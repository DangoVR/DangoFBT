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

openvrpaths="${XDG_CONFIG_HOME:-$HOME/.config}/openvr/openvrpaths.vrpath"

read_driver_info() {
  python3 - "$openvrpaths" "$BUNDLED_ID" "$LEGACY_ID" <<'PY'
import json, os, sys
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
        return str(json.loads(p.read_text(encoding="utf-8")).get("name", ""))
    except Exception:
        return None

if openvrpaths.is_file():
    try:
        data = json.loads(openvrpaths.read_text(encoding="utf-8"))
    except Exception:
        data = {}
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
        leaf = Path(entry).name
        if name == bundled_id or (name is None and leaf == bundled_id):
            out["dango"].append(entry)
        elif name == legacy_id or (name is None and leaf == legacy_id):
            out["legacy"].append(entry)
        elif name is not None and name.lower() == "slimevr":
            out["official"].append(entry)

print(json.dumps(out))
PY
}

set_vrsettings_enable() {
  local settings_path="$1"
  local drv_id="$2"
  local enable_val="$3"
  [ -n "$settings_path" ] || return 0
  python3 - "$settings_path" "$drv_id" "$enable_val" <<'PY'
import json, sys
from pathlib import Path

path = Path(sys.argv[1])
driver_id = sys.argv[2]
enable = sys.argv[3].lower() == "true"

path.parent.mkdir(parents=True, exist_ok=True)
data = {}
if path.is_file():
    try:
        raw = path.read_text(encoding="utf-8").strip()
        if raw:
            data = json.loads(raw)
    except Exception:
        data = {}
if not isinstance(data, dict):
    data = {}

target_key = f"driver_{driver_id}"
for k in list(data.keys()):
    if k.lower() == target_key.lower():
        target_key = k
        break

sec = data.get(target_key)
if not isinstance(sec, dict):
    sec = {}
sec["enable"] = enable
if enable and "blocked_by_safe_mode" in sec:
    sec["blocked_by_safe_mode"] = False
data[target_key] = sec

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
  set_vrsettings_enable "$settings_path" "slimevr" "true"
  set_vrsettings_enable "$settings_path" "$BUNDLED_ID" "false"
  set_vrsettings_enable "$settings_path" "$LEGACY_ID" "false"
  echo "Switched SteamVR settings to official 'slimevr' (enabled) and disabled '$BUNDLED_ID'/'$LEGACY_ID'."
  exit 0
fi

if [ "$action" = "switch-dango" ] || [ "$action" = "switch-rust" ]; then
  if [ -f "$driver_dir/driver.vrdrivermanifest" ] && [ -n "$vrpathreg" ] && [ -x "$vrpathreg" ]; then
    assert_managed_dir "$driver_dir" 1 0
    abs_dir="$(cd "$(dirname "$driver_dir")" && pwd)/$(basename "$driver_dir")"
    for legacy in "${legacy_paths[@]}"; do
      [ -n "$legacy" ] || continue
      "$vrpathreg" removedriver "$legacy"
      echo "Unregistered legacy $LEGACY_ID driver: $legacy"
    done
    "$vrpathreg" adddriver "$abs_dir"
  fi
  set_vrsettings_enable "$settings_path" "$BUNDLED_ID" "true"
  set_vrsettings_enable "$settings_path" "$LEGACY_ID" "false"
  set_vrsettings_enable "$settings_path" "slimevr" "false"
  echo "Switched SteamVR settings to '$BUNDLED_ID' (enabled) and disabled official 'slimevr'."
  exit 0
fi

if [ "$action" = "register" ]; then
  assert_managed_dir "$driver_dir" 1 0
  if [ "$found" != "1" ]; then
    echo "SteamVR not detected ($openvrpaths not found); skipping register."
    exit 0
  fi
  if [ -z "$vrpathreg" ] || [ ! -x "$vrpathreg" ]; then
    echo "SteamVR vrpathreg not found; skipping register."
    exit 0
  fi
  abs_dir="$(cd "$(dirname "$driver_dir")" && pwd)/$(basename "$driver_dir")"
  for legacy in "${legacy_paths[@]}"; do
    [ -n "$legacy" ] || continue
    "$vrpathreg" removedriver "$legacy"
    echo "Unregistered legacy $LEGACY_ID driver: $legacy"
  done
  for old in "${dango_paths[@]}"; do
    [ -n "$old" ] || continue
    if [ "$old" != "$abs_dir" ]; then
      "$vrpathreg" removedriver "$old"
    fi
  done
  "$vrpathreg" adddriver "$abs_dir"
  echo "Registered SteamVR driver: $abs_dir"
  set_vrsettings_enable "$settings_path" "$BUNDLED_ID" "true"
  set_vrsettings_enable "$settings_path" "$LEGACY_ID" "false"
  if [ "$keep_official" = "0" ] && [ "${#official_paths[@]}" -gt 0 ]; then
    set_vrsettings_enable "$settings_path" "slimevr" "false"
    echo "Enabled '$BUNDLED_ID' and disabled official 'slimevr' in SteamVR settings."
  else
    echo "Enabled '$BUNDLED_ID' in SteamVR settings."
  fi
  exit 0
fi

if [ "$action" = "unregister" ]; then
  assert_managed_dir "$driver_dir" 0 1
  if [ "$found" != "1" ]; then
    echo "SteamVR not detected ($openvrpaths not found); skipping unregister."
    exit 0
  fi
  if [ -z "$vrpathreg" ] || [ ! -x "$vrpathreg" ]; then
    echo "SteamVR vrpathreg not found; skipping unregister."
    exit 0
  fi
  abs_dir="$(cd "$(dirname "$driver_dir")" 2>/dev/null && pwd)/$(basename "$driver_dir")"
  declare -A seen=()
  for target in "$abs_dir" "${dango_paths[@]}" "${legacy_paths[@]}"; do
    [ -n "$target" ] || continue
    if [ -z "${seen[$target]+x}" ]; then
      seen[$target]=1
      "$vrpathreg" removedriver "$target"
      echo "Unregistered SteamVR driver: $target"
    fi
  done
  set_vrsettings_enable "$settings_path" "$BUNDLED_ID" "false"
  set_vrsettings_enable "$settings_path" "$LEGACY_ID" "false"
  if [ "$restore_official" = "1" ] && [ "${#official_paths[@]}" -gt 0 ]; then
    set_vrsettings_enable "$settings_path" "slimevr" "true"
    echo "Re-enabled official 'slimevr' driver in SteamVR settings."
  fi
  exit 0
fi
