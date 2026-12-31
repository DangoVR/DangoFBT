"""Stage or publish an already verified release bundle on GitHub."""

import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
from pathlib import Path
from urllib.error import HTTPError
from urllib.parse import unquote, urlsplit
from urllib.request import urlopen

from release_identity import release_channel


REPO = "DangoVR/DangoFBT"
_RESERVED_BUNDLE_FILES = frozenset({"latest.json", "latest.json.sig", "metadata.json", "SHA256SUMS.txt"})
_HEX_64 = re.compile(r"[0-9a-f]{64}")


def github(path):
    with urlopen(f"https://api.github.com/repos/{REPO}/{path}", timeout=30) as response:
        return json.load(response)


def tag_commit(tag):
    target = github(f"git/ref/tags/{tag}")["object"]
    while target["type"] == "tag":
        target = github(f"git/tags/{target['sha']}")["object"]
    if target["type"] != "commit":
        raise ValueError(f"{tag} does not point to a commit")
    return target["sha"]


def _safe_url_filename(url, *, version=None, required_suffix=None, earlier_version=None):
    parsed = urlsplit(url)
    if parsed.query or parsed.fragment or "\\" in parsed.path or "\x00" in parsed.path:
        raise ValueError(f"Unsafe release URL: {url!r}")
    lower_raw = parsed.path.lower()
    if any(token in lower_raw for token in ("%2f", "%5c", "%2e", "%00")):
        raise ValueError(f"Encoded traversal or separator in release URL: {url!r}")
    decoded = unquote(parsed.path)
    if not decoded.startswith("/") or "\\" in decoded or "\x00" in decoded:
        raise ValueError(f"Invalid path in release URL: {url!r}")
    raw_segments = decoded.lstrip("/").split("/")
    if not raw_segments or any(seg in ("", ".", "..") for seg in raw_segments):
        raise ValueError(f"Unsafe path segment in release URL: {url!r}")
    name = raw_segments[-1]
    if name in _RESERVED_BUNDLE_FILES:
        raise ValueError(f"Release URL collides with reserved bundle file: {name!r}")
    if required_suffix and not name.lower().endswith(required_suffix):
        raise ValueError(f"Expected {required_suffix} filename in release URL, got {name!r}")
    if version is None:
        return name
    release_tag = f"v{version}"
    is_current = (
        (len(raw_segments) >= 3 and raw_segments[-3] == "releases" and raw_segments[-2] == release_tag)
        or (
            len(raw_segments) >= 4
            and raw_segments[-4] == "releases"
            and raw_segments[-3] == "download"
            and raw_segments[-2] == release_tag
        )
    )
    if is_current:
        return name
    if earlier_version is not None:
        earlier_tag = f"v{earlier_version}"
        is_earlier = (
            (
                len(raw_segments) >= 3
                and raw_segments[-3] == "releases"
                and raw_segments[-2] == earlier_tag
                and earlier_tag != release_tag
            )
            or (
                len(raw_segments) >= 4
                and raw_segments[-4] == "releases"
                and raw_segments[-3] == "download"
                and raw_segments[-2] == earlier_tag
                and earlier_tag != release_tag
            )
        )
        if is_earlier:
            return None
    raise ValueError(f"Release URL does not point into /releases/{release_tag}/: {url!r}")


def validate_abi_fingerprint(path):
    """Validate optional abi-fingerprint.json strictly to prevent smuggling arbitrary JSON."""
    if path.is_symlink() or not path.is_file():
        raise ValueError(f"abi-fingerprint.json must be a regular file: {path}")
    try:
        doc = json.loads(path.read_bytes())
    except (OSError, UnicodeDecodeError, json.JSONDecodeError) as exc:
        raise ValueError(f"Invalid abi-fingerprint.json JSON: {exc}") from exc
    if not isinstance(doc, dict) or set(doc.keys()) != {"nativeAbiSha256", "fileCount"}:
        raise ValueError("abi-fingerprint.json must contain only nativeAbiSha256 and fileCount")
    digest = doc["nativeAbiSha256"]
    count = doc["fileCount"]
    if not isinstance(digest, str) or not _HEX_64.fullmatch(digest):
        raise ValueError("abi-fingerprint.json nativeAbiSha256 must be a 64-character lowercase hex digest")
    if type(count) is not int or count < 1:
        raise ValueError("abi-fingerprint.json fileCount must be a positive integer")
    return doc


def effective_release_identity(manifest):
    """Return the effective release identity (Fast OTA package when newer, else Shell)."""
    package = manifest.get("package")
    if isinstance(package, dict) and package.get("version") and package.get("version") != manifest["version"]:
        pkg_sha = manifest.get("packageCommitSha")
        commit_sha = manifest.get("commitSha", "") if pkg_sha is None else pkg_sha
        return {
            "version": package["version"],
            "build": package.get("build"),
            "commitSha": commit_sha,
        }
    return {
        "version": manifest["version"],
        "build": manifest.get("build"),
        "commitSha": manifest.get("commitSha", ""),
    }


def release_metadata(manifest):
    """Return the signed release identity record for metadata.json."""
    identity = effective_release_identity(manifest)
    if identity["build"] is None or not identity["commitSha"]:
        raise ValueError("Manifest is missing signed build or commitSha")
    return {
        "id": manifest["id"],
        "version": identity["version"],
        "build": identity["build"],
        "commitSha": identity["commitSha"],
    }


def allowlisted_bundle_names(directory, manifest):
    """Derive the exact set of current-release files expected in a bundle or staging directory."""
    package = manifest.get("package")
    shell_version = manifest["version"]
    release_version = package["version"] if package is not None else shell_version
    is_fast_ota = package is not None and release_version != shell_version

    names = {"latest.json", "latest.json.sig"}
    for entry in manifest.get("localizedNotes", {}).values():
        names.add(_safe_url_filename(entry["url"], version=release_version if package is not None else None))
    if package is not None:
        names.add(_safe_url_filename(package["url"], version=release_version, required_suffix=".nshpkg"))
        for delta in package.get("deltas", []):
            names.add(_safe_url_filename(delta["url"], version=release_version, required_suffix=".delta"))
    for platform, asset in manifest["platforms"].items():
        if package is not None:
            if asset.get("sha256") is not None or platform == "android":
                asset_name = _safe_url_filename(
                    asset["url"],
                    version=release_version,
                    earlier_version=shell_version if is_fast_ota else None,
                )
                if asset_name is not None:
                    names.add(asset_name)
                    for delta in asset.get("deltas", []):
                        names.add(_safe_url_filename(delta["url"], version=release_version, required_suffix=".delta"))
                else:
                    for delta in asset.get("deltas", []):
                        delta_name = _safe_url_filename(
                            delta["url"],
                            version=release_version,
                            required_suffix=".delta",
                            earlier_version=shell_version,
                        )
                        if delta_name is not None:
                            raise ValueError(
                                f"Carried earlier platform {platform!r} must not place delta {delta_name!r} in v{release_version}"
                            )
        else:
            if asset.get("sha256") is not None or platform == "android":
                names.add(_safe_url_filename(asset["url"]))
            for delta in asset.get("deltas", []):
                names.add(_safe_url_filename(delta["url"], version=release_version, required_suffix=".delta"))
    for extra in (
        f"DangoFBT-{release_version}-linux-x86_64.flatpak",
        f"dangofbt-server-{release_version}-linux-x86_64.tar.gz",
        "abi-fingerprint.json",
    ):
        extra_path = directory / extra
        if extra_path.is_symlink():
            raise ValueError(f"Release extra file must not be a symlink: {extra}")
        if extra_path.is_file():
            if extra == "abi-fingerprint.json":
                validate_abi_fingerprint(extra_path)
            names.add(extra)
    return names


def write_sha256sums(bundle, manifest=None):
    """Write SHA256SUMS.txt directly from the shared allowlisted_bundle_names() allowlist."""
    bundle = Path(bundle)
    if manifest is None:
        manifest = json.loads((bundle / "latest.json").read_bytes())
    names = sorted(allowlisted_bundle_names(bundle, manifest))
    digests = {}
    lines = []
    for name in names:
        path = bundle / name
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"Missing required release file for SHA256SUMS.txt: {name}")
        with path.open("rb") as source:
            digest = hashlib.file_digest(source, "sha256").hexdigest()
        digests[name] = digest
        lines.append(f"{digest}  {name}\n")
    (bundle / "SHA256SUMS.txt").write_text("".join(lines), encoding="utf-8")
    return digests


def _parse_hex64(value, label, *, lowercase_only=False):
    if not isinstance(value, str):
        raise ValueError(f"{label} must be a 64-character hex SHA-256 digest")
    candidate = value if lowercase_only else value.lower()
    if not _HEX_64.fullmatch(candidate):
        kind = "lowercase hex" if lowercase_only else "hex"
        raise ValueError(f"{label} must be a 64-character {kind} SHA-256 digest")
    return candidate


def _parse_positive_size(value, label):
    if type(value) is not int or value <= 0:
        raise ValueError(f"{label} must be a positive integer")
    return value


def _expected_manifest_digests(manifest):
    """Return {filename: (sha256, size_or_none)} for current-release files declared in latest.json."""
    package = manifest.get("package")
    shell_version = manifest["version"]
    release_version = package["version"] if package is not None else shell_version
    is_fast_ota = package is not None and release_version != shell_version

    expected = {}

    def record(name, sha256_val, size_val, label, *, require_size=True):
        sha = _parse_hex64(sha256_val, f"{label}.sha256")
        size = _parse_positive_size(size_val, f"{label}.size") if require_size else None
        prev = expected.get(name)
        if prev is not None and prev != (sha, size):
            raise ValueError(f"Conflicting manifest declarations for {name!r}")
        expected[name] = (sha, size)

    for locale, entry in manifest.get("localizedNotes", {}).items():
        name = _safe_url_filename(entry["url"], version=release_version if package is not None else None)
        record(name, entry.get("sha256"), None, f"localizedNotes.{locale}", require_size=False)

    if package is not None:
        pkg_name = _safe_url_filename(package["url"], version=release_version, required_suffix=".nshpkg")
        record(pkg_name, package.get("sha256"), package.get("size"), "package")
        for idx, delta in enumerate(package.get("deltas", [])):
            delta_name = _safe_url_filename(delta["url"], version=release_version, required_suffix=".delta")
            record(delta_name, delta.get("sha256"), delta.get("size"), f"package.deltas[{idx}]")

    for platform, asset in manifest.get("platforms", {}).items():
        if package is not None:
            if asset.get("sha256") is not None or asset.get("size") is not None or platform == "android":
                asset_name = _safe_url_filename(
                    asset["url"],
                    version=release_version,
                    earlier_version=shell_version if is_fast_ota else None,
                )
                if asset_name is not None:
                    if asset.get("sha256") is not None or asset.get("size") is not None:
                        record(asset_name, asset.get("sha256"), asset.get("size"), f"platforms.{platform}")
                    for idx, delta in enumerate(asset.get("deltas", [])):
                        delta_name = _safe_url_filename(delta["url"], version=release_version, required_suffix=".delta")
                        record(delta_name, delta.get("sha256"), delta.get("size"), f"platforms.{platform}.deltas[{idx}]")
                else:
                    for delta in asset.get("deltas", []):
                        delta_name = _safe_url_filename(
                            delta["url"],
                            version=release_version,
                            required_suffix=".delta",
                            earlier_version=shell_version,
                        )
                        if delta_name is not None:
                            raise ValueError(
                                f"Carried earlier platform {platform!r} must not place delta {delta_name!r} in v{release_version}"
                            )
        else:
            if asset.get("sha256") is not None or asset.get("size") is not None:
                asset_name = _safe_url_filename(asset["url"])
                record(asset_name, asset.get("sha256"), asset.get("size"), f"platforms.{platform}")
            for idx, delta in enumerate(asset.get("deltas", [])):
                delta_name = _safe_url_filename(delta["url"], version=release_version, required_suffix=".delta")
                record(delta_name, delta.get("sha256"), delta.get("size"), f"platforms.{platform}.deltas[{idx}]")

    return expected


def verify_manifest_digests(directory, manifest):
    """Verify every current-release file on disk against the sha256 and size declared in latest.json."""
    directory = Path(directory)
    signed_abi = manifest.get("nativeAbiSha256")
    if signed_abi is not None:
        _parse_hex64(signed_abi, "nativeAbiSha256", lowercase_only=True)
        abi_path = directory / "abi-fingerprint.json"
        if abi_path.is_file() and not abi_path.is_symlink():
            doc = validate_abi_fingerprint(abi_path)
            if doc["nativeAbiSha256"] != signed_abi:
                raise ValueError(
                    f"abi-fingerprint.json nativeAbiSha256 {doc['nativeAbiSha256']} does not match signed latest.json {signed_abi}"
                )

    expected = _expected_manifest_digests(manifest)
    verified = {}
    for name, (expected_sha, expected_size) in sorted(expected.items()):
        path = directory / name
        if path.is_symlink() or not path.is_file():
            raise ValueError(f"Missing required release file declared in latest.json: {name}")
        actual_size = path.stat().st_size
        if expected_size is not None and actual_size != expected_size:
            raise ValueError(
                f"Size mismatch for {name}: on disk {actual_size} bytes, latest.json declares {expected_size} bytes"
            )
        with path.open("rb") as source:
            actual_sha = hashlib.file_digest(source, "sha256").hexdigest()
        if actual_sha != expected_sha:
            raise ValueError(
                f"SHA-256 mismatch for {name}: on disk {actual_sha}, latest.json declares {expected_sha}"
            )
        verified[name] = (actual_size, actual_sha)
    return verified


def stage_current_release_files(source_dir, bundle, manifest=None):
    """Stage only current-release allowlisted files from source_dir into bundle, plus metadata and SHA256SUMS.txt."""
    source_dir = Path(source_dir)
    bundle = Path(bundle)
    if manifest is None:
        manifest = json.loads((source_dir / "latest.json").read_bytes())
    names = sorted(allowlisted_bundle_names(source_dir, manifest))
    verify_manifest_digests(source_dir, manifest)
    bundle.mkdir(parents=True, exist_ok=True)
    same_dir = source_dir.resolve() == bundle.resolve()
    for name in names:
        src = source_dir / name
        if src.is_symlink() or not src.is_file():
            raise ValueError(f"Missing required release file in staging source: {name}")
        if not same_dir:
            shutil.copyfile(src, bundle / name)
    meta = release_metadata(manifest)
    (bundle / "metadata.json").write_bytes((json.dumps(meta, indent=2) + "\n").encode("utf-8"))
    write_sha256sums(bundle, manifest)
    return names


def bundle_files(bundle, manifest):
    meta = release_metadata(manifest)
    if (bundle / "metadata.json").read_bytes() != (json.dumps(meta, indent=2) + "\n").encode():
        raise ValueError("Release metadata differs from the signed identity")
    names = allowlisted_bundle_names(bundle, manifest)
    sums = {}
    for line in (bundle / "SHA256SUMS.txt").read_text().splitlines():
        digest, name = line.split(None, 1)
        if name in sums:
            raise ValueError(f"Duplicate checksum for {name}")
        sums[name] = digest
    entries = list(bundle.iterdir())
    if any(p.is_symlink() or not p.is_file() for p in entries):
        raise ValueError("Candidate bundle must contain only regular files")
    if sums.keys() != names or {p.name for p in entries} != names | {"metadata.json", "SHA256SUMS.txt"}:
        raise ValueError("Candidate files or checksums differ from the release allowlist")
    verify_manifest_digests(bundle, manifest)
    files = {}
    for path in entries:
        with path.open("rb") as source:
            digest = hashlib.file_digest(source, "sha256").hexdigest()
        if path.name in sums and sums[path.name] != digest:
            raise ValueError(f"Checksum mismatch for {path.name}")
        files[path.name] = (path.stat().st_size, digest)
    return files


def check_files(tag, release, files):
    uploaded = {asset["name"]: asset for asset in release["assets"]}
    if uploaded.keys() != files.keys() or len(uploaded) != len(release["assets"]):
        raise ValueError(f"Unexpected or missing attachments on {tag}")
    for name, (size, digest) in files.items():
        asset = uploaded[name]
        if asset["state"] != "uploaded" or asset["size"] != size or asset.get("digest") != f"sha256:{digest}":
            raise ValueError(f"Attachment differs from the candidate on {tag}: {name}")


def check_release(manifest, release, tag_sha, files):
    identity = effective_release_identity(manifest)
    tag = f"v{identity['version']}"
    if release["draft"] or not release["published_at"]:
        raise ValueError(f"Publish the draft release for {tag} before promotion")
    if release["tag_name"] != tag or release["html_url"] != manifest["releasePage"]:
        raise ValueError(f"Wrong release page for {tag}")
    if tag_sha != identity["commitSha"]:
        raise ValueError(f"{tag} points to {tag_sha}, not the signed source commit")
    if release["prerelease"] != ("-" in tag):
        raise ValueError(f"Incorrect prerelease flag for {tag}")
    check_files(tag, release, files)


def stage_or_publish(bundle, manifest, files, notes):
    identity = effective_release_identity(manifest)
    version = identity["version"]
    tag = f"v{version}"
    if "-main." in tag:
        raise ValueError("Main previews publish only to the update server")
    title = f"DangoFBT {version}"
    sha = identity["commitSha"]
    flags = ["--prerelease", "--latest=false"] if "-" in tag else ["--prerelease=false"]
    view = subprocess.run(["gh", "release", "view", tag, "--json", "databaseId,isDraft"], capture_output=True, text=True)
    if view.returncode:
        if not notes or "release not found" not in view.stderr.lower():
            raise ValueError(f"Cannot inspect {tag}: {view.stderr.strip()}")
        subprocess.run(["gh", "release", "create", tag, "--draft", *flags, "--target", sha,
                        "--title", title, "--notes-file", notes, *(bundle / name for name in files)], check=True)
        return True
    info = json.loads(view.stdout)
    if not info["isDraft"]:
        return False
    draft = json.loads(subprocess.check_output(["gh", "api", f"repos/{REPO}/releases/{info['databaseId']}"]))
    if not draft["draft"] or draft["tag_name"] != tag or draft["target_commitish"] != sha:
        raise ValueError(f"Wrong draft or source commit for {tag}")
    if notes:
        for asset in draft["assets"]:
            if asset["name"] not in files:
                subprocess.run(["gh", "api", "--method", "DELETE", f"repos/{REPO}/releases/assets/{asset['id']}"], check=True)
        subprocess.run(["gh", "release", "edit", tag, "--title", title, "--notes-file", notes, *flags], check=True)
        subprocess.run(["gh", "release", "upload", tag, "--clobber", *(bundle / name for name in files)], check=True)
        return True
    check_files(tag, draft, files)
    try:
        if tag_commit(tag) != sha:
            raise ValueError(f"Existing {tag} does not match the signed commit")
    except HTTPError as error:
        if error.code != 404:
            raise
    subprocess.run(["gh", "release", "edit", tag, "--draft=false", "--title", title, *flags], check=True)
    return False


def verify_page(bundle, publish=False, notes=None):
    manifest = json.loads((bundle / "latest.json").read_bytes())
    identity = effective_release_identity(manifest)
    version = identity["version"]
    channel = release_channel(version, identity["build"])
    if manifest.get("releasePage") != f"https://github.com/{REPO}/releases/tag/v{version}":
        raise ValueError("Expected the signed GitHub release page for this version")
    if publish and os.environ["TARGET_CHANNEL"] != channel:
        raise ValueError("Target channel does not match the signed release")
    files = bundle_files(bundle, manifest)
    tag = f"v{version}"
    if publish or notes:
        if os.environ.get("GITHUB_REPOSITORY") != REPO:
            raise ValueError(f"Releases must run in {REPO}")
        if stage_or_publish(bundle, manifest, files, notes):
            return
    page = manifest["releasePage"]
    with urlopen(page, timeout=30) as response:
        if response.status != 200 or response.url != page:
            raise ValueError(f"Release page not publicly accessible: {page}")
    check_release(manifest, github(f"releases/tags/{tag}"), tag_commit(tag), files)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("bundle", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--stage", type=Path)
    mode.add_argument("--publish", action="store_true")
    mode.add_argument(
        "--list-checksum-files",
        action="store_true",
        help="Print sorted allowlisted current-release filenames for SHA256SUMS.txt",
    )
    mode.add_argument(
        "--finalize-bundle",
        action="store_true",
        help="Write metadata.json and SHA256SUMS.txt from the shared allowlist and verify bundle integrity",
    )
    args = parser.parse_args()
    if args.list_checksum_files:
        manifest = json.loads((args.bundle / "latest.json").read_bytes())
        for name in sorted(allowlisted_bundle_names(args.bundle, manifest)):
            print(name)
    elif args.finalize_bundle:
        manifest = json.loads((args.bundle / "latest.json").read_bytes())
        stage_current_release_files(args.bundle, args.bundle, manifest)
        bundle_files(args.bundle, manifest)
    else:
        verify_page(args.bundle, args.publish, args.stage)
