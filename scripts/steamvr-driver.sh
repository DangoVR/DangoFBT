#!/usr/bin/env bash
# Manages the bundled `dangofbt` OpenVR driver with SteamVR via `vrpathreg`,
# auto-migrates legacy `slimevr_rust` registrations, switches between `dangofbt`
# and `slimevr` in SteamVR settings without changing the SlimeVR installation,
# and cleans up SteamVR/XDG autostart registrations on uninstall.
#
# Usage:
#   steamvr-driver.sh register [driver_dir] [--keep-official-enabled]
#   steamvr-driver.sh unregister [driver_dir] [--restore-official]
#   steamvr-driver.sh uninstall [driver_dir] [--target-exe <path>] [--config-dir <path>] [--restore-official] [--keep-driver]
#   steamvr-driver.sh switch-dango|switch-rust [driver_dir]
#   steamvr-driver.sh switch-official
#   steamvr-driver.sh status
set -euo pipefail

BUNDLED_ID="dangofbt"
LEGACY_ID="slimevr_rust"

action="${1:-}"
shift || true

if [ "$action" = "-h" ] || [ "$action" = "--help" ]; then
  sed -n '2,13p' "$0"
  exit 0
fi

script_dir="$(cd "$(dirname "$0")" && pwd)"
driver_dir=""
driver_dir_explicit=0
target_exe=""
config_dir=""
keep_official=0
restore_official=0
keep_driver=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --keep-official-enabled) keep_official=1; shift ;;
    --restore-official) restore_official=1; shift ;;
    --keep-driver) keep_driver=1; shift ;;
    --target-exe)
      if [ "$#" -lt 2 ] || [ -z "$2" ] || [[ "$2" == -* ]]; then
        echo "Missing value for --target-exe (use --target-exe=<path> for paths starting with '-')" >&2
        exit 2
      fi
      target_exe="$2"
      shift 2
      ;;
    --target-exe=*)
      target_exe="${1#*=}"
      if [ -z "$target_exe" ]; then
        echo "Missing value for --target-exe" >&2
        exit 2
      fi
      shift
      ;;
    --config-dir)
      if [ "$#" -lt 2 ] || [ -z "$2" ] || [[ "$2" == -* ]]; then
        echo "Missing value for --config-dir (use --config-dir=<path> for paths starting with '-')" >&2
        exit 2
      fi
      config_dir="$2"
      shift 2
      ;;
    --config-dir=*)
      config_dir="${1#*=}"
      if [ -z "$config_dir" ]; then
        echo "Missing value for --config-dir" >&2
        exit 2
      fi
      shift
      ;;
    -h | --help)
      sed -n '2,13p' "$0"
      exit 0
      ;;
    -*)
      echo "Unknown option: $1" >&2
      exit 2
      ;;
    *)
      if [ -z "$driver_dir" ]; then
        driver_dir="$1"
        driver_dir_explicit=1
        shift
      else
        echo "Unknown argument: $1" >&2
        exit 2
      fi
      ;;
  esac
done

case "$action" in
  register | unregister | uninstall | switch-dango | switch-rust | switch-official | status) ;;
  *)
    echo "Usage: $0 register|unregister|uninstall|switch-dango|switch-rust|switch-official|status [driver_dir]" >&2
    exit 2
    ;;
esac

if [ "$action" != "uninstall" ]; then
  driver_dir="${driver_dir:-$script_dir/drivers/$BUNDLED_ID}"
fi

openvrpaths="${VR_PATHREG_OVERRIDE:-${XDG_CONFIG_HOME:-$HOME/.config}/openvr/openvrpaths.vrpath}"

read_driver_info() {
  python3 - "$openvrpaths" "$BUNDLED_ID" "$LEGACY_ID" "$action" <<'PY'
from __future__ import annotations

import json, os, sys
from pathlib import Path

openvrpaths = Path(sys.argv[1])
bundled_id = sys.argv[2]
legacy_id = sys.argv[3]
action = sys.argv[4]

out = {
    "found": openvrpaths.is_file(),
    "vrpathreg": "",
    "settings": "",
    "dango": [],
    "legacy": [],
    "official": [],
}

def string_list(data: dict, key: str) -> list[str]:
    val = data.get(key)
    if not isinstance(val, list):
        return []
    return [item for item in val if isinstance(item, str) and item.strip()]

def manifest_name(d: str) -> str | None:
    p = Path(d) / "driver.vrdrivermanifest"
    if not p.is_file():
        return None
    try:
        return str(json.loads(p.read_text(encoding="utf-8-sig")).get("name", "")).lower()
    except Exception:
        return None

if openvrpaths.is_file():
    try:
        raw = openvrpaths.read_text(encoding="utf-8-sig")
        data = json.loads(raw) if raw.strip() else {}
    except (OSError, ValueError) as exc:
        if action != "uninstall":
            raise
        print(f"Warning: could not parse {openvrpaths}: {exc}", file=sys.stderr)
        data = {}
    if not isinstance(data, dict):
        if action == "uninstall":
            print(f"Warning: expected JSON object in {openvrpaths}", file=sys.stderr)
        data = {}
    for rt in string_list(data, "runtime"):
        cand = Path(rt) / "bin" / "linux64" / "vrpathreg"
        if not out["vrpathreg"] and cand.is_file() and os.access(cand, os.X_OK):
            out["vrpathreg"] = str(cand)
        builtin = Path(rt) / "drivers" / "slimevr"
        if (builtin / "driver.vrdrivermanifest").is_file():
            out["official"].append(str(builtin))
    config_entries = string_list(data, "config")
    for cfg in config_entries:
        cand = Path(cfg) / "steamvr.vrsettings"
        if cand.is_file():
            out["settings"] = str(cand)
            break
    if not out["settings"] and config_entries:
        out["settings"] = str(Path(config_entries[0]) / "steamvr.vrsettings")
    for entry in string_list(data, "external_drivers"):
        name = manifest_name(entry)
        leaf = Path(entry).name.lower()
        if name == bundled_id or (name is None and leaf == bundled_id):
            out["dango"].append(entry)
        elif name == legacy_id or (name is None and leaf == legacy_id):
            out["legacy"].append(entry)
        elif name == "slimevr":
            out["official"].append(entry)

print(json.dumps(out))
PY
}

set_drivers() {
  python3 - "$settings_path" "$action" "$@" <<'PY'
import http.client, json, os, stat, sys, tempfile
from pathlib import Path

def steamvr(endpoint, payload=None):
    if os.environ.get("DANGOFBT_DISABLE_IPC"):
        return None
    conn = http.client.HTTPConnection("127.0.0.1", 27062, timeout=0.8)
    headers = {"Referer": "http://127.0.0.1:27062/dashboard/index.html"}
    try:
        if payload is None:
            conn.request("GET", endpoint, headers=headers)
        else:
            headers["Content-Type"] = "application/json"
            conn.request("POST", endpoint, json.dumps(payload, separators=(",", ":")), headers)
        response = conn.getresponse()
        if 200 <= response.status < 300:
            return json.load(response)
    except (OSError, http.client.HTTPException, ValueError):
        return None
    finally:
        conn.close()

def accepted(reply):
    return reply is True or (isinstance(reply, dict) and not reply.get("error")
                             and reply.get("success", True) and reply.get("ok", True))

settings_arg = sys.argv[1]
action = sys.argv[2]

report = steamvr("/drivers/list.json")
drivers = report.get("drivers") if isinstance(report, dict) else None
changes = {}
write_settings = False
for driver, value in zip(sys.argv[3::2], sys.argv[4::2]):
    enable = value == "true"
    changes[f"driver_{driver}"] = enable
    if isinstance(drivers, list):
        unblocked = not enable or accepted(steamvr("/drivers/unblock", {"driver": driver}))
        reply = steamvr("/drivers/setenable", {"driver": driver, "enable": enable})
        if unblocked and accepted(reply) and any(
            isinstance(d, dict) and isinstance(d.get("manifest"), dict)
            and d["manifest"].get("name") == driver for d in drivers
        ):
            continue
    write_settings = True

if not write_settings:
    sys.exit(0)
if not settings_arg:
    sys.exit("Cannot locate steamvr.vrsettings")
path = Path(settings_arg)
if path.exists():
    try:
        raw = path.read_text(encoding="utf-8-sig")
    except OSError as exc:
        sys.exit(f"Could not read {path}: {exc}")
    if not raw.strip():
        if action == "uninstall":
            sys.exit(f"Preserving empty or whitespace-only {path}")
        data = {}
    else:
        try:
            data = json.loads(raw)
        except ValueError as exc:
            sys.exit(f"Invalid JSON in {path}: {exc}")
else:
    if action == "uninstall":
        sys.exit(f"Missing {path}")
    data = {}
if not isinstance(data, dict):
    sys.exit(f"Expected a JSON object in {path}")
for target, enable in changes.items():
    key = next((k for k in data if k.lower() == target), target)
    section = data.get(key)
    if section is None:
        section = {}
        data[key] = section
    elif not isinstance(section, dict):
        sys.exit(f"Invalid {key} section in {path}")
    section["enable"] = enable
    if enable and "blocked_by_safe_mode" in section:
        section["blocked_by_safe_mode"] = False

target_path = Path(os.path.realpath(str(path))) if path.is_symlink() else path
try:
    target_path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(prefix=f".{target_path.name}.", suffix=".tmp", dir=str(target_path.parent))
    tmp_path = Path(tmp_name)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as fh:
            fh.write(json.dumps(data, indent=3) + "\n")
            fh.flush()
        if target_path.exists():
            try:
                os.chmod(tmp_path, stat.S_IMODE(target_path.stat().st_mode))
            except OSError:
                pass
        os.replace(tmp_path, target_path)
    except BaseException:
        try:
            tmp_path.unlink(missing_ok=True)
        except OSError:
            pass
        raise
except OSError as exc:
    sys.exit(f"Could not write {path}: {exc}")
PY
}

get_vrsettings_state() {
  local settings_path="$1"
  local drv_id="$2"
  python3 - "$settings_path" "$drv_id" <<'PY'
import json, sys
from pathlib import Path

path = Path(sys.argv[1]) if sys.argv[1] else None
driver_id = sys.argv[2]
if path is None or not path.is_file():
    print("default (enabled)")
    sys.exit(0)
try:
    data = json.loads(path.read_text(encoding="utf-8"))
except Exception:
    print("unknown")
    sys.exit(0)
target = f"driver_{driver_id}".lower()
sec = next((v for k, v in data.items() if k.lower() == target and isinstance(v, dict)), None)
if sec is None:
    print("default (enabled)")
    sys.exit(0)
blocked = sec.get("blocked_by_safe_mode") is True
if "enable" in sec:
    state = "enabled" if bool(sec["enable"]) else "disabled"
    print(f"{state} (blocked by safe mode)" if blocked else state)
elif blocked:
    print("blocked by safe mode")
else:
    print("default (enabled)")
PY
}

assert_managed_dir() {
  local dir="$1"
  local require_manifest="$2"
  local allow_legacy="$3"
  if [ -f "$dir/driver.vrdrivermanifest" ]; then
    local manifest_name
    manifest_name="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1])).get("name", ""))' "$dir/driver.vrdrivermanifest" 2>/dev/null || true)"
    if [ "$manifest_name" = "$BUNDLED_ID" ] || { [ "$allow_legacy" = "1" ] && [ "$manifest_name" = "$LEGACY_ID" ]; }; then
      return 0
    fi
    echo "Refusing to $action driver \"$manifest_name\" (only $BUNDLED_ID is managed)" >&2
    exit 1
  elif [ "$require_manifest" = "1" ]; then
    echo "Missing driver.vrdrivermanifest in $dir" >&2
    exit 1
  else
    local leaf
    leaf="$(basename "$dir")"
    if [ "$leaf" != "$BUNDLED_ID" ] && { [ "$allow_legacy" != "1" ] || [ "$leaf" != "$LEGACY_ID" ]; }; then
      echo "Refusing to $action unmanaged driver directory: $dir" >&2
      exit 1
    fi
  fi
}

resolve_uninstall_context() {
  python3 - "$script_dir" "$target_exe" "$config_dir" "$driver_dir" "$driver_dir_explicit" "$BUNDLED_ID" <<'PY'
from __future__ import annotations

import json, os, sys

script_dir, target_exe, config_dir, driver_dir, driver_dir_explicit, bundled_id = sys.argv[1:7]

def canonical_path(p: str) -> str:
    return os.path.realpath(p)

def first_nonblank(*values: str) -> str:
    for val in values:
        if val and val.strip():
            return val
    return ""

xdg_env = os.environ.get("XDG_CONFIG_HOME", "")
home_env = os.environ.get("HOME", "")
if xdg_env and xdg_env.strip():
    xdg_cfg = xdg_env
elif home_env and home_env.strip():
    xdg_cfg = os.path.join(home_env, ".config")
else:
    xdg_cfg = ".config"

if target_exe:
    canon_exe = canonical_path(target_exe)
    canon_app_dir = os.path.dirname(canon_exe)
else:
    canon_app_dir = canonical_path(script_dir)
    canon_exe = canonical_path(os.path.join(canon_app_dir, "DangoFBT"))

raw_cfg_dir = first_nonblank(
    config_dir,
    os.environ.get("DANGOFBT_CONFIG_DIR", ""),
    os.environ.get("SLIMEVR_CONFIG_DIR", ""),
)
if raw_cfg_dir:
    canon_cfg_dir = canonical_path(raw_cfg_dir)
else:
    canon_cfg_dir = canonical_path(os.path.join(xdg_cfg, "dangofbt"))

if driver_dir_explicit == "1" and driver_dir:
    canon_explicit_driver_dir = canonical_path(driver_dir)
else:
    canon_explicit_driver_dir = ""

print(json.dumps({
    "target_exe": canon_exe,
    "app_dir": canon_app_dir,
    "config_dir": canon_cfg_dir,
    "explicit_driver_dir": canon_explicit_driver_dir,
    "xdg_config_home": canonical_path(xdg_cfg),
}))
PY
}

classify_uninstall_drivers() {
  local app_dir_arg="$1"
  local explicit_driver_dir_arg="$2"
  python3 - "$openvrpaths" "$BUNDLED_ID" "$LEGACY_ID" "$app_dir_arg" "$explicit_driver_dir_arg" <<'PY'
from __future__ import annotations

import json, os, sys
from pathlib import Path

openvrpaths = Path(sys.argv[1])
bundled_id = sys.argv[2]
legacy_id = sys.argv[3]
app_dir = sys.argv[4]
explicit_driver_dir = sys.argv[5]

def canonical_path(p: str | Path) -> str:
    return os.path.realpath(str(p))

def string_list(data: dict, key: str) -> list[str]:
    val = data.get(key)
    if not isinstance(val, list):
        return []
    return [item for item in val if isinstance(item, str) and item.strip()]

def is_app_driver_dir(canon_entry: str, canon_app_dir: str, b_id: str, l_id: str) -> bool:
    drivers_root = os.path.normpath(os.path.join(canon_app_dir, "drivers"))
    try:
        if os.path.commonpath([canon_entry, drivers_root]) != drivers_root:
            return False
    except ValueError:
        return False
    rel = os.path.relpath(canon_entry, drivers_root)
    if rel in (".", "..") or rel.startswith(".." + os.sep):
        return False
    parts = Path(rel).parts
    if len(parts) == 1:
        return parts[0].lower() in (b_id, l_id)
    if len(parts) == 2:
        return bool(parts[0]) and parts[1].lower() in (b_id, l_id)
    return False

def manifest_name(d: str) -> str | None:
    p = Path(d) / "driver.vrdrivermanifest"
    if not p.is_file():
        return None
    try:
        return str(json.loads(p.read_text(encoding="utf-8-sig")).get("name", "")).lower()
    except Exception:
        return None

canon_app_dir = canonical_path(app_dir)
canon_explicit_driver_dir = canonical_path(explicit_driver_dir) if explicit_driver_dir else ""

remove: list[str] = []
seen_remove: set[str] = set()
surviving_dango: list[str] = []
surviving_legacy: list[str] = []
valid = False

if openvrpaths.is_file():
    try:
        raw = openvrpaths.read_text(encoding="utf-8-sig")
        data = json.loads(raw) if raw.strip() else {}
    except (OSError, ValueError):
        data = None
    if isinstance(data, dict):
        ext_raw = data.get("external_drivers")
        if ext_raw is None or isinstance(ext_raw, list):
            valid = True
            for entry in string_list(data, "external_drivers"):
                if not os.path.isabs(entry):
                    continue
                name = manifest_name(entry)
                leaf = Path(entry).name.lower()
                kind = None
                if name == bundled_id or (name is None and leaf == bundled_id):
                    kind = "dango"
                elif name == legacy_id or (name is None and leaf == legacy_id):
                    kind = "legacy"
                if kind is None:
                    continue
                canon_entry = canonical_path(entry)
                matches_this = is_app_driver_dir(canon_entry, canon_app_dir, bundled_id, legacy_id)
                if canon_explicit_driver_dir and canon_entry == canon_explicit_driver_dir:
                    matches_this = True
                missing_dir = not Path(entry).is_dir()
                if matches_this or missing_dir:
                    if entry not in seen_remove:
                        seen_remove.add(entry)
                        remove.append(entry)
                elif kind == "dango":
                    surviving_dango.append(entry)
                else:
                    surviving_legacy.append(entry)

print(json.dumps({
    "valid": valid,
    "remove": remove,
    "surviving_dango": surviving_dango,
    "surviving_legacy": surviving_legacy,
}))
PY
}

remove_drivers_from_openvrpaths() {
  local remove_json="$1"
  python3 - "$openvrpaths" "$remove_json" <<'PY'
from __future__ import annotations

import json, os, stat, sys, tempfile
from pathlib import Path

openvrpaths = Path(sys.argv[1])
to_remove = set(json.loads(sys.argv[2]))
if not to_remove or not openvrpaths.is_file():
    sys.exit(0)

try:
    raw = openvrpaths.read_text(encoding="utf-8-sig")
    data = json.loads(raw) if raw.strip() else {}
except (OSError, ValueError) as exc:
    print(f"Warning: could not parse {openvrpaths}: {exc}", file=sys.stderr)
    sys.exit(0)

if not isinstance(data, dict):
    sys.exit(0)

existing = data.get("external_drivers")
if not isinstance(existing, list):
    sys.exit(0)

removed_entries = [entry for entry in existing if isinstance(entry, str) and entry in to_remove]
if not removed_entries:
    sys.exit(0)

data["external_drivers"] = [
    entry for entry in existing if not (isinstance(entry, str) and entry in to_remove)
]
target_path = Path(os.path.realpath(str(openvrpaths))) if openvrpaths.is_symlink() else openvrpaths
try:
    target_path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(prefix=f".{target_path.name}.", suffix=".tmp", dir=str(target_path.parent))
    tmp_path = Path(tmp_name)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as fh:
            fh.write(json.dumps(data, indent=3) + "\n")
            fh.flush()
        if target_path.exists():
            try:
                os.chmod(tmp_path, stat.S_IMODE(target_path.stat().st_mode))
            except OSError:
                pass
        os.replace(tmp_path, target_path)
    except BaseException:
        try:
            tmp_path.unlink(missing_ok=True)
        except OSError:
            pass
        raise
except OSError as exc:
    print(f"Warning: could not write {openvrpaths}: {exc}", file=sys.stderr)
    sys.exit(0)

for removed in sorted(set(removed_entries)):
    print(f"Unregistered SteamVR driver (openvrpaths.vrpath): {removed}")
PY
}

cleanup_steamvr_and_autostart() {
  local target_exe_arg="$1"
  local app_dir_arg="$2"
  local config_dir_arg="$3"
  local xdg_cfg_arg="$4"
  python3 - "$openvrpaths" "$target_exe_arg" "$app_dir_arg" "$config_dir_arg" "$xdg_cfg_arg" <<'PY'
from __future__ import annotations

import json, os, shlex, stat, sys, tempfile
from pathlib import Path

openvrpaths = Path(sys.argv[1])
target_exe_arg = sys.argv[2]
app_dir_arg = sys.argv[3]
config_dir_arg = sys.argv[4]
xdg_cfg_arg = sys.argv[5]

MANAGED_VRAPPCONFIG_KEYS = (
    "dev.dangovr.dangofbt.server",
    "dev.dangovr.dangofbt.dashboard",
    "dev.dangovr.dangofbt.bindings-provider",
    "io.slimevr-rust.server",
)
BUNDLED_HELPER_NAMES = {
    "dangofbt-bindings-provider",
    "slimevr-bindings-provider",
    "dangofbt-overlay",
}
DESKTOP_RESERVED_CHARS = set("\"'\\><~|&;$*?()#`")
DESKTOP_QUOTED_ESCAPES = {'"', "`", "$", "\\"}

def canonical_path(p: str | Path) -> str:
    return os.path.realpath(str(p))

def string_list(data: dict, key: str) -> list[str]:
    val = data.get(key)
    if not isinstance(val, list):
        return []
    return [item for item in val if isinstance(item, str) and item.strip()]

def is_managed_app_key(key: object) -> bool:
    if not isinstance(key, str):
        return False
    k = key.strip().lower()
    return (
        k == "dev.dangovr.dangofbt"
        or k.startswith("dev.dangovr.dangofbt.")
        or k == "io.slimevr-rust"
        or k.startswith("io.slimevr-rust.")
    )

def is_server_manifest_app(app_key: str, manifest_path: Path) -> bool:
    k = app_key.strip().lower()
    if k in ("dev.dangovr.dangofbt.server", "io.slimevr-rust.server"):
        return True
    return manifest_path.name.lower() == "steamvr-app.vrmanifest"

def candidate_managed_manifest_keys(path: Path) -> tuple[str, ...]:
    name = path.name.lower()
    if name == "steamvr-app.vrmanifest":
        return ("dev.dangovr.dangofbt.server", "io.slimevr-rust.server")
    if name == "dashboard.vrmanifest":
        return ("dev.dangovr.dangofbt.dashboard",)
    if name == "manifest.vrmanifest" and path.parent.name.lower() == "bindings-provider":
        return ("dev.dangovr.dangofbt.bindings-provider",)
    return ()

def manifest_veto_keys(path: Path, raw_json_data: object = None) -> set[str]:
    keys: set[str] = set(candidate_managed_manifest_keys(path))
    try:
        keys.update(candidate_managed_manifest_keys(Path(canonical_path(path))))
    except OSError:
        pass
    if isinstance(raw_json_data, dict):
        apps = raw_json_data.get("applications")
        if isinstance(apps, list):
            for app in apps:
                if isinstance(app, dict):
                    k = app.get("app_key")
                    if is_managed_app_key(k):
                        keys.add(str(k).strip().lower())
    return keys

def read_manifest_apps(path: Path) -> tuple[list[dict] | None, object]:
    try:
        raw = path.read_text(encoding="utf-8-sig")
        data = json.loads(raw)
    except (OSError, ValueError):
        return (None, None)
    if not isinstance(data, dict):
        return (None, None)
    apps = data.get("applications")
    if not isinstance(apps, list) or not apps:
        return (None, data)
    for app in apps:
        if not isinstance(app, dict):
            return (None, data)
        app_key = app.get("app_key")
        if not isinstance(app_key, str) or not app_key.strip():
            return (None, data)
        for bin_field in ("binary_path_linux", "binary_path_windows"):
            if bin_field in app and app[bin_field] is not None:
                val = app[bin_field]
                if not isinstance(val, str) or not val.strip():
                    return (None, data)
    return (apps, data)

def extract_app_binary(app: dict, canon_manifest_path: Path) -> Path | None:
    raw = app.get("binary_path_linux")
    if raw is None:
        raw = app.get("binary_path_windows")
    if raw is None:
        return None
    p = Path(raw.strip())
    if not p.is_absolute():
        p = canon_manifest_path.parent / p
    return p

def app_binary_matches_target(
    app: dict,
    canon_manifest_path: Path,
    canon_target_exe: str,
    canon_app_dir: str,
) -> bool:
    bin_path = extract_app_binary(app, canon_manifest_path)
    if bin_path is None:
        return False
    canon_bin = canonical_path(bin_path)
    if canon_bin == canon_target_exe:
        return True
    if is_server_manifest_app(str(app.get("app_key", "")), canon_manifest_path):
        return False
    return (
        os.path.dirname(canon_bin) == canon_app_dir
        and os.path.basename(canon_bin) in BUNDLED_HELPER_NAMES
    )

def app_points_to_live_other(
    app: dict,
    canon_manifest_path: Path,
    canon_target_exe: str,
    canon_app_dir: str,
) -> bool:
    bin_path = extract_app_binary(app, canon_manifest_path)
    if bin_path is None:
        return False
    if app_binary_matches_target(app, canon_manifest_path, canon_target_exe, canon_app_dir):
        return False
    return bin_path.is_file()

def manifest_matches_uninstall(
    apps: list[dict],
    entry_path: Path,
    canon_target_exe: str,
    canon_app_dir: str,
    canon_config_dir: str,
    local_manifest_live_other: bool = False,
) -> bool:
    if not apps:
        return False
    canon_manifest_str = canonical_path(entry_path)
    canon_manifest = Path(canon_manifest_str)
    canon_manifest_dir = os.path.dirname(canon_manifest_str)
    own_cfg_bindings = os.path.normpath(
        os.path.join(canon_config_dir, "bindings-provider", "manifest.vrmanifest")
    )

    for app in apps:
        app_key = app.get("app_key")
        if not is_managed_app_key(app_key):
            return False
        bin_path = extract_app_binary(app, canon_manifest)
        if bin_path is not None:
            if not app_binary_matches_target(app, canon_manifest, canon_target_exe, canon_app_dir):
                if bin_path.is_file():
                    return False
        else:
            if is_server_manifest_app(str(app_key), canon_manifest):
                return False
            is_direct_app_manifest = (canon_manifest_dir == canon_app_dir)
            is_own_cfg_bindings = (
                canon_manifest_str == own_cfg_bindings and not local_manifest_live_other
            )
            if not is_direct_app_manifest and not is_own_cfg_bindings:
                return False
    return True

def missing_managed_manifest_key(
    entry_path: Path,
    canon_app_dir: str,
    canon_config_dir: str,
) -> str | None:
    if entry_path.exists():
        return None
    canon_str = canonical_path(entry_path)
    canon_p = Path(canon_str)
    if canon_str == os.path.normpath(os.path.join(canon_app_dir, "dashboard.vrmanifest")):
        return "dev.dangovr.dangofbt.dashboard"
    if canon_str == os.path.normpath(os.path.join(canon_config_dir, "steamvr-app.vrmanifest")):
        cfg_leaf = os.path.basename(canon_config_dir).lower()
        if cfg_leaf in ("slimevr-rust", "slimevr_rust"):
            return "io.slimevr-rust.server"
        return "dev.dangovr.dangofbt.server"
    if canon_str == os.path.normpath(
        os.path.join(canon_config_dir, "bindings-provider", "manifest.vrmanifest")
    ):
        return "dev.dangovr.dangofbt.bindings-provider"

    name = canon_p.name.lower()
    parent = canon_p.parent
    parent_name = parent.name.lower()
    if name == "steamvr-app.vrmanifest":
        if parent_name in ("dangofbt", "dev.dangovr.dangofbt"):
            return "dev.dangovr.dangofbt.server"
        if parent_name in ("slimevr-rust", "slimevr_rust"):
            return "io.slimevr-rust.server"
    if name == "manifest.vrmanifest" and parent_name == "bindings-provider":
        gp_name = parent.parent.name.lower()
        if gp_name in ("dangofbt", "dev.dangovr.dangofbt", "slimevr-rust", "slimevr_rust"):
            return "dev.dangovr.dangofbt.bindings-provider"
    return None

def write_json_atomic(path: Path, data: object, indent: int = 3) -> None:
    target_path = Path(os.path.realpath(str(path))) if path.is_symlink() else path
    target_path.parent.mkdir(parents=True, exist_ok=True)
    fd, tmp_name = tempfile.mkstemp(
        prefix=f".{target_path.name}.", suffix=".tmp", dir=str(target_path.parent)
    )
    tmp_path = Path(tmp_name)
    try:
        with os.fdopen(fd, "w", encoding="utf-8") as fh:
            fh.write(json.dumps(data, indent=indent) + "\n")
            fh.flush()
        if target_path.exists():
            try:
                os.chmod(tmp_path, stat.S_IMODE(target_path.stat().st_mode))
            except OSError:
                pass
        os.replace(tmp_path, target_path)
    except BaseException:
        try:
            tmp_path.unlink(missing_ok=True)
        except OSError:
            pass
        raise

def decode_desktop_string(raw: str) -> str | None:
    out: list[str] = []
    i = 0
    n = len(raw)
    while i < n:
        ch = raw[i]
        if ch != "\\":
            out.append(ch)
            i += 1
            continue
        if i + 1 >= n:
            return None
        nxt = raw[i + 1]
        if nxt == "s":
            out.append(" ")
        elif nxt == "n":
            out.append("\n")
        elif nxt == "t":
            out.append("\t")
        elif nxt == "r":
            out.append("\r")
        elif nxt == "\\":
            out.append("\\")
        else:
            return None
        i += 2
    return "".join(out)

def split_desktop_exec(decoded: str) -> list[str] | None:
    tokens: list[str] = []
    i = 0
    n = len(decoded)
    while i < n:
        while i < n and decoded[i] in (" ", "\t"):
            i += 1
        if i >= n:
            break
        if decoded[i] in ("\n", "\r"):
            return None
        if decoded[i] == '"':
            i += 1
            buf: list[str] = []
            closed = False
            while i < n:
                ch = decoded[i]
                if ch == '"':
                    i += 1
                    closed = True
                    break
                if ch == "\\":
                    if i + 1 >= n:
                        return None
                    nxt = decoded[i + 1]
                    if nxt not in DESKTOP_QUOTED_ESCAPES:
                        return None
                    buf.append(nxt)
                    i += 2
                elif ch in ("`", "$"):
                    return None
                else:
                    buf.append(ch)
                    i += 1
            if not closed:
                return None
            if i < n and decoded[i] not in (" ", "\t"):
                return None
            tokens.append("".join(buf))
        else:
            buf = []
            while i < n and decoded[i] not in (" ", "\t"):
                ch = decoded[i]
                if ch in ("\n", "\r") or ch in DESKTOP_RESERVED_CHARS:
                    return None
                buf.append(ch)
                i += 1
            tokens.append("".join(buf))
    return tokens if tokens else None

def apply_chdir(current_cwd: str | None, chdir_known: bool, new_dir: str) -> tuple[str | None, bool]:
    if os.path.isabs(new_dir):
        return (new_dir, True)
    if chdir_known and current_cwd is not None:
        return (os.path.join(current_cwd, new_dir), True)
    return (None, False)

def resolve_cmd_in_path(
    cmd: str,
    effective_path: str | None,
    effective_cwd: str | None,
) -> Path | None:
    if effective_path is None:
        try:
            effective_path = os.confstr("CS_PATH")
        except (AttributeError, ValueError, OSError):
            effective_path = "/usr/bin:/bin"
    if effective_path == "":
        return None
    for raw_entry in effective_path.split(os.pathsep):
        entry = raw_entry if raw_entry else "."
        if os.path.isabs(entry):
            base = entry
        elif effective_cwd is not None:
            base = os.path.join(effective_cwd, entry)
        else:
            return None
        cand = os.path.join(base, cmd)
        if os.path.isfile(cand) and os.access(cand, os.X_OK):
            return Path(cand)
    return None

def parse_desktop_exec(desktop_path: Path) -> tuple[str, str | None, str | None] | None:
    try:
        lines = desktop_path.read_text(encoding="utf-8-sig").splitlines()
    except OSError:
        return None
    in_desktop_entry = False
    exec_raw: str | None = None
    path_raw: str | None = None
    for raw_line in lines:
        line = raw_line.strip()
        if not line or line.startswith("#"):
            continue
        if line.startswith("[") and line.endswith("]"):
            in_desktop_entry = (line == "[Desktop Entry]")
            continue
        if not in_desktop_entry:
            continue
        key, sep, val = raw_line.partition("=")
        if not sep:
            continue
        k = key.strip()
        if k == "Exec" and exec_raw is None:
            exec_raw = val.strip(" \t")
        elif k == "Path" and path_raw is None:
            path_raw = val.strip(" \t")
    if not exec_raw:
        return None
    exec_decoded = decode_desktop_string(exec_raw)
    if not exec_decoded:
        return None
    tokens = split_desktop_exec(exec_decoded)
    if not tokens:
        return None

    env_path: str | None = None
    env_cleared = False
    env_chdir: str | None = None
    chdir_known = False
    if path_raw is not None:
        path_decoded = decode_desktop_string(path_raw)
        if path_decoded and os.path.isabs(path_decoded):
            env_chdir = path_decoded
            chdir_known = True
    idx = 0
    split_expansions = 0

    while idx < len(tokens) and tokens[idx] in ("env", "/usr/bin/env", "/bin/env"):
        idx += 1
        options_done = False
        while idx < len(tokens):
            tok = tokens[idx]
            if not options_done:
                if tok == "--":
                    options_done = True
                    idx += 1
                    continue
                if tok in ("-", "-i", "--ignore-environment"):
                    env_cleared = True
                    env_path = None
                    idx += 1
                    continue
                if tok in ("-0", "--null"):
                    idx += 1
                    continue
                if tok in ("-u", "--unset"):
                    if idx + 1 >= len(tokens) or not tokens[idx + 1]:
                        return None
                    if tokens[idx + 1] == "PATH":
                        env_cleared = True
                        env_path = None
                    idx += 2
                    continue
                if tok.startswith("--unset="):
                    var = tok[len("--unset="):]
                    if not var:
                        return None
                    if var == "PATH":
                        env_cleared = True
                        env_path = None
                    idx += 1
                    continue
                if tok in ("-C", "--chdir"):
                    if idx + 1 >= len(tokens) or not tokens[idx + 1]:
                        return None
                    env_chdir, chdir_known = apply_chdir(env_chdir, chdir_known, tokens[idx + 1])
                    idx += 2
                    continue
                if tok.startswith("--chdir="):
                    val = tok[len("--chdir="):]
                    if not val:
                        return None
                    env_chdir, chdir_known = apply_chdir(env_chdir, chdir_known, val)
                    idx += 1
                    continue
                if tok in ("-S", "--split-string") or tok.startswith("--split-string="):
                    if tok.startswith("--split-string="):
                        raw_split = tok[len("--split-string="):]
                        consume = 1
                    else:
                        if idx + 1 >= len(tokens):
                            return None
                        raw_split = tokens[idx + 1]
                        consume = 2
                    if "$" in raw_split or "\\" in raw_split or split_expansions >= 8:
                        return None
                    try:
                        expanded = shlex.split(raw_split, posix=True)
                    except ValueError:
                        return None
                    split_expansions += 1
                    tokens[idx : idx + consume] = expanded
                    continue
                if tok.startswith("--"):
                    return None
                if tok.startswith("-") and len(tok) > 1:
                    j = 1
                    consumed_next = False
                    expanded_s = False
                    while j < len(tok):
                        flag = tok[j]
                        if flag == "i":
                            env_cleared = True
                            env_path = None
                            j += 1
                        elif flag == "0":
                            j += 1
                        elif flag == "u":
                            rest = tok[j + 1 :]
                            if rest:
                                var = rest
                            else:
                                if idx + 1 >= len(tokens) or not tokens[idx + 1]:
                                    return None
                                var = tokens[idx + 1]
                                consumed_next = True
                            if var == "PATH":
                                env_cleared = True
                                env_path = None
                            break
                        elif flag == "C":
                            rest = tok[j + 1 :]
                            if rest:
                                val = rest
                            else:
                                if idx + 1 >= len(tokens) or not tokens[idx + 1]:
                                    return None
                                val = tokens[idx + 1]
                                consumed_next = True
                            env_chdir, chdir_known = apply_chdir(env_chdir, chdir_known, val)
                            break
                        elif flag == "S":
                            rest = tok[j + 1 :]
                            if rest:
                                raw_split = rest
                                consume = 1
                            else:
                                if idx + 1 >= len(tokens):
                                    return None
                                raw_split = tokens[idx + 1]
                                consume = 2
                            if "$" in raw_split or "\\" in raw_split or split_expansions >= 8:
                                return None
                            try:
                                expanded = shlex.split(raw_split, posix=True)
                            except ValueError:
                                return None
                            split_expansions += 1
                            tokens[idx : idx + consume] = expanded
                            expanded_s = True
                            break
                        else:
                            return None
                    if expanded_s:
                        continue
                    idx += 2 if consumed_next else 1
                    continue
            if "=" in tok:
                k, _, v = tok.partition("=")
                if k and "/" not in k and not k.startswith("-"):
                    options_done = True
                    if k == "PATH":
                        env_path = v
                    idx += 1
                    continue
            break
        if idx >= len(tokens):
            return None

    if idx >= len(tokens):
        return None
    cmd = tokens[idx]
    if not cmd or cmd.startswith("%"):
        return None
    if env_path is not None:
        effective_path: str | None = env_path
    elif env_cleared:
        try:
            effective_path = os.confstr("CS_PATH")
        except (AttributeError, ValueError, OSError):
            effective_path = "/usr/bin:/bin"
    else:
        effective_path = os.environ.get("PATH")
    return (cmd, effective_path, env_chdir if chdir_known else None)

canon_target_exe = canonical_path(target_exe_arg)
canon_app_dir = canonical_path(app_dir_arg)
canon_config_dir = canonical_path(config_dir_arg)

local_manifest = Path(config_dir_arg) / "steamvr-app.vrmanifest"
should_remove_local_manifest = False
local_manifest_live_other = False
local_removed_keys: set[str] = set()
local_live_claimed_keys: set[str] = set()

try:
    st_local = os.stat(local_manifest)
except (FileNotFoundError, NotADirectoryError):
    local_state = "missing"
except OSError:
    local_state = "unreadable"
else:
    local_state = "file" if stat.S_ISREG(st_local.st_mode) else "other"

if local_state == "file":
    local_apps, local_raw = read_manifest_apps(local_manifest)
    if local_apps is None:
        local_manifest_live_other = True
        local_live_claimed_keys.update(manifest_veto_keys(local_manifest, local_raw))
    else:
        canon_local_manifest = Path(canonical_path(local_manifest))
        if manifest_matches_uninstall(
            local_apps,
            local_manifest,
            canon_target_exe,
            canon_app_dir,
            canon_config_dir,
            local_manifest_live_other=False,
        ):
            should_remove_local_manifest = True
            for app in local_apps:
                key = app.get("app_key")
                if is_managed_app_key(key):
                    local_removed_keys.add(str(key).strip().lower())
        else:
            for app in local_apps:
                key = app.get("app_key")
                if not is_managed_app_key(key):
                    continue
                bin_path = extract_app_binary(app, canon_local_manifest)
                if bin_path is None or app_points_to_live_other(
                    app, canon_local_manifest, canon_target_exe, canon_app_dir
                ):
                    local_manifest_live_other = True
                    local_live_claimed_keys.add(str(key).strip().lower())
elif local_state != "missing":
    local_manifest_live_other = True
    local_live_claimed_keys.update(manifest_veto_keys(local_manifest))

steamvr_cfg_override = ""
for cand in (
    os.environ.get("DANGOFBT_STEAMVR_CONFIG_DIR", ""),
    os.environ.get("SLIMEVR_STEAMVR_CONFIG_DIR", ""),
):
    if cand and cand.strip():
        steamvr_cfg_override = cand
        break

steamvr_config_dirs: list[Path] = []
steamvr_config_from_override = False
seen_cfg_dirs: set[str] = set()
if steamvr_cfg_override:
    steamvr_config_from_override = True
    override_path = Path(canonical_path(steamvr_cfg_override))
    if override_path.is_dir():
        steamvr_config_dirs.append(override_path)
elif openvrpaths.is_file():
    try:
        raw = openvrpaths.read_text(encoding="utf-8-sig")
        vrpath_data = json.loads(raw) if raw.strip() else {}
    except (OSError, ValueError) as exc:
        print(f"Warning: could not parse {openvrpaths}: {exc}", file=sys.stderr)
        vrpath_data = {}
    if isinstance(vrpath_data, dict):
        for cfg in string_list(vrpath_data, "config"):
            if not os.path.isabs(cfg):
                continue
            norm_cfg = canonical_path(cfg)
            if norm_cfg not in seen_cfg_dirs and os.path.isdir(norm_cfg):
                seen_cfg_dirs.add(norm_cfg)
                steamvr_config_dirs.append(Path(cfg))

dir_states: list[dict[str, object]] = []
any_appconfig_matched_keys: set[str] = set()

for cfg_dir in steamvr_config_dirs:
    appconfig_path = cfg_dir / "appconfig.json"
    removed_keys: set[str] = set()
    live_claimed_keys: set[str] = set(local_live_claimed_keys)
    appconfig_parsed_ok = True
    appconfig_absent_or_empty = False

    try:
        st_ac = os.stat(appconfig_path)
    except (FileNotFoundError, NotADirectoryError):
        appconfig_state = "missing"
        appconfig_absent_or_empty = True
    except OSError as exc:
        print(f"Warning: could not access {appconfig_path}: {exc}", file=sys.stderr)
        appconfig_state = "error"
        appconfig_parsed_ok = False
    else:
        if stat.S_ISREG(st_ac.st_mode):
            appconfig_state = "file"
        else:
            print(f"Warning: {appconfig_path} is not a regular file", file=sys.stderr)
            appconfig_state = "error"
            appconfig_parsed_ok = False

    if appconfig_state == "file":
        try:
            raw = appconfig_path.read_text(encoding="utf-8-sig")
            if not raw.strip():
                appconfig_absent_or_empty = True
                appconfig = None
            else:
                appconfig = json.loads(raw)
        except (OSError, ValueError) as exc:
            print(f"Warning: could not parse {appconfig_path}: {exc}", file=sys.stderr)
            appconfig_parsed_ok = False
            appconfig = None

        if appconfig_parsed_ok and appconfig is not None:
            if isinstance(appconfig, dict):
                manifest_paths = appconfig.get("manifest_paths")
                if isinstance(manifest_paths, list):
                    new_paths = []
                    removed_msgs: list[str] = []
                    for entry in manifest_paths:
                        if not isinstance(entry, str) or not entry.strip():
                            new_paths.append(entry)
                            continue
                        if not os.path.isabs(entry):
                            new_paths.append(entry)
                            live_claimed_keys.update(candidate_managed_manifest_keys(Path(entry)))
                            continue
                        entry_path = Path(entry)
                        try:
                            st_entry = os.stat(entry_path)
                        except (FileNotFoundError, NotADirectoryError):
                            entry_state = "missing"
                        except OSError:
                            entry_state = "unreadable"
                        else:
                            entry_state = "file" if stat.S_ISREG(st_entry.st_mode) else "other"

                        if entry_state == "file":
                            apps, raw_data = read_manifest_apps(entry_path)
                            if apps is None:
                                live_claimed_keys.update(manifest_veto_keys(entry_path, raw_data))
                                new_paths.append(entry)
                                continue
                            canon_entry = Path(canonical_path(entry_path))
                            if manifest_matches_uninstall(
                                apps,
                                entry_path,
                                canon_target_exe,
                                canon_app_dir,
                                canon_config_dir,
                                local_manifest_live_other=local_manifest_live_other,
                            ):
                                for app in apps:
                                    key = app.get("app_key")
                                    if is_managed_app_key(key):
                                        norm_k = str(key).strip().lower()
                                        removed_keys.add(norm_k)
                                        any_appconfig_matched_keys.add(norm_k)
                                removed_msgs.append(
                                    f"Removed SteamVR manifest from {appconfig_path}: {entry}"
                                )
                            else:
                                for app in apps:
                                    key = app.get("app_key")
                                    if not is_managed_app_key(key):
                                        continue
                                    bin_path = extract_app_binary(app, canon_entry)
                                    if bin_path is not None:
                                        is_live_other = (
                                            bin_path.is_file()
                                            and not app_binary_matches_target(
                                                app, canon_entry, canon_target_exe, canon_app_dir
                                            )
                                        )
                                    else:
                                        is_live_other = True
                                    if is_live_other:
                                        live_claimed_keys.add(str(key).strip().lower())
                                new_paths.append(entry)
                        elif entry_state == "missing":
                            missing_key = missing_managed_manifest_key(
                                entry_path, canon_app_dir, canon_config_dir
                            )
                            if missing_key is not None:
                                removed_keys.add(missing_key)
                                any_appconfig_matched_keys.add(missing_key)
                                removed_msgs.append(
                                    f"Removed missing SteamVR manifest from {appconfig_path}: {entry}"
                                )
                            else:
                                new_paths.append(entry)
                        else:
                            live_claimed_keys.update(manifest_veto_keys(entry_path))
                            new_paths.append(entry)

                    if new_paths != manifest_paths:
                        appconfig["manifest_paths"] = new_paths
                        try:
                            write_json_atomic(appconfig_path, appconfig, indent=3)
                        except OSError as exc:
                            print(
                                f"Warning: could not write {appconfig_path}: {exc}",
                                file=sys.stderr,
                            )
                            appconfig_parsed_ok = False
                        else:
                            for msg in removed_msgs:
                                print(msg)
                elif manifest_paths is not None:
                    print(
                        f"Warning: unexpected manifest_paths type in {appconfig_path}",
                        file=sys.stderr,
                    )
                    appconfig_parsed_ok = False
            else:
                print(f"Warning: expected JSON object in {appconfig_path}", file=sys.stderr)
                appconfig_parsed_ok = False

    dir_states.append(
        {
            "cfg_dir": cfg_dir,
            "appconfig_parsed_ok": appconfig_parsed_ok,
            "appconfig_absent_or_empty": appconfig_absent_or_empty,
            "removed_keys": removed_keys,
            "live_claimed_keys": live_claimed_keys,
        }
    )

primary_idx: int | None = None
if dir_states:
    if steamvr_config_from_override or len(dir_states) == 1:
        primary_idx = 0
    else:
        for i, st in enumerate(dir_states):
            if (st["cfg_dir"] / "steamvr.vrsettings").is_file():
                primary_idx = i
                break
        if primary_idx is None:
            primary_idx = 0

if local_removed_keys and primary_idx is not None:
    primary_state = dir_states[primary_idx]
    if primary_state["appconfig_parsed_ok"] and primary_state["appconfig_absent_or_empty"]:
        for key in local_removed_keys:
            if key not in any_appconfig_matched_keys:
                primary_state["removed_keys"].add(key)

for st in dir_states:
    cfg_dir = st["cfg_dir"]
    vrappconfig_dir = cfg_dir / "vrappconfig"
    if st["appconfig_parsed_ok"] and vrappconfig_dir.is_dir():
        for key in MANAGED_VRAPPCONFIG_KEYS:
            if key not in st["removed_keys"] or key in st["live_claimed_keys"]:
                continue
            vrcfg = vrappconfig_dir / f"{key}.vrappconfig"
            if vrcfg.is_file():
                try:
                    vrcfg.unlink()
                    print(f"Removed SteamVR app config: {vrcfg}")
                except OSError as exc:
                    print(f"Warning: could not remove {vrcfg}: {exc}", file=sys.stderr)

if should_remove_local_manifest and local_manifest.is_file():
    try:
        local_manifest.unlink()
        print(f"Removed SteamVR app manifest: {local_manifest}")
    except OSError as exc:
        print(f"Warning: could not remove {local_manifest}: {exc}", file=sys.stderr)

desktop_file = Path(xdg_cfg_arg) / "autostart" / "dev.dangovr.dangofbt.desktop"
if desktop_file.is_file():
    parsed_exec = parse_desktop_exec(desktop_file)
    if parsed_exec is not None:
        exec_bin, effective_path, env_chdir = parsed_exec
        should_remove_desktop = False
        resolved_exec: Path | None = None
        if os.path.isabs(exec_bin):
            resolved_exec = Path(exec_bin)
        elif "/" in exec_bin:
            if env_chdir and os.path.isabs(env_chdir):
                resolved_exec = Path(os.path.join(env_chdir, exec_bin))
        else:
            resolved_exec = resolve_cmd_in_path(exec_bin, effective_path, env_chdir)

        if resolved_exec is not None:
            if canonical_path(resolved_exec) == canon_target_exe:
                should_remove_desktop = True
            elif not resolved_exec.exists():
                should_remove_desktop = True

        if should_remove_desktop:
            try:
                desktop_file.unlink()
                print(f"Removed XDG autostart entry: {desktop_file}")
            except OSError as exc:
                print(f"Warning: could not remove {desktop_file}: {exc}", file=sys.stderr)
PY
}

if [ "$action" = "uninstall" ]; then
  ctx_json="$(resolve_uninstall_context)"
  resolved_target_exe="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["target_exe"])' "$ctx_json")"
  resolved_app_dir="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["app_dir"])' "$ctx_json")"
  resolved_config_dir="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["config_dir"])' "$ctx_json")"
  resolved_explicit_driver_dir="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["explicit_driver_dir"])' "$ctx_json")"
  resolved_xdg_cfg="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["xdg_config_home"])' "$ctx_json")"

  if [ -f "$resolved_app_dir/drivers/keep" ]; then
    keep_driver=1
  fi

  if [ "$keep_driver" = "0" ]; then
    info_json="$(read_driver_info)"
    found="$(python3 -c 'import json, sys; print("1" if json.loads(sys.argv[1])["found"] else "0")' "$info_json")"
    vrpathreg="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["vrpathreg"])' "$info_json")"
    settings_path="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["settings"])' "$info_json")"

    if [ "$found" = "1" ]; then
      drv_plan="$(classify_uninstall_drivers "$resolved_app_dir" "$resolved_explicit_driver_dir")"
      drv_valid="$(python3 -c 'import json, sys; print("1" if json.loads(sys.argv[1])["valid"] else "0")' "$drv_plan")"
      remove_json="$(python3 -c 'import json, sys; print(json.dumps(json.loads(sys.argv[1])["remove"]))' "$drv_plan")"
      surviving_dango_count="$(python3 -c 'import json, sys; print(len(json.loads(sys.argv[1])["surviving_dango"]))' "$drv_plan")"
      surviving_legacy_count="$(python3 -c 'import json, sys; print(len(json.loads(sys.argv[1])["surviving_legacy"]))' "$drv_plan")"
      mapfile -t uninstall_remove_paths < <(python3 -c 'import json, sys; [print(p) for p in json.loads(sys.argv[1])["remove"]]' "$drv_plan")

      if [ "${#uninstall_remove_paths[@]}" -gt 0 ]; then
        fallback_edit=0
        if [ -n "$vrpathreg" ] && [ -x "$vrpathreg" ]; then
          for target in "${uninstall_remove_paths[@]}"; do
            if "$vrpathreg" removedriver "$target"; then
              echo "Unregistered SteamVR driver: $target"
            else
              echo "Warning: vrpathreg removedriver failed for $target; falling back to openvrpaths.vrpath edit." >&2
              fallback_edit=1
            fi
          done
        else
          fallback_edit=1
        fi
        if [ "$fallback_edit" = "1" ]; then
          remove_drivers_from_openvrpaths "$remove_json"
        fi
      fi

      if [ "$drv_valid" = "1" ] && [ "$surviving_dango_count" = "0" ] && [ -n "$settings_path" ] && [ -f "$settings_path" ]; then
        changes=("$BUNDLED_ID" false)
        if [ "$surviving_legacy_count" = "0" ]; then
          changes+=("$LEGACY_ID" false)
        fi
        if [ "$restore_official" = "1" ]; then
          changes+=(slimevr true)
        fi
        if set_drivers "${changes[@]}"; then
          echo "Updated SteamVR driver settings."
        else
          echo "Warning: skipped updating SteamVR driver settings ($settings_path)." >&2
        fi
      fi
    fi
  fi

  cleanup_steamvr_and_autostart "$resolved_target_exe" "$resolved_app_dir" "$resolved_config_dir" "$resolved_xdg_cfg"
  exit 0
fi

info_json="$(read_driver_info)"
found="$(python3 -c 'import json, sys; print("1" if json.loads(sys.argv[1])["found"] else "0")' "$info_json")"
vrpathreg="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["vrpathreg"])' "$info_json")"
settings_path="$(python3 -c 'import json, sys; print(json.loads(sys.argv[1])["settings"])' "$info_json")"

mapfile -t dango_paths < <(python3 -c 'import json, sys; [print(p) for p in json.loads(sys.argv[1])["dango"]]' "$info_json")
mapfile -t legacy_paths < <(python3 -c 'import json, sys; [print(p) for p in json.loads(sys.argv[1])["legacy"]]' "$info_json")
mapfile -t official_paths < <(python3 -c 'import json, sys; [print(p) for p in json.loads(sys.argv[1])["official"]]' "$info_json")

if [ "$action" = "status" ]; then
  echo "openvrpaths.vrpath: $openvrpaths ($([ "$found" = "1" ] && echo found || echo 'not found'))"
  echo "steamvr.vrsettings: ${settings_path:-not found}"
  echo "$BUNDLED_ID registered: $([ "${#dango_paths[@]}" -gt 0 ] && IFS='; ' echo "${dango_paths[*]}" || echo No)"
  echo "$BUNDLED_ID setting: $(get_vrsettings_state "$settings_path" "$BUNDLED_ID")"
  if [ "${#legacy_paths[@]}" -gt 0 ]; then
    echo "legacy $LEGACY_ID registered: $(IFS='; '; echo "${legacy_paths[*]}")"
    echo "legacy $LEGACY_ID setting: $(get_vrsettings_state "$settings_path" "$LEGACY_ID")"
  fi
  echo "SlimeVR driver detected: $([ "${#official_paths[@]}" -gt 0 ] && IFS='; ' echo "${official_paths[*]}" || echo No)"
  echo "SlimeVR driver setting: $(get_vrsettings_state "$settings_path" "slimevr")"
  exit 0
fi

if [ "$action" = "switch-official" ]; then
  set_drivers slimevr true "$BUNDLED_ID" false "$LEGACY_ID" false
  echo "Enabled the SlimeVR driver in SteamVR and disabled '$BUNDLED_ID'/'$LEGACY_ID'."
  exit 0
fi

if [ "$action" = "register" ] || [ "$action" = "unregister" ]; then
  if [ "$action" = "register" ]; then
    assert_managed_dir "$driver_dir" 1 0
  else
    assert_managed_dir "$driver_dir" 0 1
  fi
  if [ "$found" != "1" ]; then
    echo "Start SteamVR once to create $openvrpaths, then retry $action." >&2
    exit 1
  fi
  if [ -z "$vrpathreg" ] || [ ! -x "$vrpathreg" ]; then
    echo "SteamVR vrpathreg not found via $openvrpaths." >&2
    exit 1
  fi
fi

if [ "$action" = "unregister" ]; then
  declare -A seen=()
  for target in "${dango_paths[@]}" "${legacy_paths[@]}"; do
    if [ -z "${seen[$target]+x}" ]; then
      seen[$target]=1
      "$vrpathreg" removedriver "$target"
      echo "Unregistered SteamVR driver: $target"
    fi
  done
  changes=("$BUNDLED_ID" false "$LEGACY_ID" false)
  if [ "$restore_official" = "1" ]; then
    changes+=(slimevr true)
  fi
else
  if [ -f "$driver_dir/driver.vrdrivermanifest" ] && [ -x "$vrpathreg" ]; then
    if [ "$action" != "register" ]; then
      assert_managed_dir "$driver_dir" 1 0
    fi
    abs_dir="$(cd "$driver_dir" && pwd)"
    current=()
    for old in "${dango_paths[@]}"; do
      if [[ "$old" =~ ^"$abs_dir"/*$ ]]; then
        current+=("$old")
      fi
    done
    for old in "${legacy_paths[@]}" "${dango_paths[@]}"; do
      if [ "${#current[@]}" = "1" ] && [ "$old" = "${current[0]}" ]; then
        continue
      fi
      "$vrpathreg" removedriver "$old"
      echo "Unregistered SteamVR driver: $old"
    done
    if [ "${#current[@]}" != "1" ]; then
      "$vrpathreg" adddriver "$abs_dir"
      echo "Registered SteamVR driver: $abs_dir"
    fi
  fi
  changes=("$BUNDLED_ID" true "$LEGACY_ID" false)
  if [ "$action" != "register" ] || [ "$keep_official" = "0" ]; then
    changes+=(slimevr false)
  fi
fi
set_drivers "${changes[@]}"
echo "Updated SteamVR driver settings."
