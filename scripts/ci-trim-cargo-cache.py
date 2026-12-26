#!/usr/bin/env python3
"""Post-build cache trimmer for huacnlee/cargo in GitHub Actions.

Runs strictly AFTER all build/test/packaging steps finish and right before
`actions/cache/save` (on `main` only), never during compilation (where
`build.gc.frequency = "never"` keeps `.cargo-last-use` timestamps updated
without running mid-build eviction).

1. Drops explicitly excluded profile directories (e.g. `describe`) at both
   top-level (`<subdir>/<profile>`) and target-nested (`<subdir>/<target>/<profile>`).
2. Removes disposable `incremental/` directories inside each profile.
3. If `<cargo_home>/targets/<subdir>` still exceeds `--max-targets-mib`, prunes
   whole atomic build-unit directories (`<profile>/build/<pkg>/<hash>/`) whose
   unit-level last-use timestamp (`.cargo-last-use` / `fingerprint/`) is
   strictly older than `--build-start-epoch - 60`. Individual files inside a
   unit are NEVER unlinked, because build scripts (e.g. `quickjs-jit-sys` on
   Windows) copy bundled source files preserving historical crates.io mtimes.
4. Prints a per-profile uncompressed breakdown to make cache budgets auditable.
"""

from __future__ import annotations

import argparse
import os
import shutil
import sys
from pathlib import Path

PROFILE_MARKERS = ("build", "incremental", "deps", ".fingerprint")
UNIT_MARKERS = (".cargo-last-use", "fingerprint", "out", "build", "run", ".cargo-variant", ".lock")
LEGACY_UNIT_MARKERS = ("fingerprint", "invoked.timestamp", "output")


def dir_size_bytes(path: Path) -> int:
    total = 0
    if not path.exists():
        return 0
    for root, _, files in os.walk(path):
        for name in files:
            try:
                total += (Path(root) / name).lstat().st_size
            except OSError:
                pass
    return total


def is_profile_dir(path: Path) -> bool:
    return path.is_dir() and any((path / marker).is_dir() for marker in PROFILE_MARKERS)


def discover_profile_dirs(targets_dir: Path) -> list[Path]:
    if not targets_dir.is_dir():
        return []
    profiles: list[Path] = []
    for entry in sorted(targets_dir.iterdir()):
        if not entry.is_dir() or entry.name == "tmp":
            continue
        if is_profile_dir(entry):
            profiles.append(entry)
        else:
            for sub in sorted(entry.iterdir()):
                if is_profile_dir(sub):
                    profiles.append(sub)
    return profiles


def format_profile_breakdown(targets_dir: Path) -> str:
    if not targets_dir.is_dir():
        return "none"
    mib = 1024 * 1024
    parts: list[tuple[int, str]] = []
    for entry in targets_dir.iterdir():
        if entry.is_dir():
            sz = dir_size_bytes(entry)
            if sz > 0:
                parts.append((sz, entry.name))
    if not parts:
        return "empty"
    parts.sort(reverse=True)
    return ", ".join(f"{name}={sz / mib:.1f} MiB" for sz, name in parts[:8])


def remove_incremental_dirs(profiles: list[Path]) -> tuple[int, int]:
    removed_dirs = 0
    removed_bytes = 0
    for profile in profiles:
        inc = profile / "incremental"
        if inc.is_dir():
            removed_bytes += dir_size_bytes(inc)
            shutil.rmtree(inc, ignore_errors=True)
            removed_dirs += 1
    return removed_dirs, removed_bytes


def safe_mtime(path: Path) -> float:
    try:
        return path.lstat().st_mtime
    except OSError:
        return 0.0


def unit_last_use_epoch(unit_dir: Path) -> float:
    """Return the latest build-activity timestamp for an atomic Cargo unit.

    Matches `huacnlee/cargo`'s `build_dir_gc.rs` semantics: combines
    `.cargo-last-use` (updated on every cache hit and build when
    `build.gc.frequency = "never"`) with `fingerprint/` mtimes so newly built
    units are always protected even if individual copied files inside `out/`
    retain old crates.io tarball timestamps.
    """
    latest = safe_mtime(unit_dir / ".cargo-last-use")
    fp_dir = unit_dir / "fingerprint"
    if fp_dir.is_dir():
        latest = max(latest, safe_mtime(fp_dir))
        try:
            for child in fp_dir.iterdir():
                latest = max(latest, safe_mtime(child))
        except OSError:
            pass
    for legacy_marker in ("invoked.timestamp", "output"):
        marker_path = unit_dir / legacy_marker
        if marker_path.exists():
            latest = max(latest, safe_mtime(marker_path))
    if latest == 0.0:
        latest = safe_mtime(unit_dir)
    return latest


def iter_build_units(profiles: list[Path]) -> list[tuple[Path, Path | None]]:
    """Return `(unit_dir, parent_pkg_dir)` pairs for all atomic build units."""
    units: list[tuple[Path, Path | None]] = []
    for profile in profiles:
        build_dir = profile / "build"
        if not build_dir.is_dir():
            continue
        for pkg_entry in sorted(build_dir.iterdir()):
            if not pkg_entry.is_dir():
                continue
            if any((pkg_entry / m).exists() for m in LEGACY_UNIT_MARKERS):
                units.append((pkg_entry, None))
                continue
            for child in sorted(pkg_entry.iterdir()):
                if not child.is_dir():
                    continue
                if any((child / m).exists() for m in UNIT_MARKERS):
                    units.append((child, pkg_entry))
    return units


def prune_stale_units(
    targets_dir: Path,
    profiles: list[Path],
    max_bytes: int,
    cutoff_epoch: float,
) -> tuple[int, int]:
    """Prune whole unused build-unit directories strictly older than `cutoff_epoch`."""
    current_bytes = dir_size_bytes(targets_dir)
    if current_bytes <= max_bytes or cutoff_epoch <= 0.0:
        return 0, 0

    stale_units: list[tuple[float, int, Path, Path | None]] = []
    for unit_dir, pkg_dir in iter_build_units(profiles):
        last_use = unit_last_use_epoch(unit_dir)
        if 0.0 < last_use < cutoff_epoch:
            size = dir_size_bytes(unit_dir)
            stale_units.append((last_use, size, unit_dir, pkg_dir))

    stale_units.sort(key=lambda item: item[0])
    removed_units = 0
    removed_bytes = 0
    touched_pkgs: set[Path] = set()
    for _, size, unit_dir, pkg_dir in stale_units:
        if current_bytes <= max_bytes:
            break
        if not unit_dir.exists():
            continue
        shutil.rmtree(unit_dir, ignore_errors=True)
        if not unit_dir.exists():
            current_bytes = max(0, current_bytes - size)
            removed_bytes += size
            removed_units += 1
            if pkg_dir is not None:
                touched_pkgs.add(pkg_dir)

    for pkg_dir in touched_pkgs:
        if not pkg_dir.is_dir():
            continue
        try:
            remaining = [p for p in pkg_dir.iterdir() if p.name != ".cargo-gc-lock"]
            if not remaining:
                shutil.rmtree(pkg_dir, ignore_errors=True)
        except OSError:
            pass

    return removed_units, removed_bytes


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="Trim huacnlee/cargo cache after CI builds.")
    parser.add_argument(
        "--cargo-home",
        default=os.environ.get("CARGO_HOME") or str(Path.home() / ".cargo"),
        help="Path to CARGO_HOME (defaults to $CARGO_HOME or ~/.cargo)",
    )
    parser.add_argument(
        "--subdir",
        default="shared-deps",
        help="Subdirectory under <cargo_home>/targets to trim (default: shared-deps; '.' for all)",
    )
    parser.add_argument(
        "--max-targets-mib",
        type=int,
        default=3000,
        help="Soft post-build uncompressed MiB cap for <cargo_home>/targets/<subdir>",
    )
    parser.add_argument(
        "--build-start-epoch",
        type=float,
        default=0.0,
        help="Unix epoch recorded before build started; units used after this are never pruned",
    )
    parser.add_argument(
        "--drop-profiles",
        default="",
        help="Comma-separated profile names inside <subdir> (top-level or target-nested) to drop post-build (e.g. describe)",
    )
    args = parser.parse_args(argv)

    cargo_home = Path(args.cargo_home)
    targets_root = cargo_home / "targets"
    targets_dir = targets_root if args.subdir in ("", ".") else targets_root / args.subdir
    before_bytes = dir_size_bytes(targets_dir)
    all_targets_bytes = dir_size_bytes(targets_root)

    drop_names = {
        raw_name.strip()
        for raw_name in args.drop_profiles.split(",")
        if raw_name.strip()
        and "/" not in raw_name
        and "\\" not in raw_name
        and raw_name.strip() not in (".", "..")
    }

    dropped_profiles: list[str] = []
    dropped_bytes = 0
    remaining_profiles: list[Path] = []
    for pdir in discover_profile_dirs(targets_dir):
        if pdir.name in drop_names:
            sz = dir_size_bytes(pdir)
            rel = pdir.relative_to(targets_dir).as_posix()
            shutil.rmtree(pdir, ignore_errors=True)
            dropped_profiles.append(f"{rel}={sz / (1024 * 1024):.1f} MiB")
            dropped_bytes += sz
            if pdir.parent != targets_dir and pdir.parent.is_dir():
                try:
                    if not any(pdir.parent.iterdir()):
                        pdir.parent.rmdir()
                except OSError:
                    pass
        else:
            remaining_profiles.append(pdir)

    inc_dirs, inc_bytes = remove_incremental_dirs(remaining_profiles)
    max_bytes = max(1, args.max_targets_mib) * 1024 * 1024
    cutoff = max(0.0, args.build_start_epoch - 60.0)
    stale_units, stale_bytes = prune_stale_units(targets_dir, remaining_profiles, max_bytes, cutoff)

    after_bytes = dir_size_bytes(targets_dir)
    registry_bytes = (
        dir_size_bytes(cargo_home / "registry" / "cache")
        + dir_size_bytes(cargo_home / "git" / "db")
    )
    mib = 1024 * 1024
    breakdown = format_profile_breakdown(targets_dir)
    dropped_note = (
        f", dropped profiles [{', '.join(dropped_profiles)}] / {dropped_bytes / mib:.1f} MiB"
        if dropped_profiles
        else ""
    )
    print(
        f"ci-trim-cargo-cache ({targets_dir}): {before_bytes / mib:.1f} MiB -> {after_bytes / mib:.1f} MiB "
        f"(all targets: {all_targets_bytes / mib:.1f} MiB; "
        f"removed {inc_dirs} incremental dirs / {inc_bytes / mib:.1f} MiB, "
        f"{stale_units} stale units / {stale_bytes / mib:.1f} MiB{dropped_note}; "
        f"cap {args.max_targets_mib} MiB; registry-cache+git {registry_bytes / mib:.1f} MiB)"
    )
    print(f"ci-trim-cargo-cache breakdown: {breakdown}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
