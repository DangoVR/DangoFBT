#!/usr/bin/env bash
# Manages the bundled `dangofbt` OpenVR driver with SteamVR via `vrpathreg`,
# auto-migrates legacy `slimevr_rust` registrations, and switches between `dangofbt`
# and official `slimevr` in SteamVR settings without ever unregistering or modifying
# the official `slimevr` driver installation.
#
# Usage:
#   steamvr-driver.sh register [driver_dir] [--keep-official-enabled]
#   steamvr-driver.sh unregister [driver_dir] [--restore-official]
#   steamvr-driver.sh switch-dango|switch-rust [driver_dir]
#   steamvr-driver.sh switch-official
#   steamvr-driver.sh status
set -euo pipefail

BUNDLED_ID="dangofbt"
LEGACY_ID="slimevr_rust"

action="${1:-}"
shift || true

script_dir="$(cd "$(dirname "$0")" && pwd)"
driver_dir=""
keep_official=0
restore_official=0

while [ "$#" -gt 0 ]; do
  case "$1" in
    --keep-official-enabled) keep_official=1; shift ;;
    --restore-official) restore_official=1; shift ;;
    -h | --help)
      sed -n '2,12p' "$0"
      exit 0
      ;;
    *)
      if [ -z "$driver_dir" ]; then
        driver_dir="$1"
        shift
      else
        echo "Unknown argument: $1" >&2
        exit 2
      fi
      ;;
  esac
done

driver_dir="${driver_dir:-$script_dir/drivers/$BUNDLED_ID}"

case "$action" in
  register | unregister | switch-dango | switch-rust | switch-official | status) ;;
  *)
    echo "Usage: $0 register|unregister|switch-dango|switch-rust|switch-official|status [driver_dir]" >&2
    exit 2
    ;;
esac

openvrpaths="${VR_PATHREG_OVERRIDE:-${XDG_CONFIG_HOME:-$HOME/.config}/openvr/openvrpaths.vrpath}"

read_driver_info() {
  python3 - "$openvrpaths" "$BUNDLED_ID" "$LEGACY_ID" <<'PY'
import json, sys
from pathlib import Path

openvrpaths = Path(sys.argv[1])
bundled_id = sys.argv[2]
legacy_id = sys.argv[3]

out = {
    "found": openvrpaths.is_file(),
    "vrpathreg": "",
    "settings": "",
    "dango": [],
    "legacy": [],
    "official": [],
}

def manifest_name(d: str) -> str | None:
    p = Path(d) / "driver.vrdrivermanifest"
    if not p.is_file():
        return None
    try:
        return str(json.loads(p.read_text(encoding="utf-8-sig")).get("name", "")).lower()
    except Exception:
        return None

if openvrpaths.is_file():
    data = json.loads(openvrpaths.read_text(encoding="utf-8-sig"))
    for rt in data.get("runtime", []) or []:
        if not rt:
            continue
        cand = Path(rt) / "bin" / "linux64" / "vrpathreg"
        if not out["vrpathreg"] and cand.is_file():
            out["vrpathreg"] = str(cand)
        builtin = Path(rt) / "drivers" / "slimevr"
        if (builtin / "driver.vrdrivermanifest").is_file():
            out["official"].append(str(builtin))
    for cfg in data.get("config", []) or []:
        if not cfg:
            continue
        cand = Path(cfg) / "steamvr.vrsettings"
        if cand.is_file():
            out["settings"] = str(cand)
            break
    if not out["settings"]:
        for cfg in data.get("config", []) or []:
            if cfg:
                out["settings"] = str(Path(cfg) / "steamvr.vrsettings")
                break
    for entry in data.get("external_drivers", []) or []:
        if not entry:
            continue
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
  python3 - "$settings_path" "$@" <<'PY'
import http.client, json, sys
from pathlib import Path

def steamvr(endpoint, payload=None):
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

report = steamvr("/drivers/list.json")
drivers = report.get("drivers") if isinstance(report, dict) else None
changes = {}
write_settings = False
for driver, value in zip(sys.argv[2::2], sys.argv[3::2]):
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
if not sys.argv[1]:
    sys.exit("Cannot locate steamvr.vrsettings")
path = Path(sys.argv[1])
raw = path.read_text(encoding="utf-8-sig") if path.exists() else ""
data = json.loads(raw) if raw.strip() else {}
if not isinstance(data, dict):
    sys.exit(f"Expected a JSON object in {path}")
for target, enable in changes.items():
    key = next((k for k in data if k.lower() == target), target)
    section = data.setdefault(key, {})
    if not isinstance(section, dict):
        sys.exit(f"Invalid {key} section in {path}")
    section["enable"] = enable
    if enable and "blocked_by_safe_mode" in section:
        section["blocked_by_safe_mode"] = False

path.parent.mkdir(parents=True, exist_ok=True)
path.write_text(json.dumps(data, indent=3) + "\n", encoding="utf-8")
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
  echo "slimevr detected: $([ "${#official_paths[@]}" -gt 0 ] && IFS='; ' echo "${official_paths[*]}" || echo No)"
  echo "slimevr setting: $(get_vrsettings_state "$settings_path" "slimevr")"
  exit 0
fi

if [ "$action" = "switch-official" ]; then
  set_drivers slimevr true "$BUNDLED_ID" false "$LEGACY_ID" false
  echo "Switched SteamVR settings to official 'slimevr' (enabled) and disabled '$BUNDLED_ID'/'$LEGACY_ID'."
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
