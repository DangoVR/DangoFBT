#!/usr/bin/env python3
"""Unit tests for cross-platform packaging scripts, updater config, and installer invariants."""

from __future__ import annotations

import base64
import hashlib
import json
import os
import platform
import plistlib
import shutil
import stat
import subprocess
import tarfile
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
PACKAGE_SH = REPO_ROOT / "scripts" / "package.sh"
PACKAGE_WIN_PS1 = REPO_ROOT / "scripts" / "package-windows.ps1"
PACKAGE_ANDROID_PS1 = REPO_ROOT / "scripts" / "package-android.ps1"
PACKAGE_IPADOS_SH = REPO_ROOT / "scripts" / "package-ipados.sh"
PACKAGE_SERVER_SH = REPO_ROOT / "scripts" / "package-server.sh"
STEAMVR_DRIVER_SH = REPO_ROOT / "scripts" / "steamvr-driver.sh"
DEV_SH = REPO_ROOT / "scripts" / "dev.sh"
SYNC_AND_VERIFY_WIN_SH = REPO_ROOT / "scripts" / "sync-and-verify-win.sh"
INSTALLER_ISS = REPO_ROOT / "packaging" / "windows" / "installer.iss"
RELEASE_YML = REPO_ROOT / ".github" / "workflows" / "release.yml"

TEST_KEY_A = base64.b64encode(bytes(range(32))).decode("ascii")
TEST_KEY_B = base64.b64encode(bytes(range(32, 64))).decode("ascii")
TEST_KEY_C = base64.b64encode(bytes(range(64, 96))).decode("ascii")


def clean_updater_env(extra: dict[str, str] | None = None) -> dict[str, str]:
    env = {
        k: v
        for k, v in os.environ.items()
        if not k.startswith("DANGOFBT_UPDATER_")
        and not k.startswith("DANGOFBT_MACOS_")
        and not k.startswith("DANGOFBT_FLATPAK_")
        and k not in {
            "DANGOFBT_BUNDLED_EXTENSIONS_DIR",
            "APPLE_ID",
            "APPLE_TEAM_ID",
            "APPLE_APP_SPECIFIC_PASSWORD",
        }
    }
    if extra:
        env.update(extra)
    return env


def run_package_sh_fn(
    fn_call: str,
    env: dict[str, str] | None = None,
) -> subprocess.CompletedProcess[str]:
    cmd = f'source "{PACKAGE_SH}" && {fn_call}'
    return subprocess.run(
        ["bash", "-euo", "pipefail", "-c", cmd],
        cwd=REPO_ROOT,
        env=clean_updater_env(env),
        text=True,
        capture_output=True,
    )


def write_stub_executable(path: Path, content: str) -> None:
    path.write_text(content, encoding="utf-8")
    path.chmod(0o755)


class TestUpdaterConfigGeneration(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def write_manifest(self, data: dict) -> Path:
        path = self.tmp / "nsh.json"
        path.write_text(json.dumps(data), encoding="utf-8")
        return path

    def base_manifest(self) -> dict:
        return {
            "name": "DangoFBT",
            "id": "dev.dangovr.dangofbt",
            "version": "26.12.0-beta.2",
            "build": 2,
        }

    def test_app_only_from_env_uses_default_urls(self) -> None:
        manifest = self.write_manifest(self.base_manifest())
        out = self.tmp / "nsh-updater.json"
        res = run_package_sh_fn(
            f'write_updater_config "{manifest}" "{out}" 1',
            env={"DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A},
        )
        self.assertEqual(res.returncode, 0, res.stderr)
        cfg = json.loads(out.read_text(encoding="utf-8"))
        self.assertNotIn("updater", cfg)
        self.assertEqual(cfg["id"], "dev.dangovr.dangofbt")
        self.assertEqual(cfg["name"], "DangoFBT")
        self.assertEqual(cfg["version"], "26.12.0-beta.2")
        self.assertEqual(cfg["build"], 2)
        self.assertIsInstance(cfg["build"], int)
        self.assertEqual(cfg["url"], "https://updates.dangovr.dev/dangofbt/stable/latest.json")
        self.assertEqual(
            cfg["channels"],
            {
                "beta": "https://updates.dangovr.dev/dangofbt/beta/latest.json",
                "nightly": "https://updates.dangovr.dev/dangofbt/nightly/latest.json",
            },
        )
        self.assertEqual(cfg["publicKey"], TEST_KEY_A)
        self.assertNotIn("extensions", cfg)
        self.assertNotIn("packages", cfg)

    def test_preserves_custom_manifest_nightly_url_and_blank_env_fallback(self) -> None:
        data = self.base_manifest()
        data["updater"] = {
            "url": "https://custom.example/stable/latest.json",
            "channels": {
                "beta": "https://custom.example/beta/latest.json",
                "nightly": "https://custom.example/nightly/latest.json",
            },
            "publicKey": TEST_KEY_A,
        }
        manifest = self.write_manifest(data)
        out = self.tmp / "nsh-updater.json"
        # Unset and whitespace-only env vars must preserve the manifest's custom nightly URL.
        res = run_package_sh_fn(
            f'write_updater_config "{manifest}" "{out}" 1',
            env={
                "DANGOFBT_UPDATER_NIGHTLY_URL": "   ",
            },
        )
        self.assertEqual(res.returncode, 0, res.stderr)
        cfg = json.loads(out.read_text(encoding="utf-8"))
        self.assertEqual(cfg["url"], "https://custom.example/stable/latest.json")
        self.assertEqual(cfg["channels"]["beta"], "https://custom.example/beta/latest.json")
        self.assertEqual(cfg["channels"]["nightly"], "https://custom.example/nightly/latest.json")

        # Reject invalid nightly URL from env.
        bad = run_package_sh_fn(
            f'write_updater_config "{manifest}" "{out}" 1',
            env={
                "DANGOFBT_UPDATER_NIGHTLY_URL": "http://insecure.example/nightly/latest.json",
            },
        )
        self.assertNotEqual(bad.returncode, 0)

    def test_env_overrides_nsh_json_updater_values(self) -> None:
        data = self.base_manifest()
        data["updater"] = {
            "url": "https://old.example/stable/latest.json",
            "channels": {
                "beta": "https://old.example/beta/latest.json",
                "nightly": "https://old.example/nightly/latest.json",
            },
            "publicKey": TEST_KEY_A,
        }
        manifest = self.write_manifest(data)
        out = self.tmp / "nsh-updater.json"
        res = run_package_sh_fn(
            f'write_updater_config "{manifest}" "{out}" 1',
            env={
                "DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_B,
                "DANGOFBT_UPDATER_URL": "https://override.example/stable/latest.json",
                "DANGOFBT_UPDATER_BETA_URL": "https://override.example/beta/latest.json",
                "DANGOFBT_UPDATER_NIGHTLY_URL": "https://override.example/nightly/latest.json",
            },
        )
        self.assertEqual(res.returncode, 0, res.stderr)
        cfg = json.loads(out.read_text(encoding="utf-8"))
        self.assertEqual(cfg["publicKey"], TEST_KEY_B)
        self.assertEqual(cfg["url"], "https://override.example/stable/latest.json")
        self.assertEqual(cfg["channels"]["beta"], "https://override.example/beta/latest.json")
        self.assertEqual(cfg["channels"]["nightly"], "https://override.example/nightly/latest.json")

    def test_extensions_only_without_public_key(self) -> None:
        data = self.base_manifest()
        data["extensions"] = {
            "api": "1.1",
            "roots": [TEST_KEY_B],
        }
        manifest = self.write_manifest(data)
        out = self.tmp / "nsh-updater.json"
        res = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 0')
        self.assertEqual(res.returncode, 0, res.stderr)
        cfg = json.loads(out.read_text(encoding="utf-8"))
        self.assertEqual(cfg["id"], "dev.dangovr.dangofbt")
        self.assertEqual(cfg["name"], "DangoFBT")
        self.assertEqual(cfg["version"], "26.12.0-beta.2")
        self.assertEqual(cfg["build"], 2)
        self.assertEqual(cfg["extensions"], {"api": "1.1", "roots": [TEST_KEY_B]})
        self.assertNotIn("url", cfg)
        self.assertNotIn("channels", cfg)
        self.assertNotIn("publicKey", cfg)

        res_req = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 1')
        self.assertNotEqual(res_req.returncode, 0)

    def test_combined_app_packages_and_extensions(self) -> None:
        data = self.base_manifest()
        data["updater"] = {
            "publicKey": TEST_KEY_A,
            "packages": {"roots": [TEST_KEY_B]},
        }
        data["extensions"] = {
            "api": "1.1",
            "roots": [TEST_KEY_C],
        }
        manifest = self.write_manifest(data)
        out = self.tmp / "nsh-updater.json"
        res = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 1')
        self.assertEqual(res.returncode, 0, res.stderr)
        cfg = json.loads(out.read_text(encoding="utf-8"))
        self.assertNotIn("updater", cfg)
        self.assertEqual(cfg["publicKey"], TEST_KEY_A)
        self.assertEqual(cfg["packages"], {"roots": [TEST_KEY_B]})
        self.assertEqual(cfg["extensions"], {"api": "1.1", "roots": [TEST_KEY_C]})

    def test_unsigned_dev_build_omits_file_and_cleans_stale(self) -> None:
        manifest = self.write_manifest(self.base_manifest())
        out = self.tmp / "nsh-updater.json"
        out.write_text('{"stale":true}', encoding="utf-8")
        res = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 0')
        self.assertEqual(res.returncode, 0, res.stderr)
        self.assertFalse(out.exists())

    def test_require_updater_fails_without_key(self) -> None:
        manifest = self.write_manifest(self.base_manifest())
        out = self.tmp / "nsh-updater.json"
        res = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 1')
        self.assertNotEqual(res.returncode, 0)
        self.assertIn("public key", res.stderr.lower())

    def test_validates_build_range_1_to_65535(self) -> None:
        out = self.tmp / "nsh-updater.json"
        for bad_build in (None, 0, -1, 65536, "2", True, 1.5):
            with self.subTest(bad_build=bad_build):
                data = self.base_manifest()
                if bad_build is None:
                    del data["build"]
                else:
                    data["build"] = bad_build
                manifest = self.write_manifest(data)
                res = run_package_sh_fn(
                    f'write_updater_config "{manifest}" "{out}" 0',
                    env={"DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A},
                )
                self.assertNotEqual(res.returncode, 0)

        for ok_build in (1, 65535):
            with self.subTest(ok_build=ok_build):
                data = self.base_manifest()
                data["build"] = ok_build
                manifest = self.write_manifest(data)
                res = run_package_sh_fn(
                    f'write_updater_config "{manifest}" "{out}" 1',
                    env={"DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A},
                )
                self.assertEqual(res.returncode, 0, res.stderr)
                self.assertEqual(json.loads(out.read_text(encoding="utf-8"))["build"], ok_build)

    def test_validates_allow_http_requires_runtime_source(self) -> None:
        out = self.tmp / "nsh-updater.json"

        bad_app = self.base_manifest()
        bad_app["updater"] = {"publicKey": TEST_KEY_A, "allowHttp": True}
        manifest = self.write_manifest(bad_app)
        res = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 1')
        self.assertNotEqual(res.returncode, 0)

        ok_app = self.base_manifest()
        ok_app["updater"] = {"publicKey": TEST_KEY_A, "source": "runtime", "allowHttp": True}
        manifest = self.write_manifest(ok_app)
        res_ok = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 1')
        self.assertEqual(res_ok.returncode, 0, res_ok.stderr)
        cfg = json.loads(out.read_text(encoding="utf-8"))
        self.assertEqual(cfg["source"], "runtime")
        self.assertTrue(cfg["allowHttp"])

        bad_pkg = self.base_manifest()
        bad_pkg["updater"] = {
            "publicKey": TEST_KEY_A,
            "packages": {"roots": [TEST_KEY_B], "allowHttp": True},
        }
        manifest = self.write_manifest(bad_pkg)
        res_pkg = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 1')
        self.assertNotEqual(res_pkg.returncode, 0)

        for non_bool in ("false", "true", 1, 0, None):
            with self.subTest(non_bool=non_bool):
                bad_type = self.base_manifest()
                bad_type["updater"] = {"publicKey": TEST_KEY_A, "source": "runtime", "allowHttp": non_bool}
                manifest = self.write_manifest(bad_type)
                res_bad = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 1')
                self.assertNotEqual(res_bad.returncode, 0)

                bad_pkg_type = self.base_manifest()
                bad_pkg_type["updater"] = {
                    "publicKey": TEST_KEY_A,
                    "packages": {"roots": [TEST_KEY_B], "source": "runtime", "allowHttp": non_bool},
                }
                manifest = self.write_manifest(bad_pkg_type)
                res_pkg_bad = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 1')
                self.assertNotEqual(res_pkg_bad.returncode, 0)

    def test_rejects_invalid_public_keys(self) -> None:
        manifest = self.write_manifest(self.base_manifest())
        out = self.tmp / "nsh-updater.json"
        bad_keys = [
            "not-base64!!!",
            base64.b64encode(b"x" * 16).decode("ascii"),
            base64.b64encode(b"x" * 31).decode("ascii"),
            base64.b64encode(b"x" * 33).decode("ascii"),
            TEST_KEY_A[:10] + " " + TEST_KEY_A[10:],
        ]
        for bad_key in bad_keys:
            with self.subTest(bad_key=bad_key):
                res = run_package_sh_fn(
                    f'write_updater_config "{manifest}" "{out}" 1',
                    env={"DANGOFBT_UPDATER_PUBLIC_KEY": bad_key},
                )
                self.assertNotEqual(res.returncode, 0)

    def test_rejects_invalid_urls_and_accepts_loopback_http(self) -> None:
        manifest = self.write_manifest(self.base_manifest())
        out = self.tmp / "nsh-updater.json"
        bad_urls = [
            "http://updates.dangovr.dev/dangofbt/stable/latest.json",
            "ftp://updates.dangovr.dev/dangofbt/stable/latest.json",
            "https://user:pass@updates.dangovr.dev/dangofbt/stable/latest.json",
            "https://updates.dangovr.dev\\evil/latest.json",
            "https://updates.dangovr.dev:70000/latest.json",
            "not-a-url",
        ]
        for bad_url in bad_urls:
            with self.subTest(bad_url=bad_url):
                res = run_package_sh_fn(
                    f'write_updater_config "{manifest}" "{out}" 1',
                    env={
                        "DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A,
                        "DANGOFBT_UPDATER_URL": bad_url,
                    },
                )
                self.assertNotEqual(res.returncode, 0)

        loopback_urls = [
            "http://127.0.0.1:8080/stable/latest.json",
            "http://localhost:8080/stable/latest.json",
            "http://[::1]:8080/stable/latest.json",
        ]
        for ok_url in loopback_urls:
            with self.subTest(ok_url=ok_url):
                res = run_package_sh_fn(
                    f'write_updater_config "{manifest}" "{out}" 1',
                    env={
                        "DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A,
                        "DANGOFBT_UPDATER_URL": ok_url,
                        "DANGOFBT_UPDATER_BETA_URL": "http://127.0.0.1:8080/beta/latest.json",
                    },
                )
                self.assertEqual(res.returncode, 0, res.stderr)
                cfg = json.loads(out.read_text(encoding="utf-8"))
                self.assertEqual(cfg["url"], ok_url)

    def test_rejects_invalid_extension_and_package_roots(self) -> None:
        out = self.tmp / "nsh-updater.json"
        for field in ("extensions", "packages"):
            with self.subTest(field=field):
                data = self.base_manifest()
                if field == "extensions":
                    data["extensions"] = {"api": "1.1", "roots": []}
                else:
                    data["updater"] = {"publicKey": TEST_KEY_A, "packages": {"roots": ["bad"]}}
                manifest = self.write_manifest(data)
                res = run_package_sh_fn(f'write_updater_config "{manifest}" "{out}" 0')
                self.assertNotEqual(res.returncode, 0)

    def test_patch_app_json_injects_build_and_preserves_canonical_id(self) -> None:
        manifest = self.write_manifest(self.base_manifest())
        app_json = self.tmp / "app.json"
        app_json.write_text(
            json.dumps(
                {
                    "name": "DangoFBT",
                    "id": "dev.dangovr.DangoFBT",
                    "version": "26.12.0-beta.2",
                    "appearance": "dark",
                    "singleInstance": True,
                }
            ),
            encoding="utf-8",
        )
        res = run_package_sh_fn(f'patch_app_json "{app_json}" "{manifest}"')
        self.assertEqual(res.returncode, 0, res.stderr)
        patched = json.loads(app_json.read_text(encoding="utf-8"))
        self.assertEqual(patched["id"], "dev.dangovr.dangofbt")
        self.assertEqual(patched["build"], 2)
        self.assertEqual(patched["appearance"], "dark")
        self.assertTrue(patched["singleInstance"])


class TestLinuxPackagingAndInventory(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def _create_stub_toolchain(self) -> tuple[Path, Path, Path]:
        bin_dir = self.tmp / "bin"
        bin_dir.mkdir(exist_ok=True)
        target_dir = self.tmp / "cargo-target"
        driver_so = target_dir / "release" / "libdangofbt_openvr_driver.so"
        driver_so.parent.mkdir(parents=True, exist_ok=True)
        driver_so.write_bytes(b"\x7fELFdriver")
        record_file = self.tmp / "records.log"

        write_stub_executable(
            bin_dir / "cargo",
            f"""#!/usr/bin/env bash
set -euo pipefail
if [ "${{1:-}}" = "metadata" ]; then
  printf '{{"target_directory":"{target_dir}"}}\\n'
  exit 0
fi
exit 0
""",
        )
        write_stub_executable(
            bin_dir / "woff2_decompress",
            """#!/usr/bin/env bash
set -euo pipefail
src="$1"
printf 'fake-ttf' > "${src%.woff2}.ttf"
""",
        )
        # Reproduce real NSH app.json output: omits "build", uses --id when passed.
        write_stub_executable(
            bin_dir / "nsh",
            f"""#!/usr/bin/env bash
set -euo pipefail
if [ "${{1:-}}" = "build" ]; then
  out=""
  while [ "$#" -gt 0 ]; do
    if [ "$1" = "--out" ]; then out="$2"; shift 2; else shift; fi
  done
  mkdir -p "$out"
  printf 'console.log("overlay");\\n' > "$out/bundle.js"
  exit 0
fi
if [ "${{1:-}}" = "package" ]; then
  out=""
  fmt="tar"
  id="dev.dangovr.dangofbt"
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --out) out="$2"; shift 2 ;;
      --format) fmt="$2"; shift 2 ;;
      --id) id="$2"; shift 2 ;;
      *) shift ;;
    esac
  done
  mkdir -p "$out/DangoFBT/nsh/assets"
  printf '#!/bin/sh\\nexit 0\\n' > "$out/DangoFBT/DangoFBT"
  chmod 755 "$out/DangoFBT/DangoFBT"
  printf '{{"name":"DangoFBT","id":"%s","version":"26.12.0-beta.2","appearance":"dark"}}' "$id" > "$out/DangoFBT/nsh/app.json"
  printf 'desktop' > "$out/DangoFBT/$id.desktop"
  printf 'png' > "$out/DangoFBT/$id.png"
  printf 'meta' > "$out/DangoFBT/$id.metainfo.xml"
  tar -czf "$out/DangoFBT.tar.gz" -C "$out" DangoFBT
  if [ -e "$out/DangoFBT/nsh/assets/standalone-inventory.json" ]; then
    printf 'post-tar-inventory:present:%s\\n' "$fmt" >> "{record_file}"
  else
    printf 'post-tar-inventory:absent:%s\\n' "$fmt" >> "{record_file}"
  fi
  exit 0
fi
exit 1
""",
        )
        write_stub_executable(
            bin_dir / "flatpak",
            f"""#!/usr/bin/env bash
set -euo pipefail
case "${{1:-}}" in
  --default-arch)
    echo "x86_64"
    ;;
  info)
    exit 0
    ;;
  build-init)
    mkdir -p "$2/files"
    ;;
  build-finish)
    exit 0
    ;;
  build-export)
    printf 'flatpak-build-export:%s\\n' "$*" >> "{record_file}"
    build_dir=""
    for arg in "$@"; do
      if [ -d "$arg/files" ]; then build_dir="$arg"; fi
    done
    if [ -n "$build_dir" ] && [ -e "$build_dir/files/bin/nsh/assets/standalone-inventory.json" ]; then
      printf 'flatpak-inventory:present\\n' >> "{record_file}"
    else
      printf 'flatpak-inventory:absent\\n' >> "{record_file}"
    fi
    if [ -n "$build_dir" ] && [ -f "$build_dir/files/bin/nsh/app.json" ]; then
      printf 'flatpak-app-json:%s\\n' "$(cat "$build_dir/files/bin/nsh/app.json")" >> "{record_file}"
    fi
    if [ -n "$build_dir" ] && [ -d "$build_dir/files/bin/nsh/assets/bundled-extensions" ]; then
      for ext_f in "$build_dir/files/bin/nsh/assets/bundled-extensions"/*; do
        [ -e "$ext_f" ] || continue
        printf 'flatpak-bundled-ext:%s\\n' "$(basename "$ext_f")" >> "{record_file}"
      done
    fi
    ;;
  build-bundle)
    shift
    out_fp=""
    for arg in "$@"; do
      case "$arg" in
        *.flatpak) out_fp="$arg" ;;
      esac
    done
    printf 'fake-flatpak' > "$out_fp"
    ;;
esac
""",
        )
        return bin_dir, target_dir, record_file

    def test_write_standalone_inventory_schema_and_sorting(self) -> None:
        stage = self.tmp / "stage"
        (stage / "nsh" / "assets").mkdir(parents=True)
        (stage / "drivers" / "dangofbt").mkdir(parents=True)
        (stage / "DangoFBT").write_text("bin", encoding="utf-8")
        (stage / "nsh" / "app.json").write_text("{}", encoding="utf-8")
        (stage / "drivers" / "dangofbt" / "driver.vrdrivermanifest").write_text("{}", encoding="utf-8")

        res = run_package_sh_fn(
            f'write_standalone_inventory "{stage}" "{REPO_ROOT / "nsh.json"}" "linux-x86_64"'
        )
        self.assertEqual(res.returncode, 0, res.stderr)
        inv_path = stage / "nsh" / "assets" / "standalone-inventory.json"
        inv = json.loads(inv_path.read_text(encoding="utf-8"))
        self.assertEqual(inv["schemaVersion"], 1)
        self.assertEqual(inv["distribution"], "standalone")
        self.assertEqual(inv["platform"], "linux-x86_64")
        self.assertEqual(inv["appId"], "dev.dangovr.dangofbt")
        self.assertEqual(
            inv["files"],
            [
                "DangoFBT",
                "drivers/dangofbt/driver.vrdrivermanifest",
                "nsh/app.json",
                "nsh/assets/standalone-inventory.json",
            ],
        )

    def test_write_standalone_inventory_rejects_symlinks(self) -> None:
        stage = self.tmp / "stage-symlink"
        (stage / "nsh" / "assets").mkdir(parents=True)
        (stage / "DangoFBT").write_text("bin", encoding="utf-8")
        os.symlink("DangoFBT", stage / "stray-link")

        res = run_package_sh_fn(
            f'write_standalone_inventory "{stage}" "{REPO_ROOT / "nsh.json"}" "linux-x86_64"'
        )
        self.assertNotEqual(res.returncode, 0)
        self.assertIn("symlink", res.stderr.lower())

        (stage / "stray-link").unlink()
        os.symlink("nsh", stage / "dir-link")
        res_dir = run_package_sh_fn(
            f'write_standalone_inventory "{stage}" "{REPO_ROOT / "nsh.json"}" "linux-x86_64"'
        )
        self.assertNotEqual(res_dir.returncode, 0)
        self.assertIn("symlink", res_dir.stderr.lower())

    def test_package_sh_tar_includes_updater_build_inventory_and_modes(self) -> None:
        bin_dir, _, record_file = self._create_stub_toolchain()
        out_dir = self.tmp / "out-tar"
        env = clean_updater_env(
            {
                "PATH": f"{bin_dir}:{os.environ['PATH']}",
                "DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A,
            }
        )
        res = subprocess.run(
            ["bash", str(PACKAGE_SH), "--target", "linux", "--format", "tar", "--require-updater", "--out", str(out_dir)],
            cwd=REPO_ROOT,
            env=env,
            text=True,
            capture_output=True,
        )
        self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
        archive = out_dir / "DangoFBT.tar.gz"
        self.assertTrue(archive.is_file())

        manifest = json.loads((REPO_ROOT / "nsh.json").read_text(encoding="utf-8"))
        expected_build = manifest["build"]
        with tarfile.open(archive, "r:gz") as tf:
            members = tf.getmembers()
            file_members = [m for m in members if m.isfile()]
            roots = {m.name.split("/", 1)[0] for m in members}
            self.assertEqual(roots, {"DangoFBT"})

            app_member = tf.extractfile("DangoFBT/nsh/app.json")
            self.assertIsNotNone(app_member)
            app_json = json.loads(app_member.read().decode("utf-8"))
            self.assertEqual(app_json["build"], expected_build)
            self.assertEqual(app_json["id"], "dev.dangovr.dangofbt")
            self.assertEqual(app_json["appearance"], "dark")

            rel_files = sorted(m.name[len("DangoFBT/") :] for m in file_members)
            inv_member = tf.extractfile("DangoFBT/nsh/assets/standalone-inventory.json")
            self.assertIsNotNone(inv_member)
            inv = json.loads(inv_member.read().decode("utf-8"))
            self.assertEqual(inv["files"], rel_files)
            self.assertEqual(inv["distribution"], "standalone")

            upd_member = tf.extractfile("DangoFBT/nsh/assets/nsh-updater.json")
            self.assertIsNotNone(upd_member)
            upd = json.loads(upd_member.read().decode("utf-8"))
            self.assertEqual(upd["publicKey"], TEST_KEY_A)
            self.assertEqual(upd["extensions"], manifest["extensions"])
            self.assertEqual(upd["extensions"]["api"], "2.0")
            self.assertTrue(upd["extensions"]["roots"])
            self.assertNotIn("updater", upd)

            modes = {m.name: stat.S_IMODE(m.mode) for m in file_members}
            for exe in (
                "DangoFBT/DangoFBT",
                "DangoFBT/steamvr-driver.sh",
                "DangoFBT/drivers/dangofbt/bin/linux64/driver_dangofbt.so",
            ):
                self.assertEqual(modes[exe] & 0o755, 0o755, f"{exe} mode={oct(modes[exe])}")

        self.assertIn("post-tar-inventory:present:tar", record_file.read_text(encoding="utf-8"))

    def test_stage_bundled_extensions_validation_and_stale_cleanup(self) -> None:
        assets = self.tmp / "assets"
        stale_dir = assets / "bundled-extensions"
        stale_dir.mkdir(parents=True)
        (stale_dir / "dev.dangovr.dangofbt.stale.nshpkg").write_bytes(b"NSHPstale")

        # Empty source clears stale bundled-extensions directory.
        res_empty = run_package_sh_fn(f'stage_bundled_extensions "{assets}" ""')
        self.assertEqual(res_empty.returncode, 0, res_empty.stderr)
        self.assertFalse(stale_dir.exists())

        # Valid official extension packages are copied with 0644 permissions.
        valid_dir = self.tmp / "valid-exts"
        valid_dir.mkdir()
        pkg_a = valid_dir / "dev.dangovr.dangofbt.slimenrf.nshpkg"
        pkg_b = valid_dir / "dev.dangovr.dangofbt.slimenrf.devtools.nshpkg"
        pkg_a.write_bytes(b"NSHP\x00\x01manager")
        pkg_b.write_bytes(b"NSHP\x00\x01devtools")
        res_ok = run_package_sh_fn(f'stage_bundled_extensions "{assets}" "{valid_dir}"')
        self.assertEqual(res_ok.returncode, 0, res_ok.stderr)
        self.assertEqual((stale_dir / pkg_a.name).read_bytes(), b"NSHP\x00\x01manager")
        self.assertEqual((stale_dir / pkg_b.name).read_bytes(), b"NSHP\x00\x01devtools")
        self.assertEqual(stat.S_IMODE((stale_dir / pkg_a.name).stat().st_mode), 0o644)

        # Reject symlinked source directory.
        sym_dir = self.tmp / "sym-exts"
        os.symlink(valid_dir, sym_dir)
        res_sym_dir = run_package_sh_fn(f'stage_bundled_extensions "{assets}" "{sym_dir}"')
        self.assertNotEqual(res_sym_dir.returncode, 0)
        self.assertIn("symlink", res_sym_dir.stderr.lower())

        # Reject symlinked .nshpkg file inside directory.
        sym_file_dir = self.tmp / "sym-file-exts"
        sym_file_dir.mkdir()
        os.symlink(pkg_a, sym_file_dir / "dev.dangovr.dangofbt.slimenrf.nshpkg")
        res_sym_file = run_package_sh_fn(f'stage_bundled_extensions "{assets}" "{sym_file_dir}"')
        self.assertNotEqual(res_sym_file.returncode, 0)
        self.assertIn("symlink", res_sym_file.stderr.lower())

        # Reject empty directory.
        empty_dir = self.tmp / "empty-exts"
        empty_dir.mkdir()
        res_no_pkg = run_package_sh_fn(f'stage_bundled_extensions "{assets}" "{empty_dir}"')
        self.assertNotEqual(res_no_pkg.returncode, 0)
        self.assertIn("no *.nshpkg", res_no_pkg.stderr.lower())

        # Reject subdirectories.
        sub_dir = self.tmp / "subdir-exts"
        (sub_dir / "nested").mkdir(parents=True)
        (sub_dir / "dev.dangovr.dangofbt.slimenrf.nshpkg").write_bytes(b"NSHPpayload")
        res_subdir = run_package_sh_fn(f'stage_bundled_extensions "{assets}" "{sub_dir}"')
        self.assertNotEqual(res_subdir.returncode, 0)

        # Reject non-dev.dangovr.dangofbt.* filenames (including legacy dev.dangovr.*),
        # '..' segments, trailing '.', and non-.nshpkg files.
        for bad_name in (
            "com.example.other.nshpkg",
            "dev.dangovr.slimenrf.nshpkg",
            "dev.dangovr.slimenrf.devtools.nshpkg",
            "dev.dangovr.dangofbt.nshpkg",
            "dev.dangovr.dangofbt..bad.nshpkg",
            "dev.dangovr.dangofbt.bad..nshpkg",
            "dev.dangovr.dangofbt.bad!.nshpkg",
            "dev.dangovr.dangofbt.slimenrf.txt",
        ):
            with self.subTest(bad_name=bad_name):
                bad_dir = self.tmp / f"bad-name-{abs(hash(bad_name))}"
                bad_dir.mkdir()
                (bad_dir / bad_name).write_bytes(b"NSHPpayload")
                res_bad = run_package_sh_fn(f'stage_bundled_extensions "{assets}" "{bad_dir}"')
                self.assertNotEqual(res_bad.returncode, 0)

        # Reject empty/truncated files and invalid magic bytes.
        for label, payload in (
            ("empty", b""),
            ("short", b"NSH"),
            ("zip-magic", b"PK\x03\x04payload"),
            ("wrong-magic", b"NOPEpayload"),
        ):
            with self.subTest(bad_magic=label):
                bad_dir = self.tmp / f"bad-magic-{label}"
                bad_dir.mkdir()
                (bad_dir / "dev.dangovr.dangofbt.slimenrf.nshpkg").write_bytes(payload)
                res_bad = run_package_sh_fn(f'stage_bundled_extensions "{assets}" "{bad_dir}"')
                self.assertNotEqual(res_bad.returncode, 0)

    def test_package_sh_bundled_extensions_staged_in_tar_inventory_and_flatpak(self) -> None:
        bin_dir, _, record_file = self._create_stub_toolchain()
        ext_dir = self.tmp / "bundled-exts"
        ext_dir.mkdir()
        mgr_bytes = b"NSHP\x00\x01slimenrf-manager-pkg"
        dev_bytes = b"NSHP\x00\x01slimenrf-devtools-pkg"
        (ext_dir / "dev.dangovr.dangofbt.slimenrf.nshpkg").write_bytes(mgr_bytes)
        (ext_dir / "dev.dangovr.dangofbt.slimenrf.devtools.nshpkg").write_bytes(dev_bytes)

        out_tar = self.tmp / "out-tar-exts"
        env = clean_updater_env(
            {
                "PATH": f"{bin_dir}:{os.environ['PATH']}",
                "DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A,
            }
        )
        res_tar = subprocess.run(
            [
                "bash",
                str(PACKAGE_SH),
                "--target",
                "linux",
                "--format",
                "tar",
                "--require-updater",
                "--bundled-extensions-dir",
                str(ext_dir),
                "--out",
                str(out_tar),
            ],
            cwd=REPO_ROOT,
            env=env,
            text=True,
            capture_output=True,
        )
        self.assertEqual(res_tar.returncode, 0, res_tar.stderr + res_tar.stdout)
        with tarfile.open(out_tar / "DangoFBT.tar.gz", "r:gz") as tf:
            file_members = [m for m in tf.getmembers() if m.isfile()]
            rel_files = sorted(m.name[len("DangoFBT/") :] for m in file_members)
            self.assertIn("nsh/assets/bundled-extensions/dev.dangovr.dangofbt.slimenrf.nshpkg", rel_files)
            self.assertIn("nsh/assets/bundled-extensions/dev.dangovr.dangofbt.slimenrf.devtools.nshpkg", rel_files)
            self.assertEqual(
                tf.extractfile("DangoFBT/nsh/assets/bundled-extensions/dev.dangovr.dangofbt.slimenrf.nshpkg").read(),
                mgr_bytes,
            )
            self.assertEqual(
                tf.extractfile("DangoFBT/nsh/assets/bundled-extensions/dev.dangovr.dangofbt.slimenrf.devtools.nshpkg").read(),
                dev_bytes,
            )
            inv = json.loads(tf.extractfile("DangoFBT/nsh/assets/standalone-inventory.json").read().decode("utf-8"))
            self.assertEqual(inv["files"], rel_files)
            self.assertIn("nsh/assets/bundled-extensions/dev.dangovr.dangofbt.slimenrf.nshpkg", inv["files"])
            self.assertIn("nsh/assets/bundled-extensions/dev.dangovr.dangofbt.slimenrf.devtools.nshpkg", inv["files"])

        # Flatpak must include bundled extensions and still omit standalone-inventory.json.
        if record_file.exists():
            record_file.unlink()
        out_fp = self.tmp / "out-fp-exts"
        res_fp = subprocess.run(
            [
                "bash",
                str(PACKAGE_SH),
                "--target",
                "linux",
                "--format",
                "flatpak",
                "--bundled-extensions-dir",
                str(ext_dir),
                "--out",
                str(out_fp),
            ],
            cwd=REPO_ROOT,
            env=env,
            text=True,
            capture_output=True,
        )
        self.assertEqual(res_fp.returncode, 0, res_fp.stderr + res_fp.stdout)
        records = record_file.read_text(encoding="utf-8")
        self.assertIn("flatpak-inventory:absent", records)
        self.assertIn("flatpak-bundled-ext:dev.dangovr.dangofbt.slimenrf.nshpkg", records)
        self.assertIn("flatpak-bundled-ext:dev.dangovr.dangofbt.slimenrf.devtools.nshpkg", records)

        # Invalid --bundled-extensions-dir fails fast before compiling.
        bad_dir = self.tmp / "bad-cli-exts"
        bad_dir.mkdir()
        (bad_dir / "dev.dangovr.dangofbt.slimenrf.nshpkg").write_bytes(b"NOPEbadmagic")
        res_bad = subprocess.run(
            [
                "bash",
                str(PACKAGE_SH),
                "--target",
                "linux",
                "--format",
                "tar",
                "--bundled-extensions-dir",
                str(bad_dir),
                "--out",
                str(self.tmp / "out-bad"),
            ],
            cwd=REPO_ROOT,
            env=env,
            text=True,
            capture_output=True,
        )
        self.assertNotEqual(res_bad.returncode, 0)
        self.assertIn("magic", res_bad.stderr.lower())

        # Legacy dev.dangovr.slimenrf.nshpkg (without .dangofbt.) is rejected by --bundled-extensions-dir.
        legacy_dir = self.tmp / "legacy-cli-exts"
        legacy_dir.mkdir()
        (legacy_dir / "dev.dangovr.slimenrf.nshpkg").write_bytes(mgr_bytes)
        res_legacy = subprocess.run(
            [
                "bash",
                str(PACKAGE_SH),
                "--target",
                "linux",
                "--format",
                "tar",
                "--bundled-extensions-dir",
                str(legacy_dir),
                "--out",
                str(self.tmp / "out-legacy"),
            ],
            cwd=REPO_ROOT,
            env=env,
            text=True,
            capture_output=True,
        )
        self.assertNotEqual(res_legacy.returncode, 0)
        self.assertIn("dev\\.dangovr\\.dangofbt\\.", res_legacy.stderr)

    def test_plugin_sdk_declaration_matches_template_copy(self) -> None:
        sdk = (REPO_ROOT / "sdk" / "dango-plugin-api.d.ts").read_bytes()
        sdk_ui = (REPO_ROOT / "sdk" / "dango-plugin-ui.d.ts").read_bytes()
        for target_dir in (
            REPO_ROOT / "examples" / "plugin-template",
            REPO_ROOT / "extensions" / "slimenrf-manager",
            REPO_ROOT / "extensions" / "slimenrf-devtools",
        ):
            with self.subTest(target=target_dir.relative_to(REPO_ROOT).as_posix()):
                self.assertEqual(sdk, (target_dir / "host.d.ts").read_bytes())
                self.assertEqual(sdk_ui, (target_dir / "dango-plugin-ui.d.ts").read_bytes())

    def test_build_extensions_script_publishes_and_verifies_official_extensions(self) -> None:
        if shutil.which("nsh") is None:
            self.skipTest("nsh binary not found on PATH")
        build_extensions_sh = REPO_ROOT / "scripts" / "build-extensions.sh"
        self.assertTrue(build_extensions_sh.is_file())
        self.assertTrue(os.access(build_extensions_sh, os.X_OK))

        keys_dir = self.tmp / "ext-keys"
        keys_dir.mkdir(parents=True, exist_ok=True)
        out_dir = self.tmp / "ext-out"

        for cmd in (
            ["nsh", "keygen", str(keys_dir / "root")],
            ["nsh", "keygen", str(keys_dir / "other-root")],
            ["nsh", "keygen", str(keys_dir / "release")],
            [
                "nsh",
                "certify",
                "--root",
                str(keys_dir / "root.secret"),
                "--key",
                str(keys_dir / "release.pub"),
                "--apps",
                "dev.dangovr.dangofbt.*",
                "-o",
                str(keys_dir / "release.cert"),
            ],
        ):
            res = subprocess.run(cmd, cwd=REPO_ROOT, text=True, capture_output=True)
            self.assertEqual(res.returncode, 0, f"{cmd}: {res.stderr}\n{res.stdout}")

        build_res = subprocess.run(
            [
                str(build_extensions_sh),
                "--key",
                str(keys_dir / "release.secret"),
                "--cert",
                str(keys_dir / "release.cert"),
                "--root",
                str(keys_dir / "root.pub"),
                "--out",
                str(out_dir),
            ],
            cwd=REPO_ROOT,
            text=True,
            capture_output=True,
        )
        self.assertEqual(build_res.returncode, 0, build_res.stderr + build_res.stdout)

        for ext_id in ("dev.dangovr.dangofbt.slimenrf", "dev.dangovr.dangofbt.slimenrf.devtools"):
            pkg = out_dir / f"{ext_id}.nshpkg"
            self.assertTrue(pkg.is_file(), f"missing built package {pkg}")
            self.assertGreater(pkg.stat().st_size, 0)
            verify_ok = subprocess.run(
                ["nsh", "verify", str(pkg), "--root", str(keys_dir / "root.pub")],
                cwd=REPO_ROOT,
                text=True,
                capture_output=True,
            )
            self.assertEqual(verify_ok.returncode, 0, verify_ok.stderr + verify_ok.stdout)
            verify_wrong_root = subprocess.run(
                ["nsh", "verify", str(pkg), "--root", str(keys_dir / "other-root.pub")],
                cwd=REPO_ROOT,
                text=True,
                capture_output=True,
            )
            self.assertNotEqual(verify_wrong_root.returncode, 0)

        wrong_root_out = self.tmp / "ext-out-wrong-root"
        wrong_root_res = subprocess.run(
            [
                str(build_extensions_sh),
                "--key",
                str(keys_dir / "release.secret"),
                "--cert",
                str(keys_dir / "release.cert"),
                "--root",
                str(keys_dir / "other-root.pub"),
                "--out",
                str(wrong_root_out),
            ],
            cwd=REPO_ROOT,
            text=True,
            capture_output=True,
        )
        self.assertNotEqual(
            wrong_root_res.returncode,
            0,
            f"expected build-extensions.sh to fail with unrelated --root:\n{wrong_root_res.stdout}\n{wrong_root_res.stderr}",
        )

        # Verify --app-version and --build override the manifest values in signed packages.
        stamped_out = self.tmp / "ext-out-stamped"
        stamped_res = subprocess.run(
            [
                str(build_extensions_sh),
                "--key",
                str(keys_dir / "release.secret"),
                "--cert",
                str(keys_dir / "release.cert"),
                "--root",
                str(keys_dir / "root.pub"),
                "--app-version",
                "26.12.0-main.99",
                "--build",
                "99",
                "--out",
                str(stamped_out),
            ],
            cwd=REPO_ROOT,
            text=True,
            capture_output=True,
        )
        self.assertEqual(stamped_res.returncode, 0, stamped_res.stderr + stamped_res.stdout)
        for ext_id in ("dev.dangovr.dangofbt.slimenrf", "dev.dangovr.dangofbt.slimenrf.devtools"):
            pkg = stamped_out / f"{ext_id}.nshpkg"
            verify_stamped = subprocess.run(
                ["nsh", "verify", str(pkg), "--root", str(keys_dir / "root.pub")],
                cwd=REPO_ROOT,
                text=True,
                capture_output=True,
            )
            self.assertEqual(verify_stamped.returncode, 0, verify_stamped.stderr + verify_stamped.stdout)
            self.assertIn("26.12.0-main.99 (build 99),", verify_stamped.stdout)

        for bad_flags in (
            ["--build", ""],
            ["--build", "0"],
            ["--build", "65536"],
            ["--build", "18446744073709551617"],
            ["--build", "not-a-num"],
            ["--app-version", ""],
            ["--app-version", "-bad"],
            ["--app-version", "bad version"],
        ):
            bad_res = subprocess.run(
                [
                    str(build_extensions_sh),
                    "--key",
                    str(keys_dir / "release.secret"),
                    "--cert",
                    str(keys_dir / "release.cert"),
                    *bad_flags,
                    "--out",
                    str(self.tmp / "ext-out-bad"),
                ],
                cwd=REPO_ROOT,
                text=True,
                capture_output=True,
            )
            self.assertEqual(bad_res.returncode, 2, f"expected exit 2 for {bad_flags}: {bad_res.stderr}")

    def test_managed_linux_formats_exclude_standalone_inventory_and_preserve_canonical_id(self) -> None:
        expected_build = json.loads((REPO_ROOT / "nsh.json").read_text(encoding="utf-8"))["build"]
        for fmt in ("deb", "rpm", "appimage", "flatpak"):
            with self.subTest(fmt=fmt):
                bin_dir, _, record_file = self._create_stub_toolchain()
                if record_file.exists():
                    record_file.unlink()
                out_dir = self.tmp / f"out-{fmt}"
                cmd = [
                    "bash",
                    str(PACKAGE_SH),
                    "--target",
                    "linux",
                    "--format",
                    fmt,
                    "--out",
                    str(out_dir),
                ]
                if fmt == "flatpak":
                    cmd.extend(["--gpg-sign", "TESTGPGKEY42"])
                env = clean_updater_env(
                    {
                        "PATH": f"{bin_dir}:{os.environ['PATH']}",
                        "DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A,
                    }
                )
                res = subprocess.run(cmd, cwd=REPO_ROOT, env=env, text=True, capture_output=True)
                self.assertEqual(res.returncode, 0, res.stderr + res.stdout)

                with tarfile.open(out_dir / "DangoFBT.tar.gz", "r:gz") as tf:
                    names = {m.name for m in tf.getmembers()}
                    self.assertIn("DangoFBT/nsh/assets/standalone-inventory.json", names)
                    app_json = json.loads(tf.extractfile("DangoFBT/nsh/app.json").read().decode("utf-8"))
                    self.assertEqual(app_json["id"], "dev.dangovr.dangofbt")
                    self.assertEqual(app_json["build"], expected_build)

                self.assertFalse((out_dir / "DangoFBT" / "nsh" / "assets" / "standalone-inventory.json").exists())
                records = record_file.read_text(encoding="utf-8")
                self.assertIn("post-tar-inventory:absent:", records)
                if fmt == "flatpak":
                    self.assertIn("flatpak-inventory:absent", records)
                    self.assertIn("--gpg-sign=TESTGPGKEY42", records)
                    fp_app_lines = [line for line in records.splitlines() if line.startswith("flatpak-app-json:")]
                    self.assertEqual(len(fp_app_lines), 1)
                    fp_app = json.loads(fp_app_lines[0].split(":", 1)[1])
                    self.assertEqual(fp_app["id"], "dev.dangovr.dangofbt")
                    self.assertEqual(fp_app["build"], expected_build)

    def test_macos_refreshes_only_incomplete_desktop_types(self) -> None:
        scripts = self.tmp / "scripts"
        scripts.mkdir()
        write_stub_executable(
            scripts / "nsh",
            """#!/usr/bin/env bash
echo "$1" >> calls
if [[ $1 == package ]]; then exit 42; fi
[[ $1 == build && $2 == . && $3 == --release && $4 == --out && -n $5 ]]
""",
        )
        env = clean_updater_env({"PATH": f"{scripts}:{os.environ['PATH']}"})
        for state, modules, expected in (
            ("cold", None, ["package"]),
            ("mobile", (), ["build", "package"]),
            ("desktop only", ("desktop",), ["build", "package"]),
            ("devtools only", ("devtools",), ["build", "package"]),
            ("complete", ("desktop", "devtools"), ["package"]),
        ):
            with self.subTest(state=state):
                root = self.tmp / state
                (root / "scripts").mkdir(parents=True)
                script = shutil.copy(PACKAGE_SH, root / "scripts")
                shutil.copy(REPO_ROOT / "nsh.json", root)
                if modules is not None:
                    types = root / ".nsh" / "types"
                    types.mkdir(parents=True)
                    (types.parent / "tsconfig.json").write_text("{}")
                    for module in modules:
                        (types / f"dangofbt-{module}-nshm.d.ts").touch()
                proc = subprocess.run(
                    ["bash", script, "--target", "macos"], cwd=root, env=env, text=True, capture_output=True,
                )
                self.assertEqual(proc.returncode, 42, proc.stderr)
                self.assertEqual((root / "calls").read_text().splitlines(), expected)

    def test_macos_notarize_and_flag_guards(self) -> None:
        res_adhoc = subprocess.run(
            ["bash", str(PACKAGE_SH), "--target", "macos", "--notarize"],
            cwd=REPO_ROOT,
            env=clean_updater_env(),
            text=True,
            capture_output=True,
        )
        self.assertEqual(res_adhoc.returncode, 2)

        res_nocred = subprocess.run(
            ["bash", str(PACKAGE_SH), "--target", "macos", "--sign", "Developer ID Application: Test", "--notarize"],
            cwd=REPO_ROOT,
            env=clean_updater_env(),
            text=True,
            capture_output=True,
        )
        self.assertEqual(res_nocred.returncode, 2)

        # Standard APPLE_* fallback env vars satisfy --notarize credential validation (reaches nsh lookup).
        empty_bin = self.tmp / "empty-bin"
        empty_bin.mkdir(exist_ok=True)
        res_apple_env = subprocess.run(
            ["bash", str(PACKAGE_SH), "--target", "macos", "--sign", "Developer ID Application: Test", "--notarize"],
            cwd=REPO_ROOT,
            env=clean_updater_env(
                {
                    "PATH": f"{empty_bin}:/usr/bin:/bin",
                    "APPLE_ID": "dev@example.com",
                    "APPLE_TEAM_ID": "TEAM123456",
                    "APPLE_APP_SPECIFIC_PASSWORD": "xxxx-xxxx-xxxx-xxxx",
                }
            ),
            text=True,
            capture_output=True,
        )
        self.assertNotEqual(res_apple_env.returncode, 2, res_apple_env.stderr)

        res_bad_gpg = subprocess.run(
            ["bash", str(PACKAGE_SH), "--target", "linux", "--format", "tar", "--gpg-sign", "KEY"],
            cwd=REPO_ROOT,
            env=clean_updater_env(),
            text=True,
            capture_output=True,
        )
        self.assertEqual(res_bad_gpg.returncode, 2)


class TestWindowsAndAndroidScriptInvariants(unittest.TestCase):
    def test_installer_iss_invariants(self) -> None:
        text = INSTALLER_ISS.read_text(encoding="utf-8")
        self.assertIn("@SignDirectives@", text)
        self.assertIn("@UpdaterHelperFile@", text)
        # Inno Setup Excludes MUST be comma-separated and anchor directory exclusions cleanly.
        self.assertIn(
            'Excludes: "\\drivers\\@DriverId@,\\nsh\\assets\\standalone-inventory.json"',
            text,
        )
        self.assertNotIn(
            'Excludes: "drivers\\@DriverId@\\*;nsh\\assets\\standalone-inventory.json"',
            text,
        )
        self.assertIn(
            'Type: files; Name: "{app}\\nsh\\assets\\standalone-inventory.json"',
            text,
        )
        install_delete_section = text[text.index("[InstallDelete]") : text.index("[Files]")]
        self.assertIn(
            'Type: files; Name: "{app}\\nsh\\assets\\bundled-extensions\\*.nshpkg"',
            install_delete_section,
        )
        uninstall_delete_section = text[text.index("[UninstallDelete]") : text.index("[Code]")]
        self.assertIn(
            'Type: dirifempty; Name: "{app}\\nsh\\assets\\bundled-extensions"',
            uninstall_delete_section,
        )
        self.assertLess(
            uninstall_delete_section.index('Type: dirifempty; Name: "{app}\\nsh\\assets\\bundled-extensions"'),
            uninstall_delete_section.index('Type: dirifempty; Name: "{app}"'),
        )
        self.assertIn("ShowLanguageDialog=auto", text)
        self.assertIn("UsePreviousLanguage=yes", text)
        self.assertIn(
            'Name: "steamvr_install"; Description: "{cm:TaskSteamVrInstall}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Check: not IsSteamVrRunning; Flags: exclusive',
            text,
        )
        self.assertIn(
            'Name: "steamvr_keep"; Description: "{cm:TaskSteamVrKeep}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Check: IsSteamVrRunning; Flags: exclusive',
            text,
        )
        self.assertIn(
            'Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Check: not FirewallRulesConfigured',
            text,
        )
        self.assertIn(
            'Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Check: FirewallRulesConfigured; Flags: unchecked',
            text,
        )
        self.assertIn("DisableFinishedPage=yes", text)
        self.assertIn("Result := RestartApp or (not IsAppUpdate and not WizardSilent);", text)
        self.assertIn('Filename: "{app}\\@AppName@.exe"; Check: ShouldLaunchApp; Flags: nowait runasoriginaluser', text)
        self.assertNotIn("postinstall", text)
        self.assertIn("AppWasRunning := not IsAppUpdate and InstalledAppRunning;", text)
        self.assertIn(
            'Type: files; Name: "{app}\\drivers\\keep"; Tasks: steamvr_install; Check: not IsAppUpdate',
            text,
        )
        self.assertIn(
            'DestName: "install.pending"; Tasks: steamvr_install; Check: not IsAppUpdate',
            text,
        )
        self.assertIn('Tasks: desktopicon; Check: not IsAppUpdate', text)
        self.assertIn('Tasks: steamvr_install; Check: not IsAppUpdate; Flags: runhidden waituntilterminated', text)
        self.assertIn('Tasks: firewall or esp; Check: not IsAppUpdate; Flags: shellexec waituntilterminated', text)
        esp_text = (REPO_ROOT / "scripts" / "esp-drivers.ps1").read_text(encoding="utf-8")
        self.assertIn("https://updates.dangovr.dev/dangofbt/esp-drivers", esp_text)
        self.assertIn("DANGOFBT_ESP_DRIVERS_URL", esp_text)
        self.assertNotIn("SlimeVR-Installer", esp_text)
        fw_text = (REPO_ROOT / "scripts" / "windows-firewall.ps1").read_text(encoding="utf-8")
        self.assertIn("Get-DisplayNamePatternsForGroup", fw_text)
        self.assertIn("Get-DuplicateAppRules", fw_text)
        self.assertIn("Remove-ManagedRules -ExePath $resolvedExe", fw_text)

    def test_package_windows_ps1_contract(self) -> None:
        text = PACKAGE_WIN_PS1.read_text(encoding="utf-8")
        for token in (
            "[switch]$RequireInno",
            "[switch]$RequireUpdater",
            "$SignToolCommand",
            "$SignTimestampUrl",
            "$VerifyPublisher",
            "$PreviousSignedDriverDir",
            "$BundledExtensionsDir = $env:DANGOFBT_BUNDLED_EXTENSIONS_DIR",
            "[switch]$SkipHelperBuild",
            "Stage-BundledExtensions",
            "bundled-extensions",
            "^dev\\.dangovr\\.dangofbt\\.[A-Za-z0-9._-]+$",
            "ReparsePoint",
            "0x4E",
            "0x53",
            "0x48",
            "0x50",
            "Assert-ValidBuildNumber",
            "Resolve-SignToolSpec",
            "Test-PublisherMatchesLeafCertificate",
            "Get-PeAuthenticodePayloadHash",
            "Select-Object name, id, version, build, appearance, window, singleInstance",
            "nsh-updater.json",
            "standalone-inventory.json",
            "dangofbt-updater-helper.exe",
            "SignTool=dangofbt",
            "SignedUninstaller=yes",
            "verify /pa /v",
            "-SkipHelperBuild cannot be combined with -RequireInno and -RequireUpdater",
        ):
            self.assertIn(token, text)
        # Driver reuse must compare PE payloads directly, not trust a sidecar hash file.
        self.assertNotIn(".unsigned.sha256", text)
        # Publisher check must inspect leaf SignerCertificate, never chain-wide "Issued to:" text.
        self.assertNotIn("Issued to:", text)
        # Bundled extensions must be staged before generating standalone-inventory.json.
        self.assertLess(
            text.index("Stage-BundledExtensions -AssetsDir $assets -SourceDir $BundledExtensionsDir"),
            text.index('$inventoryRelPath = "nsh/assets/standalone-inventory.json"'),
        )

    def test_release_workflow_bundled_extensions_contract(self) -> None:
        text = RELEASE_YML.read_text(encoding="utf-8")
        sign_win_start = text.index("\n  sign-windows:\n")
        sign_mac_start = text.index("\n  sign-macos:\n")
        stage_rel_start = text.index("\n  stage-release:\n")
        promote_start = text.index("\n  promote-channel:\n")

        sign_win = text[sign_win_start:sign_mac_start]
        sign_mac = text[sign_mac_start:stage_rel_start]
        stage_rel = text[stage_rel_start:promote_start]

        # sign-windows runs for Win signing OR official extension bundling, with always() guard for optional build-package.
        for token in (
            "needs: [validate, build-windows, build-package]",
            "always() &&",
            "!cancelled() &&",
            "vars.DANGOFBT_WIN_SIGN_ENABLED == 'true' ||",
            "(vars.DANGOFBT_PKG_SIGN_ENABLED == 'true' && vars.DANGOFBT_EXT_SIGN_ENABLED == 'true')",
            "name: dist-extensions-unsigned",
            "name: release-inputs",
            "nsh-windows-x86_64.zip",
            "NSH_WINDOWS_X64_SHA256",
            "DANGOFBT_EXT_SIGN_KEY",
            "DANGOFBT_EXT_SIGN_CERT",
            "bundled-extensions",
            "standalone-inventory.json",
            "$trustedRoots -ccontains $extRootVal",
            "$winSignEnabled",
            "/Sdangofbt=$signTemplate",
        ):
            self.assertIn(token, sign_win)
        self.assertNotIn("$trustedRoots -contains $extRootVal", sign_win)

        # sign-macos runs for Developer ID signing OR official extension bundling, with always() guard.
        for token in (
            "needs: [validate, build-macos, build-package]",
            "always() &&",
            "!cancelled() &&",
            "vars.DANGOFBT_MACOS_SIGN_ENABLED == 'true' ||",
            "(vars.DANGOFBT_PKG_SIGN_ENABLED == 'true' && vars.DANGOFBT_EXT_SIGN_ENABLED == 'true')",
            "name: dist-extensions-unsigned",
            "nsh-macos-x86_64.tar.gz",
            "NSH_MACOS_X64_SHA256",
            "DANGOFBT_EXT_SIGN_KEY",
            "DANGOFBT_EXT_SIGN_CERT",
            "if: vars.DANGOFBT_MACOS_SIGN_ENABLED == 'true'",
            "Contents/Resources/nsh/assets/bundled-extensions",
            'codesign --force --deep --sign - "$app"',
            'codesign --verify --deep --strict --verbose=2 "$app"',
            "inspect-archive",
        ):
            self.assertIn(token, sign_mac)
        self.assertLess(
            sign_mac.index("Contents/Resources/nsh/assets/bundled-extensions"),
            sign_mac.index("codesign --force --deep --options runtime --timestamp"),
        )
        self.assertLess(
            sign_mac.index("Contents/Resources/nsh/assets/bundled-extensions"),
            sign_mac.index('codesign --force --deep --sign - "$app"'),
        )
        self.assertLess(
            sign_mac.index('codesign --force --deep --sign - "$app"'),
            sign_mac.index('ditto -c -k --norsrc --keepParent "$app" "$zip_dest"'),
        )

        # stage-release accepts sign-windows and sign-macos success for extension bundling,
        # never mutates macOS ZIPs on Linux, injects into Linux tar.gz with reproducible gzip,
        # and injects signed extensions into Flatpak without standalone-inventory.json.
        for token in (
            "(vars.DANGOFBT_WIN_SIGN_ENABLED == 'true' || (vars.DANGOFBT_PKG_SIGN_ENABLED == 'true' && vars.DANGOFBT_EXT_SIGN_ENABLED == 'true')) &&",
            "(vars.DANGOFBT_MACOS_SIGN_ENABLED == 'true' || (vars.DANGOFBT_PKG_SIGN_ENABLED == 'true' && vars.DANGOFBT_EXT_SIGN_ENABLED == 'true')) &&",
            "DangoFBT/nsh/assets/bundled-extensions",
            "DangoFBT/nsh/assets/standalone-inventory.json",
            'gzip.GzipFile(filename="", mode="wb", fileobj=raw_out, mtime=0)',
            'tarfile.open(fileobj=gz, mode="w")',
            "flatpak build-import-bundle",
            "files/bin/nsh/assets/bundled-extensions",
            "files/bin/nsh/assets/standalone-inventory.json",
            "flatpak build-export",
            "flatpak build-bundle",
        ):
            self.assertIn(token, stage_rel)
        # Rebuilt Flatpak must be re-imported, checked out, and verified BEFORE mv -f replaces the staged bundle.
        fp_bundle_idx = stage_rel.index("flatpak build-bundle")
        fp_mv_idx = stage_rel.index('mv -f -- "${fp_work}/rebuilt.flatpak" "staging/bundle/${linux_flatpak}"')
        self.assertLess(fp_bundle_idx, fp_mv_idx)
        fp_verify = stage_rel[fp_bundle_idx:fp_mv_idx]
        for token in (
            'flatpak build-import-bundle "${fp_work}/verify-repo" "${fp_work}/rebuilt.flatpak"',
            'ostree --repo="${fp_work}/verify-repo" checkout --user-mode "$verify_ref" "${fp_work}/verify"',
            'cmp -s -- "${fp_work}/build/metadata" "${fp_work}/verify/metadata"',
            'cmp -s -- "$src_ext" "$dest_ext"',
            '"0644"',
            '${fp_work}/verify/files/bin/nsh/assets/standalone-inventory.json',
            'test -x "${fp_work}/verify/files/bin/DangoFBT.bin"',
            '"$release_bin" inspect-archive',
            '--path "${fp_work}/verify/files/bin"',
            "--require-updater",
            "--managed",
        ):
            self.assertIn(token, fp_verify)
        self.assertNotIn("DangoFBT.app/Contents/Resources/nsh/assets/bundled-extensions", stage_rel)
        self.assertNotIn(".macos-ext-", stage_rel)

    def test_secret_exclusions_and_sync_win_ext_root_guard(self) -> None:
        gitignore_lines = [
            line.strip()
            for line in (REPO_ROOT / ".gitignore").read_text(encoding="utf-8").splitlines()
        ]
        self.assertIn("*.secret", gitignore_lines)

        sync_text = SYNC_AND_VERIFY_WIN_SH.read_text(encoding="utf-8")
        self.assertIn(".endswith(b\".secret\")", sync_text)
        self.assertIn("--exclude='*.secret'", sync_text)
        self.assertIn('staged_ext_dir="$win_mirror/.nsh/bundled-extensions"', sync_text)
        self.assertIn('realpath -m -- "$staged_ext_dir"', sync_text)
        self.assertIn('realpath -m -- "$DANGOFBT_BUNDLED_EXTENSIONS_DIR"', sync_text)
        self.assertLess(
            sync_text.index('realpath -m -- "$DANGOFBT_BUNDLED_EXTENSIONS_DIR"'),
            sync_text.index('rm -rf -- "$staged_ext_dir"'),
        )
        self.assertIn('if [ "$same_ext_dir" = 0 ]; then', sync_text)
        self.assertIn('"$repo_root/nsh.json" "$ext_root"', sync_text)
        self.assertIn('nsh_json.get("extensions")', sync_text)
        self.assertLess(
            sync_text.index('"$repo_root/nsh.json" "$ext_root"'),
            sync_text.index('"$repo_root/scripts/build-extensions.sh"'),
        )

    @unittest.skipUnless(shutil.which("rsync") and shutil.which("git"), "requires rsync and git")
    def test_sync_and_verify_win_preserves_same_bundled_extensions_dir(self) -> None:
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            fake_repo = tmp / "repo"
            (fake_repo / "scripts").mkdir(parents=True)
            script_copy = fake_repo / "scripts" / "sync-and-verify-win.sh"
            shutil.copy2(SYNC_AND_VERIFY_WIN_SH, script_copy)
            (fake_repo / "nsh.json").write_text(
                json.dumps({"name": "DangoFBT", "id": "dev.dangovr.dangofbt", "version": "26.12.0", "build": 1}),
                encoding="utf-8",
            )
            git_env = {
                **os.environ,
                "GIT_AUTHOR_NAME": "Test",
                "GIT_AUTHOR_EMAIL": "test@example.com",
                "GIT_COMMITTER_NAME": "Test",
                "GIT_COMMITTER_EMAIL": "test@example.com",
            }
            for cmd in (
                ["git", "init", "-q"],
                ["git", "add", "nsh.json", "scripts/sync-and-verify-win.sh"],
                ["git", "commit", "-q", "-m", "init"],
            ):
                res = subprocess.run(cmd, cwd=fake_repo, env=git_env, text=True, capture_output=True)
                self.assertEqual(res.returncode, 0, res.stderr)

            bin_dir = tmp / "bin"
            bin_dir.mkdir()
            ps_log = tmp / "powershell.log"
            write_stub_executable(
                bin_dir / "powershell.exe",
                f"""#!/usr/bin/env bash
set -euo pipefail
printf '%s\\n' "$*" >> "{ps_log}"
exit 0
""",
            )

            mirror = tmp / "mirror"
            staged_ext = mirror / ".nsh" / "bundled-extensions"
            pkg_path = staged_ext / "dev.dangovr.dangofbt.slimenrf.nshpkg"
            pkg_bytes = b"NSHP\x00\x01same-dir-pkg"

            base_env = clean_updater_env(
                {
                    "PATH": f"{bin_dir}:{os.environ['PATH']}",
                    "DANGOFBT_WIN_MIRROR": str(mirror),
                    "DANGOFBT_WIN_MIRROR_PS": r"C:\mirror",
                }
            )
            init_res = subprocess.run(
                ["bash", str(script_copy), "--sync-only"],
                cwd=fake_repo,
                env=base_env,
                text=True,
                capture_output=True,
            )
            self.assertEqual(init_res.returncode, 0, init_res.stderr + init_res.stdout)

            # bundle_extensions=1 with DANGOFBT_BUNDLED_EXTENSIONS_DIR == $mirror/.nsh/bundled-extensions:
            # validate in place without deleting/copying and pass -BundledExtensionsDir.
            staged_ext.mkdir(parents=True, exist_ok=True)
            pkg_path.write_bytes(pkg_bytes)
            orig_inode = pkg_path.stat().st_ino
            same_env = {**base_env, "DANGOFBT_BUNDLED_EXTENSIONS_DIR": str(staged_ext) + "/"}
            res_same = subprocess.run(
                ["bash", str(script_copy)],
                cwd=fake_repo,
                env=same_env,
                text=True,
                capture_output=True,
            )
            self.assertEqual(res_same.returncode, 0, res_same.stderr + res_same.stdout)
            self.assertEqual(pkg_path.read_bytes(), pkg_bytes)
            self.assertEqual(pkg_path.stat().st_ino, orig_inode)
            self.assertIn("-BundledExtensionsDir '.nsh\\bundled-extensions'", ps_log.read_text(encoding="utf-8"))

            # --no-bundled-extensions with DANGOFBT_BUNDLED_EXTENSIONS_DIR == $mirror/.nsh/bundled-extensions:
            # preserve existing files and omit -BundledExtensionsDir.
            ps_log.unlink()
            res_no_bundle = subprocess.run(
                ["bash", str(script_copy), "--no-bundled-extensions"],
                cwd=fake_repo,
                env=same_env,
                text=True,
                capture_output=True,
            )
            self.assertEqual(res_no_bundle.returncode, 0, res_no_bundle.stderr + res_no_bundle.stdout)
            self.assertEqual(pkg_path.read_bytes(), pkg_bytes)
            self.assertEqual(pkg_path.stat().st_ino, orig_inode)
            ps_calls = ps_log.read_text(encoding="utf-8")
            self.assertIn("package-windows.ps1", ps_calls)
            self.assertNotIn("-BundledExtensionsDir", ps_calls)

            # Invalid package in same-path dir fails in-place validation without wiping the directory.
            bad_pkg = staged_ext / "dev.dangovr.dangofbt.bad.nshpkg"
            bad_pkg.write_bytes(b"NOPE")
            res_bad = subprocess.run(
                ["bash", str(script_copy)],
                cwd=fake_repo,
                env=same_env,
                text=True,
                capture_output=True,
            )
            self.assertNotEqual(res_bad.returncode, 0)
            self.assertIn("magic", res_bad.stderr.lower())
            self.assertTrue(pkg_path.is_file())
            self.assertTrue(bad_pkg.is_file())

    def test_package_android_ps1_contract(self) -> None:
        text = PACKAGE_ANDROID_PS1.read_text(encoding="utf-8")
        for token in (
            '[ValidateSet("apk", "aab")]',
            "$Keystore",
            "$KeyAlias",
            "[switch]$RequireReleaseSigning",
            "[switch]$RebuildGlue",
            "[switch]$SkipGlueCheck",
            "dangofbt-android-glue.jar",
            "scripts/build-android-glue.sh",
            "--format",
            "--keystore",
            "--key-alias",
            "$env:NSH_KEYSTORE_PASSWORD",
            "DANGOFBT_UPDATER_PUBLIC_KEY",
            "DANGOFBT_UPDATER_URL",
            "DANGOFBT_UPDATER_BETA_URL",
            "DANGOFBT_UPDATER_NIGHTLY_URL",
            "originalNshJsonBytes",
            "ConvertTo-Json -Depth 20",
            "[IO.File]::WriteAllBytes($nshJsonPath, $originalNshJsonBytes)",
        ):
            self.assertIn(token, text)
        # Override mutation and restoration must stay inside try/finally around nsh package.
        self.assertLess(
            text.index("$originalNshJsonBytes = [IO.File]::ReadAllBytes($nshJsonPath)"),
            text.index("& $NshExe @argsList"),
        )
        self.assertLess(
            text.index("finally {"),
            text.index("[IO.File]::WriteAllBytes($nshJsonPath, $originalNshJsonBytes)"),
        )
        # Keystore password must come solely from env var (no CLI parameter, no argv flag).
        self.assertNotIn("$KeystorePassword", text)
        self.assertNotIn("--keystore-password", text)
        # Glue freshness check must not depend on filesystem mtimes.
        self.assertNotIn("LastWriteTimeUtc", text)


class TestMobileBuilds(unittest.TestCase):
    @unittest.skipUnless(shutil.which("pwsh"), "requires PowerShell")
    def test_android_release_updates(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "scripts").mkdir()
            script = shutil.copy(PACKAGE_ANDROID_PS1, root / "scripts")
            (root / "release.jks").touch()
            probe = root / "capture.ps1"
            probe.write_text(
                'if ($args[0] -eq "package") { Write-Output "updates=[$env:DANGOFBT_MOBILE_PACKAGE_ID] '
                '$env:DANGOFBT_BUILD_GIT_SHA $env:DANGOFBT_BUILD_TIME_UTC" }\n'
                "exit 0\n",
                encoding="utf-8",
            )
            app_id = "dev.dangovr.dangofbt"
            env = clean_updater_env({
                "USERPROFILE": folder, "ANDROID_HOME": folder, "ANDROID_NDK_HOME": folder,
                "LIBCLANG_PATH": folder, "DANGOFBT_MOBILE_PACKAGE_ID": app_id,
                "DANGOFBT_ANDROID_KEYSTORE": "", "DANGOFBT_ANDROID_KEY_ALIAS": "",
                "NSH_KEYSTORE_PASSWORD": "test", "DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_A,
                "DANGOFBT_BUILD_GIT_SHA": "a" * 40, "DANGOFBT_BUILD_TIME_UTC": "2026-12-01T12:34:56Z",
                "CI": "true",
            })
            for args, expected in (
                ([], ""),
                (["-ReleaseUpdates"], app_id),
                (["-Keystore", "release.jks", "-KeyAlias", "release"], app_id),
                (["-Keystore", "release.jks", "-KeyAlias", "AndroidDebugKey"], ""),
                (["-ReleaseUpdates", "-Run"], None),
            ):
                with self.subTest(args=args):
                    proc = subprocess.run(
                        ["pwsh", "-NoProfile", "-File", script, "-SkipGlueCheck", "-NshExe", probe, *args],
                        cwd=root, env=env, capture_output=True, text=True,
                    )
                    if expected is None:
                        self.assertNotEqual(proc.returncode, 0)
                    else:
                        self.assertEqual(proc.returncode, 0, proc.stderr)
                        self.assertIn(f"updates=[{expected}] {'a' * 40} 2026-12-01T12:34:56Z", proc.stdout)

    @unittest.skipUnless(shutil.which("pwsh"), "requires PowerShell")
    def test_android_updater_overrides_preserve_packages_and_restore_nsh_json(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / "scripts").mkdir()
            script = shutil.copy(PACKAGE_ANDROID_PS1, root / "scripts")
            # Warmup bypass so the mock probe only handles `nsh package`.
            (root / ".nsh" / "types" / "nsh").mkdir(parents=True)
            (root / ".nsh" / "tsconfig.json").write_text("{}", encoding="utf-8")
            (root / ".nsh" / "types" / "nsh" / "globals.d.ts").write_text("", encoding="utf-8")
            for module in ("dangofbt-native", "dangofbt-desktop-nshm", "dangofbt-devtools-nshm"):
                (root / ".nsh" / "types" / f"{module}.d.ts").write_text("", encoding="utf-8")

            original_manifest = {
                "name": "DangoFBT",
                "id": "dev.dangovr.dangofbt",
                "version": "26.12.0-beta.9",
                "build": 20,
                "updater": {
                    "url": "https://old.example/stable/latest.json",
                    "channels": {
                        "beta": "https://old.example/beta/latest.json",
                        "nightly": "https://old.example/nightly/latest.json",
                    },
                    "publicKey": TEST_KEY_A,
                    "packages": {
                        "roots": [TEST_KEY_C],
                        "source": "runtime",
                    },
                },
            }
            original_bytes = (json.dumps(original_manifest, indent=2) + "\n").encode("utf-8")
            nsh_json_path = root / "nsh.json"
            nsh_json_path.write_bytes(original_bytes)

            captured_path = root / "seen-nsh.json"
            probe = root / "capture-manifest.ps1"
            probe.write_text(
                'Copy-Item -LiteralPath "nsh.json" -Destination "' + str(captured_path) + '" -Force\n'
                'if ($env:MOCK_NSH_FAIL -eq "1") { exit 42 }\n'
                "exit 0\n",
                encoding="utf-8",
            )

            base_env = clean_updater_env({
                "USERPROFILE": folder,
                "ANDROID_HOME": folder,
                "ANDROID_NDK_HOME": folder,
                "LIBCLANG_PATH": folder,
                "DANGOFBT_UPDATER_PUBLIC_KEY": TEST_KEY_B,
                "DANGOFBT_UPDATER_URL": "https://override.example/stable/latest.json",
                "DANGOFBT_UPDATER_BETA_URL": "https://override.example/beta/latest.json",
                "DANGOFBT_UPDATER_NIGHTLY_URL": "https://override.example/nightly/latest.json",
                "DANGOFBT_BUILD_GIT_SHA": "a" * 40,
                "DANGOFBT_BUILD_TIME_UTC": "2026-12-01T12:34:56Z",
            })

            # 1. Success path: overrides applied during `nsh package`, packages preserved, nsh.json restored bit-for-bit.
            ok = subprocess.run(
                ["pwsh", "-NoProfile", "-File", script, "-SkipGlueCheck", "-ReleaseUpdates", "-NshExe", probe],
                cwd=root,
                env=base_env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(ok.returncode, 0, ok.stderr + ok.stdout)
            seen = json.loads(captured_path.read_text(encoding="utf-8"))
            self.assertEqual(seen["updater"]["publicKey"], TEST_KEY_B)
            self.assertEqual(seen["updater"]["url"], "https://override.example/stable/latest.json")
            self.assertEqual(seen["updater"]["channels"]["beta"], "https://override.example/beta/latest.json")
            self.assertEqual(seen["updater"]["channels"]["nightly"], "https://override.example/nightly/latest.json")
            self.assertEqual(seen["updater"]["packages"], {"roots": [TEST_KEY_C], "source": "runtime"})
            self.assertEqual(nsh_json_path.read_bytes(), original_bytes)

            # 2. Failure path: non-zero `nsh package` exit still restores nsh.json unconditionally.
            fail_env = dict(base_env, MOCK_NSH_FAIL="1")
            failed = subprocess.run(
                ["pwsh", "-NoProfile", "-File", script, "-SkipGlueCheck", "-ReleaseUpdates", "-NshExe", probe],
                cwd=root,
                env=fail_env,
                capture_output=True,
                text=True,
            )
            self.assertEqual(failed.returncode, 42)
            self.assertEqual(nsh_json_path.read_bytes(), original_bytes)

    def test_ipados_build_identity(self) -> None:
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            app_id = "dev.dangovr.dangofbt"
            for variant, allow_dev, version, override, expected in (
                ("simulator", "0", "26.12.0", "", ":20"),
                ("development", "0", "26.12.0", "21", ":21"),
                ("device", "0", "26.12.0", "", ":20"),
                ("device-signed", "1", "26.12.0", "", ":20"),
                ("device-signed", "0", "26.12.0", "21", f"{app_id}:21"),
                ("device-signed", "0", "26.12.0-main.20", "", f"{app_id}:20"),
                ("device-signed", "0", "26.12.0-main.20", "21", None),
                ("device-signed", "0", "26.12.0", "65536", None),
                ("device-signed", "0", "26.12.0", "0", None),
            ):
                with self.subTest(variant=variant, allow_dev=allow_dev, version=version, override=override):
                    (root / "nsh.json").write_text(json.dumps({"version": version, "build": 20}))
                    proc = subprocess.run(
                        ["bash", "-c", 'source "$1"; configure_ipados_build "$2"; bash -c "$3"',
                         "bash", PACKAGE_IPADOS_SH, variant,
                         'echo "${DANGOFBT_MOBILE_PACKAGE_ID:-}:$IPADOS_BUILD_NUMBER '
                         '$DANGOFBT_BUILD_GIT_SHA $DANGOFBT_BUILD_TIME_UTC"'],
                        cwd=root, capture_output=True, text=True,
                        env=clean_updater_env({
                            "DANGOFBT_MOBILE_PACKAGE_ID": app_id, "IPADOS_BUILD_NUMBER": override,
                            "IPADOS_ALLOW_DEV_SIGN": allow_dev,
                            "DANGOFBT_BUILD_GIT_SHA": "b" * 40, "DANGOFBT_BUILD_TIME_UTC": "2026-12-01T12:34:56Z",
                        }),
                    )
                    if expected is None:
                        self.assertNotEqual(proc.returncode, 0)
                    else:
                        self.assertEqual(proc.returncode, 0, proc.stderr)
                        self.assertEqual(proc.stdout.strip(), f"{expected} {'b' * 40} 2026-12-01T12:34:56Z")


class TestIpadosAndServerAndSyntax(unittest.TestCase):
    def test_bash_syntax(self) -> None:
        self.assertTrue(DEV_SH.is_file())
        self.assertTrue(os.access(DEV_SH, os.X_OK), "scripts/dev.sh must be executable (0755)")
        for script in (DEV_SH, PACKAGE_SH, PACKAGE_IPADOS_SH, PACKAGE_SERVER_SH, STEAMVR_DRIVER_SH, SYNC_AND_VERIFY_WIN_SH):
            with self.subTest(script=script.name):
                res = subprocess.run(["bash", "-n", str(script)], text=True, capture_output=True)
                self.assertEqual(res.returncode, 0, res.stderr)

    def test_ipados_entitlements_verification(self) -> None:
        release_plist = REPO_ROOT / "ios" / "SlimeNRF" / "SlimeNRF.entitlements"
        dev_plist = REPO_ROOT / "ios" / "SlimeNRF" / "SlimeNRF-Development.entitlements"

        ok = subprocess.run(
            ["bash", "-euo", "pipefail", "-c", f'source "{PACKAGE_IPADOS_SH}" && verify_release_driverkit_entitlements "{release_plist}"'],
            cwd=REPO_ROOT,
            text=True,
            capture_output=True,
        )
        self.assertEqual(ok.returncode, 0, ok.stderr)

        bad_dev = subprocess.run(
            ["bash", "-euo", "pipefail", "-c", f'source "{PACKAGE_IPADOS_SH}" && verify_release_driverkit_entitlements "{dev_plist}"'],
            cwd=REPO_ROOT,
            text=True,
            capture_output=True,
        )
        self.assertNotEqual(bad_dev.returncode, 0)
        self.assertIn("*", bad_dev.stderr)

        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)

            # Missing required 0x7692 PID must fail.
            missing_pid = tmp / "missing-pid.entitlements"
            missing_pid.write_bytes(
                plistlib.dumps(
                    {
                        "com.apple.developer.driverkit": True,
                        "com.apple.developer.driverkit.transport.usb": [
                            {"idVendor": 4617, "idProduct": 30352}
                        ],
                    }
                )
            )
            res_missing = subprocess.run(
                ["bash", "-euo", "pipefail", "-c", f'source "{PACKAGE_IPADOS_SH}" && verify_release_driverkit_entitlements "{missing_pid}"'],
                cwd=REPO_ROOT,
                text=True,
                capture_output=True,
            )
            self.assertNotEqual(res_missing.returncode, 0)
            self.assertIn("0x7692", res_missing.stderr)

            # Host entitlements: distribution ok, get-task-allow rejected unless IPADOS_ALLOW_DEV_SIGN=1.
            host_dist = tmp / "host-dist.entitlements"
            host_dist.write_bytes(
                plistlib.dumps({"com.apple.developer.driverkit.communicates-with-drivers": True})
            )
            res_host_ok = subprocess.run(
                ["bash", "-euo", "pipefail", "-c", f'source "{PACKAGE_IPADOS_SH}" && verify_release_host_entitlements "{host_dist}" 0'],
                cwd=REPO_ROOT,
                text=True,
                capture_output=True,
            )
            self.assertEqual(res_host_ok.returncode, 0, res_host_ok.stderr)

            host_dev = tmp / "host-dev.entitlements"
            host_dev.write_bytes(
                plistlib.dumps(
                    {
                        "com.apple.developer.driverkit.communicates-with-drivers": True,
                        "get-task-allow": True,
                    }
                )
            )
            res_host_bad = subprocess.run(
                ["bash", "-euo", "pipefail", "-c", f'source "{PACKAGE_IPADOS_SH}" && verify_release_host_entitlements "{host_dev}" 0'],
                cwd=REPO_ROOT,
                text=True,
                capture_output=True,
            )
            self.assertNotEqual(res_host_bad.returncode, 0)
            self.assertIn("get-task-allow", res_host_bad.stderr)

            res_host_allow = subprocess.run(
                ["bash", "-euo", "pipefail", "-c", f'source "{PACKAGE_IPADOS_SH}" && verify_release_host_entitlements "{host_dev}" 1'],
                cwd=REPO_ROOT,
                text=True,
                capture_output=True,
            )
            self.assertEqual(res_host_allow.returncode, 0, res_host_allow.stderr)

        ipados_text = PACKAGE_IPADOS_SH.read_text(encoding="utf-8")
        self.assertIn("CODE_SIGN_ENTITLEMENTS=SlimeNRF.entitlements", ipados_text)
        self.assertIn('$variant" == development || "$variant" == device-signed', ipados_text)
        self.assertIn("IPADOS_BUILD_NUMBER", ipados_text)
        self.assertIn("IPADOS_EXPORT_ARCHIVE", ipados_text)
        self.assertIn("verify_release_host_entitlements", ipados_text)

    def test_package_server_sh_archive_and_sha256(self) -> None:
        host_sys = platform.system()
        expected_os = {"Linux": "linux", "Darwin": "macos"}.get(host_sys, "windows")
        with tempfile.TemporaryDirectory() as tmp_str:
            tmp = Path(tmp_str)
            bin_dir = tmp / "bin"
            bin_dir.mkdir()
            # Place binary under a custom target triple directory to verify cargo JSON executable lookup.
            srv_bin = tmp / "custom-target" / "release" / "dangofbt-server"
            srv_bin.parent.mkdir(parents=True)
            srv_bin.write_bytes(b"\x7fELFserver")
            out_dir = tmp / "out"

            artifact_msg = json.dumps(
                {
                    "reason": "compiler-artifact",
                    "target": {"name": "dangofbt-server", "kind": ["bin"]},
                    "executable": str(srv_bin),
                }
            )
            write_stub_executable(
                bin_dir / "cargo",
                f"""#!/usr/bin/env bash
set -euo pipefail
printf '%s\\n' '{artifact_msg}'
""",
            )
            env = dict(os.environ)
            env["PATH"] = f"{bin_dir}:{env['PATH']}"
            res = subprocess.run(
                ["bash", str(PACKAGE_SERVER_SH), "--out", str(out_dir)],
                cwd=REPO_ROOT,
                env=env,
                text=True,
                capture_output=True,
            )
            self.assertEqual(res.returncode, 0, res.stderr + res.stdout)

            version = json.loads((REPO_ROOT / "nsh.json").read_text(encoding="utf-8"))["version"]
            archives = list(out_dir.glob(f"dangofbt-server-{version}-{expected_os}-*.tar.gz"))
            self.assertEqual(len(archives), 1)
            archive = archives[0]
            sha_file = Path(f"{archive}.sha256")
            self.assertTrue(sha_file.is_file())

            expected_hash = hashlib.sha256(archive.read_bytes()).hexdigest()
            self.assertEqual(sha_file.read_text(encoding="utf-8").strip(), f"{expected_hash}  {archive.name}")

            root_name = archive.name[: -len(".tar.gz")]
            expected_files = {
                f"{root_name}/dangofbt-server",
                f"{root_name}/LICENSE-MIT",
                f"{root_name}/LICENSE-APACHE",
            }
            if expected_os == "linux":
                expected_files.add(f"{root_name}/99-dangofbt.rules")
            with tarfile.open(archive, "r:gz") as tf:
                names = {m.name for m in tf.getmembers() if m.isfile()}
                self.assertEqual(names, expected_files)
                bin_member = tf.getmember(f"{root_name}/dangofbt-server")
                self.assertEqual(stat.S_IMODE(bin_member.mode) & 0o755, 0o755)

    def test_package_server_detect_os_arch_targets(self) -> None:
        cases = [
            ("x86_64-unknown-linux-gnu", "linux x86_64"),
            ("aarch64-unknown-linux-gnu", "linux aarch64"),
            ("aarch64-apple-darwin", "macos aarch64"),
            ("x86_64-pc-windows-msvc", "windows x86_64"),
        ]
        for triple, expected in cases:
            with self.subTest(triple=triple):
                res = subprocess.run(
                    ["bash", "-euo", "pipefail", "-c", f'source "{PACKAGE_SERVER_SH}" && detect_os_arch "{triple}"'],
                    cwd=REPO_ROOT,
                    text=True,
                    capture_output=True,
                )
                self.assertEqual(res.returncode, 0, res.stderr)
                self.assertEqual(res.stdout.strip(), expected)


class TestSteamVrDriverUninstall(unittest.TestCase):
    def setUp(self) -> None:
        self._tmp = tempfile.TemporaryDirectory()
        self.tmp = Path(self._tmp.name)

    def tearDown(self) -> None:
        self._tmp.cleanup()

    def _write_json(self, path: Path, payload: object) -> Path:
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps(payload, indent=2) + "\n", encoding="utf-8")
        return path

    def _create_fake_exe(self, path: Path) -> Path:
        path.parent.mkdir(parents=True, exist_ok=True)
        write_stub_executable(path, "#!/bin/sh\nexit 0\n")
        return path

    def _create_driver_dir(self, path: Path, driver_name: str) -> Path:
        self._write_json(path / "driver.vrdrivermanifest", {"name": driver_name})
        return path

    def _create_vrmanifest(
        self,
        path: Path,
        app_key: str,
        binary_linux: str | None = None,
        binary_windows: str | None = None,
    ) -> Path:
        app: dict[str, object] = {
            "app_key": app_key,
            "launch_type": "binary",
            "is_dashboard_overlay": True,
        }
        if binary_linux is not None:
            app["binary_path_linux"] = binary_linux
        if binary_windows is not None:
            app["binary_path_windows"] = binary_windows
        return self._write_json(path, {"source": "builtin", "applications": [app]})

    def _create_stub_vrpathreg(self, runtime_dir: Path, log_file: Path) -> Path:
        vrpathreg = runtime_dir / "bin" / "linux64" / "vrpathreg"
        vrpathreg.parent.mkdir(parents=True, exist_ok=True)
        write_stub_executable(
            vrpathreg,
            f"""#!/usr/bin/env python3
import json, os, sys
from pathlib import Path

log_file = Path({str(log_file)!r})
with log_file.open("a", encoding="utf-8") as fh:
    fh.write(" ".join(sys.argv[1:]) + "\\n")

if len(sys.argv) == 3 and sys.argv[1] == "removedriver":
    target = sys.argv[2]
    vrpath = Path(os.environ["VR_PATHREG_OVERRIDE"])
    data = json.loads(vrpath.read_text(encoding="utf-8-sig"))
    data["external_drivers"] = [p for p in data.get("external_drivers", []) if p != target]
    vrpath.write_text(json.dumps(data, indent=3) + "\\n", encoding="utf-8")
""",
        )
        return vrpathreg

    def _run_uninstall(
        self,
        script_path: Path,
        args: list[str],
        *,
        openvrpaths: Path,
        xdg_config_home: Path,
        home_dir: Path,
        extra_env: dict[str, str] | None = None,
        cwd: Path = REPO_ROOT,
    ) -> subprocess.CompletedProcess[str]:
        env = dict(os.environ)
        for var in (
            "DANGOFBT_CONFIG_DIR",
            "SLIMEVR_CONFIG_DIR",
            "DANGOFBT_STEAMVR_CONFIG_DIR",
            "SLIMEVR_STEAMVR_CONFIG_DIR",
        ):
            env.pop(var, None)
        env.update(
            {
                "HOME": str(home_dir),
                "XDG_CONFIG_HOME": str(xdg_config_home),
                "VR_PATHREG_OVERRIDE": str(openvrpaths),
                "DANGOFBT_DISABLE_IPC": "1",
            }
        )
        if extra_env:
            env.update(extra_env)
        return subprocess.run(
            ["bash", str(script_path), "uninstall", *args],
            cwd=cwd,
            env=env,
            text=True,
            capture_output=True,
        )

    def test_uninstall_multi_instance_preserves_other_live_instance_and_third_party(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_rt = self.tmp / "steamvr-runtime"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        vrpathreg_log = self.tmp / "vrpathreg.log"
        self._create_stub_vrpathreg(steamvr_rt, vrpathreg_log)

        app1_dir = self.tmp / "app1"
        app1_exe = self._create_fake_exe(app1_dir / "DangoFBT")
        app1_drv = self._create_driver_dir(app1_dir / "drivers" / "dangofbt", "dangofbt")
        app1_dash = self._create_vrmanifest(
            app1_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
            binary_windows="DangoFBT.exe",
        )

        app2_dir = self.tmp / "app2"
        app2_exe = self._create_fake_exe(app2_dir / "DangoFBT")
        app2_drv = self._create_driver_dir(app2_dir / "drivers" / "dangofbt", "dangofbt")

        oyasumi_manifest = self._create_vrmanifest(
            self.tmp / "thirdparty" / "OyasumiVR" / "manifest.vrmanifest",
            "co.raphii.oyasumivr",
            binary_linux="/opt/OyasumiVR/OyasumiVR",
        )
        slimevr_manifest = self._create_vrmanifest(
            self.tmp / "thirdparty" / "SlimeVR" / "manifest.vrmanifest",
            "slimevr.server",
            binary_linux="/opt/SlimeVR/slimevr",
        )
        official_drv = self._create_driver_dir(self.tmp / "thirdparty" / "SlimeVR" / "drivers" / "slimevr", "slimevr")

        cfg1_dir = self.tmp / "cfg1"
        cfg2_dir = self.tmp / "cfg2"
        cfg1_server = self._create_vrmanifest(
            cfg1_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app1_exe),
        )
        cfg2_server = self._create_vrmanifest(
            cfg2_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app2_exe),
        )
        cfg1_bindings = self._create_vrmanifest(
            cfg1_dir / "bindings-provider" / "manifest.vrmanifest",
            "dev.dangovr.dangofbt.bindings-provider",
            binary_linux=str(app1_exe),
        )
        missing_legacy = xdg_cfg / "slimevr-rust" / "steamvr-app.vrmanifest"

        self._write_json(
            vrpath_file,
            {
                "config": [str(steamvr_cfg)],
                "runtime": [str(steamvr_rt)],
                "external_drivers": [str(app1_drv), str(app2_drv), str(official_drv)],
            },
        )
        settings_file = self._write_json(
            steamvr_cfg / "steamvr.vrsettings",
            {
                "driver_dangofbt": {"enable": True},
                "driver_slimevr": {"enable": False},
            },
        )
        appconfig_file = self._write_json(
            steamvr_cfg / "appconfig.json",
            {
                "jsonid": "AppConfig",
                "extra_key": "preserve-me",
                "manifest_paths": [
                    str(oyasumi_manifest),
                    str(slimevr_manifest),
                    str(app1_dash),
                    str(cfg1_server),
                    str(cfg2_server),
                    str(cfg1_bindings),
                    str(missing_legacy),
                ],
            },
        )

        vrapp_dir = steamvr_cfg / "vrappconfig"
        vrcfg_server = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})
        vrcfg_dash = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.dashboard.vrappconfig", {"autolaunch": False})
        vrcfg_bindings = self._write_json(
            vrapp_dir / "dev.dangovr.dangofbt.bindings-provider.vrappconfig", {"autolaunch": False}
        )
        vrcfg_legacy = self._write_json(vrapp_dir / "io.slimevr-rust.server.vrappconfig", {"autolaunch": True})
        vrcfg_oyasumi = self._write_json(vrapp_dir / "co.raphii.oyasumivr.vrappconfig", {"autolaunch": True})
        vrcfg_slimevr = self._write_json(vrapp_dir / "slimevr.server.vrappconfig", {"autolaunch": True})

        desktop_file = xdg_cfg / "autostart" / "dev.dangovr.dangofbt.desktop"
        desktop_file.parent.mkdir(parents=True, exist_ok=True)
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec=\"{app2_exe}\" --minimized\n",
            encoding="utf-8",
        )

        res = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app1_exe), "--config-dir", str(cfg1_dir), "--restore-official"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res.returncode, 0, res.stderr + res.stdout)

        # vrpathreg removed only app1's driver; app2 and official SlimeVR survived.
        vrpath_after = json.loads(vrpath_file.read_text(encoding="utf-8"))
        self.assertEqual(vrpath_after["external_drivers"], [str(app2_drv), str(official_drv)])
        self.assertEqual(vrpathreg_log.read_text(encoding="utf-8").strip(), f"removedriver {app1_drv}")
        settings_after = json.loads(settings_file.read_text(encoding="utf-8"))
        self.assertTrue(settings_after["driver_dangofbt"]["enable"])
        self.assertFalse(settings_after["driver_slimevr"]["enable"])

        # appconfig.json preserved OyasumiVR, official SlimeVR, and app2's live manifest.
        appcfg_after = json.loads(appconfig_file.read_text(encoding="utf-8"))
        self.assertEqual(appcfg_after["extra_key"], "preserve-me")
        self.assertEqual(
            appcfg_after["manifest_paths"],
            [str(oyasumi_manifest), str(slimevr_manifest), str(cfg2_server)],
        )

        # Server vrappconfig survived (still claimed by live app2), third-party survived, removed/dangling cleaned.
        self.assertTrue(vrcfg_server.is_file())
        self.assertTrue(vrcfg_oyasumi.is_file())
        self.assertTrue(vrcfg_slimevr.is_file())
        self.assertFalse(vrcfg_dash.exists())
        self.assertFalse(vrcfg_bindings.exists())
        self.assertFalse(vrcfg_legacy.exists())

        # Local manifest for app1 removed; app2's manifest and XDG autostart survived.
        self.assertFalse(cfg1_server.exists())
        self.assertTrue(cfg2_server.is_file())
        self.assertTrue(desktop_file.is_file())

    def test_uninstall_final_instance_with_drivers_keep_marker(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg_dir = xdg_cfg / "dangofbt"

        app_dir = self.tmp / "installed-app"
        app_exe = self._create_fake_exe(app_dir / "DangoFBT")
        app_script = app_dir / "steamvr-driver.sh"
        shutil.copy2(STEAMVR_DRIVER_SH, app_script)
        app_script.chmod(0o755)
        app_drv = self._create_driver_dir(app_dir / "drivers" / "dangofbt", "dangofbt")
        (app_dir / "drivers" / "keep").write_text("keep\n", encoding="utf-8")
        app_dash = self._create_vrmanifest(
            app_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
        )
        local_server = self._create_vrmanifest(
            cfg_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app_exe),
        )
        local_bindings = self._create_vrmanifest(
            cfg_dir / "bindings-provider" / "manifest.vrmanifest",
            "dev.dangovr.dangofbt.bindings-provider",
            binary_linux=str(app_exe),
        )
        oyasumi_manifest = self._create_vrmanifest(
            self.tmp / "OyasumiVR" / "manifest.vrmanifest",
            "co.raphii.oyasumivr",
            binary_linux="/opt/OyasumiVR/OyasumiVR",
        )

        self._write_json(
            vrpath_file,
            {
                "config": [str(steamvr_cfg)],
                "runtime": [],
                "external_drivers": [str(app_drv)],
            },
        )
        settings_file = self._write_json(
            steamvr_cfg / "steamvr.vrsettings",
            {
                "driver_dangofbt": {"enable": True},
                "driver_slimevr": {"enable": False},
            },
        )
        appconfig_file = self._write_json(
            steamvr_cfg / "appconfig.json",
            {
                "manifest_paths": [
                    str(oyasumi_manifest),
                    str(app_dash),
                    str(local_server),
                    str(local_bindings),
                ]
            },
        )
        vrapp_dir = steamvr_cfg / "vrappconfig"
        matched_vrcfgs = [
            self._write_json(vrapp_dir / f"{key}.vrappconfig", {"autolaunch": True})
            for key in (
                "dev.dangovr.dangofbt.server",
                "dev.dangovr.dangofbt.dashboard",
                "dev.dangovr.dangofbt.bindings-provider",
            )
        ]
        unclaimed_legacy_vrcfg = self._write_json(
            vrapp_dir / "io.slimevr-rust.server.vrappconfig", {"autolaunch": True}
        )
        desktop_file = xdg_cfg / "autostart" / "dev.dangovr.dangofbt.desktop"
        desktop_file.parent.mkdir(parents=True, exist_ok=True)
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec=\"{app_exe}\" --autostart\n",
            encoding="utf-8",
        )

        # Omit --target-exe and --config-dir to also verify default inference beside script & XDG config dir.
        res = self._run_uninstall(
            app_script,
            ["--restore-official"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res.returncode, 0, res.stderr + res.stdout)

        # Driver registration and steamvr.vrsettings must stay untouched because drivers/keep exists.
        self.assertEqual(json.loads(vrpath_file.read_text(encoding="utf-8"))["external_drivers"], [str(app_drv)])
        settings_after = json.loads(settings_file.read_text(encoding="utf-8"))
        self.assertTrue(settings_after["driver_dangofbt"]["enable"])
        self.assertFalse(settings_after["driver_slimevr"]["enable"])

        # Auto-launch, manifests, matched vrappconfigs, and XDG autostart must still be cleaned,
        # while unclaimed legacy io.slimevr-rust.server.vrappconfig stays untouched.
        self.assertEqual(
            json.loads(appconfig_file.read_text(encoding="utf-8"))["manifest_paths"],
            [str(oyasumi_manifest)],
        )
        for vrcfg in matched_vrcfgs:
            self.assertFalse(vrcfg.exists(), f"{vrcfg.name} should have been removed")
        self.assertTrue(unclaimed_legacy_vrcfg.is_file())
        self.assertFalse(local_server.exists())
        self.assertFalse(desktop_file.exists())

        # Remove the keep marker and verify explicit --keep-driver behaves identically.
        (app_dir / "drivers" / "keep").unlink()
        self._create_vrmanifest(local_server, "dev.dangovr.dangofbt.server", binary_linux=str(app_exe))
        self._write_json(appconfig_file, {"manifest_paths": [str(oyasumi_manifest), str(local_server)]})
        self._write_json(vrapp_dir / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec={app_exe}\n",
            encoding="utf-8",
        )

        res_flag = self._run_uninstall(
            app_script,
            ["--keep-driver", "--restore-official"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res_flag.returncode, 0, res_flag.stderr + res_flag.stdout)
        self.assertEqual(json.loads(vrpath_file.read_text(encoding="utf-8"))["external_drivers"], [str(app_drv)])
        settings_flag = json.loads(settings_file.read_text(encoding="utf-8"))
        self.assertTrue(settings_flag["driver_dangofbt"]["enable"])
        self.assertFalse(settings_flag["driver_slimevr"]["enable"])
        self.assertEqual(
            json.loads(appconfig_file.read_text(encoding="utf-8"))["manifest_paths"],
            [str(oyasumi_manifest)],
        )
        self.assertFalse((vrapp_dir / "dev.dangovr.dangofbt.server.vrappconfig").exists())
        self.assertFalse(local_server.exists())
        self.assertFalse(desktop_file.exists())

    def test_uninstall_fallback_openvrpaths_and_restore_official_without_vrpathreg(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg"

        app_dir = self.tmp / "app"
        app_exe = self._create_fake_exe(app_dir / "DangoFBT")
        app_drv = self._create_driver_dir(app_dir / "drivers" / "dangofbt", "dangofbt")
        missing_legacy_drv = self.tmp / "deleted-install" / "drivers" / "slimevr_rust"
        official_drv = self._create_driver_dir(self.tmp / "slimevr" / "drivers" / "slimevr", "slimevr")

        # Point runtime at a directory without vrpathreg (and also test non-executable vrpathreg).
        broken_rt = self.tmp / "partial-steamvr"
        non_exec_vrpathreg = broken_rt / "bin" / "linux64" / "vrpathreg"
        non_exec_vrpathreg.parent.mkdir(parents=True, exist_ok=True)
        non_exec_vrpathreg.write_text("#!/bin/sh\nexit 1\n", encoding="utf-8")
        non_exec_vrpathreg.chmod(0o644)

        self._write_json(
            vrpath_file,
            {
                "version": 1,
                "jsonid": "vrpathreg",
                "config": [str(steamvr_cfg)],
                "runtime": [str(broken_rt)],
                "external_drivers": [str(app_drv), str(missing_legacy_drv), str(official_drv)],
            },
        )
        settings_file = self._write_json(
            steamvr_cfg / "steamvr.vrsettings",
            {
                "driver_dangofbt": {"enable": True},
                "driver_slimevr_rust": {"enable": True},
                "driver_slimevr": {"enable": False, "blocked_by_safe_mode": True},
            },
        )

        res = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res.returncode, 0, res.stderr + res.stdout)

        vrpath_after = json.loads(vrpath_file.read_text(encoding="utf-8"))
        self.assertEqual(vrpath_after["version"], 1)
        self.assertEqual(vrpath_after["jsonid"], "vrpathreg")
        self.assertEqual(vrpath_after["external_drivers"], [str(official_drv)])

        settings_after = json.loads(settings_file.read_text(encoding="utf-8"))
        self.assertFalse(settings_after["driver_dangofbt"]["enable"])
        self.assertFalse(settings_after["driver_slimevr_rust"]["enable"])
        self.assertTrue(settings_after["driver_slimevr"]["enable"])
        self.assertFalse(settings_after["driver_slimevr"]["blocked_by_safe_mode"])

    def test_uninstall_missing_steamvr_exits_zero_and_cleans_local_and_xdg(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        missing_vrpath = self.tmp / "no-steamvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg"

        app1_dir = self.tmp / "Dango FBT App 1"
        app1_exe = self._create_fake_exe(app1_dir / "DangoFBT")
        app2_dir = self.tmp / "app2"
        app2_exe = self._create_fake_exe(app2_dir / "DangoFBT")

        # Case 1: local manifest and XDG desktop match target-exe -> both removed, exit 0.
        local_manifest = self._create_vrmanifest(
            cfg_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app1_exe),
        )
        desktop_file = xdg_cfg / "autostart" / "dev.dangovr.dangofbt.desktop"
        desktop_file.parent.mkdir(parents=True, exist_ok=True)
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec=\"{app1_exe}\" --minimized\n",
            encoding="utf-8",
        )

        res1 = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app1_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            openvrpaths=missing_vrpath,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res1.returncode, 0, res1.stderr + res1.stdout)
        self.assertFalse(missing_vrpath.exists())
        self.assertFalse(local_manifest.exists())
        self.assertFalse(desktop_file.exists())

        # Case 2: local manifest and XDG desktop point to another live binary -> both preserved.
        self._create_vrmanifest(
            local_manifest,
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app2_exe),
        )
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec={app2_exe} --minimized\n",
            encoding="utf-8",
        )

        res2 = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app1_exe), "--config-dir", str(cfg_dir)],
            openvrpaths=missing_vrpath,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res2.returncode, 0, res2.stderr + res2.stdout)
        self.assertTrue(local_manifest.is_file())
        self.assertTrue(desktop_file.is_file())

        # Case 3: dead/non-existent binary in local manifest and XDG desktop -> both cleaned.
        dead_exe = self.tmp / "removed-somewhere" / "DangoFBT"
        self._create_vrmanifest(
            local_manifest,
            "io.slimevr-rust.server",
            binary_linux=str(dead_exe),
        )
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec={dead_exe}\n",
            encoding="utf-8",
        )

        res3 = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app1_exe), "--config-dir", str(cfg_dir)],
            openvrpaths=missing_vrpath,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res3.returncode, 0, res3.stderr + res3.stdout)
        self.assertFalse(local_manifest.exists())
        self.assertFalse(desktop_file.exists())

    def test_uninstall_preserves_nested_portable_third_party_and_outside_symlinks(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg1"

        app_dir = self.tmp / "app1"
        app_exe = self._create_fake_exe(app_dir / "DangoFBT")
        app_drv = self._create_driver_dir(app_dir / "drivers" / "dangofbt", "dangofbt")
        app_build_drv = self._create_driver_dir(app_dir / "drivers" / "26.12.0-beta.2" / "dangofbt", "dangofbt")
        app_dash = self._create_vrmanifest(
            app_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
        )

        # Nested portable DangoFBT instance inside <app_dir>/portable/
        portable_dir = app_dir / "portable"
        portable_exe = self._create_fake_exe(portable_dir / "DangoFBT")
        portable_drv = self._create_driver_dir(portable_dir / "drivers" / "dangofbt", "dangofbt")
        portable_dash = self._create_vrmanifest(
            portable_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
        )
        portable_server = self._create_vrmanifest(
            portable_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(portable_exe),
        )

        # Nested third-party manifests inside <app_dir>/thirdparty/
        nested_oyasumi = self._create_vrmanifest(
            app_dir / "thirdparty" / "oyasumi.vrmanifest",
            "co.raphii.oyasumivr",
            binary_linux="/opt/OyasumiVR/OyasumiVR",
        )
        nested_slimevr = self._create_vrmanifest(
            app_dir / "thirdparty" / "slimevr.vrmanifest",
            "slimevr.server",
            binary_linux="/opt/SlimeVR/slimevr",
        )

        # Symlinks inside <app_dir> pointing to an external live instance outside <app_dir>
        outside_dir = self.tmp / "outside-app"
        outside_exe = self._create_fake_exe(outside_dir / "DangoFBT")
        outside_drv = self._create_driver_dir(outside_dir / "drivers" / "dangofbt", "dangofbt")
        outside_dash = self._create_vrmanifest(
            outside_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
        )
        symlink_outside_drv = app_dir / "drivers" / "ext-link" / "dangofbt"
        symlink_outside_drv.parent.mkdir(parents=True, exist_ok=True)
        os.symlink(outside_drv, symlink_outside_drv)
        symlink_outside_manifest = app_dir / "outside-dashboard.vrmanifest"
        os.symlink(outside_dash, symlink_outside_manifest)
        symlink_outside_exe = app_dir / "outside-exe-link"
        os.symlink(outside_exe, symlink_outside_exe)
        symlink_exe_server = self._create_vrmanifest(
            self.tmp / "cfg-outside" / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(symlink_outside_exe),
        )

        self._write_json(
            vrpath_file,
            {
                "config": [str(steamvr_cfg)],
                "runtime": [],
                "external_drivers": [
                    str(app_drv),
                    str(app_build_drv),
                    str(portable_drv),
                    str(symlink_outside_drv),
                ],
            },
        )
        settings_file = self._write_json(
            steamvr_cfg / "steamvr.vrsettings",
            {
                "driver_dangofbt": {"enable": True},
                "driver_slimevr": {"enable": False},
            },
        )
        appconfig_file = self._write_json(
            steamvr_cfg / "appconfig.json",
            {
                "manifest_paths": [
                    str(app_dash),
                    str(portable_dash),
                    str(portable_server),
                    str(nested_oyasumi),
                    str(nested_slimevr),
                    str(symlink_outside_manifest),
                    str(symlink_exe_server),
                ]
            },
        )
        vrapp_dir = steamvr_cfg / "vrappconfig"
        vrcfg_dash = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.dashboard.vrappconfig", {"autolaunch": True})
        vrcfg_server = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})

        desktop_file = xdg_cfg / "autostart" / "dev.dangovr.dangofbt.desktop"
        desktop_file.parent.mkdir(parents=True, exist_ok=True)
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec=\"{portable_exe}\" --minimized\n",
            encoding="utf-8",
        )

        res = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res.returncode, 0, res.stderr + res.stdout)

        # Direct drivers for app_dir (unversioned + versioned build) removed; nested portable + outside symlink preserved.
        vrpath_after = json.loads(vrpath_file.read_text(encoding="utf-8"))
        self.assertEqual(vrpath_after["external_drivers"], [str(portable_drv), str(symlink_outside_drv)])
        settings_after = json.loads(settings_file.read_text(encoding="utf-8"))
        self.assertTrue(settings_after["driver_dangofbt"]["enable"])
        self.assertFalse(settings_after["driver_slimevr"]["enable"])

        # Only app_dir's own managed dashboard manifest removed; nested portable, third-party, and outside symlinks survive.
        appcfg_after = json.loads(appconfig_file.read_text(encoding="utf-8"))
        self.assertEqual(
            appcfg_after["manifest_paths"],
            [
                str(portable_dash),
                str(portable_server),
                str(nested_oyasumi),
                str(nested_slimevr),
                str(symlink_outside_manifest),
                str(symlink_exe_server),
            ],
        )
        self.assertTrue(vrcfg_dash.is_file())
        self.assertTrue(vrcfg_server.is_file())
        self.assertTrue(desktop_file.is_file())

        # Also verify XDG autostart pointing to the symlink inside <app_dir> resolving outside survives.
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec=\"{symlink_outside_exe}\"\n",
            encoding="utf-8",
        )
        res2 = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--keep-driver"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res2.returncode, 0, res2.stderr + res2.stdout)
        self.assertTrue(desktop_file.is_file())

    def test_uninstall_vrappconfig_requires_positive_evidence_and_local_live_veto(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg"

        app1_exe = self._create_fake_exe(self.tmp / "app1" / "DangoFBT")
        app2_exe = self._create_fake_exe(self.tmp / "app2" / "DangoFBT")
        self._write_json(
            vrpath_file,
            {"config": [str(steamvr_cfg)], "runtime": [], "external_drivers": []},
        )
        vrapp_dir = steamvr_cfg / "vrappconfig"
        vrcfg_server = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})
        vrcfg_legacy = self._write_json(vrapp_dir / "io.slimevr-rust.server.vrappconfig", {"autolaunch": True})
        vrcfg_bindings = self._write_json(
            vrapp_dir / "dev.dangovr.dangofbt.bindings-provider.vrappconfig", {"autolaunch": False}
        )
        appconfig_file = steamvr_cfg / "appconfig.json"

        # Case 1: missing, empty, {}, and manifest_paths:[] appconfig.json with no local manifest preserve all vrappconfigs.
        for label, content in (
            ("missing", None),
            ("empty", ""),
            ("empty-obj", "{}\n"),
            ("empty-list", '{"manifest_paths": []}\n'),
        ):
            with self.subTest(appconfig=label):
                if content is None:
                    appconfig_file.unlink(missing_ok=True)
                else:
                    appconfig_file.write_text(content, encoding="utf-8")
                res = self._run_uninstall(
                    STEAMVR_DRIVER_SH,
                    ["--target-exe", str(app1_exe), "--config-dir", str(cfg_dir), "--keep-driver"],
                    openvrpaths=vrpath_file,
                    xdg_config_home=xdg_cfg,
                    home_dir=home,
                )
                self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
                self.assertTrue(vrcfg_server.is_file())
                self.assertTrue(vrcfg_legacy.is_file())
                self.assertTrue(vrcfg_bindings.is_file())

        # Case 2: local steamvr-app.vrmanifest points to live app2 -> vetoes deleting server & bindings vrappconfig
        # even when appconfig.json removes an old app1 server manifest.
        local_manifest = self._create_vrmanifest(
            cfg_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app2_exe),
        )
        stale_app1_server = self._create_vrmanifest(
            self.tmp / "old-cfg" / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app1_exe),
        )
        # Real bindings-provider manifest has no binary_path_linux.
        cfg_bindings = self._create_vrmanifest(
            cfg_dir / "bindings-provider" / "manifest.vrmanifest",
            "dev.dangovr.dangofbt.bindings-provider",
        )
        self._write_json(appconfig_file, {"manifest_paths": [str(stale_app1_server), str(cfg_bindings)]})

        res_veto = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app1_exe), "--config-dir", str(cfg_dir), "--keep-driver"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res_veto.returncode, 0, res_veto.stderr + res_veto.stdout)
        self.assertTrue(local_manifest.is_file())
        self.assertEqual(json.loads(appconfig_file.read_text(encoding="utf-8"))["manifest_paths"], [str(cfg_bindings)])
        self.assertTrue(vrcfg_server.is_file())
        self.assertTrue(vrcfg_bindings.is_file())
        self.assertTrue(vrcfg_legacy.is_file())

        # Case 3: matching local manifest with empty appconfig.json deletes only server vrappconfig, preserving legacy.
        self._create_vrmanifest(
            local_manifest,
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app1_exe),
        )
        appconfig_file.write_text("", encoding="utf-8")
        res_local = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app1_exe), "--config-dir", str(cfg_dir), "--keep-driver"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res_local.returncode, 0, res_local.stderr + res_local.stdout)
        self.assertFalse(local_manifest.exists())
        self.assertFalse(vrcfg_server.exists())
        self.assertTrue(vrcfg_legacy.is_file())
        self.assertTrue(vrcfg_bindings.is_file())

    def test_uninstall_corrupt_openvrpaths_and_vrsettings_preserved_and_cleans_local(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg"
        app_exe = self._create_fake_exe(self.tmp / "app" / "DangoFBT")
        settings_file = steamvr_cfg / "steamvr.vrsettings"
        local_manifest = cfg_dir / "steamvr-app.vrmanifest"
        desktop_file = xdg_cfg / "autostart" / "dev.dangovr.dangofbt.desktop"

        cases = [
            (
                "non-string-runtime-and-corrupt-vrsettings",
                json.dumps({"runtime": [123], "config": [str(steamvr_cfg)], "external_drivers": [456]}) + "\n",
                "{corrupt-settings-json\n",
                ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            ),
            (
                "whitespace-vrsettings",
                json.dumps({"runtime": [123], "config": [str(steamvr_cfg)], "external_drivers": []}) + "\n",
                "   \n\t\n",
                ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            ),
            (
                "invalid-openvrpaths-json",
                "{{{not-valid-json\n",
                '{"driver_dangofbt": {"enable": true}}\n',
                ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            ),
            (
                "invalid-openvrpaths-json-keep-driver",
                "{{{not-valid-json\n",
                '{"driver_dangofbt": {"enable": true}}\n',
                ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--keep-driver"],
            ),
            (
                "scalar-string-collections",
                json.dumps({"runtime": "/opt/steamvr", "config": str(steamvr_cfg), "external_drivers": "/opt/drv"}) + "\n",
                '{"driver_dangofbt": {"enable": true}}\n',
                ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            ),
        ]

        for label, vrpath_bytes, settings_bytes, args in cases:
            with self.subTest(case=label):
                vrpath_file.parent.mkdir(parents=True, exist_ok=True)
                vrpath_file.write_text(vrpath_bytes, encoding="utf-8")
                settings_file.parent.mkdir(parents=True, exist_ok=True)
                settings_file.write_text(settings_bytes, encoding="utf-8")
                self._create_vrmanifest(local_manifest, "dev.dangovr.dangofbt.server", binary_linux=str(app_exe))
                desktop_file.parent.mkdir(parents=True, exist_ok=True)
                desktop_file.write_text(
                    f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec=\"{app_exe}\"\n",
                    encoding="utf-8",
                )

                res = self._run_uninstall(
                    STEAMVR_DRIVER_SH,
                    args,
                    openvrpaths=vrpath_file,
                    xdg_config_home=xdg_cfg,
                    home_dir=home,
                )
                self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
                self.assertEqual(vrpath_file.read_text(encoding="utf-8"), vrpath_bytes)
                self.assertEqual(settings_file.read_text(encoding="utf-8"), settings_bytes)
                self.assertNotIn("Updated SteamVR driver settings.", res.stdout)
                self.assertFalse(local_manifest.exists())
                self.assertFalse(desktop_file.exists())

    def test_uninstall_atomic_writes_preserve_symlinks(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        real_dir = self.tmp / "real-configs"
        steamvr_cfg = self.tmp / "steamvr-config"
        openvr_dir = self.tmp / "openvr"
        cfg_dir = self.tmp / "cfg"

        app_dir = self.tmp / "app"
        app_exe = self._create_fake_exe(app_dir / "DangoFBT")
        app_drv = self._create_driver_dir(app_dir / "drivers" / "dangofbt", "dangofbt")
        official_drv = self._create_driver_dir(self.tmp / "slimevr" / "drivers" / "slimevr", "slimevr")
        app_dash = self._create_vrmanifest(
            app_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
        )
        oyasumi = self._create_vrmanifest(
            self.tmp / "oyasumi" / "manifest.vrmanifest",
            "co.raphii.oyasumivr",
            binary_linux="/opt/oyasumi",
        )

        real_vrpath = self._write_json(
            real_dir / "openvrpaths.vrpath",
            {
                "config": [str(steamvr_cfg)],
                "runtime": [],
                "external_drivers": [str(app_drv), str(official_drv)],
            },
        )
        real_settings = self._write_json(
            real_dir / "steamvr.vrsettings",
            {
                "driver_dangofbt": {"enable": True},
                "driver_slimevr": {"enable": False},
            },
        )
        real_appconfig = self._write_json(
            real_dir / "appconfig.json",
            {"manifest_paths": [str(oyasumi), str(app_dash)]},
        )

        openvr_dir.mkdir(parents=True, exist_ok=True)
        steamvr_cfg.mkdir(parents=True, exist_ok=True)
        vrpath_link = openvr_dir / "openvrpaths.vrpath"
        settings_link = steamvr_cfg / "steamvr.vrsettings"
        appconfig_link = steamvr_cfg / "appconfig.json"
        os.symlink(real_vrpath, vrpath_link)
        os.symlink(real_settings, settings_link)
        os.symlink(real_appconfig, appconfig_link)

        res = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            openvrpaths=vrpath_link,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res.returncode, 0, res.stderr + res.stdout)

        for link, target in (
            (vrpath_link, real_vrpath),
            (settings_link, real_settings),
            (appconfig_link, real_appconfig),
        ):
            self.assertTrue(link.is_symlink(), f"{link.name} symlink was replaced by a regular file")
            self.assertEqual(os.readlink(link), str(target))

        self.assertEqual(json.loads(real_vrpath.read_text(encoding="utf-8"))["external_drivers"], [str(official_drv)])
        settings_after = json.loads(real_settings.read_text(encoding="utf-8"))
        self.assertFalse(settings_after["driver_dangofbt"]["enable"])
        self.assertTrue(settings_after["driver_slimevr"]["enable"])
        self.assertEqual(json.loads(real_appconfig.read_text(encoding="utf-8"))["manifest_paths"], [str(oyasumi)])

    def test_uninstall_failing_executable_vrpathreg_triggers_python_fallback(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_rt = self.tmp / "steamvr-runtime"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        vrpathreg_log = self.tmp / "vrpathreg-fail.log"
        cfg_dir = self.tmp / "cfg"

        vrpathreg = steamvr_rt / "bin" / "linux64" / "vrpathreg"
        vrpathreg.parent.mkdir(parents=True, exist_ok=True)
        write_stub_executable(
            vrpathreg,
            f"""#!/usr/bin/env bash
printf '%s\\n' "$*" >> {str(vrpathreg_log)!r}
exit 1
""",
        )
        self.assertTrue(os.access(vrpathreg, os.X_OK))

        app_dir = self.tmp / "app"
        app_exe = self._create_fake_exe(app_dir / "DangoFBT")
        app_drv = self._create_driver_dir(app_dir / "drivers" / "dangofbt", "dangofbt")
        official_drv = self._create_driver_dir(self.tmp / "slimevr" / "drivers" / "slimevr", "slimevr")

        self._write_json(
            vrpath_file,
            {
                "config": [str(steamvr_cfg)],
                "runtime": [str(steamvr_rt)],
                "external_drivers": [str(app_drv), str(official_drv)],
            },
        )
        settings_file = self._write_json(
            steamvr_cfg / "steamvr.vrsettings",
            {"driver_dangofbt": {"enable": True}, "driver_slimevr": {"enable": False}},
        )

        res = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
        self.assertEqual(vrpathreg_log.read_text(encoding="utf-8").strip(), f"removedriver {app_drv}")
        self.assertIn("falling back to openvrpaths.vrpath edit", res.stderr)
        self.assertEqual(json.loads(vrpath_file.read_text(encoding="utf-8"))["external_drivers"], [str(official_drv)])
        settings_after = json.loads(settings_file.read_text(encoding="utf-8"))
        self.assertFalse(settings_after["driver_dangofbt"]["enable"])
        self.assertTrue(settings_after["driver_slimevr"]["enable"])

    def test_uninstall_xdg_exec_quoting_and_env_variants(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        missing_vrpath = self.tmp / "no-steamvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg"

        app1_dir = self.tmp / "app1"
        app1_exe = self._create_fake_exe(app1_dir / "DangoFBT")
        app_special_dir = self.tmp / 'App $1 "Q" \\ B'
        app_special_exe = self._create_fake_exe(app_special_dir / "DangoFBT")
        other_space_exe = self._create_fake_exe(self.tmp / "Other Dango FBT" / "DangoFBT")
        other_bin_exe = self._create_fake_exe(self.tmp / "other-bin" / "DangoFBT")
        other_plain_exe = self._create_fake_exe(self.tmp / "other-plain" / "DangoFBT")
        other_rel_bin_exe = self._create_fake_exe(self.tmp / "other-rel" / "bin" / "DangoFBT")

        desktop_file = xdg_cfg / "autostart" / "dev.dangovr.dangofbt.desktop"
        desktop_file.parent.mkdir(parents=True, exist_ok=True)

        preserved_execs = [
            ("quoted-spaces", f'"{other_space_exe}" --minimized'),
            ("env-path-override", f"env PATH={other_bin_exe.parent} DangoFBT --minimized"),
            ("env-unset-short", f"env -u FOO {other_plain_exe} --minimized"),
            ("env-unset-long", f"env --unset=FOO {other_plain_exe}"),
            ("env-ignore-with-path", f"env -i PATH={other_bin_exe.parent} DangoFBT"),
            ("env-chdir-relative", f"env -C {other_plain_exe.parent} ./DangoFBT"),
            ("env-chdir-relative-dot-path", f"env -C {other_plain_exe.parent} PATH=. DangoFBT"),
            ("env-chdir-relative-subpath", f"env --chdir={other_rel_bin_exe.parent.parent} PATH=./bin DangoFBT"),
            ("env-relative-path-no-chdir", "env PATH=. DangoFBT"),
            ("env-split-string", f'env -S "PATH={other_bin_exe.parent} DangoFBT --minimized"'),
            ("env-unknown-flag", f"env --unknown-flag {app1_exe}"),
            ("malformed-quote", f'"{app1_exe} --minimized'),
            ("single-quote-non-spec", f"'{app1_exe}' --minimized"),
            ("invalid-desktop-escape", f'"{app1_dir}/\\x/DangoFBT"'),
            ("unescaped-dollar-in-quotes", f'"{app1_dir}/$DangoFBT"'),
            ("unresolvable-bare-cmd", "DangoFBT-not-on-path --minimized"),
        ]
        for label, exec_line in preserved_execs:
            with self.subTest(preserved=label):
                desktop_file.write_text(
                    f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec={exec_line}\n",
                    encoding="utf-8",
                )
                # Run with cwd=app1_dir so relative PATH="." would falsely match app1 if resolved against uninstall cwd.
                res = self._run_uninstall(
                    STEAMVR_DRIVER_SH,
                    ["--target-exe", str(app1_exe), "--config-dir", str(cfg_dir)],
                    openvrpaths=missing_vrpath,
                    xdg_config_home=xdg_cfg,
                    home_dir=home,
                    cwd=app1_dir,
                )
                self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
                self.assertTrue(desktop_file.is_file(), f"{label} should have preserved desktop file")

        # Matching-target deletion counterparts (including env -S, env -C, env -C + relative PATH, and Desktop Entry escapes).
        desktop_escaped_special = (
            str(app_special_exe)
            .replace("\\", "\\\\\\\\")
            .replace('"', '\\\\"')
            .replace("$", "\\\\$")
            .replace(" ", "\\s")
        )
        matching_cases = [
            ("env-unset-path", f"env -u FOO PATH={app1_dir} DangoFBT --minimized", app1_exe, other_plain_exe.parent),
            ("env-split-string-match", f'env -S "PATH={app1_dir} DangoFBT --minimized"', app1_exe, other_plain_exe.parent),
            ("env-chdir-short-match", f"env -C {app1_dir} ./DangoFBT", app1_exe, other_plain_exe.parent),
            ("env-chdir-long-match", f"env --chdir={app1_dir} ./DangoFBT", app1_exe, other_plain_exe.parent),
            ("env-chdir-dot-path-match", f"env -C {app1_dir} PATH=. DangoFBT", app1_exe, other_plain_exe.parent),
            ("env-split-chdir-match", f'env -S "-C {app1_dir} PATH=. DangoFBT"', app1_exe, other_plain_exe.parent),
            ("desktop-entry-escapes-match", f'"{desktop_escaped_special}" --minimized', app_special_exe, REPO_ROOT),
        ]
        for label, exec_line, target, run_cwd in matching_cases:
            with self.subTest(matched=label):
                desktop_file.write_text(
                    f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec={exec_line}\n",
                    encoding="utf-8",
                )
                res_match = self._run_uninstall(
                    STEAMVR_DRIVER_SH,
                    ["--target-exe", str(target), "--config-dir", str(cfg_dir)],
                    openvrpaths=missing_vrpath,
                    xdg_config_home=xdg_cfg,
                    home_dir=home,
                    cwd=run_cwd,
                )
                self.assertEqual(res_match.returncode, 0, res_match.stderr + res_match.stdout)
                self.assertFalse(desktop_file.exists(), f"{label} should have removed desktop file")

    def test_uninstall_rejects_missing_option_values_without_touching_driver(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"

        app_dir = self.tmp / "app"
        app_exe = self._create_fake_exe(app_dir / "DangoFBT")
        app_drv = self._create_driver_dir(app_dir / "drivers" / "dangofbt", "dangofbt")
        self._write_json(
            vrpath_file,
            {
                "config": [str(steamvr_cfg)],
                "runtime": [],
                "external_drivers": [str(app_drv)],
            },
        )
        settings_file = self._write_json(
            steamvr_cfg / "steamvr.vrsettings",
            {"driver_dangofbt": {"enable": True}, "driver_slimevr": {"enable": False}},
        )

        for bad_args, expected_flag in (
            (["--config-dir", "--keep-driver"], "--config-dir"),
            (["--target-exe", "--restore-official"], "--target-exe"),
        ):
            with self.subTest(bad_args=bad_args):
                res = self._run_uninstall(
                    STEAMVR_DRIVER_SH,
                    bad_args,
                    openvrpaths=vrpath_file,
                    xdg_config_home=xdg_cfg,
                    home_dir=home,
                )
                self.assertEqual(res.returncode, 2)
                self.assertIn(expected_flag, res.stderr)
                self.assertEqual(json.loads(vrpath_file.read_text(encoding="utf-8"))["external_drivers"], [str(app_drv)])
                self.assertTrue(json.loads(settings_file.read_text(encoding="utf-8"))["driver_dangofbt"]["enable"])

        # Equals syntax still permits paths beginning with '-'.
        dash_cfg_dir = self.tmp / "-dash-config"
        local_manifest = self._create_vrmanifest(
            dash_cfg_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app_exe),
        )
        res_eq = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            [
                "--target-exe",
                str(app_exe),
                "--config-dir=-dash-config",
                "--keep-driver",
            ],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
            cwd=self.tmp,
        )
        self.assertEqual(res_eq.returncode, 0, res_eq.stderr + res_eq.stdout)
        self.assertFalse(local_manifest.exists())
        self.assertEqual(json.loads(vrpath_file.read_text(encoding="utf-8"))["external_drivers"], [str(app_drv)])

    def test_uninstall_unreadable_and_malformed_manifests_veto_vrappconfig(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg1_dir = self.tmp / "cfg1"

        app1_dir = self.tmp / "app1"
        app1_exe = self._create_fake_exe(app1_dir / "DangoFBT")
        app1_dash = self._create_vrmanifest(
            app1_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
        )
        app1_server = self._create_vrmanifest(
            cfg1_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app1_exe),
        )
        app1_bindings = self._create_vrmanifest(
            cfg1_dir / "bindings-provider" / "manifest.vrmanifest",
            "dev.dangovr.dangofbt.bindings-provider",
            binary_linux=str(app1_exe),
        )

        # Surviving unreadable/malformed manifests in another location must veto vrappconfig deletions.
        other_unreadable_server = self._create_vrmanifest(
            self.tmp / "other-unreadable" / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app1_exe),
        )
        other_corrupt_dash = self.tmp / "other-corrupt" / "dashboard.vrmanifest"
        other_corrupt_dash.parent.mkdir(parents=True, exist_ok=True)
        other_corrupt_dash.write_text("{{{corrupt-json\n", encoding="utf-8")
        other_bad_apps_bindings = self._write_json(
            self.tmp / "other-bad-apps" / "bindings-provider" / "manifest.vrmanifest",
            {"source": "builtin", "applications": "not-a-list"},
        )

        self._write_json(
            vrpath_file,
            {"config": [str(steamvr_cfg)], "runtime": [], "external_drivers": []},
        )
        appconfig_file = self._write_json(
            steamvr_cfg / "appconfig.json",
            {
                "manifest_paths": [
                    str(app1_server),
                    str(app1_dash),
                    str(app1_bindings),
                    str(other_unreadable_server),
                    str(other_corrupt_dash),
                    str(other_bad_apps_bindings),
                ]
            },
        )
        vrapp_dir = steamvr_cfg / "vrappconfig"
        vrcfg_server = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})
        vrcfg_legacy = self._write_json(vrapp_dir / "io.slimevr-rust.server.vrappconfig", {"autolaunch": True})
        vrcfg_dash = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.dashboard.vrappconfig", {"autolaunch": True})
        vrcfg_bindings = self._write_json(
            vrapp_dir / "dev.dangovr.dangofbt.bindings-provider.vrappconfig", {"autolaunch": False}
        )

        # Make server manifest unreadable (or corrupt when running as root where chmod 000 stays readable).
        is_root = hasattr(os, "geteuid") and os.geteuid() == 0
        if is_root:
            other_unreadable_server.write_text("{{{unparseable\n", encoding="utf-8")
        else:
            other_unreadable_server.chmod(0o000)
        try:
            res = self._run_uninstall(
                STEAMVR_DRIVER_SH,
                ["--target-exe", str(app1_exe), "--config-dir", str(cfg1_dir), "--keep-driver"],
                openvrpaths=vrpath_file,
                xdg_config_home=xdg_cfg,
                home_dir=home,
            )
            self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
            self.assertEqual(
                json.loads(appconfig_file.read_text(encoding="utf-8"))["manifest_paths"],
                [
                    str(other_unreadable_server),
                    str(other_corrupt_dash),
                    str(other_bad_apps_bindings),
                ],
            )
            self.assertTrue(vrcfg_server.is_file())
            self.assertTrue(vrcfg_legacy.is_file())
            self.assertTrue(vrcfg_dash.is_file())
            self.assertTrue(vrcfg_bindings.is_file())
        finally:
            if not is_root:
                other_unreadable_server.chmod(0o644)

        # Malformed non-string binary fields (e.g. binary_path_linux: 123) must never be treated as binary-less.
        cfg_bad = self.tmp / "cfg-bad-bin"
        bad_bindings = self._write_json(
            cfg_bad / "bindings-provider" / "manifest.vrmanifest",
            {
                "source": "builtin",
                "applications": [
                    {
                        "app_key": "dev.dangovr.dangofbt.bindings-provider",
                        "binary_path_linux": 123,
                    }
                ],
            },
        )
        bad_dash = self._write_json(
            app1_dir / "dashboard.vrmanifest",
            {
                "source": "builtin",
                "applications": [
                    {
                        "app_key": "dev.dangovr.dangofbt.dashboard",
                        "binary_path_linux": [],
                    }
                ],
            },
        )
        bad_local_server = self._write_json(
            cfg_bad / "steamvr-app.vrmanifest",
            {
                "source": "builtin",
                "applications": [
                    {
                        "app_key": "dev.dangovr.dangofbt.server",
                        "binary_path_windows": {"bad": True},
                    }
                ],
            },
        )
        stale_app1_server = self._create_vrmanifest(
            self.tmp / "stale-app1" / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app1_exe),
        )
        self._write_json(
            appconfig_file,
            {"manifest_paths": [str(stale_app1_server), str(bad_bindings), str(bad_dash)]},
        )

        res_bad_bin = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app1_exe), "--config-dir", str(cfg_bad), "--keep-driver"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res_bad_bin.returncode, 0, res_bad_bin.stderr + res_bad_bin.stdout)
        self.assertTrue(bad_local_server.is_file())
        self.assertEqual(
            json.loads(appconfig_file.read_text(encoding="utf-8"))["manifest_paths"],
            [str(bad_bindings), str(bad_dash)],
        )
        self.assertTrue(vrcfg_server.is_file())
        self.assertTrue(vrcfg_legacy.is_file())
        self.assertTrue(vrcfg_dash.is_file())
        self.assertTrue(vrcfg_bindings.is_file())

    def test_uninstall_failed_appconfig_write_skips_vrappconfig_and_continues(self) -> None:
        if hasattr(os, "geteuid") and os.geteuid() == 0:
            self.skipTest("chmod read-only enforcement requires non-root user")

        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg"

        app_dir = self.tmp / "app"
        app_exe = self._create_fake_exe(app_dir / "DangoFBT")
        app_dash = self._create_vrmanifest(
            app_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
        )
        local_server = self._create_vrmanifest(
            cfg_dir / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=str(app_exe),
        )
        desktop_file = xdg_cfg / "autostart" / "dev.dangovr.dangofbt.desktop"
        desktop_file.parent.mkdir(parents=True, exist_ok=True)
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec=\"{app_exe}\"\n",
            encoding="utf-8",
        )

        # Dir A: appconfig.json parent is read-only (atomic write fails) while vrappconfig/ stays writable.
        cfg_ro = self.tmp / "steamvr-cfg-ro"
        appcfg_ro = self._write_json(cfg_ro / "appconfig.json", {"manifest_paths": [str(local_server)]})
        vrcfg_ro_server = self._write_json(
            cfg_ro / "vrappconfig" / "dev.dangovr.dangofbt.server.vrappconfig",
            {"autolaunch": True},
        )
        # Dir B: writable config dir that must still be cleaned.
        cfg_rw = self.tmp / "steamvr-cfg-rw"
        appcfg_rw = self._write_json(cfg_rw / "appconfig.json", {"manifest_paths": [str(app_dash)]})
        vrcfg_rw_dash = self._write_json(
            cfg_rw / "vrappconfig" / "dev.dangovr.dangofbt.dashboard.vrappconfig",
            {"autolaunch": True},
        )
        self._write_json(
            vrpath_file,
            {"config": [str(cfg_ro), str(cfg_rw)], "runtime": [], "external_drivers": []},
        )

        cfg_ro.chmod(0o555)
        try:
            res = self._run_uninstall(
                STEAMVR_DRIVER_SH,
                ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--keep-driver"],
                openvrpaths=vrpath_file,
                xdg_config_home=xdg_cfg,
                home_dir=home,
            )
            self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
            self.assertIn("could not write", res.stderr)
            self.assertEqual(
                json.loads(appcfg_ro.read_text(encoding="utf-8"))["manifest_paths"],
                [str(local_server)],
            )
            self.assertTrue(vrcfg_ro_server.is_file())
            self.assertEqual(json.loads(appcfg_rw.read_text(encoding="utf-8"))["manifest_paths"], [])
            self.assertFalse(vrcfg_rw_dash.exists())
            self.assertFalse(local_server.exists())
            self.assertFalse(desktop_file.exists())
        finally:
            cfg_ro.chmod(0o755)

    def test_uninstall_env_override_precedence(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        app_exe = self._create_fake_exe(self.tmp / "app" / "DangoFBT")

        cfg_cli = self.tmp / "cfg-cli"
        cfg_dango = self.tmp / "cfg-dango"
        cfg_slime = self.tmp / "cfg-slime"
        cfg_default = xdg_cfg / "dangofbt"
        m_cli = self._create_vrmanifest(cfg_cli / "steamvr-app.vrmanifest", "dev.dangovr.dangofbt.server", binary_linux=str(app_exe))
        m_dango = self._create_vrmanifest(cfg_dango / "steamvr-app.vrmanifest", "dev.dangovr.dangofbt.server", binary_linux=str(app_exe))
        m_slime = self._create_vrmanifest(cfg_slime / "steamvr-app.vrmanifest", "dev.dangovr.dangofbt.server", binary_linux=str(app_exe))
        m_default = self._create_vrmanifest(cfg_default / "steamvr-app.vrmanifest", "dev.dangovr.dangofbt.server", binary_linux=str(app_exe))

        svr_dango = self.tmp / "svr-dango"
        svr_slime = self.tmp / "svr-slime"
        svr_vrpath = self.tmp / "svr-vrpath"
        v_dango = self._write_json(svr_dango / "vrappconfig" / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})
        v_slime = self._write_json(svr_slime / "vrappconfig" / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})
        v_vrpath = self._write_json(svr_vrpath / "vrappconfig" / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})
        self._write_json(
            vrpath_file,
            {"config": [str(svr_vrpath)], "runtime": [], "external_drivers": []},
        )

        # Step 1: --config-dir beats env; DANGOFBT_STEAMVR_CONFIG_DIR beats SLIMEVR_STEAMVR_CONFIG_DIR and openvrpaths.
        res1 = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--config-dir", str(cfg_cli), "--keep-driver"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
            extra_env={
                "DANGOFBT_CONFIG_DIR": str(cfg_dango),
                "SLIMEVR_CONFIG_DIR": str(cfg_slime),
                "DANGOFBT_STEAMVR_CONFIG_DIR": str(svr_dango),
                "SLIMEVR_STEAMVR_CONFIG_DIR": str(svr_slime),
            },
        )
        self.assertEqual(res1.returncode, 0, res1.stderr + res1.stdout)
        self.assertFalse(m_cli.exists())
        self.assertTrue(m_dango.is_file())
        self.assertTrue(m_slime.is_file())
        self.assertTrue(m_default.is_file())
        self.assertFalse(v_dango.exists())
        self.assertTrue(v_slime.is_file())
        self.assertTrue(v_vrpath.is_file())

        # Step 2: DANGOFBT_CONFIG_DIR beats SLIMEVR_CONFIG_DIR; whitespace DANGOFBT_STEAMVR_CONFIG_DIR falls back to SLIMEVR_STEAMVR_CONFIG_DIR.
        res2 = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--keep-driver"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
            extra_env={
                "DANGOFBT_CONFIG_DIR": str(cfg_dango),
                "SLIMEVR_CONFIG_DIR": str(cfg_slime),
                "DANGOFBT_STEAMVR_CONFIG_DIR": "   ",
                "SLIMEVR_STEAMVR_CONFIG_DIR": str(svr_slime),
            },
        )
        self.assertEqual(res2.returncode, 0, res2.stderr + res2.stdout)
        self.assertFalse(m_dango.exists())
        self.assertTrue(m_slime.is_file())
        self.assertTrue(m_default.is_file())
        self.assertFalse(v_slime.exists())
        self.assertTrue(v_vrpath.is_file())

        # Step 3: whitespace DANGOFBT_CONFIG_DIR falls back to SLIMEVR_CONFIG_DIR; blank SteamVR overrides fall back to openvrpaths.
        res3 = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--keep-driver"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
            extra_env={
                "DANGOFBT_CONFIG_DIR": "  ",
                "SLIMEVR_CONFIG_DIR": str(cfg_slime),
                "DANGOFBT_STEAMVR_CONFIG_DIR": "",
                "SLIMEVR_STEAMVR_CONFIG_DIR": "  ",
            },
        )
        self.assertEqual(res3.returncode, 0, res3.stderr + res3.stdout)
        self.assertFalse(m_slime.exists())
        self.assertTrue(m_default.is_file())
        self.assertFalse(v_vrpath.exists())

        # Step 4: blank config env vars fall back to XDG_CONFIG_HOME/dangofbt.
        res4 = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--keep-driver"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
            extra_env={"DANGOFBT_CONFIG_DIR": "", "SLIMEVR_CONFIG_DIR": "  "},
        )
        self.assertEqual(res4.returncode, 0, res4.stderr + res4.stdout)
        self.assertFalse(m_default.exists())

    def test_uninstall_two_steamvr_config_dirs_do_not_leak_local_removed_keys(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg"
        app_exe = self._create_fake_exe(self.tmp / "app" / "DangoFBT")
        oyasumi = self._create_vrmanifest(
            self.tmp / "oyasumi" / "manifest.vrmanifest",
            "co.raphii.oyasumivr",
            binary_linux="/opt/oyasumi",
        )

        dir_a = self.tmp / "steamvr-dir-a"
        dir_b = self.tmp / "steamvr-dir-b"
        self._write_json(
            vrpath_file,
            {"config": [str(dir_a), str(dir_b)], "runtime": [], "external_drivers": []},
        )

        for label, a_manifests, b_manifests, expect_a_removed, expect_b_removed in (
            ("dir-a-matched-dir-b-unrelated", True, "unrelated", True, False),
            ("dir-a-matched-dir-b-missing-appconfig", True, None, True, False),
            ("dir-a-missing-appconfig-dir-b-matched", None, True, False, True),
        ):
            with self.subTest(case=label):
                local_manifest = self._create_vrmanifest(
                    cfg_dir / "steamvr-app.vrmanifest",
                    "dev.dangovr.dangofbt.server",
                    binary_linux=str(app_exe),
                )
                for d, spec in ((dir_a, a_manifests), (dir_b, b_manifests)):
                    ac = d / "appconfig.json"
                    if spec is None:
                        ac.unlink(missing_ok=True)
                    elif spec is True:
                        self._write_json(ac, {"manifest_paths": [str(local_manifest)]})
                    else:
                        self._write_json(ac, {"manifest_paths": [str(oyasumi)]})
                vrcfg_a = self._write_json(
                    dir_a / "vrappconfig" / "dev.dangovr.dangofbt.server.vrappconfig",
                    {"autolaunch": True},
                )
                vrcfg_b = self._write_json(
                    dir_b / "vrappconfig" / "dev.dangovr.dangofbt.server.vrappconfig",
                    {"autolaunch": True},
                )

                res = self._run_uninstall(
                    STEAMVR_DRIVER_SH,
                    ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--keep-driver"],
                    openvrpaths=vrpath_file,
                    xdg_config_home=xdg_cfg,
                    home_dir=home,
                )
                self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
                self.assertFalse(local_manifest.exists())
                self.assertEqual(not vrcfg_a.exists(), expect_a_removed)
                self.assertEqual(not vrcfg_b.exists(), expect_b_removed)

    def test_uninstall_symlink_dotdot_traversal_resolves_in_filesystem_order(self) -> None:
        home = self.tmp / "home"
        xdg_cfg = self.tmp / "xdg-config"
        steamvr_cfg = self.tmp / "steamvr-config"
        vrpath_file = self.tmp / "openvr" / "openvrpaths.vrpath"
        cfg_dir = self.tmp / "cfg"

        app_dir = self.tmp / "app"
        app_exe = self._create_fake_exe(app_dir / "DangoFBT")
        (app_dir / "drivers").mkdir(parents=True, exist_ok=True)

        other_dir = self.tmp / "other"
        other_exe = self._create_fake_exe(other_dir / "DangoFBT")
        other_sub = other_dir / "subdir"
        other_sub.mkdir(parents=True, exist_ok=True)
        other_drv = self._create_driver_dir(other_dir / "drivers" / "dangofbt", "dangofbt")
        other_drv_sub = other_dir / "drivers" / "subdir"
        other_drv_sub.mkdir(parents=True, exist_ok=True)
        self._create_vrmanifest(
            other_dir / "dashboard.vrmanifest",
            "dev.dangovr.dangofbt.dashboard",
            binary_linux="DangoFBT",
        )

        # /app/link -> /other/subdir so /app/link/../DangoFBT resolves to /other/DangoFBT (NOT /app/DangoFBT).
        os.symlink(other_sub, app_dir / "link")
        os.symlink(other_drv_sub, app_dir / "drivers" / "link")

        tricky_exe = f"{app_dir}/link/../DangoFBT"
        tricky_drv = f"{app_dir}/drivers/link/../dangofbt"
        tricky_dash = f"{app_dir}/link/../dashboard.vrmanifest"
        tricky_server = self._create_vrmanifest(
            self.tmp / "other-cfg" / "steamvr-app.vrmanifest",
            "dev.dangovr.dangofbt.server",
            binary_linux=tricky_exe,
        )

        self._write_json(
            vrpath_file,
            {
                "config": [str(steamvr_cfg)],
                "runtime": [],
                "external_drivers": [tricky_drv],
            },
        )
        settings_file = self._write_json(
            steamvr_cfg / "steamvr.vrsettings",
            {"driver_dangofbt": {"enable": True}, "driver_slimevr": {"enable": False}},
        )
        appconfig_file = self._write_json(
            steamvr_cfg / "appconfig.json",
            {"manifest_paths": [tricky_dash, str(tricky_server)]},
        )
        vrapp_dir = steamvr_cfg / "vrappconfig"
        vrcfg_dash = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.dashboard.vrappconfig", {"autolaunch": True})
        vrcfg_server = self._write_json(vrapp_dir / "dev.dangovr.dangofbt.server.vrappconfig", {"autolaunch": True})
        desktop_file = xdg_cfg / "autostart" / "dev.dangovr.dangofbt.desktop"
        desktop_file.parent.mkdir(parents=True, exist_ok=True)
        desktop_file.write_text(
            f"[Desktop Entry]\nType=Application\nName=DangoFBT\nExec=\"{tricky_exe}\" --minimized\n",
            encoding="utf-8",
        )

        res = self._run_uninstall(
            STEAMVR_DRIVER_SH,
            ["--target-exe", str(app_exe), "--config-dir", str(cfg_dir), "--restore-official"],
            openvrpaths=vrpath_file,
            xdg_config_home=xdg_cfg,
            home_dir=home,
        )
        self.assertEqual(res.returncode, 0, res.stderr + res.stdout)
        self.assertEqual(json.loads(vrpath_file.read_text(encoding="utf-8"))["external_drivers"], [tricky_drv])
        settings_after = json.loads(settings_file.read_text(encoding="utf-8"))
        self.assertTrue(settings_after["driver_dangofbt"]["enable"])
        self.assertFalse(settings_after["driver_slimevr"]["enable"])
        self.assertEqual(
            json.loads(appconfig_file.read_text(encoding="utf-8"))["manifest_paths"],
            [tricky_dash, str(tricky_server)],
        )
        self.assertTrue(vrcfg_dash.is_file())
        self.assertTrue(vrcfg_server.is_file())
        self.assertTrue(desktop_file.is_file())
        self.assertTrue(other_exe.is_file())
        self.assertTrue(other_drv.is_dir())


if __name__ == "__main__":
    unittest.main()
