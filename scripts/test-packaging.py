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
INSTALLER_ISS = REPO_ROOT / "packaging" / "windows" / "installer.iss"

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
        and k not in {"APPLE_ID", "APPLE_TEAM_ID", "APPLE_APP_SPECIFIC_PASSWORD"}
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
            self.assertEqual(upd["extensions"]["api"], "1.2")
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

    def test_plugin_sdk_declaration_matches_template_copy(self) -> None:
        sdk = (REPO_ROOT / "sdk" / "dango-plugin-api.d.ts").read_bytes()
        template = (REPO_ROOT / "examples" / "plugin-template" / "host.d.ts").read_bytes()
        self.assertEqual(sdk, template)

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
            "[switch]$SkipHelperBuild",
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
        ):
            self.assertIn(token, text)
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
        for script in (PACKAGE_SH, PACKAGE_IPADOS_SH, PACKAGE_SERVER_SH):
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


if __name__ == "__main__":
    unittest.main()
