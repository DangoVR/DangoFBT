#!/usr/bin/env bash
# Package NSH's iPad app with its system Settings page and physical USB driver.
# Usage: scripts/package-ipados.sh simulator|device|development
#
# Optional environment:
#   IPADOS_BUILD_NUMBER=<n>       Set the app, updater and DriverKit build number (1..65535).
#   IPADOS_EXPORT_ARCHIVE=1       Also export DangoFBT.xcarchive for device-signed builds.
#   IPADOS_ALLOW_DEV_SIGN=1       Allow get-task-allow on the host app in device-signed mode.
set -euo pipefail

_IPADOS_STAGE_DIR=""
cleanup_ipados_stage() {
  if [ -n "${_IPADOS_STAGE_DIR:-}" ] && [ -d "$_IPADOS_STAGE_DIR" ]; then
    rm -rf "$_IPADOS_STAGE_DIR"
  fi
}

verify_release_driverkit_entitlements() {
  local plist_path="$1"
  python3 - "$plist_path" <<'PY'
import plistlib
import sys
from pathlib import Path

EXPECTED_USB_IDS = {
    (4617, 30352),  # 0x1209:0x7690 SlimeNRF receiver/tracker
    (4617, 30354),  # 0x1209:0x7692 SlimeNRF receiver/tracker
}

path = Path(sys.argv[1])
if not path.is_file():
    sys.exit(f"Missing DriverKit entitlements file: {path}")

data = plistlib.loads(path.read_bytes())
if not isinstance(data, dict):
    sys.exit(f"{path}: expected plist dictionary")

if data.get("com.apple.developer.driverkit") is not True:
    sys.exit(f"{path}: missing com.apple.developer.driverkit = true")

if data.get("get-task-allow") is True:
    sys.exit(f"{path}: release DriverKit entitlements must not enable get-task-allow")

usb = data.get("com.apple.developer.driverkit.transport.usb")
if not isinstance(usb, list) or not usb:
    sys.exit(f"{path}: missing com.apple.developer.driverkit.transport.usb array")

found_ids = set()
for idx, entry in enumerate(usb):
    if not isinstance(entry, dict):
        sys.exit(f"{path}: transport.usb[{idx}] must be a dictionary")
    for key, val in entry.items():
        if isinstance(val, str) and val.strip() == "*":
            sys.exit(
                f"{path}: transport.usb[{idx}].{key} contains development wildcard '*' "
                "(release builds must use explicit vendor/product IDs from SlimeNRF.entitlements)"
            )
    vendor = entry.get("idVendor")
    product = entry.get("idProduct")
    if isinstance(vendor, bool) or not isinstance(vendor, int):
        sys.exit(f"{path}: transport.usb[{idx}].idVendor must be an integer, got {vendor!r}")
    if isinstance(product, bool) or not isinstance(product, int):
        sys.exit(f"{path}: transport.usb[{idx}].idProduct must be an integer, got {product!r}")
    pair = (vendor, product)
    if pair not in EXPECTED_USB_IDS:
        sys.exit(f"{path}: unexpected USB VID:PID {vendor:#06x}:{product:#06x} in transport.usb[{idx}]")
    found_ids.add(pair)

missing = EXPECTED_USB_IDS - found_ids
if missing:
    missing_str = ", ".join(f"{v:#06x}:{p:#06x}" for v, p in sorted(missing))
    sys.exit(f"{path}: missing required SlimeNRF USB VID:PID entries: {missing_str}")
PY
}

verify_release_host_entitlements() {
  local plist_path="$1"
  local allow_dev_sign="${2:-${IPADOS_ALLOW_DEV_SIGN:-0}}"
  python3 - "$plist_path" "$allow_dev_sign" <<'PY'
import plistlib
import sys
from pathlib import Path

path = Path(sys.argv[1])
allow_dev_sign = sys.argv[2] == "1"

if not path.is_file():
    sys.exit(f"Missing host entitlements file: {path}")

data = plistlib.loads(path.read_bytes())
if not isinstance(data, dict):
    sys.exit(f"{path}: expected plist dictionary")

if data.get("com.apple.developer.driverkit.communicates-with-drivers") is not True:
    sys.exit(f"{path}: missing com.apple.developer.driverkit.communicates-with-drivers = true")

if data.get("get-task-allow") is True and not allow_dev_sign:
    sys.exit(
        f"{path}: device-signed distribution host entitlements must not enable get-task-allow "
        "(use an Apple Distribution signing identity/profile, or set IPADOS_ALLOW_DEV_SIGN=1 for dev-signed tests)"
    )
PY
}

strip_ipados_updater_packages() {
  local target_path="$1"
  python3 - "$target_path" <<'PY'
import json
import sys
from pathlib import Path

target = Path(sys.argv[1])
if target.is_file():
    candidates = [target]
elif target.is_dir():
    candidates = sorted(
        p for p in target.rglob("*.json")
        if not p.is_symlink() and p.is_file() and p.name in {"nsh-updater.json", "app.json", "nsh.json"}
    )
else:
    sys.exit(f"Missing iPadOS bundle or config path: {target}")

for cfg_path in candidates:
    raw = cfg_path.read_bytes()
    try:
        doc = json.loads(raw)
    except (UnicodeDecodeError, json.JSONDecodeError) as exc:
        sys.exit(f"{cfg_path}: invalid JSON while stripping updater.packages: {exc}")
    if not isinstance(doc, dict):
        continue
    changed = False
    if "packages" in doc:
        del doc["packages"]
        changed = True
    updater = doc.get("updater")
    if isinstance(updater, dict) and "packages" in updater:
        del updater["packages"]
        changed = True
    if changed:
        cfg_path.write_text(json.dumps(doc, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")

    verify = json.loads(cfg_path.read_bytes())
    if isinstance(verify, dict):
        if "packages" in verify or (isinstance(verify.get("updater"), dict) and "packages" in verify["updater"]):
            sys.exit(f"{cfg_path}: updater.packages must not remain in iPadOS bundle")
PY
}

configure_ipados_build() {
  local variant=$1
  unset DANGOFBT_MOBILE_PACKAGE_ID
  if [[ "$variant" == device-signed && "${IPADOS_ALLOW_DEV_SIGN:-0}" != 1 ]]; then
    export DANGOFBT_MOBILE_PACKAGE_ID=dev.dangovr.dangofbt
  fi
  IPADOS_BUILD_NUMBER=$(python3 - "${IPADOS_BUILD_NUMBER:-}" <<'PY'
import json
import re
import sys

with open("nsh.json", encoding="utf-8") as file:
    manifest = json.load(file)
build = sys.argv[1] or str(manifest["build"])
if not re.fullmatch(r"[1-9][0-9]{0,4}", build) or int(build) > 65535:
    sys.exit("IPADOS_BUILD_NUMBER must be an integer from 1 to 65535")
if "-main." in manifest["version"] and manifest["version"].split("-main.")[1] != build:
    sys.exit("IPADOS_BUILD_NUMBER must match the main preview build")
print(build)
PY
  )
  export IPADOS_BUILD_NUMBER
  export DANGOFBT_BUILD_TIME_UTC="${DANGOFBT_BUILD_TIME_UTC:-${SLIMEVR_BUILD_TIME_UTC:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}}"
  if [[ -z "${DANGOFBT_BUILD_GIT_SHA:-}" ]]; then
    DANGOFBT_BUILD_GIT_SHA=${SLIMEVR_BUILD_GIT_SHA:-}
    if [[ -z "$DANGOFBT_BUILD_GIT_SHA" && -e .git ]]; then
      DANGOFBT_BUILD_GIT_SHA=$(git rev-parse HEAD)
    elif [[ -z "$DANGOFBT_BUILD_GIT_SHA" && -f .dangofbt-git-sha ]]; then
      DANGOFBT_BUILD_GIT_SHA=$(<.dangofbt-git-sha)
    fi
    export DANGOFBT_BUILD_GIT_SHA
  fi
}

main() {
  cd "$(dirname "${BASH_SOURCE[0]}")/.."
  local target variant
  case "${1:-}" in
    simulator) target=ios-simulator ;;
    device) target=ios ;;
    development) target=ios; : "${IPADOS_APP_PROFILE:?set the iOS development mobileprovision path}" ;;
    *) echo "usage: $0 simulator|device|development" >&2; exit 2 ;;
  esac

  variant=$1
  if [[ "$variant" == device && -n "${IPADOS_SIGN_IDENTITY:-}${IPADOS_APP_PROFILE:-}${IPADOS_DRIVER_PROFILE:-}" ]]; then
    : "${IPADOS_SIGN_IDENTITY:?set the signing identity}"
    : "${IPADOS_APP_PROFILE:?set the iOS mobileprovision path}"
    : "${IPADOS_DRIVER_PROFILE:?set the installed DriverKit profile name or UUID}"
    variant=device-signed
  fi
  configure_ipados_build "$variant"
  local out="$PWD/.nsh/out/ios-$variant"
  local app="$out/DangoFBT.app"
  local build="$PWD/target/ipados/$variant"
  mkdir -p "$out" "$build"
  local stage
  stage=$(mktemp -d "$build/stage.XXXXXX")
  _IPADOS_STAGE_DIR="$stage"
  trap cleanup_ipados_stage EXIT

  local bundle="$stage/Payload/DangoFBT.app"
  local driver_id=dev.dangovr.dangofbt.SlimeNRF
  local host_entitlements="$stage/base/DangoFBT.entitlements"
  local team="" identity=""
  local signing=()

  if [[ "$variant" == device-signed ]]; then
    verify_release_driverkit_entitlements "ios/SlimeNRF/SlimeNRF.entitlements"
  fi

  if [[ "$variant" == development || "$variant" == device-signed ]]; then
    security cms -D -i "$IPADOS_APP_PROFILE" > "$stage/profile.plist"
    team=$(plutil -extract TeamIdentifier.0 raw "$stage/profile.plist")
  fi

  profile_grants() {
    [[ $(/usr/libexec/PlistBuddy -c "Print :Entitlements:$1" "$stage/profile.plist" 2>/dev/null) == true ]]
  }

  # iOS omits the desktop modules that createNativeBridge.ts imports during type checking.
  if [[ ! -f .nsh/tsconfig.json || ! -f .nsh/types/nsh/globals.d.ts || ! -f .nsh/types/dangofbt-native.d.ts ||
        ! -f .nsh/types/dangofbt-desktop-nshm.d.ts || ! -f .nsh/types/dangofbt-devtools-nshm.d.ts ]]; then
    nsh build . --release --out "$stage/nsh-types-warmup"
  fi

  # Only Cargo checks external inputs such as assets/i18n and nsh.json.
  rm -f .nsh/rust-describe/.built/*-nsh-app-*-ios-app*---profile-runner.json

  # NSH packages .appex targets only. Keep its intermediate IPA private until
  # the .dext and Settings.bundle have both been sealed into the app.
  if [[ "$variant" == device-signed ]]; then
    signing=(CODE_SIGN_STYLE=Manual "DEVELOPMENT_TEAM=$team" "CODE_SIGN_IDENTITY=$IPADOS_SIGN_IDENTITY"
             "PROVISIONING_PROFILE_SPECIFIER=$IPADOS_DRIVER_PROFILE"
             CODE_SIGN_ENTITLEMENTS=SlimeNRF.entitlements)
    identity=$IPADOS_SIGN_IDENTITY
    nsh package . --target ios --out "$stage/base" --sign "$IPADOS_SIGN_IDENTITY" --profile "$IPADOS_APP_PROFILE"
  elif [[ "$variant" == development ]]; then
    if [[ $(plutil -extract Entitlements.application-identifier raw "$stage/profile.plist") != "$team.dev.dangovr.dangofbt" ]] ||
       ! profile_grants get-task-allow || ! profile_grants com.apple.developer.driverkit.communicates-with-drivers; then
      echo "Expected a DangoFBT development profile with DriverKit communication enabled." >&2
      exit 1
    fi
    # Use Xcode's installed development profile without making any portal changes.
    signing=(CODE_SIGN_STYLE=Automatic "DEVELOPMENT_TEAM=$team" "CODE_SIGN_IDENTITY=Apple Development"
             CODE_SIGN_ENTITLEMENTS=SlimeNRF-Development.entitlements)
    nsh package . --target ios --out "$stage/base"
    plutil -extract ios.entitlements xml1 -o "$host_entitlements" nsh.json
    # Bonjour needs only the declared service types. Preserve an optional grant
    # for raw UDP tracker broadcasts, as NSH does for manual signing.
    if profile_grants com.apple.developer.networking.multicast; then
      /usr/libexec/PlistBuddy -c 'Add :com.apple.developer.networking.multicast bool true' "$host_entitlements"
    fi
    /usr/libexec/PlistBuddy -c "Add :application-identifier string $team.dev.dangovr.dangofbt" \
      -c "Add :com.apple.developer.team-identifier string $team" -c 'Add :get-task-allow bool true' "$host_entitlements"
  else
    signing=(CODE_SIGNING_ALLOWED=NO)
    nsh package . --target "$target" --out "$stage/base"
  fi
  mkdir "$stage/Payload"
  mv "$stage/base/DangoFBT.app" "$bundle"
  strip_ipados_updater_packages "$bundle"
  ditto ios/Settings.bundle "$bundle/Settings.bundle"
  if [[ "$variant" == development ]]; then
    cp "$IPADOS_APP_PROFILE" "$bundle/embedded.mobileprovision"
  fi
  plutil -replace CFBundleVersion -string "$IPADOS_BUILD_NUMBER" "$bundle/Info.plist"

  local short_version bundle_version dext
  short_version=$(plutil -extract CFBundleShortVersionString raw "$bundle/Info.plist")
  bundle_version=$(plutil -extract CFBundleVersion raw "$bundle/Info.plist")

  if [[ "$target" == ios-simulator ]]; then
    plutil -replace PreferenceSpecifiers.0.FooterText -string \
      "USB drivers require a physical iPad with an M-series chip. The simulator can use a virtual SlimeNRF receiver." \
      "$bundle/Settings.bundle/Root.plist"
    # The simulator runner's entitlements are already in its Mach-O image.
    codesign --force --sign - "$bundle"
    codesign --verify --deep --strict "$bundle"
  else
    xcodebuild -quiet -project ios/SlimeNRF/SlimeNRF.xcodeproj -target SlimeNRF \
      -configuration Release -sdk driverkit "SYMROOT=$build/products" "OBJROOT=$build/obj" \
      "CURRENT_PROJECT_VERSION=$bundle_version" \
      "MARKETING_VERSION=$short_version" \
      "${signing[@]}"
    dext="$bundle/SystemExtensions/$driver_id.dext"
    ditto "$build/products/Release-driverkit/$driver_id.dext" "$dext"
    xcrun lipo -verify_arch arm64 "$dext/$driver_id"
    test "$(plutil -extract CFBundlePackageType raw "$dext/Info.plist")" = DEXT
    if [[ "$variant" == development || "$variant" == device-signed ]]; then
      codesign --verify --strict "$dext"
      if [[ "$variant" == device-signed ]]; then
        codesign -d --entitlements - --xml "$dext" > "$stage/dext.entitlements" 2>/dev/null
        verify_release_driverkit_entitlements "$stage/dext.entitlements"
      fi
      if [[ "$variant" == development ]]; then
        # Sign the containing app with the exact certificate Xcode chose for the driver.
        codesign -d --extract-certificates="$stage/cert" "$dext"
        identity=$(shasum -a 1 "$stage/cert0" | awk '{print $1}')
      fi
      codesign --force --sign "$identity" --entitlements "$host_entitlements" "$bundle"
      codesign --verify --deep --strict "$bundle"
      if [[ "$variant" == device-signed ]]; then
        codesign -d --entitlements - --xml "$bundle" > "$stage/host-sealed.entitlements" 2>/dev/null
        verify_release_host_entitlements "$stage/host-sealed.entitlements"
      fi
      ditto -c -k --norsrc --keepParent "$stage/Payload" "$stage/DangoFBT.ipa"
      mv "$stage/DangoFBT.ipa" "$out/DangoFBT.ipa"

      local dext_version dext_build
      dext_version=$(plutil -extract CFBundleShortVersionString raw "$dext/Info.plist")
      dext_build=$(plutil -extract CFBundleVersion raw "$dext/Info.plist")
      echo "Verified iPadOS $variant bundle: app=${short_version} (${bundle_version}) dext=${dext_version} (${dext_build})"
      echo "Packaged IPA: $out/DangoFBT.ipa"

      if [[ "$variant" == device-signed && "${IPADOS_EXPORT_ARCHIVE:-0}" == "1" ]]; then
        local archive="$out/DangoFBT.xcarchive"
        rm -rf "$archive"
        mkdir -p "$archive/Products/Applications"
        ditto "$bundle" "$archive/Products/Applications/DangoFBT.app"
        python3 - "$archive/Info.plist" "$short_version" "$bundle_version" "$identity" <<'PY'
import datetime
import plistlib
import sys
from pathlib import Path

out_plist, short_ver, build_ver, sign_id = sys.argv[1:5]
info = {
    "ApplicationProperties": {
        "ApplicationPath": "Applications/DangoFBT.app",
        "CFBundleIdentifier": "dev.dangovr.dangofbt",
        "CFBundleShortVersionString": short_ver,
        "CFBundleVersion": build_ver,
        "SigningIdentity": sign_id,
    },
    "ArchiveVersion": 2,
    "CreationDate": datetime.datetime.now(datetime.timezone.utc),
    "Name": "DangoFBT",
    "SchemeName": "DangoFBT",
}
Path(out_plist).write_bytes(plistlib.dumps(info, fmt=plistlib.FMT_XML))
PY
        echo "Exported archive: $archive"
      fi
    else
      echo "Unsigned device build for link and bundle checks only."
    fi
  fi

  plutil -lint "$bundle/Settings.bundle/Root.plist"
  rm -rf "$app"
  mv "$bundle" "$app"
  echo "Packaged $app"
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  main "$@"
fi
