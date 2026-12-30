"""Select main CI sources and comparison commits from verified live feeds."""

import argparse
import json
import re
import subprocess


MAIN = "refs/remotes/origin/main"
SHA = re.compile(r"[0-9a-f]{40}")


def _github(endpoint):
    return json.loads(subprocess.check_output(["gh", "api", endpoint]))


def _successful_push(run, repo):
    return (
        run.get("path") == ".github/workflows/ci.yml"
        and run.get("event") == "push"
        and run.get("head_branch") == "main"
        and (run.get("repository") or {}).get("full_name") == repo
        and (run.get("head_repository") or {}).get("full_name") == repo
        and run.get("status") == "completed"
        and run.get("conclusion") == "success"
    )


def eligible(repo, repo_root, ci_run_id, sha) -> bool:
    if not (
        re.fullmatch(r"[A-Za-z0-9-]+/[A-Za-z0-9_.-]+", repo)
        and isinstance(ci_run_id, str)
        and re.fullmatch(r"[1-9][0-9]*", ci_run_id)
        and SHA.fullmatch(sha)
    ):
        return False
    actions = f"repos/{repo}/actions"
    run = _github(f"{actions}/runs/{ci_run_id}")
    if (
        run.get("id") != int(ci_run_id)
        or run.get("head_sha") != sha
        or not _successful_push(run, repo)
    ):
        return False

    history = subprocess.check_output(
        ["git", "rev-list", "--first-parent", MAIN], cwd=repo_root, text=True
    )
    index = history.find(sha + "\n")
    if index <= 0:
        return index == 0
    newer = set(history[:index].splitlines())
    page = 1
    while True:
        runs = _github(
            f"{actions}/workflows/ci.yml/runs?per_page=100&page={page}"
        )["workflow_runs"]
        if any(r.get("head_sha") in newer and _successful_push(r, repo) for r in runs):
            return False
        if len(runs) < 100:
            return True
        page += 1


def _published_commit(repo_root, channel, feed):
    ref = feed["commitSha"]
    if not ref:
        if channel == "nightly":
            return None
        # Legacy releases signed the version but not the commit in metadata.json.
        ref = f"refs/tags/v{feed['version']}"
    elif not SHA.fullmatch(ref):
        raise ValueError("Invalid published commitSha")
    result = subprocess.run(
        ["git", "rev-parse", "--verify", "--quiet", f"{ref}^{{commit}}"],
        cwd=repo_root, text=True, stdout=subprocess.PIPE,
    )
    if result.returncode == 1:
        return None
    result.check_returncode()
    return result.stdout.strip()


def _ancestor(repo_root, before, after):
    command = ["git", "merge-base", "--is-ancestor", before, after]
    result = subprocess.run(command, cwd=repo_root)
    if result.returncode != 1:
        result.check_returncode()
    return result.returncode == 0


def baseline(repo_root, live, sha) -> tuple[str, str] | None:
    if not SHA.fullmatch(sha):
        raise ValueError("Expected a full preview source SHA")
    options = []
    for channel in ("nightly", "beta", "stable"):
        feed = live.get(channel)
        if not feed:
            continue
        commit = _published_commit(repo_root, channel, feed)
        if not commit:
            continue
        if commit == sha or _ancestor(repo_root, sha, commit):
            return None
        if not _ancestor(repo_root, commit, sha):
            continue
        kind = channel if "-" in feed["version"] else "stable"
        options.append((kind == "nightly", feed["build"], commit, kind))
    if not options:
        raise ValueError("No published preview, beta or stable ancestor for comparison")
    _, _, commit, kind = max(options)
    if kind != "nightly":
        for _, _, other, channel in options:
            if other != commit and _ancestor(repo_root, commit, other):
                commit, kind = other, channel
    return commit, kind


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", required=True)
    parser.add_argument("--repo-root", required=True)
    parser.add_argument("--ci-run-id", required=True)
    parser.add_argument("--sha", required=True)
    print(json.dumps(eligible(**vars(parser.parse_args()))))
