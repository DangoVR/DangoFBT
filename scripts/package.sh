#!/usr/bin/env bash
# Packages DangoFBT for Linux or macOS.
# Linux bundles the SteamVR driver and dashboard overlay.
#
# Usage:
#   scripts/package.sh [--target linux|macos] [--format tar|deb|rpm|appimage|flatpak] [--out <dir>]
#
# Optional environment:
#   DANGOFBT_OPENVR_LIB=/path/to/libopenvr_api.so  stage OpenVR runtime alongside DangoFBT
set -euo pipefail

cd "$(dirname "$0")/.."

target=""
format=""
out_dir=".nsh/out"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --target)
      target="${2:-}"
      shift 2
      ;;
    --format)
      format="${2:-}"
      shift 2
      ;;
    --out)
      out_dir="${2:-}"
      shift 2
      ;;
    -h | --help)
      sed -n '2,9p' "$0"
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

step() { printf '\n\033[1m== %s\033[0m\n' "$*"; }

command -v nsh > /dev/null || { echo "nsh not on PATH" >&2; exit 1; }

if [ -z "${DANGOFBT_BUILD_TIME_UTC:-}" ]; then
  export DANGOFBT_BUILD_TIME_UTC="${SLIMEVR_BUILD_TIME_UTC:-$(date -u +%Y-%m-%dT%H:%M:%SZ)}"
fi
if [ -z "${DANGOFBT_BUILD_GIT_SHA:-}" ]; then
  resolved_sha="${SLIMEVR_BUILD_GIT_SHA:-}"
  if [ -z "$resolved_sha" ] && [ -e .git ] && command -v git > /dev/null; then
    resolved_sha="$(git rev-parse --short HEAD 2>/dev/null || true)"
  elif [ -z "$resolved_sha" ] && [ -f .dangofbt-git-sha ]; then
    resolved_sha="$(tr -d '[:space:]' < .dangofbt-git-sha || true)"
  fi
  if [ -n "$resolved_sha" ]; then
    export DANGOFBT_BUILD_GIT_SHA="$resolved_sha"
  fi
fi
echo "build metadata: gitSha=${DANGOFBT_BUILD_GIT_SHA:-unknown} buildTime=${DANGOFBT_BUILD_TIME_UTC}"

pkg_args=(. --target "$target" --out "$out_dir")
if [ "$target" = macos ]; then
  pkg_args+=(--sign -)
elif [ "$format" = flatpak ]; then
  flatpak_id=dev.dangovr.DangoFBT
  command -v flatpak >/dev/null || { echo "flatpak is required for --format flatpak" >&2; exit 1; }
  flatpak info org.gnome.Platform//51 >/dev/null
  pkg_args+=(--id "$flatpak_id")
elif [ -n "$format" ] && [ "$format" != "tar" ]; then
  pkg_args+=(--format "$format")
fi

# Let Cargo check the embedded Fluent catalogs and build metadata outside NSH's input list.
rm -f .nsh/rust-describe/.built/*-nsh-app-dangofbt-native-"$target"-app-*---profile-runner.json

if [ "$target" != linux ]; then
  step "nsh package ${pkg_args[*]}"
  exec nsh package "${pkg_args[@]}"
fi

command -v woff2_decompress >/dev/null || { echo "woff2_decompress is required for Linux overlay fonts" >&2; exit 1; }

step "build SteamVR driver"
cargo build --release -p dangofbt-openvr-driver

target_dir="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
driver_lib="$target_dir/release/libdangofbt_openvr_driver.so"
[ -f "$driver_lib" ] || { echo "missing built driver: $driver_lib" >&2; exit 1; }

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
step "build SteamVR overlay UI"
nsh build crates/dangofbt-overlay/ui --out "$work/overlay-ui"
[ -s "$work/overlay-ui/bundle.js" ] || { echo "Missing or empty SteamVR overlay bundle" >&2; exit 1; }

app_dir="$work/steamvr"
resources=crates/dangofbt-overlay/resources
mkdir -p "$app_dir/input"
install -m 644 "$work/overlay-ui/bundle.js" "$app_dir/overlay.js"
install -m 644 "$resources/dashboard.vrmanifest" "$app_dir/"
install -m 644 "$resources"/input/*.json "$app_dir/input/"
install -m 644 assets/icons/icon-rounded.png "$app_dir/dango-dashboard.png"
install -m 755 "scripts/steamvr-driver.sh" "$app_dir/steamvr-driver.sh"

# The windowless text engine registers TTF faces directly.
install -Dm644 packaging/linux/fonts/LICENSE.txt "$app_dir/overlay-fonts/LICENSE.txt"
for font in 'assets/fonts/NotoSansSC-UI[wght].woff2' packaging/linux/fonts/NotoSansCJKkr-Hangul.woff2; do
  name="${font##*/}"
  cp "$font" "$work/$name"
  woff2_decompress "$work/$name"
  install -m644 "$work/${name%.woff2}.ttf" "$app_dir/overlay-fonts/"
done

driver_stage="$app_dir/drivers/dangofbt"
mkdir -p "$driver_stage/bin/linux64"
install -m 644 "crates/dangofbt-openvr-driver/resources/driver.vrdrivermanifest" "$driver_stage/driver.vrdrivermanifest"
cp -R "crates/dangofbt-openvr-driver/resources/resources" "$driver_stage/resources"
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

openvr_src="${DANGOFBT_OPENVR_LIB:-${SLIMEVR_OPENVR_LIB:-}}"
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
  rm -f "$4/$5/dangofbt-overlay"
  cp -a "$work/steamvr/." "$4/$5/"
  python3 - "$4/$5" <<'PY'
import json, os, sys
from pathlib import Path

root = Path(sys.argv[1])
app = json.loads((root / "dashboard.vrmanifest").read_bytes())["applications"][0]
binary = root / app["binary_path_linux"]
if not os.access(binary, os.X_OK):
    sys.exit(f"Missing SteamVR executable: {binary}")
actions = root / app["action_manifest_path"]
bindings = json.loads(actions.read_bytes())["default_bindings"]
for path in [root / app["image_path"], *(actions.parent / b["binding_url"] for b in bindings)]:
    if not path.is_file():
        sys.exit(f"Missing SteamVR resource: {path}")
PY
  printf '%s\n' "$5" >"$work/staged"
fi
exec "$DANGOFBT_TAR" "$@"
EOF
chmod 755 "$work/tar"
step "nsh package ${pkg_args[*]}"
DANGOFBT_TAR="$(type -P tar)" DANGOFBT_OUT="$(realpath -m "$out_dir")" \
  PATH="$work:$PATH" nsh package "${pkg_args[@]}"
[ -s "$work/staged" ] || { echo "NSH skipped SteamVR staging before archiving" >&2; exit 1; }
app_name="$(<"$work/staged")"
app_dir="$out_dir/$app_name"
echo "packaged: $app_dir and $app_dir.tar.gz"
if [ "$format" = flatpak ]; then
  step "bundle the complete Linux app for GNOME 51"
  build="$work/build"
  flatpak build-init "$build" "$flatpak_id" org.gnome.Platform org.gnome.Platform 51
  files="$build/files"
  mkdir -p "$files/bin" "$files/share"
  cp -a "$app_dir"/{DangoFBT,nsh,drivers,steamvr-driver.sh,overlay.js,overlay-fonts,dashboard.vrmanifest,dango-dashboard.png,input} "$files/bin/"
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
  flatpak build-export "$work/repo" "$build" stable
  flatpak build-bundle --runtime-repo=https://flathub.org/repo/flathub.flatpakrepo \
    "$work/repo" "$out_dir/$app_name.flatpak" "$flatpak_id" stable
  echo "packaged: $out_dir/$app_name.flatpak"
fi
