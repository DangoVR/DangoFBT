"""Write bilingual preview notes from the first-parent history between two commits."""

import argparse
from pathlib import Path
import re
import subprocess


GROUPS = {
    "feat": ("Added", "新增"),
    "fix": ("Fixed", "修复"),
    "perf": ("Performance", "性能优化"),
    "other": ("Other changes", "其他变更"),
}
BASES = {
    "nightly": ("previous preview", "上次发布的主线版"),
    "beta": ("beta release", "测试版"),
    "stable": ("stable release", "稳定版"),
}


def group_changes(history):
    groups = {key: [] for key in GROUPS}
    for sha, subject, body in history:
        title = subject.strip()
        merge = re.match(r"Merge pull request #([0-9]+)\b", title)
        if merge and body.strip():
            title = body.strip().splitlines()[0]
            if not re.search(rf"#{merge[1]}\b", title):
                title += f" (#{merge[1]})"
        prefix = re.match(r"([\w-]+)(?:\(([^)]+)\))?!?:", title.lower())
        kind, scope = prefix.groups() if prefix else (None, None)
        if not title or kind in {"docs", "doc", "release", "ci", "test", "build", "style", "refactor"}:
            continue
        if scope in {"docs", "ci"} or (kind == "chore" and scope == "release"):
            continue
        if re.match(r"(?:chore: )?(?:release|bump) (?:DangoFBT (?:to )?)?v?\d+\.", title, re.I):
            continue
        # Keep titles literal in GitHub Markdown, including mentions and link syntax.
        title = re.sub(r"([\\`*_{}\[\]<>~|!&$])", r"\\\1", title).replace("@", "@\u200b")
        title = re.sub(r"(?i)\b(https?|ftp)://", r"\1\://", title)
        group = kind if kind in GROUPS else "other"
        groups[group].append(f"- {title} (`{sha[:8]}`)")
    return groups


def write_notes(root: Path, base: str, head: str, base_kind: str, out: Path):
    if not all(re.fullmatch(r"[0-9a-f]{40}", sha) for sha in (base, head)):
        raise ValueError("Provide full base and head commit SHAs")
    git = ["git", "-C", str(root)]
    if subprocess.run([*git, "merge-base", "--is-ancestor", base, head]).returncode:
        raise ValueError("Base must be an ancestor of head; fetch the full history")
    history = subprocess.check_output([
        *git, "log", "--first-parent", "--reverse", "--no-show-signature", "-z",
        "--format=%H%x00%s%x00%b", f"{base}..{head}", "--",
    ]).decode("utf-8", errors="replace")
    fields = iter(history.split("\0")[:-1])
    groups = group_changes(zip(fields, fields, fields, strict=True))
    url = f"https://github.com/DangoVR/DangoFBT/compare/{base}...{head}"
    baseline_en, baseline_zh = BASES[base_kind]
    out.mkdir(parents=True, exist_ok=True)
    for language, (locale, label) in enumerate((
        ("en", f"Compare with the {baseline_en}"),
        ("zh-Hans", f"与{baseline_zh}比较"),
    )):
        sections = [f"[{label}: {base[:8]}...{head[:8]}]({url})"]
        for key, entries in groups.items():
            if entries:
                sections.append(f"### {GROUPS[key][language]}\n\n" + "\n".join(entries))
        (out / f"notes.{locale}.md").write_text(
            "\n\n".join(sections) + "\n", encoding="utf-8", newline="\n",
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo-root", required=True, type=Path)
    parser.add_argument("--base-sha", required=True)
    parser.add_argument("--head-sha", required=True)
    parser.add_argument("--base-kind", choices=BASES, required=True)
    parser.add_argument("--out", required=True, type=Path)
    args = parser.parse_args()
    try:
        write_notes(args.repo_root, args.base_sha, args.head_sha, args.base_kind, args.out)
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.error(str(error))
