import json
import os
from subprocess import CalledProcessError
from types import SimpleNamespace
import unittest
from unittest.mock import patch
from urllib.error import HTTPError

from release_plan import prepare, read_live, require_current


REPO = "DangoVR/DangoFBT"
SHA = "a" * 40
VERSION = "27.1.0-main.21"
ORIGIN = "https://example.org/dangofbt"
CANDIDATE = {"version": VERSION, "commitSha": SHA, "build": 21,
             "releasePage": f"{ORIGIN}/releases/v{VERSION}/index.html"}


class ReleasePlanTests(unittest.TestCase):
    def test_stale_run_and_already_published_source_never_reserve(self):
        args = SimpleNamespace(repo=REPO, repo_root=".", sha=SHA, ci_run_id="123", channel="nightly",
                               build=0, version="", origin="", release_bin="", public_key="", app_id="app")
        reserve = self.enterContext(patch("release_identity.reserve"))
        eligible = self.enterContext(patch("preview_source.eligible", return_value=False))
        live = self.enterContext(patch("release_plan.read_live", return_value={"nightly": CANDIDATE}))
        self.assertIsNone(prepare(args))
        live.assert_not_called()
        eligible.return_value = True
        with patch("preview_source.baseline", return_value=None):
            self.assertIsNone(prepare(args))
        reserve.assert_not_called()
        args.ci_run_id, args.version, args.build = "", VERSION, 21
        with self.assertRaises(ValueError):
            prepare(args)

    def test_missing_signature_and_invalid_feed_are_not_missing_channels(self):
        missing = HTTPError("https://example.org", 404, "not found", None, None)
        with patch("release_plan.fetch", side_effect=[missing, b"{}", missing]), self.assertRaises(HTTPError):
            read_live("https://example.org", "bin", "key")
        with patch("release_plan.fetch", side_effect=[json.dumps(CANDIDATE).encode(), b"bad"]), \
                patch("subprocess.run", side_effect=CalledProcessError(1, "verify-feed")), \
                self.assertRaises(CalledProcessError):
            read_live("https://example.org", "bin", "key")

    def test_main_build_must_come_from_the_signed_manifest(self):
        missing = HTTPError("https://example.org", 404, "not found", None, None)
        for build in (None, 20, 21):
            body = json.dumps(CANDIDATE | {"build": build}).encode()
            with patch("release_plan.fetch", side_effect=[missing, missing, body, b"sig"]), \
                    patch("subprocess.run"):
                if build == 21:
                    self.assertEqual(read_live("https://example.org", "bin", "key")["nightly"],
                                     {"version": VERSION, "build": 21, "commitSha": SHA})
                else:
                    with self.assertRaises(ValueError):
                        read_live("https://example.org", "bin", "key")

    def test_nightly_rejects_manual_release_versions(self):
        missing = HTTPError(ORIGIN, 404, "not found", None, None)
        for version in ("27.1.0", "27.1.0-beta.1"):
            body = json.dumps(CANDIDATE | {"version": version}).encode()
            with patch("release_plan.fetch", side_effect=[missing, missing, body, b"sig"]), \
                    patch("subprocess.run"), self.assertRaises(ValueError):
                read_live(ORIGIN, "bin", "key")

    def test_legacy_metadata_supplies_only_the_build(self):
        missing = HTTPError("https://example.org", 404, "not found", None, None)
        version = "26.12.0-beta.9"
        for recorded in (version, "26.12.0-beta.8"):
            record = json.dumps({"version": recorded, "build": 20, "commitSha": SHA}).encode()
            inputs = [missing, json.dumps({"version": version}).encode(), b"sig", record, missing]
            with patch("release_plan.fetch", side_effect=inputs), patch("subprocess.run"):
                if recorded != version:
                    with self.assertRaises(ValueError):
                        read_live("https://example.org", "bin", "key")
                else:
                    self.assertEqual(read_live("https://example.org", "bin", "key"), {
                        "beta": {"version": version, "build": 20, "commitSha": ""},
                    })

    def test_superseded_or_foreign_candidate_cannot_change_the_channel(self):
        record = {"build": 21, "ownerRunId": "100", "ciRunId": "42"}
        self.enterContext(patch("release_identity.lookup", return_value=record))
        selected = self.enterContext(patch("preview_source.eligible", return_value=True))
        self.enterContext(patch.dict(os.environ, UPDATES_ORIGIN=ORIGIN + "/"))
        self.assertEqual(require_current(REPO, ".", CANDIDATE, "100"), "42")
        for different, owner in [
            ({"releasePage": None}, "100"), ({"build": 22}, "100"), ({}, "101"),
            ({"releasePage": f"https://github.com/{REPO}/releases/tag/v{VERSION}"}, "100"),
            ({"releasePage": f"{ORIGIN}/releases/v27.1.0-main.20/index.html"}, "100"),
            ({"releasePage": f"https://other.org/releases/v{VERSION}/index.html"}, "100"),
        ]:
            with self.assertRaises(ValueError):
                require_current(REPO, ".", CANDIDATE | different, owner)
        selected.return_value = False
        with self.assertRaisesRegex(ValueError, "latest successful"):
            require_current(REPO, ".", CANDIDATE, "100")

    def test_invalid_preview_builds_cannot_be_promoted(self):
        for version in ("27.1.0-main.0", "27.1.0-main.021", "27.1.0-main.22"):
            with self.subTest(version=version), self.assertRaises(ValueError):
                require_current(REPO, ".", CANDIDATE | {"version": version}, "100")
