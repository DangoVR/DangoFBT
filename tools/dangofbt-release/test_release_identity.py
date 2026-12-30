import base64
from datetime import UTC, datetime
import json
import os
from subprocess import CompletedProcess
import unittest
from unittest.mock import patch
from urllib.error import HTTPError

from release_identity import lookup, promotion_lock, reserve
from release_plan import require_current


REPO = "DangoVR/DangoFBT"
ORIGIN = "https://example.org/dangofbt/"
A, B, C = (c * 40 for c in "abc")


def feed(version, build, sha=""):
    return {"version": version, "build": build, "commitSha": sha}


class GitHub:
    def __init__(self):
        self.head = None
        self.trees = {}
        self.commits = {}
        self.published = set()
        self.before_update = None
        self.fail = None

    def run(self, args, *, input, **kwargs):
        _, _, url, _, method, *_ = args
        path = url.removeprefix(f"repos/{REPO}/")
        data = json.loads(input) if input else None

        def error(status):
            return CompletedProcess(args, 1, "", f"gh: request failed (HTTP {status})")

        if path == self.fail:
            return error(403)
        if method == "GET":
            if path == "git/ref/heads/release-builds":
                if not self.head:
                    return error(404)
                result = {"object": {"sha": self.head}}
            elif path.startswith("releases/tags/v"):
                if "-main." in path:
                    raise AssertionError(path)
                if path.removeprefix("releases/tags/v") not in self.published:
                    return error(404)
                result = {"draft": False}
            elif path.startswith("contents/"):
                name, ref = path.removeprefix("contents/").split("?ref=")
                files = self.trees[self.commits[ref]["tree"]]
                if name not in files:
                    return error(404)
                result = {"content": base64.b64encode(files[name].encode()).decode()}
            elif path.startswith("git/commits/"):
                result = {"tree": {"sha": self.commits[path.split("/")[-1]]["tree"]}}
            else:
                raise AssertionError(path)
        elif path == "git/trees":
            key = f"tree{len(self.trees)}"
            files = self.trees[data["base_tree"]].copy() if "base_tree" in data else {}
            files.update((entry["path"], entry["content"]) for entry in data["tree"])
            self.trees[key] = files
            result = {"sha": key}
        elif path == "git/commits":
            key = f"commit{len(self.commits)}"
            self.commits[key] = data
            result = {"sha": key}
        else:
            if self.before_update:
                other, self.before_update = self.before_update, None
                other()
            if (method, path) == ("POST", "git/refs") and data["ref"] == "refs/heads/release-builds":
                if self.head:
                    return error(422)
            elif (method, path) == ("PATCH", "git/refs/heads/release-builds"):
                if not data["force"] and self.head not in self.commits[data["sha"]]["parents"]:
                    return error(409)
            else:
                raise AssertionError((method, path))
            self.head = data["sha"]
            result = data
        return CompletedProcess(args, 0, json.dumps(result), "")


class ReleaseIdentityTests(unittest.TestCase):
    def setUp(self):
        self.github = GitHub()
        self.origin = self.enterContext(patch("release_identity.urlopen"))
        self.origin.side_effect = HTTPError(ORIGIN, 404, "not found", None, None)
        self.enterContext(patch("release_identity.subprocess.run", self.github.run))
        self.clock = self.enterContext(patch("release_identity.datetime"))
        self.clock.now.return_value = datetime(2026, 12, 31, 23, 59, 59, tzinfo=UTC)
        self.live = {"beta": feed("26.12.0-beta.9", 20, A)}

    def preview(self, sha=B, owner="100", **kwargs):
        return reserve(REPO, self.live, "nightly", sha, "", 0, "90", owner, A, "beta",
                       origin=ORIGIN, **kwargs)

    def manual(self, version="26.12.0-beta.10", build=20, channel="beta", owner="110", **kwargs):
        return reserve(REPO, self.live, channel, C, version, build, "", owner, "", "",
                       origin=ORIGIN, **kwargs)

    def test_live_and_reserved_high_water_marks(self):
        first = self.preview()
        self.assertEqual(first["version"], "26.12.0-main.21")
        self.assertEqual(self.preview(C)["version"], "26.12.0-main.22")
        self.assertEqual(self.manual(build=30)["build"], 30)
        self.assertEqual(self.manual("26.12.0", 12, "stable")["build"], 31)
        self.assertEqual(self.manual(build=50)["build"], 30)
        self.assertEqual(lookup(REPO, "nightly", B, first["version"]), first)
        self.assertIsNone(lookup(REPO, "nightly", B, "26.12.0-main.22"))
        self.assertIsNone(lookup(REPO, "beta", B, "26.12.0-beta.10"))

    def test_duplicate_race_and_retry_preserve_first_owner_and_baseline(self):
        self.github.before_update = lambda: self.preview(owner="99")
        winner = self.preview()
        self.assertEqual(winner["ownerRunId"], "99")
        self.assertEqual(winner["buildTimeUtc"], "2026-12-31T23:59:59Z")
        self.clock.now.return_value = datetime(2027, 1, 1, tzinfo=UTC)
        retry = reserve(REPO, self.live, "nightly", B, "", 0, "150", "151", C, "nightly",
                        origin=ORIGIN)
        self.assertEqual(retry, winner)
        self.assertEqual(lookup(REPO, "nightly", B, ""), winner)
        self.assertEqual(self.preview(C)["version"], "27.1.0-main.22")

    def test_overlapping_manual_and_preview_writers_rebase_on_winner(self):
        self.github.before_update = lambda: self.manual(build=25)
        self.assertEqual(self.preview()["version"], "26.12.0-main.26")
        self.assertIsNone(self.preview(C))
        self.assertEqual(self.manual("26.12.0", 25, "stable")["build"], 27)
        self.assertEqual(lookup(REPO, "beta", C, "26.12.0-beta.10")["build"], 25)

    def test_same_sha_manual_wins_even_if_ci_reserved_first(self):
        candidate = self.preview(C)
        self.assertEqual(self.manual()["build"], 22)
        self.assertIsNone(self.preview(C))
        candidate["releasePage"] = f"{ORIGIN}releases/v{candidate['version']}/index.html"
        with patch.dict(os.environ, UPDATES_ORIGIN=ORIGIN), patch("preview_source.eligible", return_value=True), \
                self.assertRaises(ValueError):
            require_current(REPO, ".", candidate, "100")

    def test_same_sha_manual_wins_during_ci_reservation(self):
        self.github.before_update = self.manual
        self.assertIsNone(self.preview(C))
        self.assertEqual(self.preview(B)["build"], 22)

    def test_fresh_manual_run_replaces_only_stale_unpublished_build(self):
        candidates = [self.manual(), self.manual("26.12.0", channel="stable")]
        self.assertEqual(self.manual(owner="120"), candidates[0])
        self.live["nightly"] = feed("26.12.0-main.32", 32, B)
        self.clock.now.return_value = datetime(2027, 1, 1, tzinfo=UTC)
        for expected, old in enumerate(candidates, start=33):
            version, channel = old["version"], old["channel"]
            with self.subTest(channel=channel):
                self.assertEqual(self.manual(version, channel=channel), old)
                fresh = self.manual(version, channel=channel, owner="121")
                self.assertEqual((fresh["build"], fresh["ownerRunId"]), (expected, "121"))
                self.assertEqual(fresh["buildTimeUtc"], "2027-01-01T00:00:00Z")
                self.assertEqual(self.manual(version, channel=channel, owner="121"), fresh)
                require_current(REPO, ".", fresh, "121")
                with self.assertRaises(ValueError):
                    require_current(REPO, ".", old, "110")

    def test_published_version_never_rebuilt_even_after_rollback(self):
        beta = self.manual()
        self.live["beta"] = beta
        self.assertIsNone(self.manual(owner="111"))
        self.live["beta"] = feed("26.12.0-beta.11", 23, B)
        self.assertIsNone(self.manual(owner="112"))
        self.live["beta"] = feed("26.12.0-beta.9", 20, A)
        self.github.published.add(beta["version"])
        self.assertIsNone(self.manual(owner="113"))

    def test_only_unpublished_previews_can_retry_after_rollback(self):
        first = self.preview()
        self.assertEqual(self.preview(), first)
        self.origin.side_effect = HTTPError(ORIGIN, 503, "unavailable", None, None)
        with self.assertRaises(HTTPError):
            self.preview()
        self.live["nightly"] = first
        self.assertIsNone(self.preview())
        del self.live["nightly"]
        self.origin.side_effect = None
        self.assertIsNone(self.preview())
        self.assertEqual(self.origin.call_args.args[0], ORIGIN + "releases/v26.12.0-main.21/latest.json")

    def test_older_run_finishing_last_never_acquires_a_newer_build(self):
        older = self.preview(B)
        newer = self.preview(C, owner="101")
        self.live["nightly"] = newer
        self.assertIsNone(self.preview(B, owner="102"))
        self.assertIsNone(self.preview(B))
        self.assertLess(older["build"], newer["build"])
        self.assertEqual(self.manual()["build"], 23)

    def test_late_duplicate_after_publication_is_skipped(self):
        self.assertIsNone(self.preview(A))
        self.live["nightly"] = self.preview(C)
        self.assertIsNone(self.preview(C))
        self.assertEqual(self.preview()["build"], 22)

    def test_next_preview_does_not_regress_the_live_core(self):
        self.live["nightly"] = feed("26.12.1-main.21", 21)
        self.assertEqual(self.preview(dry_run=True)["version"], "26.12.1-main.22")
        self.clock.now.return_value = datetime(2027, 1, 1, tzinfo=UTC)
        self.assertEqual(self.preview()["version"], "27.1.0-main.22")

    def test_stable_on_beta_advances_preview_patch_once(self):
        self.live = dict.fromkeys(("stable", "beta"), feed("26.12.2", 31))
        self.live["nightly"] = feed("26.12.2-main.30", 30)
        self.assertEqual(self.preview()["version"], "26.12.3-main.32")

    def test_dry_run_never_creates_git_objects(self):
        self.assertEqual(self.preview(dry_run=True)["build"], 21)
        self.assertEqual(self.github.trees, {})
        self.manual("26.12.0", 42, "stable")
        self.assertEqual(self.preview(dry_run=True)["build"], 43)
        self.assertIsNone(lookup(REPO, "nightly", B, ""))
        self.assertEqual(self.manual()["build"], 43)

    def test_invalid_requests_and_exhausted_counters(self):
        for args in [("26.12.0-beta.0",), ("26.12.0-beta.1", 0), ("26.12.0", 65536, "stable"),
                     ("26.12.0-main.21", 21, "nightly"), ("26.12.0", 23, "beta")]:
            with self.subTest(args=args), self.assertRaises(ValueError):
                self.manual(*args)
        self.live = {"stable": feed("26.12.65535", 22)}
        with self.assertRaises(ValueError):
            self.preview()
        self.live = {"beta": feed("26.12.0-beta.9", 65534)}
        self.assertEqual(self.preview()["build"], 65535)
        with self.assertRaises(ValueError):
            self.manual()
        self.assertEqual(self.preview()["build"], 65535)

    def test_local_and_actions_cannot_switch_feeds_concurrently(self):
        self.preview()
        promotion_lock(REPO, "local-12", True)
        self.assertEqual(self.manual()["build"], 22)
        for owner, acquire in [("actions-21", True), ("actions-21", False), ("local-12", True)]:
            with self.assertRaisesRegex(ValueError, "local-12"):
                promotion_lock(REPO, owner, acquire)
        self.github.before_update = lambda: self.manual("26.12.0", 23, "stable")
        promotion_lock(REPO, "local-12", False)
        promotion_lock(REPO, "actions-21", True)
        self.assertEqual(self.manual("26.12.0", 23, "stable")["build"], 23)
        promotion_lock(REPO, "actions-21", False)

    def test_api_failure_is_not_an_empty_ledger(self):
        self.github.fail = "git/ref/heads/release-builds"
        with self.assertRaises(RuntimeError):
            self.preview()
        self.github.fail = "git/refs"
        with self.assertRaises(RuntimeError):
            self.preview()
        self.assertIsNone(self.github.head)
        self.github.fail = None
        self.assertEqual(self.preview()["build"], 21)
