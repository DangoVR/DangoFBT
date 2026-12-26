#!/usr/bin/env python3
"""Unit tests for scripts/ci-trim-cargo-cache.py."""

from __future__ import annotations

import importlib.util
import os
import tempfile
import unittest
from pathlib import Path

SCRIPT_PATH = Path(__file__).resolve().parent / "ci-trim-cargo-cache.py"
SPEC = importlib.util.spec_from_file_location("ci_trim_cargo_cache", SCRIPT_PATH)
assert SPEC is not None and SPEC.loader is not None
MOD = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MOD)


def write_blob(path: Path, size: int, mtime: float) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"x" * size)
    os.utime(path, (mtime, mtime))


class CiTrimCargoCacheTests(unittest.TestCase):
    def test_preserves_live_unit_with_old_copied_out_dir_file(self) -> None:
        """Regression test for Windows std::fs::copy preserving old crates.io mtime."""
        build_start = 1_800_000_000.0
        old_crate_mtime = 1_700_000_000.0

        with tempfile.TemporaryDirectory() as tmp:
            cargo_home = Path(tmp)
            unit = cargo_home / "targets/shared-deps/debug/build/quickjs-jit-sys/777cc3f5b047b618"
            bindings = unit / "build/script/out/bindings.rs"
            # Over 2 MiB total so the 1 MiB cap triggers pruning evaluation.
            write_blob(bindings, 2 * 1024 * 1024, old_crate_mtime)
            write_blob(unit / "fingerprint/run-build-script.json", 128, build_start + 15)
            write_blob(unit / ".cargo-last-use", 0, build_start + 15)

            rc = MOD.main(
                [
                    "--cargo-home",
                    str(cargo_home),
                    "--subdir",
                    "shared-deps",
                    "--max-targets-mib",
                    "1",
                    "--build-start-epoch",
                    str(build_start),
                ]
            )
            self.assertEqual(rc, 0)
            self.assertTrue(bindings.is_file(), "copied OUT_DIR file inside live unit must survive")
            self.assertTrue((unit / "fingerprint/run-build-script.json").is_file())

    def test_prunes_whole_stale_unit_while_keeping_reused_unit(self) -> None:
        """Warm cache hit units stay intact; orphaned old-lockfile units are removed whole."""
        build_start = 1_800_000_000.0
        old_mtime = build_start - 7200.0

        with tempfile.TemporaryDirectory() as tmp:
            cargo_home = Path(tmp)
            pkg = cargo_home / "targets/shared-deps/debug/build/serde"
            write_blob(pkg / ".cargo-gc-lock", 0, old_mtime)

            reused = pkg / "1111111111111111"
            write_blob(reused / "out/libserde.rlib", 2 * 1024 * 1024, old_mtime)
            write_blob(reused / "fingerprint/lib-serde.json", 128, old_mtime)
            write_blob(reused / ".cargo-last-use", 0, build_start + 5)

            orphan = pkg / "2222222222222222"
            write_blob(orphan / "out/libserde.rlib", 2 * 1024 * 1024, old_mtime)
            write_blob(orphan / "fingerprint/lib-serde.json", 128, old_mtime)
            write_blob(orphan / ".cargo-last-use", 0, old_mtime)
            os.utime(orphan / "fingerprint", (old_mtime, old_mtime))

            rc = MOD.main(
                [
                    "--cargo-home",
                    str(cargo_home),
                    "--subdir",
                    "shared-deps",
                    "--max-targets-mib",
                    "1",
                    "--build-start-epoch",
                    str(build_start),
                ]
            )
            self.assertEqual(rc, 0)
            self.assertTrue((reused / "out/libserde.rlib").is_file())
            self.assertFalse(orphan.exists(), "stale unit must be removed atomically as a whole directory")
            self.assertTrue(pkg.is_dir())

    def test_drops_requested_profiles_and_incremental_across_targets(self) -> None:
        build_start = 1_800_000_000.0
        with tempfile.TemporaryDirectory() as tmp:
            cargo_home = Path(tmp)
            sd = cargo_home / "targets/shared-deps"
            write_blob(sd / "describe/build/foo/aaa/out/libfoo.rlib", 1024, build_start + 1)
            write_blob(
                sd / "aarch64-linux-android/describe/build/bar/bbb/out/libbar.rlib",
                1024,
                build_start + 1,
            )
            write_blob(sd / "aarch64-linux-android/runner/build/bar/ccc/out/libbar.rlib", 1024, build_start + 1)
            write_blob(sd / "aarch64-linux-android/runner/incremental/s1/dep.bin", 1024, build_start + 1)

            rc = MOD.main(
                [
                    "--cargo-home",
                    str(cargo_home),
                    "--subdir",
                    "shared-deps",
                    "--drop-profiles",
                    "describe",
                    "--max-targets-mib",
                    "10",
                    "--build-start-epoch",
                    str(build_start),
                ]
            )
            self.assertEqual(rc, 0)
            self.assertFalse((sd / "describe").exists())
            self.assertFalse((sd / "aarch64-linux-android/describe").exists())
            self.assertFalse((sd / "aarch64-linux-android/runner/incremental").exists())
            self.assertTrue((sd / "aarch64-linux-android/runner/build/bar/ccc/out/libbar.rlib").is_file())


if __name__ == "__main__":
    unittest.main()
