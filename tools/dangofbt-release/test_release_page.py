import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from release_page import (
    bundle_files,
    check_release,
    effective_release_identity,
    stage_current_release_files,
    stage_or_publish,
    validate_abi_fingerprint,
    verify_page,
    write_sha256sums,
)


class ReleasePageTests(unittest.TestCase):
    def test_only_matching_public_release_is_promotable(self):
        manifest = {
            "version": "27.1.0-beta.1",
            "commitSha": "a" * 40,
            "releasePage": "https://github.com/DangoVR/DangoFBT/releases/tag/v27.1.0-beta.1",
        }
        files = {"app.zip": (32, "b" * 64)}
        asset = {"name": "app.zip", "state": "uploaded", "size": 32, "digest": "sha256:" + "b" * 64}
        release = {
            "draft": False,
            "prerelease": True,
            "published_at": "2027-01-01T00:00:00Z",
            "tag_name": "v27.1.0-beta.1",
            "html_url": manifest["releasePage"],
            "assets": [asset],
        }
        sha = manifest["commitSha"]
        check_release(manifest, release, sha, files)
        for change in [
            {"draft": True},
            {"published_at": None},
            {"tag_name": "v27.1.0"},
            {"html_url": "https://github.com/DangoVR/DangoFBT/releases/latest"},
            {"assets": []},
            {"assets": [asset, dict(asset, name="obsolete.apk")]},
            {"prerelease": False},
            {"assets": [dict(asset, state="starter")]},
            {"assets": [dict(asset, size=31)]},
            {"assets": [dict(asset, digest="sha256:" + "c" * 64)]},
        ]:
            with self.subTest(change=change), self.assertRaises(ValueError):
                check_release(manifest, release | change, sha, files)
        with self.assertRaises(ValueError):
            check_release(manifest, release, "d" * 40, files)

    def test_candidate_requires_exact_metadata_and_checksums(self):
        manifest = {
            "id": "dev.dangovr.dangofbt", "version": "27.1.0-main.23",
            "build": 23, "commitSha": "a" * 40,
        }
        with tempfile.TemporaryDirectory() as directory:
            bundle = Path(directory)
            meta = bundle / "metadata.json"
            meta.write_bytes((json.dumps(manifest, indent=2) + "\n").encode())
            manifest["platforms"] = {}
            manifest["releasePage"] = "https://updates.example.org/releases/v27.1.0-main.23/index.html"
            signed = {"latest.json": json.dumps(manifest).encode(), "latest.json.sig": b"sig"}
            for name, content in signed.items():
                (bundle / name).write_bytes(content)
            (bundle / "SHA256SUMS.txt").write_text("".join(
                f"{hashlib.sha256(data).hexdigest()}  {name}\n" for name, data in signed.items()
            ))
            files = bundle_files(bundle, manifest)
            self.assertEqual(files["metadata.json"][1], hashlib.sha256(meta.read_bytes()).hexdigest())
            (bundle / "latest.json.sig").write_bytes(b"bad")
            with self.assertRaises(ValueError):
                bundle_files(bundle, manifest)
            (bundle / "latest.json.sig").write_bytes(b"sig")
            meta.write_bytes(meta.read_bytes().rstrip())
            with self.assertRaises(ValueError):
                bundle_files(bundle, manifest)

    @patch("release_page.subprocess.run")
    def test_main_never_creates_or_publishes_a_github_release(self, run):
        for notes in ("notes.md", None):
            with self.assertRaisesRegex(ValueError, "only to the update server"):
                stage_or_publish(Path(), {"version": "27.1.0-main.23"}, {}, notes)
        run.assert_not_called()

    @patch("release_page.tag_commit")
    @patch("release_page.subprocess.check_output")
    @patch("release_page.subprocess.run")
    def test_only_complete_matching_draft_is_published_and_replay_does_not_edit(self, run, api, commit):
        manifest = {"version": "27.1.0-beta.3", "commitSha": "abc12345" + "a" * 32}
        files = {"latest.json.sig": (32, "b" * 64)}
        asset = {"name": "latest.json.sig", "size": 32, "state": "uploaded", "digest": "sha256:" + "b" * 64}
        draft = {"draft": True, "tag_name": "v27.1.0-beta.3", "target_commitish": manifest["commitSha"], "assets": [asset]}
        run.return_value = subprocess.CompletedProcess([], 0, '{"databaseId":1,"isDraft":true}')
        commit.return_value = manifest["commitSha"]
        for change in ({"target_commitish": "c" * 40}, {"assets": []}, {"assets": [dict(asset, digest="sha256:" + "d" * 64)]}):
            api.return_value = json.dumps(draft | change)
            with self.assertRaises(ValueError):
                stage_or_publish(Path(), manifest, files, None)
        api.return_value = json.dumps(draft)
        commit.return_value = "c" * 40
        with self.assertRaises(ValueError):
            stage_or_publish(Path(), manifest, files, None)
        commit.return_value = manifest["commitSha"]
        stage_or_publish(Path(), manifest, files, None)
        run.return_value = subprocess.CompletedProcess([], 0, '{"databaseId":1,"isDraft":false}')
        stage_or_publish(Path(), manifest, files, None)
        edits = [call.args[0] for call in run.call_args_list if "edit" in call.args[0]]
        self.assertEqual(len(edits), 1)
        self.assertIn("DangoFBT 27.1.0-beta.3", edits[0])
        self.assertIn("--draft=false", edits[0])
        self.assertIn("--prerelease", edits[0])
        self.assertIn("--latest=false", edits[0])

    def _write_bundle(self, directory, manifest, extra_files):
        bundle = Path(directory)
        package = manifest.get("package")
        if package is not None and package.get("version") != manifest["version"]:
            meta = {
                "id": manifest["id"],
                "version": package["version"],
                "build": package["build"],
                "commitSha": manifest.get("packageCommitSha", manifest["commitSha"]),
            }
        else:
            meta = {key: manifest[key] for key in ("id", "version", "build", "commitSha")}
        (bundle / "metadata.json").write_bytes((json.dumps(meta, indent=2) + "\n").encode())
        signed = {
            "latest.json": json.dumps(manifest).encode(),
            "latest.json.sig": b"sig",
            **extra_files,
        }
        for name, content in signed.items():
            (bundle / name).write_bytes(content)
        (bundle / "SHA256SUMS.txt").write_text(
            "".join(f"{hashlib.sha256(data).hexdigest()}  {name}\n" for name, data in signed.items())
        )
        return bundle

    def test_bundle_allows_nshpkg_deltas_and_optional_abi_sidecar(self):
        version = "27.1.0-beta.2"
        base = f"https://updates.example.org/dangofbt/releases/v{version}"
        zip_bytes = b"zip-bytes"
        win_delta = b"win-delta"
        pkg_bytes = b"pkg-bytes"
        pkg_delta = b"pkg-delta"
        manifest = {
            "id": "dev.dangovr.dangofbt",
            "version": version,
            "build": 11,
            "commitSha": "a" * 40,
            "releasePage": f"https://github.com/DangoVR/DangoFBT/releases/tag/v{version}",
            "platforms": {
                "windows-x86_64": {
                    "url": f"{base}/DangoFBT-{version}-windows-x86_64.zip",
                    "sha256": hashlib.sha256(zip_bytes).hexdigest(),
                    "size": len(zip_bytes),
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
                }
            },
            "package": {
                "version": version,
                "build": 11,
                "url": f"{base}/DangoFBT-{version}.nshpkg",
                "sha256": hashlib.sha256(pkg_bytes).hexdigest(),
                "size": len(pkg_bytes),
                "minRuntime": "0.11.0",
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
        extras = {
            f"DangoFBT-{version}-windows-x86_64.zip": zip_bytes,
            f"DangoFBT-{version}-windows-x86_64-from-27.1.0-beta.1.delta": win_delta,
            f"DangoFBT-{version}.nshpkg": pkg_bytes,
            f"DangoFBT-{version}-from-27.1.0-beta.1.delta": pkg_delta,
            "abi-fingerprint.json": b'{"nativeAbiSha256":"' + b"9" * 64 + b'","fileCount":10}\n',
        }
        with tempfile.TemporaryDirectory() as directory:
            bundle = self._write_bundle(directory, manifest, extras)
            files = bundle_files(bundle, manifest)
            self.assertIn(f"DangoFBT-{version}.nshpkg", files)
            self.assertIn(f"DangoFBT-{version}-from-27.1.0-beta.1.delta", files)
            self.assertIn(f"DangoFBT-{version}-windows-x86_64-from-27.1.0-beta.1.delta", files)
            self.assertIn("abi-fingerprint.json", files)

        # Also passes cleanly without optional abi-fingerprint.json.
        extras.pop("abi-fingerprint.json")
        with tempfile.TemporaryDirectory() as directory:
            bundle = self._write_bundle(directory, manifest, extras)
            files = bundle_files(bundle, manifest)
            self.assertNotIn("abi-fingerprint.json", files)

    def test_bundle_fast_ota_skips_earlier_shell_archives_and_rejects_traversal(self):
        shell_version = "27.1.0-main.21"
        ota_version = "27.1.0-main.25"
        cur_base = f"https://updates.example.org/dangofbt/releases/v{ota_version}"
        old_base = f"https://updates.example.org/dangofbt/releases/v{shell_version}"
        ota_pkg = b"ota-pkg"
        ota_delta = b"ota-delta"
        manifest = {
            "id": "dev.dangovr.dangofbt",
            "version": shell_version,
            "build": 21,
            "commitSha": "a" * 40,
            "packageCommitSha": "b" * 40,
            "releasePage": f"{cur_base}/index.html",
            "platforms": {
                "windows-x86_64": {
                    "url": f"{old_base}/DangoFBT-{shell_version}-windows-x86_64.zip",
                    "sha256": "1" * 64,
                    "size": 100,
                }
            },
            "package": {
                "version": ota_version,
                "build": 25,
                "url": f"{cur_base}/DangoFBT-{ota_version}.nshpkg",
                "sha256": hashlib.sha256(ota_pkg).hexdigest(),
                "size": len(ota_pkg),
                "minRuntime": "0.11.0",
                "deltas": [
                    {
                        "from": shell_version,
                        "base": "6" * 64,
                        "url": f"{cur_base}/DangoFBT-{ota_version}-from-{shell_version}.delta",
                        "sha256": hashlib.sha256(ota_delta).hexdigest(),
                        "size": len(ota_delta),
                        "result": "8" * 64,
                    }
                ],
            },
        }
        extras = {
            f"DangoFBT-{ota_version}.nshpkg": ota_pkg,
            f"DangoFBT-{ota_version}-from-{shell_version}.delta": ota_delta,
        }
        with tempfile.TemporaryDirectory() as directory:
            bundle = self._write_bundle(directory, manifest, extras)
            files = bundle_files(bundle, manifest)
            self.assertIn(f"DangoFBT-{ota_version}.nshpkg", files)
            self.assertIn(f"DangoFBT-{ota_version}-from-{shell_version}.delta", files)
            self.assertNotIn(f"DangoFBT-{shell_version}-windows-x86_64.zip", files)
            # Stray unknown file must be rejected.
            (bundle / "unexpected.bin").write_bytes(b"stray")
            with self.assertRaises(ValueError):
                bundle_files(bundle, manifest)

        bad_urls = [
            f"{cur_base}/../v{shell_version}/DangoFBT-{ota_version}.nshpkg",
            f"{cur_base}/%2e%2e/DangoFBT-{ota_version}.nshpkg",
            f"{old_base}/DangoFBT-{ota_version}.nshpkg",
            f"{cur_base}/DangoFBT-{ota_version}.zip",
            f"{cur_base}/metadata.json",
        ]
        for bad_pkg_url in bad_urls:
            with self.subTest(bad_pkg_url=bad_pkg_url), tempfile.TemporaryDirectory() as directory:
                bad_manifest = json.loads(json.dumps(manifest))
                bad_manifest["package"]["url"] = bad_pkg_url
                bundle = self._write_bundle(directory, bad_manifest, extras)
                with self.assertRaises(ValueError):
                    bundle_files(bundle, bad_manifest)

        for bad_delta_url in (
            f"{cur_base}/../escape.delta",
            f"{old_base}/DangoFBT-{ota_version}-from-{shell_version}.delta",
            f"{cur_base}/DangoFBT-{ota_version}.zip",
        ):
            with self.subTest(bad_delta_url=bad_delta_url), tempfile.TemporaryDirectory() as directory:
                bad_manifest = json.loads(json.dumps(manifest))
                bad_manifest["package"]["deltas"][0]["url"] = bad_delta_url
                bundle = self._write_bundle(directory, bad_manifest, extras)
                with self.assertRaises(ValueError):
                    bundle_files(bundle, bad_manifest)

        # Carried Shell URL pointing to a version other than manifest["version"] MUST be rejected.
        with tempfile.TemporaryDirectory() as directory:
            bad_manifest = json.loads(json.dumps(manifest))
            bad_manifest["platforms"]["windows-x86_64"]["url"] = (
                "https://updates.example.org/dangofbt/releases/v27.1.0-main.20/"
                "DangoFBT-27.1.0-main.20-windows-x86_64.zip"
            )
            bundle = self._write_bundle(directory, bad_manifest, extras)
            with self.assertRaises(ValueError):
                bundle_files(bundle, bad_manifest)

    def test_stage_current_release_files_write_sha256sums_and_abi_schema(self):
        shell_version = "27.1.0-main.21"
        ota_version = "27.1.0-main.25"
        cur_base = f"https://updates.example.org/dangofbt/releases/v{ota_version}"
        old_base = f"https://updates.example.org/dangofbt/releases/v{shell_version}"
        notes_zh = b"- notes\n"
        ota_pkg = b"ota-pkg"
        ota_delta = b"ota-delta"
        manifest = {
            "id": "dev.dangovr.dangofbt",
            "version": shell_version,
            "build": 21,
            "commitSha": "a" * 40,
            "packageCommitSha": "b" * 40,
            "releasePage": f"{cur_base}/index.html",
            "localizedNotes": {
                "zh-Hans": {
                    "url": f"{cur_base}/notes.zh-Hans.md",
                    "sha256": hashlib.sha256(notes_zh).hexdigest(),
                }
            },
            "platforms": {
                "windows-x86_64": {
                    "url": f"{old_base}/DangoFBT-{shell_version}-windows-x86_64.zip",
                    "sha256": "1" * 64,
                    "size": 100,
                }
            },
            "package": {
                "version": ota_version,
                "build": 25,
                "url": f"{cur_base}/DangoFBT-{ota_version}.nshpkg",
                "sha256": hashlib.sha256(ota_pkg).hexdigest(),
                "size": len(ota_pkg),
                "minRuntime": "0.11.0",
                "deltas": [
                    {
                        "from": shell_version,
                        "base": "6" * 64,
                        "url": f"{cur_base}/DangoFBT-{ota_version}-from-{shell_version}.delta",
                        "sha256": hashlib.sha256(ota_delta).hexdigest(),
                        "size": len(ota_delta),
                        "result": "8" * 64,
                    }
                ],
            },
        }
        valid_abi = json.dumps({"nativeAbiSha256": "9" * 64, "fileCount": 42}).encode("utf-8") + b"\n"

        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            src = root / "source"
            staged = root / "bundle"
            src.mkdir()
            (src / "latest.json").write_bytes(json.dumps(manifest).encode("utf-8"))
            (src / "latest.json.sig").write_bytes(b"sig-bytes")
            (src / "notes.zh-Hans.md").write_bytes(b"- notes\n")
            (src / f"DangoFBT-{ota_version}.nshpkg").write_bytes(b"ota-pkg")
            (src / f"DangoFBT-{ota_version}-from-{shell_version}.delta").write_bytes(b"ota-delta")
            (src / "abi-fingerprint.json").write_bytes(valid_abi)
            # Carried earlier Shell archive & unrelated stray files in source MUST NOT be staged.
            (src / f"DangoFBT-{shell_version}-windows-x86_64.zip").write_bytes(b"old-shell-zip")
            (src / "stray-debug.log").write_bytes(b"debug")

            staged_names = stage_current_release_files(src, staged)
            expected_names = sorted([
                "latest.json",
                "latest.json.sig",
                "notes.zh-Hans.md",
                f"DangoFBT-{ota_version}.nshpkg",
                f"DangoFBT-{ota_version}-from-{shell_version}.delta",
                "abi-fingerprint.json",
            ])
            self.assertEqual(staged_names, expected_names)
            self.assertFalse((staged / f"DangoFBT-{shell_version}-windows-x86_64.zip").exists())
            self.assertFalse((staged / "stray-debug.log").exists())

            meta = json.loads((staged / "metadata.json").read_text(encoding="utf-8"))
            self.assertEqual(
                meta,
                {
                    "id": "dev.dangovr.dangofbt",
                    "version": ota_version,
                    "build": 25,
                    "commitSha": "b" * 40,
                },
            )
            files = bundle_files(staged, manifest)
            self.assertEqual(set(files.keys()), set(expected_names) | {"metadata.json", "SHA256SUMS.txt"})

            # write_sha256sums called directly rewrites matching digests from the shared allowlist.
            digests = write_sha256sums(staged)
            self.assertEqual(sorted(digests.keys()), expected_names)
            self.assertEqual(digests["abi-fingerprint.json"], hashlib.sha256(valid_abi).hexdigest())
            bundle_files(staged, manifest)

        # Invalid abi-fingerprint.json payloads MUST be rejected by both validate_abi_fingerprint and bundle_files.
        invalid_abi_payloads = [
            b"not-json",
            b"[]",
            json.dumps({"nativeAbiSha256": "9" * 64}).encode(),
            json.dumps({"nativeAbiSha256": "9" * 64, "fileCount": 10, "extra": "smuggled"}).encode(),
            json.dumps({"nativeAbiSha256": "A" * 64, "fileCount": 10}).encode(),
            json.dumps({"nativeAbiSha256": "9" * 63, "fileCount": 10}).encode(),
            json.dumps({"nativeAbiSha256": "g" * 64, "fileCount": 10}).encode(),
            json.dumps({"nativeAbiSha256": "9" * 64, "fileCount": 0}).encode(),
            json.dumps({"nativeAbiSha256": "9" * 64, "fileCount": -5}).encode(),
            json.dumps({"nativeAbiSha256": "9" * 64, "fileCount": True}).encode(),
            json.dumps({"nativeAbiSha256": "9" * 64, "fileCount": "10"}).encode(),
        ]
        for payload in invalid_abi_payloads:
            with self.subTest(payload=payload), tempfile.TemporaryDirectory() as directory:
                abi_path = Path(directory) / "abi-fingerprint.json"
                abi_path.write_bytes(payload)
                with self.assertRaises(ValueError):
                    validate_abi_fingerprint(abi_path)
                bundle = self._write_bundle(
                    directory,
                    manifest,
                    {
                        "notes.zh-Hans.md": b"- notes\n",
                        f"DangoFBT-{ota_version}.nshpkg": b"ota-pkg",
                        f"DangoFBT-{ota_version}-from-{shell_version}.delta": b"ota-delta",
                        "abi-fingerprint.json": payload,
                    },
                )
                with self.assertRaises(ValueError):
                    bundle_files(bundle, manifest)
                with self.assertRaises(ValueError):
                    write_sha256sums(bundle, manifest)

        # Symlink abi-fingerprint.json MUST be rejected.
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            real_target = root / "real.json"
            real_target.write_bytes(valid_abi)
            sym_path = root / "abi-fingerprint.json"
            os.symlink(real_target, sym_path)
            with self.assertRaises(ValueError):
                validate_abi_fingerprint(sym_path)

    @patch("release_page.tag_commit")
    @patch("release_page.subprocess.check_output")
    @patch("release_page.subprocess.run")
    def test_fast_ota_effective_identity_drives_release_page_and_github_staging(self, run, api, commit):
        shell_ver = "27.1.0-beta.2"
        ota_ver = "27.1.0-beta.3"
        shell_sha = "a" * 40
        ota_sha = "b" * 40
        manifest = {
            "id": "dev.dangovr.dangofbt",
            "version": shell_ver,
            "build": 11,
            "commitSha": shell_sha,
            "packageCommitSha": ota_sha,
            "releasePage": f"https://github.com/DangoVR/DangoFBT/releases/tag/v{ota_ver}",
            "platforms": {
                "windows-x86_64": {
                    "url": f"https://updates.example.org/dangofbt/releases/v{shell_ver}/DangoFBT-{shell_ver}-windows-x86_64.zip",
                    "sha256": "1" * 64,
                    "size": 100,
                }
            },
            "package": {
                "version": ota_ver,
                "build": 12,
                "url": f"https://updates.example.org/dangofbt/releases/v{ota_ver}/DangoFBT-{ota_ver}.nshpkg",
                "sha256": "2" * 64,
                "size": 50,
                "minRuntime": "0.11.0",
            },
        }
        self.assertEqual(
            effective_release_identity(manifest),
            {"version": ota_ver, "build": 12, "commitSha": ota_sha},
        )
        # Fallback to top-level commitSha when packageCommitSha is omitted.
        no_pkg_sha = {k: v for k, v in manifest.items() if k != "packageCommitSha"}
        self.assertEqual(effective_release_identity(no_pkg_sha)["commitSha"], shell_sha)

        files = {f"DangoFBT-{ota_ver}.nshpkg": (50, "2" * 64)}
        asset = {
            "name": f"DangoFBT-{ota_ver}.nshpkg",
            "state": "uploaded",
            "size": 50,
            "digest": "sha256:" + "2" * 64,
        }
        release = {
            "draft": False,
            "prerelease": True,
            "published_at": "2027-01-02T00:00:00Z",
            "tag_name": f"v{ota_ver}",
            "html_url": manifest["releasePage"],
            "assets": [asset],
        }
        check_release(manifest, release, ota_sha, files)
        with self.assertRaises(ValueError):
            check_release(manifest, release, shell_sha, files)

        draft = {
            "draft": True,
            "tag_name": f"v{ota_ver}",
            "target_commitish": ota_sha,
            "assets": [asset],
        }
        run.return_value = subprocess.CompletedProcess([], 0, '{"databaseId":2,"isDraft":true}')
        api.return_value = json.dumps(draft)
        commit.return_value = ota_sha
        stage_or_publish(Path(), manifest, files, None)
        edit_cmd = [call.args[0] for call in run.call_args_list if "edit" in call.args[0]][0]
        self.assertIn(f"v{ota_ver}", edit_cmd)
        self.assertIn(f"DangoFBT {ota_ver}", edit_cmd)

        # verify_page rejects a stale Shell releasePage on a Fast OTA manifest.
        with tempfile.TemporaryDirectory() as directory:
            stale_manifest = manifest | {
                "releasePage": f"https://github.com/DangoVR/DangoFBT/releases/tag/v{shell_ver}"
            }
            bundle = self._write_bundle(directory, stale_manifest, {f"DangoFBT-{ota_ver}.nshpkg": b"x"})
            with self.assertRaisesRegex(ValueError, "release page"):
                verify_page(bundle)
