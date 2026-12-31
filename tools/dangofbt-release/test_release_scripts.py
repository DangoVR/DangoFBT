"""Unit tests for release_page CLI helpers, release.yml invariants, and iPadOS packaging compliance."""

from __future__ import annotations

import ast
import hashlib
import json
import re
import subprocess
import sys
import tempfile
import textwrap
import unittest
from pathlib import Path

import yaml

REPO_ROOT = Path(__file__).resolve().parent.parent.parent
RELEASE_TOOLS = Path(__file__).resolve().parent
RELEASE_PAGE_PY = RELEASE_TOOLS / "release_page.py"
RELEASE_YML = REPO_ROOT / ".github" / "workflows" / "release.yml"
NIGHTLY_YML = REPO_ROOT / ".github" / "workflows" / "nightly.yml"
PACKAGE_IPADOS_SH = REPO_ROOT / "scripts" / "package-ipados.sh"

from delta_baselines import plan_delta_baselines  # noqa: E402
from release_page import bundle_files  # noqa: E402


class ReleasePageCliTests(unittest.TestCase):
    def _run_cli(self, *args: str) -> subprocess.CompletedProcess[str]:
        return subprocess.run(
            [sys.executable, str(RELEASE_PAGE_PY), *args],
            capture_output=True,
            text=True,
        )

    def test_list_checksum_files_and_finalize_bundle_for_full_shell_with_package_and_deltas(self) -> None:
        version = "27.1.0-beta.2"
        base = f"https://updates.example.org/dangofbt/releases/v{version}"
        notes_zh = b"- notes\n"
        win_zip = b"win-zip"
        win_delta = b"win-delta"
        pkg_bytes = b"pkg-bytes"
        pkg_delta = b"pkg-delta"
        abi_sha = "9" * 64
        manifest = {
            "id": "dev.dangovr.dangofbt",
            "version": version,
            "build": 11,
            "commitSha": "a" * 40,
            "nativeAbiSha256": abi_sha,
            "releasePage": f"https://github.com/DangoVR/DangoFBT/releases/tag/v{version}",
            "localizedNotes": {
                "zh-Hans": {
                    "url": f"{base}/notes.zh-Hans.md",
                    "sha256": hashlib.sha256(notes_zh).hexdigest(),
                }
            },
            "platforms": {
                "windows-x86_64": {
                    "url": f"{base}/DangoFBT-{version}-windows-x86_64.zip",
                    "sha256": hashlib.sha256(win_zip).hexdigest(),
                    "size": len(win_zip),
                    "deltas": [
                        {
                            "from": "27.1.0-beta.1",
                            "base": "2" * 64,
                            "url": f"{base}/DangoFBT-{version}-windows-x86_64-from-27.1.0-beta.1.delta",
                            "sha256": hashlib.sha256(win_delta).hexdigest(),
                            "size": len(win_delta),
                            "result": "4" * 64,
                        }
                    ],
                },
                "android": {
                    "url": f"{base}/DangoFBT-{version}-android.apk",
                },
            },
            "package": {
                "version": version,
                "build": 11,
                "url": f"{base}/DangoFBT-{version}.nshpkg",
                "sha256": hashlib.sha256(pkg_bytes).hexdigest(),
                "size": len(pkg_bytes),
                "minRuntime": "0.11.1",
                "deltas": [
                    {
                        "from": "27.1.0-beta.1",
                        "base": "6" * 64,
                        "url": f"{base}/DangoFBT-{version}-from-27.1.0-beta.1.delta",
                        "sha256": hashlib.sha256(pkg_delta).hexdigest(),
                        "size": len(pkg_delta),
                        "result": "8" * 64,
                    }
                ],
            },
        }
        abi = json.dumps({"nativeAbiSha256": abi_sha, "fileCount": 123}) + "\n"

        with tempfile.TemporaryDirectory() as tmp:
            bundle = Path(tmp)
            payloads = {
                "latest.json": (json.dumps(manifest, indent=2) + "\n").encode("utf-8"),
                "latest.json.sig": b"sig-bytes\n",
                "notes.zh-Hans.md": notes_zh,
                f"DangoFBT-{version}-windows-x86_64.zip": win_zip,
                f"DangoFBT-{version}-windows-x86_64-from-27.1.0-beta.1.delta": win_delta,
                f"DangoFBT-{version}-android.apk": b"apk-bytes",
                f"DangoFBT-{version}-linux-x86_64.flatpak": b"flatpak-bytes",
                f"dangofbt-server-{version}-linux-x86_64.tar.gz": b"server-bytes",
                f"DangoFBT-{version}.nshpkg": pkg_bytes,
                f"DangoFBT-{version}-from-27.1.0-beta.1.delta": pkg_delta,
                "abi-fingerprint.json": abi.encode("utf-8"),
            }
            for name, data in payloads.items():
                (bundle / name).write_bytes(data)

            listed = self._run_cli(str(bundle), "--list-checksum-files")
            self.assertEqual(listed.returncode, 0, listed.stderr)
            self.assertEqual(listed.stdout.splitlines(), sorted(payloads.keys()))

            fin = self._run_cli(str(bundle), "--finalize-bundle")
            self.assertEqual(fin.returncode, 0, fin.stderr)

            meta = json.loads((bundle / "metadata.json").read_text(encoding="utf-8"))
            self.assertEqual(
                meta,
                {
                    "id": "dev.dangovr.dangofbt",
                    "version": version,
                    "build": 11,
                    "commitSha": "a" * 40,
                },
            )
            verified = bundle_files(bundle, manifest)
            self.assertEqual(set(verified.keys()), set(payloads.keys()) | {"metadata.json", "SHA256SUMS.txt"})
            self.assertEqual(
                verified["abi-fingerprint.json"][1],
                hashlib.sha256(abi.encode("utf-8")).hexdigest(),
            )

    def test_fast_ota_cli_excludes_carried_shell_assets_and_rejects_stray_files(self) -> None:
        shell_ver = "27.1.0-main.21"
        ota_ver = "27.1.0-main.25"
        cur_base = f"https://updates.example.org/dangofbt/releases/v{ota_ver}"
        old_base = f"https://updates.example.org/dangofbt/releases/v{shell_ver}"
        notes_zh = b"- ota notes\n"
        ota_pkg = b"ota-pkg"
        ota_delta = b"ota-delta"
        abi_sha = "f" * 64
        manifest = {
            "id": "dev.dangovr.dangofbt",
            "version": shell_ver,
            "build": 21,
            "commitSha": "a" * 40,
            "packageCommitSha": "b" * 40,
            "nativeAbiSha256": abi_sha,
            "releasePage": f"{cur_base}/index.html",
            "localizedNotes": {
                "zh-Hans": {
                    "url": f"{cur_base}/notes.zh-Hans.md",
                    "sha256": hashlib.sha256(notes_zh).hexdigest(),
                }
            },
            "platforms": {
                "windows-x86_64": {
                    "url": f"{old_base}/DangoFBT-{shell_ver}-windows-x86_64.zip",
                    "sha256": "1" * 64,
                    "size": 100,
                },
                "android": {
                    "url": f"{old_base}/DangoFBT-{shell_ver}-android.apk",
                },
            },
            "package": {
                "version": ota_ver,
                "build": 25,
                "url": f"{cur_base}/DangoFBT-{ota_ver}.nshpkg",
                "sha256": hashlib.sha256(ota_pkg).hexdigest(),
                "size": len(ota_pkg),
                "minRuntime": "0.11.1",
                "deltas": [
                    {
                        "from": shell_ver,
                        "base": "6" * 64,
                        "url": f"{cur_base}/DangoFBT-{ota_ver}-from-{shell_ver}.delta",
                        "sha256": hashlib.sha256(ota_delta).hexdigest(),
                        "size": len(ota_delta),
                        "result": "8" * 64,
                    }
                ],
            },
        }
        abi = json.dumps({"nativeAbiSha256": abi_sha, "fileCount": 42}) + "\n"

        with tempfile.TemporaryDirectory() as tmp:
            bundle = Path(tmp)
            expected = {
                "latest.json": (json.dumps(manifest, indent=2) + "\n").encode("utf-8"),
                "latest.json.sig": b"sig-bytes\n",
                "notes.zh-Hans.md": notes_zh,
                f"DangoFBT-{ota_ver}.nshpkg": ota_pkg,
                f"DangoFBT-{ota_ver}-from-{shell_ver}.delta": ota_delta,
                "abi-fingerprint.json": abi.encode("utf-8"),
            }
            for name, data in expected.items():
                (bundle / name).write_bytes(data)

            listed = self._run_cli(str(bundle), "--list-checksum-files")
            self.assertEqual(listed.returncode, 0, listed.stderr)
            self.assertEqual(listed.stdout.splitlines(), sorted(expected.keys()))

            fin = self._run_cli(str(bundle), "--finalize-bundle")
            self.assertEqual(fin.returncode, 0, fin.stderr)
            meta = json.loads((bundle / "metadata.json").read_text(encoding="utf-8"))
            self.assertEqual(
                meta,
                {
                    "id": "dev.dangovr.dangofbt",
                    "version": ota_ver,
                    "build": 25,
                    "commitSha": "b" * 40,
                },
            )

            # Stray file in bundle must fail --finalize-bundle.
            (bundle / "stray.tmp").write_bytes(b"stray")
            bad = self._run_cli(str(bundle), "--finalize-bundle")
            self.assertNotEqual(bad.returncode, 0)

    def test_finalize_bundle_rejects_tampered_package_delta_asset_or_abi_sidecar(self) -> None:
        version = "27.1.0-beta.4"
        base = f"https://updates.example.org/dangofbt/releases/v{version}"
        win_zip = b"valid-win-zip-bytes"
        pkg_bytes = b"valid-nshpkg-bytes"
        delta_bytes = b"valid-delta-bytes"
        abi_sha = "d" * 64
        manifest = {
            "id": "dev.dangovr.dangofbt",
            "version": version,
            "build": 14,
            "commitSha": "a" * 40,
            "nativeAbiSha256": abi_sha,
            "releasePage": f"https://github.com/DangoVR/DangoFBT/releases/tag/v{version}",
            "platforms": {
                "windows-x86_64": {
                    "url": f"{base}/DangoFBT-{version}-windows-x86_64.zip",
                    "sha256": hashlib.sha256(win_zip).hexdigest(),
                    "size": len(win_zip),
                },
            },
            "package": {
                "version": version,
                "build": 14,
                "url": f"{base}/DangoFBT-{version}.nshpkg",
                "sha256": hashlib.sha256(pkg_bytes).hexdigest(),
                "size": len(pkg_bytes),
                "minRuntime": "0.11.1",
                "deltas": [
                    {
                        "from": "27.1.0-beta.3",
                        "base": "1" * 64,
                        "url": f"{base}/DangoFBT-{version}-from-27.1.0-beta.3.delta",
                        "sha256": hashlib.sha256(delta_bytes).hexdigest(),
                        "size": len(delta_bytes),
                        "result": "2" * 64,
                    }
                ],
            },
        }
        base_payloads = {
            "latest.json": (json.dumps(manifest, indent=2) + "\n").encode("utf-8"),
            "latest.json.sig": b"sig-bytes\n",
            f"DangoFBT-{version}-windows-x86_64.zip": win_zip,
            f"DangoFBT-{version}.nshpkg": pkg_bytes,
            f"DangoFBT-{version}-from-27.1.0-beta.3.delta": delta_bytes,
            "abi-fingerprint.json": (json.dumps({"nativeAbiSha256": abi_sha, "fileCount": 50}) + "\n").encode("utf-8"),
        }

        tamper_cases = [
            ("nshpkg_sha_mismatch", f"DangoFBT-{version}.nshpkg", b"TAMPR-nshpkg-bytes", "SHA-256 mismatch"),
            ("nshpkg_size_mismatch", f"DangoFBT-{version}.nshpkg", pkg_bytes + b"!", "Size mismatch"),
            (
                "delta_sha_mismatch",
                f"DangoFBT-{version}-from-27.1.0-beta.3.delta",
                b"TAMPR-delta-bytes",
                "SHA-256 mismatch",
            ),
            (
                "delta_size_mismatch",
                f"DangoFBT-{version}-from-27.1.0-beta.3.delta",
                delta_bytes + b"x",
                "Size mismatch",
            ),
            (
                "asset_sha_mismatch",
                f"DangoFBT-{version}-windows-x86_64.zip",
                b"TAMPR-win-zip-bytes",
                "SHA-256 mismatch",
            ),
            (
                "abi_sidecar_mismatch",
                "abi-fingerprint.json",
                (json.dumps({"nativeAbiSha256": "e" * 64, "fileCount": 50}) + "\n").encode("utf-8"),
                "does not match signed latest.json",
            ),
        ]
        for label, target_name, bad_bytes, expected_err in tamper_cases:
            with self.subTest(case=label), tempfile.TemporaryDirectory() as tmp:
                bundle = Path(tmp)
                for name, data in base_payloads.items():
                    (bundle / name).write_bytes(bad_bytes if name == target_name else data)
                res = self._run_cli(str(bundle), "--finalize-bundle")
                self.assertNotEqual(res.returncode, 0, f"{label} unexpectedly succeeded")
                self.assertIn(expected_err, res.stderr)
                self.assertFalse((bundle / "SHA256SUMS.txt").exists())


class ReleaseWorkflowInvariantTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        cls.workflow = yaml.safe_load(RELEASE_YML.read_text(encoding="utf-8"))
        cls.jobs = cls.workflow["jobs"]
        cls.nightly_workflow = yaml.safe_load(NIGHTLY_YML.read_text(encoding="utf-8"))

    def _on_block(self) -> dict:
        # PyYAML parses unquoted `on:` as boolean True.
        return self.workflow.get("on") or self.workflow[True]

    def test_fast_ota_workflow_dispatch_input_and_validate_outputs(self) -> None:
        inputs = self._on_block()["workflow_dispatch"]["inputs"]
        self.assertIn("fast_ota", inputs)
        self.assertEqual(inputs["fast_ota"]["type"], "boolean")
        self.assertIs(inputs["fast_ota"]["default"], False)
        self.assertIn("auto_fast_ota", inputs)
        self.assertEqual(inputs["auto_fast_ota"]["type"], "boolean")
        self.assertIs(inputs["auto_fast_ota"]["default"], False)

        validate = self.jobs["validate"]
        self.assertNotIn("environment", validate)
        outputs = validate["outputs"]
        self.assertIn("native_abi_sha256", outputs)
        self.assertIn("fast_ota", outputs)
        self.assertIn("main-sign", outputs["sign_environment"])
        self.assertIn("release-sign", outputs["sign_environment"])

        validate_runs = "\n".join(step.get("run", "") for step in validate["steps"])
        self.assertIn("compute-abi-fingerprint --repo-root release-source --json", validate_runs)
        self.assertIn("verify-feed", validate_runs)
        self.assertIn(".nativeAbiSha256", validate_runs)
        self.assertIn("INPUT_AUTO_FAST_OTA", validate_runs)
        self.assertNotIn("releases/v${live_shell_version}/abi-fingerprint.json", validate_runs)
        self.assertNotIn("dist/live-shell/abi-fingerprint.json", validate_runs)

        uploaded = {
            step["with"]["name"]
            for step in validate["steps"]
            if str(step.get("uses", "")).startswith("actions/upload-artifact@")
        }
        self.assertTrue({"release-inputs", "release-notes", "abi-fingerprint", "live-shell-manifest"} <= uploaded)

    def test_nightly_workflow_passes_auto_fast_ota_from_variable(self) -> None:
        dispatch_job = self.nightly_workflow["jobs"]["dispatch"]
        steps = dispatch_job["steps"]
        runs = "\n".join(step.get("run", "") for step in steps)
        envs = {k: v for step in steps for k, v in (step.get("env") or {}).items()}
        self.assertIn("MAIN_FAST_OTA", envs)
        self.assertIn("vars.DANGOFBT_MAIN_FAST_OTA == 'true'", str(envs["MAIN_FAST_OTA"]))
        self.assertIn("-f auto_fast_ota=", runs)
        for idx, step in enumerate(steps):
            script = step.get("run")
            if not script:
                continue
            with self.subTest(step=step.get("name", idx)):
                res = subprocess.run(["bash", "-n"], input=script, text=True, capture_output=True)
                self.assertEqual(res.returncode, 0, res.stderr)

    def test_native_jobs_gated_on_fast_ota(self) -> None:
        native_jobs = [
            "build-windows",
            "sign-windows",
            "build-linux",
            "build-macos",
            "sign-macos",
            "build-android",
            "build-server",
        ]
        for job_name in native_jobs:
            with self.subTest(job=job_name):
                job = self.jobs[job_name]
                self.assertIn("needs.validate.outputs.fast_ota != 'true'", str(job.get("if", "")))

    def test_build_package_is_unprivileged_and_gated(self) -> None:
        job = self.jobs["build-package"]
        self.assertEqual(job["needs"], ["validate"])
        self.assertNotIn(
            "environment",
            job,
            "build-package runs nsh publish (cargo build.rs) on release-source and must never receive signing secrets",
        )
        cond = str(job["if"])
        self.assertIn("vars.DANGOFBT_PKG_SIGN_ENABLED == 'true'", cond)
        self.assertIn("needs.validate.outputs.version != ''", cond)
        self.assertIn("inputs.promote_run_id == ''", cond)

        runs = "\n".join(step.get("run", "") for step in job["steps"])
        self.assertIn("NSH_LINUX_X64_SHA256", runs)
        self.assertIn("nsh publish", runs)
        self.assertIn("nsh verify", runs)
        self.assertIn("scripts/build-extensions.sh", runs)
        self.assertNotIn("secrets.", yaml.safe_dump(job))

    def test_privileged_jobs_preserve_four_environments_and_trusted_checkout_only(self) -> None:
        expected_env_jobs = {
            "sign-windows": "${{ needs.validate.outputs.sign_environment }}",
            "sign-macos": "${{ needs.validate.outputs.sign_environment }}",
            "stage-release": "${{ needs.validate.outputs.sign_environment }}",
            "promote-channel": "${{ (needs.validate.outputs.channel || inputs.channel) == 'nightly' && 'main-promote' || 'release-promote' }}",
        }
        actual_env_jobs = {
            name: job["environment"] for name, job in self.jobs.items() if "environment" in job
        }
        self.assertEqual(actual_env_jobs, expected_env_jobs)

        for name in expected_env_jobs:
            with self.subTest(job=name):
                checkouts = [
                    step for step in self.jobs[name]["steps"]
                    if str(step.get("uses", "")).startswith("actions/checkout@")
                ]
                self.assertEqual(len(checkouts), 1, f"{name} must perform exactly one trusted checkout")
                self.assertEqual(checkouts[0]["with"]["ref"], "${{ github.sha }}")
                self.assertNotIn("path", checkouts[0]["with"])

    def test_stage_release_wires_package_resign_fast_ota_deltas_and_shared_allowlist(self) -> None:
        stage = self.jobs["stage-release"]
        self.assertIn("build-package", stage["needs"])
        cond = str(stage["if"])
        self.assertIn("needs.validate.outputs.version != ''", cond)
        self.assertIn("needs.build-package.result == 'success'", cond)
        self.assertIn("needs.build-package.result == 'skipped'", cond)
        self.assertIn("needs.validate.outputs.fast_ota == 'true'", cond)

        runs = "\n".join(step.get("run", "") for step in stage["steps"])
        self.assertIn("nsh publish --key", runs)
        self.assertIn("nsh verify", runs)
        self.assertIn("--shell-manifest artifacts/live-shell/latest.json", runs)
        self.assertIn('--native-abi-sha256 "$NATIVE_ABI_SHA256"', runs)
        self.assertIn("--package-root", runs)
        self.assertIn("--previous", runs)
        self.assertIn("--previous-package", runs)
        self.assertIn("plan_delta_baselines", runs)
        self.assertIn("build-extension-manifest", runs)
        self.assertIn("verify-extension-feed", runs)
        self.assertIn("release_page.py staging/bundle --finalize-bundle", runs)
        self.assertIn("validate_abi_fingerprint", runs)
        self.assertIn('host_nsh_json="artifacts/release-inputs/nsh.json"', runs)
        self.assertIn("index($root)", runs)

        # stage-release must download release-inputs into an isolated dir and not read extensions.* from checkout nsh.json.
        downloaded = {
            step["with"]["name"]: step["with"].get("path")
            for step in stage["steps"]
            if str(step.get("uses", "")).startswith("actions/download-artifact@")
        }
        self.assertEqual(downloaded.get("release-inputs"), "artifacts/release-inputs")
        self.assertNotIn("'.extensions.roots[0]' nsh.json", runs)
        self.assertNotIn("'.extensions.api' nsh.json", runs)

        # stage-release must never attach app release notes to extension feeds.
        ext_feed_steps = [
            step.get("run", "")
            for step in stage["steps"]
            if "build-extension-manifest" in (step.get("run") or "")
        ]
        self.assertEqual(len(ext_feed_steps), 1)
        self.assertNotIn("artifacts/notes/", ext_feed_steps[0])
        self.assertNotIn("--notes ", ext_feed_steps[0])
        self.assertNotIn("--localized-notes ", ext_feed_steps[0])

        uploaded = {
            step["with"]["name"]
            for step in stage["steps"]
            if str(step.get("uses", "")).startswith("actions/upload-artifact@")
        }
        self.assertTrue(
            {"dist-package", "dist-extensions", "staged-extensions-candidate", "staged-release-candidate"} <= uploaded
        )

    def test_promote_channel_handles_fast_ota_and_preserves_replay(self) -> None:
        promote = self.jobs["promote-channel"]
        self.assertIn("inputs.promote_run_id != ''", str(promote["if"]))
        runs = "\n".join(step.get("run", "") for step in promote["steps"])
        self.assertIn("packageCommitSha", runs)
        self.assertIn("IS_FAST_OTA", runs)
        self.assertIn("--package-root", runs)

    def test_ubuntu_workflow_bash_steps_pass_syntax_check(self) -> None:
        for job_name in ("validate", "build-package", "stage-release", "promote-channel"):
            for idx, step in enumerate(self.jobs[job_name]["steps"]):
                script = step.get("run")
                if not script:
                    continue
                with self.subTest(job=job_name, step=step.get("name", idx)):
                    res = subprocess.run(["bash", "-n"], input=script, text=True, capture_output=True)
                    self.assertEqual(res.returncode, 0, f"{job_name}/{step.get('name')}:\n{res.stderr}")

    def test_embedded_python_heredocs_parse_cleanly(self) -> None:
        pattern = re.compile(r"<<'PY'\n(.*?)\n[ \t]*PY(?:\n|$)", re.DOTALL)
        found = 0
        for job_name, job in self.jobs.items():
            for idx, step in enumerate(job.get("steps", [])):
                script = step.get("run") or ""
                for match_idx, match in enumerate(pattern.finditer(script)):
                    found += 1
                    body = textwrap.dedent(match.group(1))
                    with self.subTest(job=job_name, step=step.get("name", idx), block=match_idx):
                        ast.parse(body)
        self.assertGreaterEqual(found, 3, "expected embedded Python heredocs in release.yml")


class DeltaBaselinePlanningTests(unittest.TestCase):
    @staticmethod
    def _make_manifest(
        *,
        shell_ver: str,
        shell_build: int,
        pkg_ver: str,
        pkg_build: int,
        shell_delta_froms: list[str] | None = None,
        pkg_delta_froms: list[str] | None = None,
    ) -> dict:
        origin = "https://updates.example.org/dangofbt"
        shell_base = f"{origin}/releases/v{shell_ver}"
        pkg_base = f"{origin}/releases/v{pkg_ver}"
        shell_deltas = [
            {
                "from": frm,
                "base": "1" * 64,
                "url": f"{shell_base}/DangoFBT-{shell_ver}-windows-x86_64-from-{frm}.delta",
                "sha256": "2" * 64,
                "size": 100,
                "result": "3" * 64,
            }
            for frm in (shell_delta_froms or [])
        ]
        pkg_deltas = [
            {
                "from": frm,
                "base": "4" * 64,
                "url": f"{pkg_base}/DangoFBT-{pkg_ver}-from-{frm}.delta",
                "sha256": "5" * 64,
                "size": 50,
                "result": "6" * 64,
            }
            for frm in (pkg_delta_froms or [])
        ]
        return {
            "id": "dev.dangovr.dangofbt",
            "version": shell_ver,
            "build": shell_build,
            "commitSha": "a" * 40,
            "platforms": {
                "windows-x86_64": {
                    "url": f"{shell_base}/DangoFBT-{shell_ver}-windows-x86_64.zip",
                    "sha256": "a" * 64,
                    "size": 1000,
                    "deltas": shell_deltas,
                },
                "linux-x86_64": {
                    "url": f"{shell_base}/DangoFBT-{shell_ver}-linux-x86_64.tar.gz",
                    "sha256": "b" * 64,
                    "size": 900,
                    "deltas": shell_deltas,
                },
            },
            "package": {
                "version": pkg_ver,
                "build": pkg_build,
                "url": f"{pkg_base}/DangoFBT-{pkg_ver}.nshpkg",
                "sha256": "c" * 64,
                "size": 300,
                "minRuntime": "0.11.1",
                "deltas": pkg_deltas,
            },
        }

    def test_successive_fast_ota_releases_do_not_evict_native_shell_baselines(self) -> None:
        # History: Shell B -> Shell A -> Fast OTA A.1 -> Fast OTA A.2
        shell_b = self._make_manifest(
            shell_ver="27.1.0-beta.1",
            shell_build=10,
            pkg_ver="27.1.0-beta.1",
            pkg_build=10,
        )
        shell_a = self._make_manifest(
            shell_ver="27.1.0-beta.2",
            shell_build=11,
            pkg_ver="27.1.0-beta.2",
            pkg_build=11,
            shell_delta_froms=["27.1.0-beta.1"],
            pkg_delta_froms=["27.1.0-beta.1"],
        )
        ota_a1 = self._make_manifest(
            shell_ver="27.1.0-beta.2",
            shell_build=11,
            pkg_ver="27.1.0-beta.3",
            pkg_build=12,
            shell_delta_froms=["27.1.0-beta.1"],
            pkg_delta_froms=["27.1.0-beta.2", "27.1.0-beta.1"],
        )
        ota_a2 = self._make_manifest(
            shell_ver="27.1.0-beta.2",
            shell_build=11,
            pkg_ver="27.1.0-beta.4",
            pkg_build=13,
            shell_delta_froms=["27.1.0-beta.1"],
            pkg_delta_froms=["27.1.0-beta.3", "27.1.0-beta.2"],
        )
        releases = {
            "27.1.0-beta.1": shell_b,
            "27.1.0-beta.2": shell_a,
            "27.1.0-beta.3": ota_a1,
            "27.1.0-beta.4": ota_a2,
        }
        fetched: list[str] = []

        def fetch_release(ver: str) -> dict | None:
            fetched.append(ver)
            return releases.get(ver)

        # Building a new full native Shell C (27.1.0-beta.5, build 14) on beta:
        plan = plan_delta_baselines(
            seed_manifests=[ota_a2],
            fetch_release_manifest=fetch_release,
            fetch_stable_manifest=lambda: None,
            cur_ver="27.1.0-beta.5",
            cur_build=14,
            wanted_platforms=["windows-x86_64", "linux-x86_64"],
            have_pkg=True,
            channel="beta",
            fast_ota=False,
            max_baselines=2,
        )

        # Must retain BOTH Shell A and Shell B for native deltas AND A.2 + A.1 for package deltas.
        self.assertEqual(
            [m["version"] for m in plan.shell_baselines],
            ["27.1.0-beta.2", "27.1.0-beta.1"],
        )
        self.assertEqual(
            [(m["package"]["version"], m["package"]["build"]) for m in plan.package_baselines],
            [("27.1.0-beta.4", 13), ("27.1.0-beta.3", 12)],
        )
        # Each missing version fetched at most once.
        self.assertEqual(len(fetched), len(set(fetched)))

    def test_fast_ota_skips_shell_baselines_and_beta_falls_back_to_stable_for_shell(self) -> None:
        stable_shell = self._make_manifest(
            shell_ver="27.1.0",
            shell_build=9,
            pkg_ver="27.1.0",
            pkg_build=9,
        )
        ota_a2 = self._make_manifest(
            shell_ver="27.2.0-beta.1",
            shell_build=11,
            pkg_ver="27.2.0-beta.3",
            pkg_build=13,
            shell_delta_froms=[],
            pkg_delta_froms=["27.2.0-beta.2"],
        )
        ota_a1 = self._make_manifest(
            shell_ver="27.2.0-beta.1",
            shell_build=11,
            pkg_ver="27.2.0-beta.2",
            pkg_build=12,
            shell_delta_froms=[],
            pkg_delta_froms=["27.2.0-beta.1"],
        )

        # Fast OTA skips native shell baselines completely while preserving N=2 package baselines.
        fast_plan = plan_delta_baselines(
            seed_manifests=[ota_a2],
            fetch_release_manifest=lambda ver: {"27.2.0-beta.2": ota_a1}.get(ver),
            fetch_stable_manifest=lambda: stable_shell,
            cur_ver="27.2.0-beta.4",
            cur_build=14,
            wanted_platforms=[],
            have_pkg=True,
            channel="beta",
            fast_ota=True,
            max_baselines=2,
        )
        self.assertEqual(fast_plan.shell_baselines, [])
        self.assertEqual(
            [m["package"]["version"] for m in fast_plan.package_baselines],
            ["27.2.0-beta.3", "27.2.0-beta.2"],
        )

        # Full beta Shell with only 1 beta Shell in delta history falls back to stable for 2nd Shell.
        full_plan = plan_delta_baselines(
            seed_manifests=[ota_a2],
            fetch_release_manifest=lambda ver: {"27.2.0-beta.2": ota_a1}.get(ver),
            fetch_stable_manifest=lambda: stable_shell,
            cur_ver="27.2.0-beta.4",
            cur_build=14,
            wanted_platforms=["windows-x86_64"],
            have_pkg=True,
            channel="beta",
            fast_ota=False,
            max_baselines=2,
        )
        self.assertEqual(
            [m["version"] for m in full_plan.shell_baselines],
            ["27.2.0-beta.1", "27.1.0"],
        )
        self.assertEqual(
            [m["package"]["version"] for m in full_plan.package_baselines],
            ["27.2.0-beta.3", "27.2.0-beta.2"],
        )


class IpadosPackageComplianceTests(unittest.TestCase):
    def test_package_ipados_bash_syntax(self) -> None:
        res = subprocess.run(["bash", "-n", str(PACKAGE_IPADOS_SH)], capture_output=True, text=True)
        self.assertEqual(res.returncode, 0, res.stderr)

    def test_strip_ipados_updater_packages_removes_nested_and_top_level_packages(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            app_dir = Path(tmp) / "DangoFBT.app"
            assets_dir = app_dir / "nsh" / "assets"
            assets_dir.mkdir(parents=True)

            updater_json = assets_dir / "nsh-updater.json"
            updater_json.write_text(
                json.dumps(
                    {
                        "id": "dev.dangovr.dangofbt",
                        "version": "27.1.0-beta.1",
                        "build": 10,
                        "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
                        "publicKey": "t+aWwfi6JU1wT4sRdQTRZwT4Mw4dA+CpKuc0gUAEJk0=",
                        "packages": {
                            "roots": ["Ywmm8ejPay1Z2RWUalddeI2eU1Dd1HjmQHb16OOTh1A="],
                        },
                    }
                ),
                encoding="utf-8",
            )
            nsh_json = app_dir / "nsh" / "nsh.json"
            nsh_json.write_text(
                json.dumps(
                    {
                        "id": "dev.dangovr.dangofbt",
                        "version": "27.1.0-beta.1",
                        "build": 10,
                        "updater": {
                            "url": "https://updates.dangovr.dev/dangofbt/stable/latest.json",
                            "publicKey": "t+aWwfi6JU1wT4sRdQTRZwT4Mw4dA+CpKuc0gUAEJk0=",
                            "packages": {
                                "roots": ["Ywmm8ejPay1Z2RWUalddeI2eU1Dd1HjmQHb16OOTh1A="],
                            },
                        },
                    }
                ),
                encoding="utf-8",
            )
            app_json = app_dir / "nsh" / "app.json"
            app_json.write_text(
                json.dumps({"id": "dev.dangovr.dangofbt", "version": "27.1.0-beta.1", "build": 10}),
                encoding="utf-8",
            )

            res = subprocess.run(
                [
                    "bash",
                    "-euo",
                    "pipefail",
                    "-c",
                    f'source "{PACKAGE_IPADOS_SH}" && strip_ipados_updater_packages "{app_dir}"',
                ],
                cwd=REPO_ROOT,
                capture_output=True,
                text=True,
            )
            self.assertEqual(res.returncode, 0, res.stderr)

            stripped_updater = json.loads(updater_json.read_text(encoding="utf-8"))
            self.assertNotIn("packages", stripped_updater)
            self.assertEqual(stripped_updater["publicKey"], "t+aWwfi6JU1wT4sRdQTRZwT4Mw4dA+CpKuc0gUAEJk0=")
            self.assertEqual(stripped_updater["url"], "https://updates.dangovr.dev/dangofbt/stable/latest.json")

            stripped_nsh = json.loads(nsh_json.read_text(encoding="utf-8"))
            self.assertNotIn("packages", stripped_nsh["updater"])
            self.assertEqual(stripped_nsh["updater"]["publicKey"], "t+aWwfi6JU1wT4sRdQTRZwT4Mw4dA+CpKuc0gUAEJk0=")

            # Existing app.json without packages remains valid and untouched.
            self.assertEqual(json.loads(app_json.read_text(encoding="utf-8"))["build"], 10)

            # Verify package-ipados.sh invokes strip_ipados_updater_packages before codesign.
            script_text = PACKAGE_IPADOS_SH.read_text(encoding="utf-8")
            strip_pos = script_text.index('strip_ipados_updater_packages "$bundle"')
            codesign_pos = script_text.index('codesign --force --sign - "$bundle"')
            self.assertLess(strip_pos, codesign_pos)


if __name__ == "__main__":
    unittest.main()
