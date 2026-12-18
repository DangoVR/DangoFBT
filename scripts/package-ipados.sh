#!/usr/bin/env bash
# Package NSH's iPad app with its system Settings page and physical USB driver.
# Usage: scripts/package-ipados.sh simulator|device|development
set -euo pipefail
cd "$(dirname "$0")/.."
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
out="$PWD/.nsh/out/ios-$variant"
app="$out/DangoFBT.app"
build="$PWD/target/ipados/$variant"
mkdir -p "$out" "$build"
stage=$(mktemp -d "$build/stage.XXXXXX")
trap 'rm -rf "$stage"' EXIT
bundle="$stage/Payload/DangoFBT.app"
driver_id=dev.dangovr.dangofbt.SlimeNRF
host_entitlements="$stage/base/DangoFBT.entitlements"

if [[ "$variant" == development || "$variant" == device-signed ]]; then
  security cms -D -i "$IPADOS_APP_PROFILE" > "$stage/profile.plist"
  team=$(plutil -extract TeamIdentifier.0 raw "$stage/profile.plist")
fi

profile_grants() {
  [[ $(/usr/libexec/PlistBuddy -c "Print :Entitlements:$1" "$stage/profile.plist" 2>/dev/null) == true ]]
}

# NSH packages .appex targets only. Keep its intermediate IPA private until
# the .dext and Settings.bundle have both been sealed into the app.
if [[ "$variant" == device-signed ]]; then
  signing=(CODE_SIGN_STYLE=Manual "DEVELOPMENT_TEAM=$team" "CODE_SIGN_IDENTITY=$IPADOS_SIGN_IDENTITY"
           "PROVISIONING_PROFILE_SPECIFIER=$IPADOS_DRIVER_PROFILE")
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
ditto ios/Settings.bundle "$bundle/Settings.bundle"
if [[ "$variant" == development ]]; then
  cp "$IPADOS_APP_PROFILE" "$bundle/embedded.mobileprovision"
  if [[ -n "${IPADOS_BUILD_NUMBER:-}" ]]; then
    plutil -replace CFBundleVersion -string "$IPADOS_BUILD_NUMBER" "$bundle/Info.plist"
  fi
fi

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
    "CURRENT_PROJECT_VERSION=$(plutil -extract CFBundleVersion raw "$bundle/Info.plist")" \
    "MARKETING_VERSION=$(plutil -extract CFBundleShortVersionString raw "$bundle/Info.plist")" \
    "${signing[@]}"
  dext="$bundle/SystemExtensions/$driver_id.dext"
  ditto "$build/products/Release-driverkit/$driver_id.dext" "$dext"
  xcrun lipo -verify_arch arm64 "$dext/$driver_id"
  test "$(plutil -extract CFBundlePackageType raw "$dext/Info.plist")" = DEXT
  if [[ "$variant" == development || "$variant" == device-signed ]]; then
    codesign --verify --strict "$dext"
    if [[ "$variant" == development ]]; then
      # Sign the containing app with the exact certificate Xcode chose for the driver.
      codesign -d --extract-certificates="$stage/cert" "$dext"
      identity=$(shasum -a 1 "$stage/cert0" | awk '{print $1}')
    fi
    codesign --force --sign "$identity" --entitlements "$host_entitlements" "$bundle"
    codesign --verify --deep --strict "$bundle"
    ditto -c -k --norsrc --keepParent "$stage/Payload" "$stage/DangoFBT.ipa"
    mv "$stage/DangoFBT.ipa" "$out/DangoFBT.ipa"
  else
    echo "Unsigned device build for link and bundle checks only."
  fi
fi

plutil -lint "$bundle/Settings.bundle/Root.plist"
rm -rf "$app"
mv "$bundle" "$app"
echo "Packaged $app"
