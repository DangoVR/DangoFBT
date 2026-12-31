#!/usr/bin/env bash
# Packages DangoFBT for Linux or macOS.
# Linux bundles the SteamVR driver and dashboard overlay.
#
# Usage:
#   scripts/package.sh [--target linux|macos] [--format tar|deb|rpm|appimage|flatpak]
#                      [--arch arm64|x86_64|universal]
#                      [--out <dir>] [--require-updater]
#                      [--bundled-extensions-dir <dir>]
#                      [--sign <identity>] [--notarize] [--dmg] [--zip]
#                      [--gpg-sign <key-id>]
#
# Optional environment:
#   DANGOFBT_OPENVR_LIB=/path/to/libopenvr_api.so   stage OpenVR runtime alongside DangoFBT
#   DANGOFBT_BUNDLED_EXTENSIONS_DIR=/path/to/dir    stage signed dev.dangovr.dangofbt.*.nshpkg extensions
#   DANGOFBT_UPDATER_PUBLIC_KEY=<32B base64>        override nsh.json updater.publicKey
#   DANGOFBT_UPDATER_URL=<https-url>                override stable updater feed URL
#   DANGOFBT_UPDATER_BETA_URL=<https-url>           override beta updater feed URL
#   DANGOFBT_UPDATER_NIGHTLY_URL=<https-url>        override nightly updater feed URL
#   DANGOFBT_MACOS_SIGN_IDENTITY=<identity>         default macOS signing identity (default: -)
#   DANGOFBT_MACOS_NOTARY_PROFILE=<profile>         keychain profile for xcrun notarytool
#   DANGOFBT_MACOS_APPLE_ID / APPLE_ID              Apple ID for xcrun notarytool
#   DANGOFBT_MACOS_TEAM_ID / APPLE_TEAM_ID          Apple Team ID for xcrun notarytool
#   DANGOFBT_MACOS_APP_PASSWORD / APPLE_APP_SPECIFIC_PASSWORD
#                                                   App-specific password for xcrun notarytool
#   DANGOFBT_FLATPAK_GPG_SIGN=<key-id>              GPG key ID for flatpak build-export
set -euo pipefail

step() { printf '\n\033[1m== %s\033[0m\n' "$*"; }

_PACKAGE_WORK_DIR=""
cleanup_work_dir() {
  if [ -n "${_PACKAGE_WORK_DIR:-}" ] && [ -d "$_PACKAGE_WORK_DIR" ]; then
    rm -rf "$_PACKAGE_WORK_DIR"
  fi
}

patch_app_json() {
  local app_json="$1"
  local nsh_json="$2"
  python3 - "$app_json" "$nsh_json" <<'PY'
import json
import sys
from pathlib import Path


def fail(msg: str) -> None:
    print(f"error: {msg}", file=sys.stderr)
    sys.exit(1)


app_json_path = Path(sys.argv[1])
nsh_json_path = Path(sys.argv[2])

if not app_json_path.is_file():
    fail(f"missing app.json: {app_json_path}")

manifest = json.loads(nsh_json_path.read_text(encoding="utf-8"))
app_id = manifest.get("id")
if not isinstance(app_id, str) or not app_id.strip():
    fail(f"{nsh_json_path}: missing valid id")

build_raw = manifest.get("build")
if isinstance(build_raw, bool) or not isinstance(build_raw, int) or not (1 <= build_raw <= 65535):
    fail(f"{nsh_json_path}: invalid integer build {build_raw!r} (expected 1..65535)")

app_data = json.loads(app_json_path.read_text(encoding="utf-8"))
if not isinstance(app_data, dict):
    fail(f"{app_json_path}: expected JSON object")

app_data["id"] = app_id
app_data["build"] = build_raw
rendered = json.dumps(app_data, separators=(",", ":"))
if not app_json_path.exists() or app_json_path.read_text(encoding="utf-8") != rendered:
    app_json_path.write_text(rendered, encoding="utf-8")
PY
}

write_updater_config() {
  local nsh_json="$1"
  local out_path="$2"
  local require_updater="${3:-0}"
  python3 - "$nsh_json" "$out_path" "$require_updater" <<'PY'
import base64
import json
import os
import re
import sys
from pathlib import Path

DEFAULT_STABLE_URL = "https://updates.dangovr.dev/dangofbt/stable/latest.json"
DEFAULT_BETA_URL = "https://updates.dangovr.dev/dangofbt/beta/latest.json"
DEFAULT_NIGHTLY_URL = "https://updates.dangovr.dev/dangofbt/nightly/latest.json"
CHANNEL_RE = re.compile(r"^[A-Za-z0-9._-]+$")


def fail(msg: str) -> None:
    print(f"error: {msg}", file=sys.stderr)
    sys.exit(1)


def validate_key32(value: str, field: str) -> str:
    trimmed = value.strip()
    if not trimmed or any(ch.isspace() for ch in trimmed):
        fail(f"invalid {field}: expected 32 bytes of base64")
    try:
        raw = base64.b64decode(trimmed, validate=True)
    except Exception:
        fail(f"invalid {field}: expected 32 bytes of base64")
    if len(raw) != 32:
        fail(f"invalid {field}: expected 32 bytes of base64, got {len(raw)} bytes")
    return trimmed


def validate_url(url: str, field: str) -> str:
    trimmed = url.strip()
    if "://" not in trimmed:
        fail(f"invalid {field} {url!r}: expected https:// URL (or loopback http:// for local tests)")
    scheme, rest = trimmed.split("://", 1)
    scheme = scheme.lower()
    end = len(rest)
    for sep in ("/", "?", "#"):
        pos = rest.find(sep)
        if pos != -1 and pos < end:
            end = pos
    authority = rest[:end].lower()
    if not scheme or not authority or "\\" in authority:
        fail(f"invalid {field} {url!r}: malformed authority")
    if "@" in authority:
        fail(f"invalid {field} {url!r}: URL must not carry credentials")

    if authority.startswith("["):
        close = authority.find("]")
        if close <= 1 or "[" in authority[1:close]:
            fail(f"invalid {field} {url!r}: malformed IPv6 host")
        host = authority[: close + 1]
        tail = authority[close + 1 :]
        if tail:
            if not tail.startswith(":"):
                fail(f"invalid {field} {url!r}: malformed port")
            port_str = tail[1:]
        else:
            port_str = ""
    else:
        if "[" in authority or "]" in authority:
            fail(f"invalid {field} {url!r}: malformed host")
        if ":" in authority:
            host, port_str = authority.split(":", 1)
        else:
            host, port_str = authority, ""

    if not host:
        fail(f"invalid {field} {url!r}: empty host")
    if port_str:
        if not port_str.isdigit() or not (0 <= int(port_str) <= 65535):
            fail(f"invalid {field} {url!r}: invalid port {port_str!r}")

    loopback = scheme == "http" and host in {"127.0.0.1", "localhost", "[::1]"}
    if scheme != "https" and not loopback:
        fail(f"invalid {field} {url!r}: expected https:// URL (or loopback http:// for local tests)")
    return trimmed


def validate_roots_block(block: object, name: str) -> None:
    if not isinstance(block, dict):
        fail(f"{name}: expected JSON object")
    roots = block.get("roots")
    if not isinstance(roots, list) or not roots:
        fail(f"{name}.roots: expected at least one 32-byte base64 root key")
    for idx, root in enumerate(roots):
        if not isinstance(root, str):
            fail(f"{name}.roots[{idx}]: expected base64 string")
        validate_key32(root, f"{name}.roots[{idx}]")


def parse_optional_bool(obj: dict, key: str, field: str) -> bool:
    if key not in obj:
        return False
    val = obj[key]
    if not isinstance(val, bool):
        fail(f"invalid {field}: expected boolean true/false, got {val!r}")
    return val


nsh_json_path = Path(sys.argv[1])
out_arg = sys.argv[2]
require_updater = sys.argv[3] == "1"

manifest = json.loads(nsh_json_path.read_text(encoding="utf-8"))
app_id = manifest.get("id")
app_name = manifest.get("name")
version = manifest.get("version")
build_raw = manifest.get("build")
if not app_id or not app_name or not version:
    fail(f"{nsh_json_path}: missing required id, name, or version")
if isinstance(build_raw, bool) or not isinstance(build_raw, int) or not (1 <= build_raw <= 65535):
    fail(f"{nsh_json_path}: invalid integer build {build_raw!r} (expected 1..65535)")

updater_block = manifest.get("updater")
if updater_block is not None and not isinstance(updater_block, dict):
    fail(f"{nsh_json_path}: updater must be a JSON object")
updater_block = updater_block or {}

extensions_block = manifest.get("extensions")
packages_block = updater_block.get("packages")

env_key = os.environ.get("DANGOFBT_UPDATER_PUBLIC_KEY", "").strip()
cfg_key = str(updater_block.get("publicKey") or "").strip()
public_key = env_key or cfg_key

updater_source = updater_block.get("source")
allow_http = parse_optional_bool(updater_block, "allowHttp", "updater.allowHttp")
if allow_http and updater_source != "runtime":
    fail("updater.allowHttp=true is only permitted when updater.source='runtime'")
if updater_source == "runtime" and not public_key:
    fail("updater.source='runtime' requires a valid updater publicKey")

if extensions_block is not None:
    validate_roots_block(extensions_block, "extensions")
    if extensions_block.get("source") == "runtime" and not public_key:
        fail("extensions.source='runtime' requires a valid updater publicKey")
if packages_block is not None:
    validate_roots_block(packages_block, "packages")
    pkg_source = packages_block.get("source")
    pkg_allow_http = parse_optional_bool(packages_block, "allowHttp", "packages.allowHttp")
    if pkg_allow_http and pkg_source != "runtime":
        fail("packages.allowHttp=true is only permitted when packages.source='runtime'")
    if pkg_source == "runtime" and not public_key:
        fail("packages.source='runtime' requires a valid updater publicKey")

out_path = None if out_arg == "-" else Path(out_arg)

if not public_key:
    if require_updater:
        fail("missing updater public key (--require-updater requires DANGOFBT_UPDATER_PUBLIC_KEY or nsh.json updater.publicKey)")
    if extensions_block is not None:
        ext_only = {
            "id": app_id,
            "name": app_name,
            "version": version,
            "build": build_raw,
            "extensions": extensions_block,
        }
        if out_path is not None:
            out_path.parent.mkdir(parents=True, exist_ok=True)
            out_path.write_text(json.dumps(ext_only, separators=(",", ":")), encoding="utf-8")
    elif out_path is not None and out_path.exists():
        out_path.unlink()
    sys.exit(0)

validated_key = validate_key32(public_key, "publicKey")

env_url = os.environ.get("DANGOFBT_UPDATER_URL", "").strip()
cfg_url = str(updater_block.get("url") or "").strip()
feed_url = validate_url(env_url or cfg_url or DEFAULT_STABLE_URL, "url")

channels = {}
cfg_channels = updater_block.get("channels")
if cfg_channels is not None:
    if not isinstance(cfg_channels, dict):
        fail("updater.channels must be a JSON object")
    for k, v in cfg_channels.items():
        if v is not None and str(v).strip():
            channels[str(k)] = str(v).strip()

env_beta = os.environ.get("DANGOFBT_UPDATER_BETA_URL", "").strip()
if env_beta:
    channels["beta"] = env_beta
elif not channels.get("beta"):
    channels["beta"] = DEFAULT_BETA_URL

env_nightly = os.environ.get("DANGOFBT_UPDATER_NIGHTLY_URL", "").strip()
if env_nightly:
    channels["nightly"] = env_nightly
elif not channels.get("nightly"):
    channels["nightly"] = DEFAULT_NIGHTLY_URL

validated_channels = {}
for ch_name, ch_url in channels.items():
    if not CHANNEL_RE.match(ch_name):
        fail(f"invalid updater channel name {ch_name!r}")
    validated_channels[ch_name] = validate_url(ch_url, f"channels.{ch_name}")

config = {
    "id": app_id,
    "name": app_name,
    "version": version,
    "build": build_raw,
    "url": feed_url,
    "channels": validated_channels,
    "publicKey": validated_key,
}
if updater_source:
    config["source"] = updater_source
if allow_http:
    config["allowHttp"] = True
if packages_block is not None:
    config["packages"] = packages_block
if extensions_block is not None:
    config["extensions"] = extensions_block

if out_path is not None:
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(json.dumps(config, separators=(",", ":")), encoding="utf-8")
PY
}

stage_bundled_extensions() {
  local assets_dir="$1"
  local src_dir="${2:-}"
  python3 - "$assets_dir" "$src_dir" <<'PY'
import os
import re
import shutil
import stat
import sys
from pathlib import Path

STEM_RE = re.compile(r"^dev\.dangovr\.dangofbt\.[A-Za-z0-9._-]+$")


def fail(msg: str) -> None:
    print(f"error: {msg}", file=sys.stderr)
    sys.exit(1)


assets_arg = sys.argv[1]
src_raw = sys.argv[2].strip()
dest_dir = None if assets_arg == "-" else Path(assets_arg) / "bundled-extensions"

if dest_dir is not None:
    if dest_dir.is_symlink() or dest_dir.is_file():
        dest_dir.unlink()
    elif dest_dir.exists():
        shutil.rmtree(dest_dir)

if not src_raw:
    sys.exit(0)

src_dir = Path(src_raw)
try:
    src_st = os.lstat(src_dir)
except FileNotFoundError:
    fail(f"bundled extensions directory not found: {src_dir}")
if stat.S_ISLNK(src_st.st_mode):
    fail(f"bundled extensions directory must not be a symlink: {src_dir}")
if not stat.S_ISDIR(src_st.st_mode):
    fail(f"bundled extensions path is not a directory: {src_dir}")

entries = sorted(os.listdir(src_dir))
pkgs: list[Path] = []
for name in entries:
    entry = src_dir / name
    st = os.lstat(entry)
    if stat.S_ISLNK(st.st_mode):
        fail(f"bundled extensions directory must not contain symlink: {name}")
    if not stat.S_ISREG(st.st_mode):
        fail(f"bundled extensions directory must contain only regular .nshpkg files: {name}")
    if not name.endswith(".nshpkg"):
        fail(f"unexpected file in bundled extensions directory (expected *.nshpkg): {name}")
    stem = name[: -len(".nshpkg")]
    if not STEM_RE.fullmatch(stem) or ".." in stem or stem.endswith("."):
        fail(
            f"invalid bundled extension filename {name!r}: "
            "stem must match ^dev\\.dangovr\\.dangofbt\\.[A-Za-z0-9._-]+$ without '..' or trailing '.'"
        )
    if st.st_size < 4:
        fail(f"bundled extension package is empty or truncated: {name}")
    with open(entry, "rb") as fh:
        magic = fh.read(4)
    if magic != b"NSHP":
        fail(f"invalid bundled extension package magic in {name!r} (expected ASCII 'NSHP')")
    pkgs.append(entry)

if not pkgs:
    fail(f"bundled extensions directory contains no *.nshpkg files: {src_dir}")

if dest_dir is not None:
    dest_dir.mkdir(parents=True, exist_ok=True)
    for pkg in pkgs:
        dest = dest_dir / pkg.name
        shutil.copyfile(pkg, dest)
        os.chmod(dest, 0o644)
        print(f"staged bundled extension: {dest}")
PY
}

write_standalone_inventory() {
  local app_dir="$1"
  local nsh_json="$2"
  local platform="$3"
  python3 - "$app_dir" "$nsh_json" "$platform" <<'PY'
import json
import os
import stat
import sys
from pathlib import Path

INVENTORY_REL = "nsh/assets/standalone-inventory.json"
root = Path(sys.argv[1])
manifest = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))
platform = sys.argv[3]

build_raw = manifest.get("build")
if isinstance(build_raw, bool) or not isinstance(build_raw, int) or not (1 <= build_raw <= 65535):
    sys.exit(f"error: invalid integer build {build_raw!r} in {sys.argv[2]} (expected 1..65535)")

files = set()
for dirpath, dirnames, filenames in os.walk(root, followlinks=False):
    cur = Path(dirpath)
    for dname in dirnames:
        dpath = cur / dname
        if dpath.is_symlink():
            rel = dpath.relative_to(root).as_posix()
            sys.exit(f"error: standalone archive must not contain symlink directory: {rel}")
    for fname in filenames:
        fpath = cur / fname
        rel = fpath.relative_to(root).as_posix()
        st = os.lstat(fpath)
        if stat.S_ISLNK(st.st_mode):
            sys.exit(f"error: standalone archive must not contain symlink: {rel}")
        if not stat.S_ISREG(st.st_mode):
            sys.exit(f"error: standalone archive must not contain non-regular file: {rel}")
        files.add(rel)

files.add(INVENTORY_REL)

inventory = {
    "schemaVersion": 1,
    "distribution": "standalone",
    "platform": platform,
    "appId": manifest["id"],
    "version": manifest["version"],
    "build": build_raw,
    "files": sorted(files),
}

out_path = root / INVENTORY_REL
out_path.parent.mkdir(parents=True, exist_ok=True)
out_path.write_text(json.dumps(inventory, separators=(",", ":")), encoding="utf-8")
PY
}

verify_linux_stage() {
  local stage_dir="$1"
  local nsh_json="$2"
  python3 - "$stage_dir" "$nsh_json" <<'PY'
import json
import os
import stat
import sys
from pathlib import Path

root = Path(sys.argv[1])
manifest_src = json.loads(Path(sys.argv[2]).read_text(encoding="utf-8"))

app_json_path = root / "nsh" / "app.json"
if not app_json_path.is_file():
    sys.exit(f"Missing staged app.json: {app_json_path}")
app_json = json.loads(app_json_path.read_text(encoding="utf-8"))
if app_json.get("id") != manifest_src.get("id"):
    sys.exit(f"Staged app.json id {app_json.get('id')!r} != canonical {manifest_src.get('id')!r}")
if app_json.get("build") != manifest_src.get("build"):
    sys.exit(f"Staged app.json build {app_json.get('build')!r} != {manifest_src.get('build')!r}")

manifest_path = root / "dashboard.vrmanifest"
if not manifest_path.is_file():
    sys.exit(f"Missing SteamVR dashboard manifest: {manifest_path}")

app = json.loads(manifest_path.read_bytes())["applications"][0]
binary = root / app["binary_path_linux"]
if not binary.is_file() or not os.access(binary, os.X_OK):
    sys.exit(f"Missing or non-executable SteamVR binary: {binary}")

actions = root / app["action_manifest_path"]
if not actions.is_file():
    sys.exit(f"Missing SteamVR action manifest: {actions}")
bindings = json.loads(actions.read_bytes())["default_bindings"]
for path in [root / app["image_path"], *(actions.parent / b["binding_url"] for b in bindings)]:
    if not path.is_file():
        sys.exit(f"Missing SteamVR resource: {path}")

for exe_rel in (
    app["binary_path_linux"],
    "steamvr-driver.sh",
    "drivers/dangofbt/bin/linux64/driver_dangofbt.so",
):
    exe_path = root / exe_rel
    if not exe_path.is_file():
        sys.exit(f"Missing Linux executable/library: {exe_path}")
    mode = stat.S_IMODE(exe_path.stat().st_mode)
    if (mode & 0o755) != 0o755:
        sys.exit(f"Expected mode 0755 on {exe_path}, got {oct(mode)}")

driver_manifest = root / "drivers/dangofbt/driver.vrdrivermanifest"
if not driver_manifest.is_file():
    sys.exit(f"Missing OpenVR driver manifest: {driver_manifest}")
for model in ("virtual_tracker", "wifi_tracker", "hid_tracker"):
    for ext in ("obj", "mtl", "png"):
        res = root / f"drivers/dangofbt/resources/rendermodels/{model}/{model}.{ext}"
        if not res.is_file() or res.stat().st_size == 0:
            sys.exit(f"Missing OpenVR render model resource: {res}")
PY
}

linux_platform_key() {
  case "$(uname -m)" in
    x86_64 | amd64) echo "linux-x86_64" ;;
    aarch64 | arm64) echo "linux-aarch64" ;;
    *) echo "linux-$(uname -m)" ;;
  esac
}

main() {
  local repo_root
  repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  cd "$repo_root"

  local target=""
  local format=""
  local macos_arch=""
  local out_dir=".nsh/out"
  local require_updater=0
  local bundled_extensions_dir="${DANGOFBT_BUNDLED_EXTENSIONS_DIR:-}"
  local sign_identity=""
  local sign_explicit=0
  local notarize=0
  local make_dmg=0
  local make_zip=0
  local gpg_sign=""
  local gpg_sign_explicit=0

  while [ "$#" -gt 0 ]; do
    case "$1" in
      --target)
        [ "$#" -ge 2 ] || { echo "--target requires a value" >&2; exit 2; }
        target="$2"
        shift 2
        ;;
      --format)
        [ "$#" -ge 2 ] || { echo "--format requires a value" >&2; exit 2; }
        format="$2"
        shift 2
        ;;
      --arch)
        [ "$#" -ge 2 ] || { echo "--arch requires a value" >&2; exit 2; }
        macos_arch="$2"
        shift 2
        ;;
      --out)
        [ "$#" -ge 2 ] || { echo "--out requires a value" >&2; exit 2; }
        out_dir="$2"
        shift 2
        ;;
      --require-updater)
        require_updater=1
        shift
        ;;
      --bundled-extensions-dir)
        [ "$#" -ge 2 ] || { echo "--bundled-extensions-dir requires a value" >&2; exit 2; }
        bundled_extensions_dir="$2"
        shift 2
        ;;
      --sign)
        [ "$#" -ge 2 ] || { echo "--sign requires a value" >&2; exit 2; }
        sign_identity="$2"
        sign_explicit=1
        shift 2
        ;;
      --notarize)
        notarize=1
        shift
        ;;
      --dmg)
        make_dmg=1
        shift
        ;;
      --zip)
        make_zip=1
        shift
        ;;
      --gpg-sign)
        [ "$#" -ge 2 ] || { echo "--gpg-sign requires a value" >&2; exit 2; }
        gpg_sign="$2"
        gpg_sign_explicit=1
        shift 2
        ;;
      -h | --help)
        sed -n '2,24p' "${BASH_SOURCE[0]}"
        exit 0
        ;;
      *)
        echo "unknown argument: $1" >&2
        exit 2
        ;;
    esac
  done

  if [ -z "$target" ]; then
    case "$(uname -s)" in
      Darwin) target=macos ;;
      Linux) target=linux ;;
      *)
        echo "no Unix package target for $(uname -s); use scripts/package-windows.ps1 on Windows" >&2
        exit 1
        ;;
    esac
  fi

  case "$target" in
    linux | macos) ;;
    *)
      echo "unsupported target: $target (expected linux or macos)" >&2
      exit 2
      ;;
  esac

  if [ "$target" != macos ] && { [ "$sign_explicit" -eq 1 ] || [ "$notarize" -eq 1 ] || [ "$make_dmg" -eq 1 ] || [ "$make_zip" -eq 1 ] || [ -n "$macos_arch" ]; }; then
    echo "--arch, --sign, --notarize, --dmg, and --zip are only supported for --target macos" >&2
    exit 2
  fi

  if [ -n "$macos_arch" ]; then
    case "$macos_arch" in
      arm64 | x86_64 | universal) ;;
      *)
        echo "unsupported macOS arch: $macos_arch (expected arm64, x86_64, or universal)" >&2
        exit 2
        ;;
    esac
  fi

  if [ -n "$format" ] && [ "$format" != "tar" ]; then
    if [ "$target" != "linux" ]; then
      echo "--format $format is only supported for --target linux" >&2
      exit 2
    fi
    case "$format" in
      deb | rpm | appimage | flatpak) ;;
      *)
        echo "unsupported Linux package format: $format (expected tar, deb, rpm, appimage, or flatpak)" >&2
        exit 2
        ;;
    esac
  fi

  if [ "$gpg_sign_explicit" -eq 1 ] && { [ "$target" != "linux" ] || [ "$format" != "flatpak" ]; }; then
    echo "--gpg-sign is only supported for --target linux --format flatpak" >&2
    exit 2
  fi
  if [ -z "$gpg_sign" ] && [ "$format" = "flatpak" ]; then
    gpg_sign="${DANGOFBT_FLATPAK_GPG_SIGN:-}"
  fi

  if [ -n "$bundled_extensions_dir" ]; then
    bundled_extensions_dir="$(python3 -c 'import os, sys; print(os.path.abspath(sys.argv[1]))' "$bundled_extensions_dir")"
  fi

  # Validate updater configuration, nsh.json build number, and optional bundled extensions early before compiling.
  write_updater_config "$repo_root/nsh.json" "-" "$require_updater"
  stage_bundled_extensions "-" "$bundled_extensions_dir"

  local macos_sign=""
  local notary_args=()
  if [ "$target" = macos ]; then
    macos_sign="${sign_identity:-${DANGOFBT_MACOS_SIGN_IDENTITY:--}}"
    if [ "$notarize" -eq 1 ]; then
      if [ -z "$macos_sign" ] || [ "$macos_sign" = "-" ]; then
        echo "--notarize requires a Developer ID signing identity (--sign or DANGOFBT_MACOS_SIGN_IDENTITY), not ad-hoc '-'" >&2
        exit 2
      fi
      local apple_id="${DANGOFBT_MACOS_APPLE_ID:-${APPLE_ID:-}}"
      local team_id="${DANGOFBT_MACOS_TEAM_ID:-${APPLE_TEAM_ID:-}}"
      local app_password="${DANGOFBT_MACOS_APP_PASSWORD:-${APPLE_APP_SPECIFIC_PASSWORD:-}}"
      if [ -n "${DANGOFBT_MACOS_NOTARY_PROFILE:-}" ]; then
        notary_args=(--keychain-profile "$DANGOFBT_MACOS_NOTARY_PROFILE")
        if [ -n "${DANGOFBT_MACOS_NOTARY_KEYCHAIN:-}" ]; then
          notary_args+=(--keychain "$DANGOFBT_MACOS_NOTARY_KEYCHAIN")
        fi
      elif [ -n "$apple_id" ] && [ -n "$team_id" ] && [ -n "$app_password" ]; then
        notary_args=(--apple-id "$apple_id" --team-id "$team_id" --password "$app_password")
      elif [ -n "${DANGOFBT_MACOS_API_KEY:-}" ] && [ -n "${DANGOFBT_MACOS_API_KEY_ID:-}" ] && [ -n "${DANGOFBT_MACOS_API_ISSUER:-}" ]; then
        notary_args=(--key "$DANGOFBT_MACOS_API_KEY" --key-id "$DANGOFBT_MACOS_API_KEY_ID" --issuer "$DANGOFBT_MACOS_API_ISSUER")
      else
        echo "--notarize requires DANGOFBT_MACOS_NOTARY_PROFILE, or DANGOFBT_MACOS_APPLE_ID/APPLE_ID + DANGOFBT_MACOS_TEAM_ID/APPLE_TEAM_ID + DANGOFBT_MACOS_APP_PASSWORD/APPLE_APP_SPECIFIC_PASSWORD, or DANGOFBT_MACOS_API_KEY + DANGOFBT_MACOS_API_KEY_ID + DANGOFBT_MACOS_API_ISSUER" >&2
        exit 2
      fi
    fi
  fi

  command -v nsh > /dev/null || { echo "nsh not on PATH" >&2; exit 1; }

  if [ -z "${DANGOFBT_BUILD_TIME_UTC:-}" ]; then
    export DANGOFBT_BUILD_TIME_UTC="${SLIMEVR_BUILD_TIME_UTC:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}"
  fi
  if [ -z "${DANGOFBT_BUILD_GIT_SHA:-}" ]; then
    local resolved_sha="${SLIMEVR_BUILD_GIT_SHA:-}"
    if [ -z "$resolved_sha" ] && [ -e .git ] && command -v git > /dev/null; then
      resolved_sha="$(git rev-parse HEAD 2>/dev/null || true)"
    elif [ -z "$resolved_sha" ] && [ -f .dangofbt-git-sha ]; then
      resolved_sha="$(tr -d '[:space:]' < .dangofbt-git-sha || true)"
    fi
    if [ -n "$resolved_sha" ]; then
      export DANGOFBT_BUILD_GIT_SHA="$resolved_sha"
    fi
  fi
  echo "build metadata: gitSha=${DANGOFBT_BUILD_GIT_SHA:-unknown} buildTime=${DANGOFBT_BUILD_TIME_UTC}"

  local flatpak_id=""
  local pkg_args=(. --target "$target" --out "$out_dir")
  if [ "$target" = macos ]; then
    pkg_args+=(--sign "$macos_sign")
    if [ -n "$macos_arch" ]; then
      pkg_args+=(--arch "$macos_arch")
    fi
  elif [ "$format" = flatpak ]; then
    flatpak_id=dev.dangovr.DangoFBT
    command -v flatpak >/dev/null || { echo "flatpak is required for --format flatpak" >&2; exit 1; }
    flatpak info org.gnome.Platform//51 >/dev/null
    pkg_args+=(--id "$flatpak_id")
  elif [ -n "$format" ] && [ "$format" != "tar" ]; then
    pkg_args+=(--format "$format")
  fi

  # Let Cargo check the embedded Fluent catalogs and build metadata outside NSH's input list.
  rm -f .nsh/rust-describe/.built/*-nsh-app-*-"$target"-app-*---profile-runner.json

  if [ "$target" = macos ]; then
    local work app_name app_bundle updater_tmp target_assets updater_dest app_json_dest app_json_before resign_needed=0
    work=$(mktemp -d)
    _PACKAGE_WORK_DIR="$work"
    trap cleanup_work_dir EXIT

    # NSH 0.11.x skips generating .nsh/tsconfig.json and .nsh/types/ during cross-target
    # packaging when a native dependency is filtered out via `targets` in nsh.json.
    if [ ! -f .nsh/tsconfig.json ] || [ ! -f .nsh/types/nsh/globals.d.ts ] || [ ! -f .nsh/types/dangofbt-native.d.ts ]; then
      step "nsh build . --release (generate .nsh/tsconfig.json and .nsh/types)"
      nsh build . --release --out "$work/nsh-types-warmup"
    fi

    step "nsh package ${pkg_args[*]}"
    nsh package "${pkg_args[@]}"

    app_name="$(python3 -c 'import json; print(json.load(open("nsh.json", encoding="utf-8"))["name"])')"
    app_bundle="$out_dir/$app_name.app"
    [ -d "$app_bundle" ] || { echo "missing macOS app bundle: $app_bundle" >&2; exit 1; }

    app_json_dest=""
    if [ -f "$app_bundle/Contents/Resources/nsh/app.json" ]; then
      app_json_dest="$app_bundle/Contents/Resources/nsh/app.json"
    elif [ -f "$app_bundle/Contents/Resources/app.json" ]; then
      app_json_dest="$app_bundle/Contents/Resources/app.json"
    else
      echo "missing macOS app.json inside $app_bundle/Contents/Resources" >&2
      exit 1
    fi
    app_json_before="$work/app.json.before"
    cp "$app_json_dest" "$app_json_before"
    patch_app_json "$app_json_dest" "$repo_root/nsh.json"
    if ! cmp -s "$app_json_before" "$app_json_dest"; then
      resign_needed=1
    fi

    if [ -d "$app_bundle/Contents/Resources/nsh/assets" ] || [ -d "$app_bundle/Contents/Resources/nsh" ]; then
      target_assets="$app_bundle/Contents/Resources/nsh/assets"
    else
      target_assets="$app_bundle/Contents/Resources/assets"
    fi

    updater_tmp="$work/nsh-updater.json"
    write_updater_config "$repo_root/nsh.json" "$updater_tmp" "$require_updater"
    if [ -f "$updater_tmp" ]; then
      updater_dest="$target_assets/nsh-updater.json"
      if [ ! -f "$updater_dest" ] || ! cmp -s "$updater_tmp" "$updater_dest"; then
        mkdir -p "$target_assets"
        install -m 644 "$updater_tmp" "$updater_dest"
        resign_needed=1
      fi
    fi

    if [ -e "$target_assets/bundled-extensions" ] || [ -L "$target_assets/bundled-extensions" ] || [ -n "$bundled_extensions_dir" ]; then
      stage_bundled_extensions "$target_assets" "$bundled_extensions_dir"
      resign_needed=1
    fi

    if [ "$resign_needed" -eq 1 ]; then
      step "re-sign $app_bundle with patched metadata"
      if [ "$macos_sign" = "-" ]; then
        codesign --force --deep --sign - "$app_bundle"
      else
        codesign --force --deep --options runtime --timestamp --sign "$macos_sign" "$app_bundle"
      fi
    fi
    codesign --verify --deep --strict "$app_bundle"

    if [ "$notarize" -eq 1 ]; then
      step "notarize and staple $app_bundle"
      local notarize_zip="$work/$app_name-notarize.zip"
      ditto -c -k --keepParent "$app_bundle" "$notarize_zip"
      xcrun notarytool submit "$notarize_zip" "${notary_args[@]}" --wait
      xcrun stapler staple "$app_bundle"
      xcrun stapler validate "$app_bundle"
      spctl -a -vv --type exec "$app_bundle"
    fi

    if [ "$make_zip" -eq 1 ]; then
      local zip_out="$out_dir/$app_name.zip"
      step "create macOS ZIP archive $zip_out"
      rm -f "$zip_out"
      ditto -c -k --keepParent "$app_bundle" "$zip_out"
      echo "packaged: $zip_out"
    fi

    if [ "$make_dmg" -eq 1 ]; then
      local dmg_stage="$work/dmg"
      local dmg_out="$out_dir/$app_name.dmg"
      step "create macOS DMG $dmg_out"
      mkdir -p "$dmg_stage"
      ditto "$app_bundle" "$dmg_stage/$app_name.app"
      ln -s /Applications "$dmg_stage/Applications"
      rm -f "$dmg_out"
      hdiutil create -volname "$app_name" -srcfolder "$dmg_stage" -ov -format UDZO "$dmg_out"
      if [ "$macos_sign" != "-" ]; then
        codesign --force --timestamp --sign "$macos_sign" "$dmg_out"
      fi
      if [ "$notarize" -eq 1 ]; then
        xcrun notarytool submit "$dmg_out" "${notary_args[@]}" --wait
        xcrun stapler staple "$dmg_out"
      fi
      echo "packaged: $dmg_out"
    fi

    echo "packaged: $app_bundle"
    exit 0
  fi

  command -v woff2_decompress >/dev/null || { echo "woff2_decompress is required for Linux overlay fonts" >&2; exit 1; }

  step "build SteamVR driver"
  cargo build --release -p dangofbt-openvr-driver

  local target_dir driver_lib
  target_dir="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
  driver_lib="$target_dir/release/libdangofbt_openvr_driver.so"
  [ -f "$driver_lib" ] || { echo "missing built driver: $driver_lib" >&2; exit 1; }

  local work
  work=$(mktemp -d)
  _PACKAGE_WORK_DIR="$work"
  trap cleanup_work_dir EXIT
  step "build SteamVR overlay UI"
  nsh build crates/dangofbt-overlay/ui --out "$work/overlay-ui"
  [ -s "$work/overlay-ui/bundle.js" ] || { echo "Missing or empty SteamVR overlay bundle" >&2; exit 1; }

  local app_dir="$work/steamvr"
  local resources=crates/dangofbt-overlay/resources
  mkdir -p "$app_dir/input"
  install -m 644 "$work/overlay-ui/bundle.js" "$app_dir/overlay.js"
  install -m 644 "$resources/dashboard.vrmanifest" "$app_dir/"
  install -m 644 "$resources"/input/*.json "$app_dir/input/"
  install -m 644 assets/icons/icon-rounded.png "$app_dir/dango-dashboard.png"
  install -m 755 "scripts/steamvr-driver.sh" "$app_dir/steamvr-driver.sh"

  # The windowless text engine registers TTF faces directly.
  install -Dm644 packaging/linux/fonts/LICENSE.txt "$app_dir/overlay-fonts/LICENSE.txt"
  local font name
  for font in 'assets/fonts/NotoSansSC-UI[wght].woff2' packaging/linux/fonts/NotoSansCJKkr-Hangul.woff2; do
    name="${font##*/}"
    cp "$font" "$work/$name"
    woff2_decompress "$work/$name"
    install -m644 "$work/${name%.woff2}.ttf" "$app_dir/overlay-fonts/"
  done

  local driver_stage="$app_dir/drivers/dangofbt"
  mkdir -p "$driver_stage/bin/linux64"
  install -m 644 "crates/dangofbt-openvr-driver/resources/driver.vrdrivermanifest" "$driver_stage/driver.vrdrivermanifest"
  cp -R "crates/dangofbt-openvr-driver/resources/resources" "$driver_stage/resources"
  local model file
  for model in virtual_tracker wifi_tracker hid_tracker; do
    for file in "$driver_stage/resources/rendermodels/$model/$model".{obj,mtl,png}; do
      [ -s "$file" ] || { echo "Missing OpenVR render model resource: $file" >&2; exit 1; }
    done
  done
  install -m 755 "$driver_lib" "$driver_stage/bin/linux64/driver_dangofbt.so"

  if [ -f "third_party/openvr/LICENSE" ]; then
    install -m 644 "third_party/openvr/LICENSE" "$app_dir/LICENSE-OPENVR.txt"
  fi

  if [ -f "packaging/linux/dev.dangovr.DangoFBT.desktop" ]; then
    mkdir -p "$app_dir/share/applications"
    install -m 644 "packaging/linux/dev.dangovr.DangoFBT.desktop" "$app_dir/share/applications/dev.dangovr.DangoFBT.desktop"
  fi
  if [ -f "packaging/linux/99-dangofbt.rules" ]; then
    mkdir -p "$app_dir/share/udev/rules.d"
    install -m 644 "packaging/linux/99-dangofbt.rules" "$app_dir/share/udev/rules.d/99-dangofbt.rules"
  fi

  local openvr_src="${DANGOFBT_OPENVR_LIB:-${SLIMEVR_OPENVR_LIB:-}}"
  if [ -z "$openvr_src" ] && [ -f "third_party/openvr/linux64/libopenvr_api.so" ]; then
    openvr_src="third_party/openvr/linux64/libopenvr_api.so"
  fi
  if [ -n "$openvr_src" ]; then
    [ -f "$openvr_src" ] || { echo "DANGOFBT_OPENVR_LIB not found: $openvr_src" >&2; exit 1; }
    install -m 755 "$openvr_src" "$app_dir/libopenvr_api.so"
    echo "staged OpenVR runtime: $app_dir/libopenvr_api.so"
  else
    echo "note: libopenvr_api.so not staged (set DANGOFBT_OPENVR_LIB to bundle it alongside DangoFBT)"
  fi

  # NSH recreates the stage, then invokes tar before copying it into deb, rpm and AppImage.
  cat >"$work/tar" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
if [[ $# == 5 && $1 == -czf && $3 == -C && $4 -ef $DANGOFBT_OUT &&
      ${5,,} == dangofbt && $2 == "${4%/}/$5.tar.gz" ]]; then
  work="$(dirname "$0")"
  stage_dir="$4/$5"
  rm -f "$stage_dir/dangofbt-overlay"
  cp -a "$work/steamvr/." "$stage_dir/"
  chmod 755 "$stage_dir/DangoFBT" "$stage_dir/steamvr-driver.sh" \
    "$stage_dir/drivers/dangofbt/bin/linux64/driver_dangofbt.so"
  # shellcheck source=/dev/null
  source "$DANGOFBT_PACKAGE_SH"
  patch_app_json "$stage_dir/nsh/app.json" "$DANGOFBT_REPO_ROOT/nsh.json"
  write_updater_config "$DANGOFBT_REPO_ROOT/nsh.json" \
    "$stage_dir/nsh/assets/nsh-updater.json" "${DANGOFBT_REQUIRE_UPDATER:-0}"
  stage_bundled_extensions "$stage_dir/nsh/assets" "${DANGOFBT_BUNDLED_EXTENSIONS_DIR:-}"
  verify_linux_stage "$stage_dir" "$DANGOFBT_REPO_ROOT/nsh.json"
  write_standalone_inventory "$stage_dir" "$DANGOFBT_REPO_ROOT/nsh.json" "$DANGOFBT_PLATFORM"
  printf '%s\n' "$5" >"$work/staged"
  "$DANGOFBT_TAR" "$@"
  case "${DANGOFBT_FORMAT:-}" in
    deb | rpm | appimage | flatpak)
      rm -f "$stage_dir/nsh/assets/standalone-inventory.json"
      ;;
  esac
  exit 0
fi
exec "$DANGOFBT_TAR" "$@"
EOF
  chmod 755 "$work/tar"

  local real_tar resolved_out platform_key
  real_tar="$(type -P tar)"
  resolved_out="$(realpath -m "$out_dir")"
  platform_key="$(linux_platform_key)"

  step "nsh package ${pkg_args[*]}"
  DANGOFBT_TAR="$real_tar" \
  DANGOFBT_OUT="$resolved_out" \
  DANGOFBT_REPO_ROOT="$repo_root" \
  DANGOFBT_PACKAGE_SH="$repo_root/scripts/package.sh" \
  DANGOFBT_REQUIRE_UPDATER="$require_updater" \
  DANGOFBT_BUNDLED_EXTENSIONS_DIR="$bundled_extensions_dir" \
  DANGOFBT_FORMAT="$format" \
  DANGOFBT_PLATFORM="$platform_key" \
    PATH="$work:$PATH" nsh package "${pkg_args[@]}"
  [ -s "$work/staged" ] || { echo "NSH skipped SteamVR staging before archiving" >&2; exit 1; }

  local app_name
  app_name="$(<"$work/staged")"
  app_dir="$out_dir/$app_name"
  echo "packaged: $app_dir and $app_dir.tar.gz"

  if [ "$format" = flatpak ]; then
    step "bundle the complete Linux app for GNOME 51"
    rm -f "$app_dir/nsh/assets/standalone-inventory.json"
    stage_bundled_extensions "$app_dir/nsh/assets" "$bundled_extensions_dir"
    local build="$work/build"
    flatpak build-init "$build" "$flatpak_id" org.gnome.Platform org.gnome.Platform 51
    local files="$build/files"
    mkdir -p "$files/bin" "$files/share"
    cp -a "$app_dir"/{DangoFBT,nsh,drivers,steamvr-driver.sh,overlay.js,overlay-fonts,dashboard.vrmanifest,dango-dashboard.png,input} "$files/bin/"
    if [ -e "$files/bin/nsh/assets/standalone-inventory.json" ]; then
      echo "error: Flatpak bundle must not contain nsh/assets/standalone-inventory.json" >&2
      exit 1
    fi
    if [ -f "$app_dir/libopenvr_api.so" ]; then
      cp "$app_dir/libopenvr_api.so" "$files/bin/"
    fi
    cp -a "$app_dir/share/udev" "$files/share/"
    install -Dm644 "$app_dir/$flatpak_id.desktop" "$files/share/applications/$flatpak_id.desktop"
    install -Dm644 "$app_dir/$flatpak_id.png" "$files/share/icons/hicolor/256x256/apps/$flatpak_id.png"
    install -Dm644 "$app_dir/$flatpak_id.metainfo.xml" "$files/share/metainfo/$flatpak_id.metainfo.xml"
    install -Dm644 -t "$files/share/licenses/$flatpak_id" LICENSE-MIT LICENSE-APACHE "$app_dir/LICENSE-OPENVR.txt"

    # Flatpak Steam can reach its own OpenVR directory, but not our private runtime directory.
    mv "$files/bin/DangoFBT" "$files/bin/DangoFBT.bin"
    cat >"$files/bin/DangoFBT" <<'EOF'
#!/bin/sh
socket_dir="$XDG_RUNTIME_DIR/app/$FLATPAK_ID"
steam="$HOME/.var/app/com.valvesoftware.Steam"
for dir in "$steam/.config/openvr" "$steam/config/openvr"; do
  if [ -f "$dir/openvrpaths.vrpath" ] && [ -w "$dir" ]; then
    socket_dir=$dir
    break
  fi
done
# vrserver reads manifests and images outside this sandbox.
registry="${VR_PATHREG_OVERRIDE:-$socket_dir/openvrpaths.vrpath}"
if [ ! -f "$registry" ]; then
  registry="${HOST_XDG_CONFIG_HOME:-$HOME/.config}/openvr/openvrpaths.vrpath"
fi
if [ -f "$registry" ]; then
  export VR_PATHREG_OVERRIDE="$registry"
  dashboard="${registry%/*}/dangofbt-dashboard"
  if mkdir -p "$dashboard" &&
     cp -R /app/bin/dashboard.vrmanifest /app/bin/dango-dashboard.png /app/bin/input "$dashboard/" &&
     cp /app/bin/launch-dashboard "$dashboard/DangoFBT"; then
    export DANGOFBT_OVERLAY_RESOURCES="$dashboard"
  fi
fi
export DANGOFBT_SOCKET_DIR="${DANGOFBT_SOCKET_DIR:-${SLIMEVR_SOCKET_DIR:-$socket_dir}}"
export SLIMEVR_SOCKET_DIR="${SLIMEVR_SOCKET_DIR:-$DANGOFBT_SOCKET_DIR}"
exec /app/bin/DangoFBT.bin "$@"
EOF
    cat >"$files/bin/launch-dashboard" <<'EOF'
#!/bin/sh
exec flatpak run dev.dangovr.DangoFBT "$@"
EOF
    chmod 755 "$files/bin/DangoFBT" "$files/bin/launch-dashboard"
    # hidraw and serial devices are not accessible through the USB portal.
    flatpak build-finish "$build" --command=DangoFBT --sdk="org.gnome.Sdk/$(flatpak --default-arch)/51" \
      --socket=wayland --socket=fallback-x11 --share=ipc --socket=pulseaudio \
      --share=network --device=all --filesystem=/run/udev:ro \
      --talk-name=org.kde.StatusNotifierWatcher \
      --filesystem=xdg-config/openvr \
      --filesystem=~/.local/share/Steam/steamapps/common/SteamVR:ro \
      --filesystem=~/.var/app/com.valvesoftware.Steam/.local/share/Steam/steamapps/common/SteamVR:ro \
      --filesystem=~/.var/app/com.valvesoftware.Steam/data/Steam/steamapps/common/SteamVR:ro \
      --filesystem=~/.var/app/com.valvesoftware.Steam/.config/openvr \
      --filesystem=~/.var/app/com.valvesoftware.Steam/config/openvr \
      --filesystem=~/.var/app/io.slimevr_rust.SlimeVR/config/slimevr-rust:ro \
      --filesystem=xdg-config/slimevr-rust:ro \
      --filesystem=xdg-config/dev.slimevr.SlimeVR:ro \
      --filesystem=xdg-data/dev.slimevr.SlimeVR:ro \
      --filesystem=~/.var/app/dev.slimevr.SlimeVR/config/dev.slimevr.SlimeVR:ro \
      --filesystem=~/.var/app/dev.slimevr.SlimeVR/data/dev.slimevr.SlimeVR:ro

    local export_args=()
    if [ -n "$gpg_sign" ]; then
      export_args+=(--gpg-sign="$gpg_sign")
      if [ -n "${DANGOFBT_FLATPAK_GPG_HOMEDIR:-}" ]; then
        export_args+=(--gpg-homedir="$DANGOFBT_FLATPAK_GPG_HOMEDIR")
      fi
    fi
    flatpak build-export "${export_args[@]}" "$work/repo" "$build" stable
    flatpak build-bundle --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo \
      "$work/repo" "$out_dir/$app_name.flatpak" "$flatpak_id" stable
    echo "packaged: $out_dir/$app_name.flatpak"
  fi
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  main "$@"
fi
