#!/usr/bin/env python3
"""Post-build cache trimmer for huacnlee/cargo in GitHub Actions.

Runs strictly AFTER all build/test/packaging steps finish and right before
`actions/cache/save` (on `main` only), never during compilation (where
`build.gc.enabled = false` prevents mid-build cache eviction and timeout loops).

1. Removes disposable `incremental/` directories under `<cargo_home>/targets/<subdir>`.
2. If `<cargo_home>/targets/<subdir>` still exceeds `--max-targets-mib`, prunes
   oldest stale leaf artifacts strictly older than `--build-start-epoch - 60` so
   nothing compiled or updated by the current run is ever removed.
3. Prints a per-profile uncompressed breakdown to make cache budgets auditable.
"""

from __future__ import annotations

import argparse
import os
import shutil
import sys
from pathlib import Path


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


def remove_incremental_dirs(targets_dir: Path) -> tuple[int, int]:
    removed_dirs = 0
    removed_bytes = 0
    if not targets_dir.is_dir():
        return 0, 0
    to_remove: list[Path] = []
    for root, dirs, _ in os.walk(targets_dir):
        if "incremental" in dirs:
            inc = Path(root) / "incremental"
            to_remove.append(inc)
            dirs.remove("incremental")
    for inc in to_remove:
        removed_bytes += dir_size_bytes(inc)
        shutil.rmtree(inc, ignore_errors=True)
        removed_dirs += 1
    return removed_dirs, removed_bytes


def prune_stale_files(targets_dir: Path, max_bytes: int, cutoff_epoch: float) -> tuple[int, int]:
    current_bytes = dir_size_bytes(targets_dir)
    if current_bytes <= max_bytes:
        return 0, 0

    stale_files: list[tuple[float, int, Path]] = []
    for root, _, files in os.walk(targets_dir):
        for name in files:
            fpath = Path(root) / name
            try:
                st = fpath.lstat()
            except OSError:
                continue
            if st.st_mtime < cutoff_epoch:
                stale_files.append((st.st_mtime, st.st_size, fpath))

    stale_files.sort(key=lambda item: item[0])
    removed_files = 0
    removed_bytes = 0
    for _, size, fpath in stale_files:
        if current_bytes <= max_bytes:
            break
        try:
            fpath.unlink()
            current_bytes -= size
            removed_bytes += size
            removed_files += 1
        except OSError:
            pass

    for root, dirs, files in os.walk(targets_dir, topdown=False):
        if not dirs and not files:
            p = Path(root)
            if p != targets_dir:
                try:
                    p.rmdir()
                except OSError:
                    pass
    return removed_files, removed_bytes


def main() -> int:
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
        help="Unix epoch recorded before build started; files newer than this are never pruned",
    )
    parser.add_argument(
        "--drop-profiles",
        default="",
        help="Comma-separated top-level profile directories inside <subdir> to drop post-build (e.g. describe)",
    )
    args = parser.parse_args()

    cargo_home = Path(args.cargo_home)
    targets_root = cargo_home / "targets"
    targets_dir = targets_root if args.subdir in ("", ".") else targets_root / args.subdir
    before_bytes = dir_size_bytes(targets_dir)
    all_targets_bytes = dir_size_bytes(targets_root)

    dropped_profiles: list[str] = []
    dropped_bytes = 0
    for raw_name in args.drop_profiles.split(","):
        profile_name = raw_name.strip()
        if not profile_name or "/" in profile_name or "\\" in profile_name or profile_name in (".", ".."):
            continue
        pdir = targets_dir / profile_name
        if pdir.is_dir():
            sz = dir_size_bytes(pdir)
            shutil.rmtree(pdir, ignore_errors=True)
            dropped_profiles.append(f"{profile_name}={sz / (1024 * 1024):.1f} MiB")
            dropped_bytes += sz

    inc_dirs, inc_bytes = remove_incremental_dirs(targets_dir)
    max_bytes = max(1, args.max_targets_mib) * 1024 * 1024
    cutoff = max(0.0, args.build_start_epoch - 60.0)
    stale_files, stale_bytes = prune_stale_files(targets_dir, max_bytes, cutoff)

    after_bytes = dir_size_bytes(targets_dir)
    registry_bytes = (
        dir_size_bytes(cargo_home / "registry" / "cache")
        + dir_size_bytes(cargo_home / "git" / "db")
    )
    mib = 1024 * 1024
    breakdown = format_profile_breakdown(targets_dir)
    dropped_note = f", dropped profiles [{', '.join(dropped_profiles)}] / {dropped_bytes / mib:.1f} MiB" if dropped_profiles else ""
    print(
        f"ci-trim-cargo-cache ({targets_dir}): {before_bytes / mib:.1f} MiB -> {after_bytes / mib:.1f} MiB "
        f"(all targets: {all_targets_bytes / mib:.1f} MiB; "
        f"removed {inc_dirs} incremental dirs / {inc_bytes / mib:.1f} MiB, "
        f"{stale_files} stale files / {stale_bytes / mib:.1f} MiB{dropped_note}; "
        f"cap {args.max_targets_mib} MiB; registry-cache+git {registry_bytes / mib:.1f} MiB)"
    )
    print(f"ci-trim-cargo-cache breakdown: {breakdown}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
