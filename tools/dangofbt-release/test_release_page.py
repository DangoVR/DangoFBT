import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from unittest.mock import patch

from release_page import bundle_files, check_release, stage_or_publish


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
