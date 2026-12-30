import base64
from datetime import UTC, datetime
import json
import re
import subprocess
from urllib.error import HTTPError
from urllib.request import urlopen


_REF = "heads/release-builds"
_SHA = re.compile(r"[a-f0-9]{40}")
_VERSION = re.compile(
    r"([1-9][0-9])\.([1-9]|1[0-2])\.(0|[1-9][0-9]*)"
    r"(?:-(beta|main)\.([1-9][0-9]*))?"
)


def _parse(version):
    match = _VERSION.fullmatch(version)
    if not match:
        raise ValueError(f"invalid release version: {version}")
    year, month, patch, kind, n = match.groups()
    core = int(year), int(month), int(patch)
    counter = int(n or 0)
    if core[2] > 65535 or counter >= 2**64 or (kind == "main" and counter > 65535):
        raise ValueError(f"invalid release version: {version}")
    return core, kind or "stable", counter


def _build(value):
    if type(value) is not int or not 1 <= value <= 65535:
        raise ValueError(f"build must be in 1..65535, got {value!r}")
    return value


def release_channel(version, build):
    _, kind, counter = _parse(version)
    _build(build)
    if kind == "main" and counter != build:
        raise ValueError(f"Invalid release version {version!r} for build {build}")
    return "nightly" if kind == "main" else kind


def _preview_prefix(live, now):
    core = (now.year % 100, now.month, 0)
    for feed in live.values():
        current, kind, _ = _parse(feed["version"])
        if kind == "stable":
            current = (*current[:2], current[2] + 1)
        core = max(core, current)
    if core[2] > 65535:
        raise ValueError("monthly patch counter exhausted")
    return f"{core[0]}.{core[1]}.{core[2]}-main."


def _superseded(version, live):
    core, kind, counter = _parse(version)
    for feed in live.values():
        current, track, n = _parse(feed["version"])
        if track == "stable" and current >= core:
            return True
        if kind == track == "beta" and (current > core or n >= counter):
            return True
    return False


class _ApiError(RuntimeError):
    def __init__(self, detail):
        super().__init__(detail)
        status = re.search(r"\(HTTP ([0-9]+)\)", detail)
        self.status = int(status[1]) if status else None


def _api(repo, endpoint, method="GET", data=None):
    args = ["gh", "api", f"repos/{repo}/{endpoint}", "--method", method]
    if data is not None:
        args.extend(["--input", "-"])
    result = subprocess.run(args, input=json.dumps(data) if data is not None else None,
                            text=True, capture_output=True)
    if result.returncode:
        raise _ApiError(result.stderr.strip())
    return json.loads(result.stdout)


def _head(repo):
    try:
        return _api(repo, f"git/ref/{_REF}")["object"]["sha"]
    except _ApiError as error:
        if error.status != 404:
            raise
        return None


def _read(repo, head, path):
    file = _api(repo, f"contents/{path}?ref={head}")
    return json.loads(base64.b64decode(file["content"]))


def _path(channel, sha, version):
    if not _SHA.fullmatch(sha):
        raise ValueError("expected a full release commit SHA")
    kind = _parse(version)[1] if version else "main"
    if kind == "main" and channel == "nightly":
        return f"nightly/{sha}.json"
    if kind != channel or channel not in ("stable", "beta"):
        raise ValueError(f"version {version!r} does not match {channel}")
    return f"{channel}/{sha}-{version}.json"


def _preview_published(origin, version):
    url = f"{origin.rstrip('/')}/releases/v{version}/latest.json"
    try:
        with urlopen(url, timeout=30):
            return True
    except HTTPError as error:
        if error.code != 404:
            raise
        return False


def _published(repo, version):
    try:
        return not _api(repo, f"releases/tags/v{version}")["draft"]
    except _ApiError as error:
        if error.status != 404:
            raise
        return False


def _optional(repo, head, path):
    if not head:
        return None
    try:
        return _read(repo, head, path)
    except _ApiError as error:
        if error.status != 404:
            raise
        return None


def _existing(repo, head, path):
    item = _optional(repo, head, path)
    if item is None:
        return None
    if _path(item["channel"], item["commitSha"], item["version"]) != path:
        raise ValueError(f"reservation does not match {path}")
    release_channel(item["version"], item["build"])
    return item


def lookup(repo, channel, sha, version):
    path = _path(channel, sha, version)
    head = _head(repo)
    if channel == "nightly" and _optional(repo, head, f"manual/{sha}.json"):
        return None
    item = _existing(repo, head, path)
    if item and version and item["version"] != version:
        return None
    return item


def _append(repo, head, message, files):
    tree = {"tree": [
        {"path": name, "type": "blob", "mode": "100644", "content": json.dumps(value) + "\n"}
        for name, value in files.items()
    ]}
    if head:
        tree["base_tree"] = _api(repo, f"git/commits/{head}")["tree"]["sha"]
    commit = _api(repo, "git/commits", "POST", {
        "message": message,
        "tree": _api(repo, "git/trees", "POST", tree)["sha"],
        "parents": [head] if head else [],
    })
    if head:
        _api(repo, f"git/refs/{_REF}", "PATCH", {"sha": commit["sha"], "force": False})
    else:
        _api(repo, "git/refs", "POST", {"ref": f"refs/{_REF}", "sha": commit["sha"]})


def _revisions(repo):
    head = _head(repo)
    for _ in range(8):
        yield head
        latest = _head(repo)
        if latest == head:
            raise RuntimeError("GitHub rejected the release-builds update without a concurrent write")
        head = latest
    raise RuntimeError("release-builds kept changing; retry the release")


def _try_append(repo, head, message, files):
    try:
        _append(repo, head, message, files)
        return True
    except _ApiError as error:
        if error.status not in (409, 422):
            raise
        return False


def promotion_lock(repo, owner, acquire):
    if not owner:
        raise ValueError("Missing promotion owner")
    for head in _revisions(repo):
        if not head:
            raise ValueError("No builds reserved on release-builds")
        held = _optional(repo, head, "promotion.json")
        if (acquire and held) or (not acquire and owner != held):
            raise ValueError(f"Promotion lock belongs to {held!r}, requested by {owner!r}")
        action = "Lock" if acquire else "Unlock"
        if _try_append(repo, head, f"{action} promotion for {owner}", {"promotion.json": owner if acquire else ""}):
            return


def reserve(repo, live, channel, sha, version, build, ci_run_id, owner_run_id,
            base_sha, base_kind, *, origin, dry_run=False):
    path = _path(channel, sha, version)
    if version:
        if release_channel(version, build) == "nightly" or ci_run_id:
            raise ValueError("preview versions are allocated automatically")
        if _superseded(version, live) or _published(repo, version):
            return None
    elif build != 0 or not ci_run_id:
        raise ValueError("automatic previews require a CI run and build 0")
    elif any(feed["commitSha"] == sha for feed in live.values()):
        return None

    now = datetime.now(UTC)
    highest = max((_build(feed["build"]) for feed in live.values()), default=0)
    manual = f"manual/{sha}.json"
    for head in _revisions(repo):
        if not version and _optional(repo, head, manual):
            return None
        existing = _existing(repo, head, path)
        if existing:
            if not version:
                if existing["build"] <= highest or _preview_published(origin, existing["version"]):
                    return None
                return existing
            if existing["build"] > highest or existing["ownerRunId"] == owner_run_id:
                return existing
        reserved = _build(_read(repo, head, "build.json")) if head else 0
        number = _build(max(build, highest + 1, reserved + 1))
        item = {
            "channel": channel, "commitSha": sha,
            "version": version or f"{_preview_prefix(live, now)}{number}",
            "build": number, "buildTimeUtc": now.strftime("%Y-%m-%dT%H:%M:%SZ"),
            "ciRunId": ci_run_id, "ownerRunId": owner_run_id,
            "baseSha": base_sha, "baseKind": base_kind,
        }
        if dry_run:
            return item
        files = {"build.json": number, path: item}
        if version:
            files[manual] = path
        if _try_append(repo, head, f"Reserve build {number} for {item['version']}", files):
            return item
