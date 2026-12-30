"""Select a source and reserve one build for all release platforms."""

import argparse
import json
import os
import re
from pathlib import Path
import subprocess
import sys
import tempfile
from urllib.error import HTTPError
from urllib.request import urlopen

import preview_source
import release_identity
from release_page import effective_release_identity


APP_ID = "dev.dangovr.dangofbt"


def fetch(url):
    with urlopen(url, timeout=30) as response:
        return response.read()


def read_live(origin, release_bin, public_key, app_id=APP_ID):
    live = {}
    origin = origin.rstrip("/")
    with tempfile.TemporaryDirectory() as tmp:
        for channel in ("stable", "beta", "nightly"):
            url = f"{origin}/{channel}/latest.json"
            try:
                raw = fetch(url)
            except HTTPError as error:
                if error.code == 404:
                    continue
                raise
            directory = Path(tmp) / channel
            directory.mkdir()
            (directory / "latest.json").write_bytes(raw)
            (directory / "latest.json.sig").write_bytes(fetch(url + ".sig"))
            manifest = json.loads(raw)
            identity = effective_release_identity(manifest)
            version = identity["version"]
            if not re.fullmatch(r"[0-9a-z.-]+", version):
                raise ValueError("Invalid version in live feed")
            for locale in manifest.get("localizedNotes", {}):
                if not re.fullmatch(r"[a-zA-Z0-9-]+", locale):
                    raise ValueError("Invalid locale in live feed")
                name = f"notes.{locale}.md"
                (directory / name).write_bytes(fetch(f"{origin}/releases/v{version}/{name}"))
            subprocess.run([
                release_bin, "verify-feed", "--feed-dir", directory, "--channel", channel,
                "--expected-id", app_id, "--expected-public-key", public_key,
            ], check=True, stdout=sys.stderr)
            build = identity["build"]
            if build is None and channel in ("stable", "beta") and manifest.get("package") is None:
                legacy = json.loads(fetch(f"{origin}/releases/v{version}/metadata.json"))
                if legacy["version"] != version:
                    raise ValueError(f"Invalid legacy build record for {version}")
                build = legacy["build"]
            kind = release_identity.release_channel(version, build)
            if channel == "nightly" and kind != "nightly":
                raise ValueError(f"Expected a Main preview on nightly, got {version}")
            live[channel] = {"version": version, "build": build, "commitSha": identity["commitSha"]}
    return live


def prepare(args):
    if args.ci_run_id:
        if args.channel != "nightly" or args.build or args.version:
            raise ValueError("Main previews derive their version and build from the published channels")
        if not preview_source.eligible(args.repo, args.repo_root, args.ci_run_id, args.sha):
            return None
    elif not args.version or not args.build or args.channel == "nightly":
        raise ValueError("Provide a CI run for previews or a version and build for a manual release")

    live = read_live(args.origin, args.release_bin, args.public_key, args.app_id)
    base_sha = base_kind = ""
    if args.ci_run_id:
        base = preview_source.baseline(args.repo_root, live, args.sha)
        if not base:
            return None
        base_sha, base_kind = base
    return release_identity.reserve(
        args.repo, live, args.channel, args.sha, args.version, args.build,
        args.ci_run_id, args.owner_run_id, base_sha, base_kind, origin=args.origin, dry_run=args.dry_run,
    )


def require_current(repo, root, candidate, owner):
    identity = effective_release_identity(candidate)
    version = identity["version"]
    build = identity["build"]
    sha = identity["commitSha"]
    channel = release_identity.release_channel(version, build)
    record = release_identity.lookup(repo, channel, sha, version)
    if channel != "nightly":
        if not record or record["build"] != build:
            raise ValueError(f"No matching build reservation for {version} at {sha}")
        return ""
    if (not record or not record["ciRunId"] or record["ownerRunId"] != owner
            or record["build"] != build):
        raise ValueError(f"No CI reservation for {version} at {sha}")
    origin = os.environ.get("UPDATES_ORIGIN", "").rstrip("/")
    if not origin or candidate.get("releasePage") != f"{origin}/releases/v{version}/index.html":
        raise ValueError("Main preview releasePage must match the update server and version")
    if not preview_source.eligible(repo, root, record["ciRunId"], sha):
        raise ValueError(f"{sha} is no longer the latest successful main push; discard {version}")
    return record["ciRunId"]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    live = commands.add_parser("live")
    plan = commands.add_parser("prepare")
    current = commands.add_parser("require-current")
    for cmd in (live, plan):
        cmd.add_argument("--origin", required=True)
        cmd.add_argument("--release-bin", required=True)
        cmd.add_argument("--public-key", required=True)
        cmd.add_argument("--app-id", default=APP_ID)
    lock = commands.add_parser("lock")
    unlock = commands.add_parser("unlock")
    for cmd in (lock, unlock):
        cmd.add_argument("--owner", required=True)
    for cmd in (plan, current, lock, unlock):
        cmd.add_argument("--repo", default=os.environ.get("GITHUB_REPOSITORY", "DangoVR/DangoFBT"))
    for cmd in (plan, current):
        cmd.add_argument("--repo-root", type=Path, default=Path.cwd())
    current.add_argument("manifest", type=Path, help="Already verified latest.json")
    current.add_argument("--owner-run-id", required=True)
    plan.add_argument("--channel", choices=("stable", "beta", "nightly"), required=True)
    plan.add_argument("--sha", required=True)
    plan.add_argument("--ci-run-id", default="")
    plan.add_argument("--owner-run-id", required=True)
    plan.add_argument("--version", default="")
    plan.add_argument("--build", type=int, default=0)
    plan.add_argument("--dry-run", action="store_true")
    args = parser.parse_args()
    if args.command in ("lock", "unlock"):
        release_identity.promotion_lock(args.repo, args.owner, args.command == "lock")
    elif args.command == "live":
        print(json.dumps(read_live(args.origin, args.release_bin, args.public_key, args.app_id)))
    elif args.command == "require-current":
        require_current(args.repo, args.repo_root, json.loads(args.manifest.read_bytes()), args.owner_run_id)
    else:
        print(json.dumps(prepare(args)))


if __name__ == "__main__":
    main()
