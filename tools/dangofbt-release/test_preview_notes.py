import os
from pathlib import Path
import subprocess
import tempfile
import unittest

from preview_notes import group_changes, write_notes


class NotesTests(unittest.TestCase):
    def test_sample_65be2906_to_73df2b77(self):
        groups = group_changes([
            ("a123f166", "feat(firmware): match DangoFBT UF2 targets and Holyiot OpenDFU images", ""),
            ("3239c7a4", "fix(bvh): share recording controls and preserve directory paths", ""),
            ("ccdf854f", "feat(settings): group mocap positioning, BVH and VMC controls", ""),
            ("73df2b77", "docs: explain BVH recording and VMC positioning", ""),
        ])
        self.assertEqual(groups["feat"], [
            "- feat(firmware): match DangoFBT UF2 targets and Holyiot OpenDFU images (`a123f166`)",
            "- feat(settings): group mocap positioning, BVH and VMC controls (`ccdf854f`)",
        ])
        self.assertEqual(groups["fix"], [
            "- fix(bvh): share recording controls and preserve directory paths (`3239c7a4`)",
        ])
        self.assertEqual(groups["other"], [])

    def git(self, *args, text=""):
        return subprocess.check_output(
            ["git", "-C", str(self.root), *args], input=text, encoding="utf-8",
            env=dict(os.environ, GIT_AUTHOR_NAME="Test", GIT_COMMITTER_NAME="Test",
                     GIT_AUTHOR_EMAIL="test@example.org", GIT_COMMITTER_EMAIL="test@example.org"),
        ).strip()

    def commit(self, message, *parents):
        args = [arg for parent in parents for arg in ("-p", parent)]
        return self.git("commit-tree", self.tree, *args, "-m", message)

    def history(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = Path(folder.name)
        self.out = self.root / "notes"
        self.git("init", "-q", "--object-format=sha1")
        self.tree = self.git("mktree")
        return self.commit("feat: already published")

    def test_merge_uses_pr_title_once_and_escapes_untrusted_text(self):
        base = self.history()
        first = self.commit("fix: first change (#7)", base)
        branch = self.commit("feat: implementation detail", base)
        merge = self.commit(
            "Merge pull request #8 from user/branch\n\n"
            "fix(ui): [click](https://example.org) @dev <img> `run` **bold**\n\nprivate body",
            first, branch,
        )
        perf = self.commit("perf: reduce latency", merge)
        head = self.commit("Improve controller labels", perf)
        write_notes(self.root, base, head, "beta", self.out)
        for locale, labels in [
            ("en", ("beta release", "Fixed", "Performance", "Other changes")),
            ("zh-Hans", ("测试版", "修复", "性能优化", "其他变更")),
        ]:
            notes = (self.out / f"notes.{locale}.md").read_text(encoding="utf-8")
            for label in labels:
                self.assertIn(label, notes)
            self.assertIn(f"https://github.com/DangoVR/DangoFBT/compare/{base}...{head}", notes)
            self.assertLess(notes.index("first change (#7)"), notes.index("fix(ui)"))
            self.assertIn(f"(#8) (`{merge[:8]}`)", notes)
            self.assertIn("Improve controller labels", notes)
            self.assertIn("perf: reduce latency", notes)
            for text in ["already published", "implementation detail", "private body", "Merge pull",
                         "[click]", "https://example.org", "@dev", "<img>", "`run`", "**bold**"]:
                self.assertNotIn(text, notes)

    def test_empty_groups_still_show_range_and_baseline(self):
        base = self.history()
        docs = self.commit("docs(release): update changelog", base)
        head = self.commit("chore(release): bump DangoFBT to 27.1.0", docs)
        for kind, label, comparison in [
            ("stable", "stable release", "与稳定版比较"),
            ("nightly", "previous preview", "与上次发布的主线版比较"),
        ]:
            write_notes(self.root, base, head, kind, self.out)
            notes = (self.out / "notes.en.md").read_text(encoding="utf-8")
            self.assertIn(label, notes)
            self.assertIn(comparison, (self.out / "notes.zh-Hans.md").read_text(encoding="utf-8"))
            self.assertIn(f"{base[:8]}...{head[:8]}", notes)
            self.assertIn(f"/compare/{base}...{head}", notes)
            self.assertNotIn("###", notes)
        for invalid in ("", head[:8], self.commit("unrelated")):
            with self.subTest(invalid=invalid), self.assertRaises(ValueError):
                write_notes(self.root, invalid, head, "stable", self.out)
