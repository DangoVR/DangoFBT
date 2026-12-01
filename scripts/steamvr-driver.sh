#!/usr/bin/env bash
# Registers or unregisters the bundled `slimevr_rust` OpenVR driver with SteamVR via `vrpathreg`.
# Explicitly refuses to touch any other driver (such as upstream `slimevr`).
#
# Usage:
#   steamvr-driver.sh register [driver_dir]
#   steamvr-driver.sh unregister [driver_dir]
set -euo pipefail

action="${1:-}"
script_dir="$(cd "$(dirname "$0")" && pwd)"
driver_dir="${2:-$script_dir/drivers/slimevr_rust}"

if [ "$action" != "register" ] && [ "$action" != "unregister" ]; then
  echo "Usage: $0 register|unregister [driver_dir]" >&2
  exit 2
fi

if [ -f "$driver_dir/driver.vrdrivermanifest" ]; then
  manifest_name="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1])).get("name", ""))' "$driver_dir/driver.vrdrivermanifest" 2>/dev/null || true)"
  if [ "$manifest_name" != "slimevr_rust" ]; then
    echo "Refusing to $action driver \"$manifest_name\" (only slimevr_rust is managed)" >&2
    exit 1
  fi
elif [ "$action" = "register" ]; then
  echo "Missing driver.vrdrivermanifest in $driver_dir" >&2
  exit 1
elif [ "$(basename "$driver_dir")" != "slimevr_rust" ]; then
  echo "Refusing to unregister non-slimevr_rust directory: $driver_dir" >&2
  exit 1
fi

openvrpaths="${XDG_CONFIG_HOME:-$HOME/.config}/openvr/openvrpaths.vrpath"
if [ ! -f "$openvrpaths" ]; then
  echo "SteamVR not detected ($openvrpaths not found); skipping $action."
  exit 0
fi

vrpathreg="$(python3 - "$openvrpaths" <<'PY'
import json, os, sys
from pathlib import Path
try:
    data = json.load(open(sys.argv[1]))
except Exception:
    sys.exit(0)
for rt in data.get("runtime", []):
    cand = Path(rt) / "bin" / "linux64" / "vrpathreg"
    if cand.is_file():
        print(cand)
        sys.exit(0)
PY
)"

if [ -z "$vrpathreg" ] || [ ! -x "$vrpathreg" ]; then
  echo "SteamVR vrpathreg not found; skipping $action."
  exit 0
fi

abs_dir="$(cd "$(dirname "$driver_dir")" 2>/dev/null && pwd)/$(basename "$driver_dir")"
if [ "$action" = "register" ]; then
  "$vrpathreg" adddriver "$abs_dir"
  echo "Registered SteamVR driver: $abs_dir"
else
  "$vrpathreg" removedriver "$abs_dir"
  echo "Unregistered SteamVR driver: $abs_dir"
fi
