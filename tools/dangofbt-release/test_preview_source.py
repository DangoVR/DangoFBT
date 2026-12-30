import subprocess
import tempfile
import unittest
from unittest.mock import patch

from preview_source import baseline, eligible


REPO = "DangoVR/DangoFBT"


def ci(sha, **changes):
    return {
        "id": 42,
        "repository": {"full_name": REPO},
        "head_repository": {"full_name": REPO},
        "path": ".github/workflows/ci.yml",
        "event": "push",
        "head_branch": "main",
        "head_sha": sha,
        "status": "completed",
        "conclusion": "success",
    } | changes


def published(version, sha, build):
    return {"version": version, "commitSha": sha, "build": build}


class PreviewSourceTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        temp = tempfile.TemporaryDirectory()
        cls.addClassCleanup(temp.cleanup)
        cls.root = temp.name

        def git(*args):
            return subprocess.check_output(
                ["git", "-c", "user.name=CI", "-c", "user.email=ci@example.org", *args],
                cwd=cls.root, text=True, input="",
            ).strip()

        git("init", "--bare", "-q")
        tree = git("mktree")

        def commit(title, *parents):
            args = [arg for parent in parents for arg in ("-p", parent)]
            return git("commit-tree", tree, "-m", title, *args)

        cls.old = commit("stable")
        cls.beta = commit("beta", cls.old)
        cls.side = commit("side", cls.old)
        cls.abandoned = commit("abandoned", cls.old)
        cls.merge = commit("merge", cls.beta, cls.side)
        cls.tip = commit("latest", cls.merge)
        git("update-ref", "refs/remotes/origin/main", cls.tip)
        git("tag", "-a", "v26.12.0-beta.9", "-m", "Legacy beta", cls.beta)
        git("tag", "v26.11.0", cls.old)

    def selected(self, run, *pages, sha=None):
        responses = [run, *({"workflow_runs": page} for page in pages)]
        with patch("preview_source._github", side_effect=responses):
            return eligible(REPO, self.root, "42", sha or run["head_sha"])

    def test_only_completed_main_push_for_the_requested_run_and_source(self):
        self.assertTrue(self.selected(ci(self.tip)))
        for change in [
            {"id": 43}, {"event": "pull_request"}, {"event": "workflow_dispatch"},
            {"path": ".github/workflows/other.yml"}, {"path": "other/ci.yml"},
            {"repository": {"full_name": "fork/DangoFBT"}},
            {"head_repository": {"full_name": "fork/DangoFBT"}},
            {"head_repository": None}, {"head_branch": "feature"},
            {"head_sha": self.old}, {"status": "in_progress"},
            {"conclusion": "cancelled"}, {"conclusion": "failure"},
        ]:
            with self.subTest(change=change):
                self.assertFalse(self.selected(ci(self.tip, **change), [], sha=self.tip))

    def test_run_id_must_be_a_positive_decimal_string(self):
        for run_id in (42, "0", "042", "42\n", "-42"):
            with self.subTest(run_id=run_id), patch("preview_source._github", return_value=ci(self.tip)):
                self.assertFalse(eligible(REPO, self.root, run_id, self.tip))

    def test_only_first_parent_commits_are_eligible(self):
        for sha in (self.abandoned, self.side):
            with self.subTest(sha=sha):
                self.assertFalse(self.selected(ci(sha), []))

    def test_newer_unsuccessful_or_unrelated_runs_do_not_displace_last_success(self):
        previous = ci(self.merge, run_attempt=2)
        self.assertTrue(self.selected(previous, [
            ci(self.tip, id=43, status="in_progress", conclusion=None),
            ci(self.tip, id=44, conclusion="failure"),
            ci(self.tip, id=45, event="workflow_dispatch"),
            ci(self.tip, id=46, event="pull_request"),
            ci(self.abandoned, id=47), ci(self.merge, id=48), previous,
        ]))

    def test_late_success_or_rerun_loses_to_newer_commit_across_pages(self):
        previous = ci(self.beta, run_attempt=3)
        newer = ci(self.merge, id=41)
        self.assertFalse(self.selected(previous, [previous, newer]))
        self.assertFalse(self.selected(previous, [previous] * 100, [newer]))

    def test_last_preview_precedes_more_recent_beta_for_comparison(self):
        live = {"beta": published("27.1.0-beta.1", self.merge, 25)}
        live["nightly"] = published("27.1.0-main.24", self.beta, 24)
        self.assertEqual(baseline(self.root, live, self.tip), (self.beta, "nightly"))
        self.assertIsNone(baseline(self.root, live, self.merge))
        self.assertIsNone(baseline(self.root, live, self.beta))
        self.assertIsNone(baseline(self.root, live, self.old))

    def test_first_preview_uses_nearest_published_ancestor(self):
        live = {"beta": published("26.12.0-beta.9", self.beta, 11)}
        self.assertIsNone(baseline(self.root, live, self.beta))
        live["stable"] = published("26.11.0", self.old, 10)
        live["nightly"] = published("26.12.0-main.12", self.abandoned, 12)
        self.assertEqual(baseline(self.root, live, self.tip), (self.beta, "beta"))
        live["beta"] = published("26.12.0-beta.9", self.abandoned, 11)
        self.assertEqual(baseline(self.root, live, self.tip), (self.old, "stable"))

    def test_first_preview_after_legacy_release_uses_its_tag_only_without_a_signed_commit(self):
        beta = published("26.12.0-beta.9", "", 20)
        stable = published("26.11.0", "", 10)
        self.assertEqual(baseline(self.root, {"beta": beta}, self.tip), (self.beta, "beta"))
        self.assertEqual(baseline(self.root, {"stable": stable}, self.tip), (self.old, "stable"))
        self.assertIsNone(baseline(self.root, {"beta": beta}, self.beta))
        beta["commitSha"] = self.merge
        self.assertEqual(baseline(self.root, {"beta": beta}, self.tip), (self.merge, "beta"))

    def test_stable_promoted_to_beta_keeps_its_label(self):
        live = {"beta": published("27.1.0", self.merge, 26)}
        self.assertEqual(baseline(self.root, live, self.tip), (self.merge, "stable"))

    def test_no_ancestral_published_source_is_an_error(self):
        for live in [
            {}, {"beta": published("26.12.0-beta.8", "", 0)},
            {"stable": published("26.11.0", self.abandoned, 10)},
            {"metadata": published("26.12.0-beta.9", self.beta, 11)},
        ]:
            with self.subTest(live=live), self.assertRaises(ValueError):
                baseline(self.root, live, self.tip)
