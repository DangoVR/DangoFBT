#!/usr/bin/env python3
"""Post-build cache trimmer for huacnlee/cargo in GitHub Actions.

Runs strictly AFTER all build/test/packaging steps finish and right before
`actions/cache/save`, never during compilation (where `build.gc.enabled = false`
prevents mid-build cache eviction and timeout loops).

1. Removes disposable `incremental/` directories under `<cargo_home>/targets`.
2. If `<cargo_home>/targets` still exceeds `--max-targets-mib`, prunes oldest
   stale leaf artifacts strictly older than `--build-start-epoch - 60` so
   nothing compiled or updated by the current run is ever removed.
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

    # Clean up empty directories left behind by pruning.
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
        "--max-targets-mib",
        type=int,
        default=4096,
        help="Soft post-build uncompressed MiB cap for <cargo_home>/targets",
    )
    parser.add_argument(
        "--build-start-epoch",
        type=float,
        default=0.0,
        help="Unix epoch recorded before build started; files newer than this are never pruned",
    )
    args = parser.parse_args()

    cargo_home = Path(args.cargo_home)
    targets_dir = cargo_home / "targets"
    before_bytes = dir_size_bytes(targets_dir)

    inc_dirs, inc_bytes = remove_incremental_dirs(targets_dir)
    max_bytes = max(1, args.max_targets_mib) * 1024 * 1024
    cutoff = max(0.0, args.build_start_epoch - 60.0)
    stale_files, stale_bytes = prune_stale_files(targets_dir, max_bytes, cutoff)

    after_bytes = dir_size_bytes(targets_dir)
    registry_bytes = (
        dir_size_bytes(cargo_home / "registry" / "cache")
        + dir_size_bytes(cargo_home / "registry" / "index")
        + dir_size_bytes(cargo_home / "git" / "db")
    )
    mib = 1024 * 1024
    print(
        f"ci-trim-cargo-cache: targets {before_bytes / mib:.1f} MiB -> {after_bytes / mib:.1f} MiB "
        f"(removed {inc_dirs} incremental dirs / {inc_bytes / mib:.1f} MiB, "
        f"{stale_files} stale files / {stale_bytes / mib:.1f} MiB; "
        f"cap {args.max_targets_mib} MiB; registry+git {registry_bytes / mib:.1f} MiB)"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
