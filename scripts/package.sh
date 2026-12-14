#!/usr/bin/env bash
# Packages DangoFBT for Linux or macOS and bundles `dangofbt-bindings-provider`
# and the `dangofbt` SteamVR OpenVR driver on supported SteamVR platforms (Linux).
#
# Usage:
#   scripts/package.sh [--target linux|macos] [--format tar|deb|rpm|appimage|flatpak] [--out <dir>]
#
# Optional environment:
#   DANGOFBT_OPENVR_LIB=/path/to/libopenvr_api.so  stage OpenVR runtime alongside the helper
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
export SLIMEVR_BUILD_TIME_UTC="${SLIMEVR_BUILD_TIME_UTC:-$DANGOFBT_BUILD_TIME_UTC}"
if [ -z "${DANGOFBT_BUILD_GIT_SHA:-}" ]; then
  resolved_sha="${SLIMEVR_BUILD_GIT_SHA:-}"
  if [ -z "$resolved_sha" ] && [ -e .git ] && command -v git > /dev/null; then
    resolved_sha="$(git rev-parse --short HEAD 2>/dev/null || true)"
  elif [ -z "$resolved_sha" ] && [ -f .slimevr-git-sha ]; then
    resolved_sha="$(tr -d '[:space:]' < .slimevr-git-sha || true)"
  fi
  if [ -n "$resolved_sha" ]; then
    export DANGOFBT_BUILD_GIT_SHA="$resolved_sha"
    export SLIMEVR_BUILD_GIT_SHA="$resolved_sha"
  fi
fi
echo "build metadata: gitSha=${DANGOFBT_BUILD_GIT_SHA:-unknown} buildTime=${DANGOFBT_BUILD_TIME_UTC}"

pkg_args=(. --target "$target" --out "$out_dir")
if [ "$format" = flatpak ]; then
  flatpak_id=dev.dangovr.DangoFBT
  command -v flatpak >/dev/null || { echo "flatpak is required for --format flatpak" >&2; exit 1; }
  flatpak info org.gnome.Platform//51 >/dev/null
  pkg_args+=(--id "$flatpak_id")
elif [ -n "$format" ] && [ "$format" != "tar" ]; then
  pkg_args+=(--format "$format")
fi
step "nsh package ${pkg_args[*]}"
nsh package "${pkg_args[@]}"

if [ "$target" != "linux" ]; then
  step "packaged $target (SteamVR bindings provider not applicable)"
  exit 0
fi

step "cargo build --release -p slimevr-bindings-provider -p slimevr-openvr-driver"
cargo build --release -p slimevr-bindings-provider -p slimevr-openvr-driver

target_dir="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
helper_bin="$target_dir/release/dangofbt-bindings-provider"
driver_lib="$target_dir/release/libslimevr_openvr_driver.so"
[ -f "$helper_bin" ] || { echo "missing built binary: $helper_bin" >&2; exit 1; }
[ -f "$driver_lib" ] || { echo "missing built driver: $driver_lib" >&2; exit 1; }

# Locate the staged app directory produced by `nsh package --target linux`.
manifest_name="$(python3 -c 'import json; print(json.load(open("nsh.json"))["name"])')"
manifest_lower="$(printf '%s' "$manifest_name" | tr '[:upper:]' '[:lower:]')"
app_dir=""
for candidate in "$out_dir/$manifest_name" "$out_dir/$manifest_lower" "$out_dir/DangoFBT" "$out_dir/dangofbt"; do
  if [ -d "$candidate" ]; then
    app_dir="$candidate"
    break
  fi
done
[ -n "$app_dir" ] || { echo "could not find staged Linux app directory under $out_dir" >&2; exit 1; }
app_name="$(basename "$app_dir")"

step "stage dangofbt-bindings-provider and dangofbt OpenVR driver into $app_dir"
install -m 755 "$helper_bin" "$app_dir/dangofbt-bindings-provider"
install -m 755 "scripts/steamvr-driver.sh" "$app_dir/steamvr-driver.sh"

driver_stage="$app_dir/drivers/dangofbt"
rm -rf "$driver_stage"
mkdir -p "$driver_stage/bin/linux64"
install -m 644 "crates/slimevr-openvr-driver/resources/driver.vrdrivermanifest" "$driver_stage/driver.vrdrivermanifest"
cp -R "crates/slimevr-openvr-driver/resources/resources" "$driver_stage/resources"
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
  echo "note: libopenvr_api.so not staged (set DANGOFBT_OPENVR_LIB to bundle it alongside dangofbt-bindings-provider)"
fi

tar_path="$out_dir/$app_name.tar.gz"
step "rebuild $tar_path with bundled dangofbt-bindings-provider"
tar -C "$out_dir" -czf "$tar_path" "$app_name"
echo "packaged: $app_dir and $tar_path"
if [ "$format" = flatpak ]; then
  step "bundle the complete Linux app for GNOME 51"
  work=$(mktemp -d)
  trap 'rm -rf "$work"' EXIT
  build="$work/build"
  # NSH already built the binaries; staging needs only the runtime.
  flatpak build-init "$build" "$flatpak_id" org.gnome.Platform org.gnome.Platform 51
  files="$build/files"
  mkdir -p "$files/bin" "$files/share"
  cp -a "$app_dir"/{DangoFBT,nsh,drivers,dangofbt-bindings-provider,steamvr-driver.sh} "$files/bin/"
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
export DANGOFBT_SOCKET_DIR="${DANGOFBT_SOCKET_DIR:-${SLIMEVR_SOCKET_DIR:-$socket_dir}}"
export SLIMEVR_SOCKET_DIR="${SLIMEVR_SOCKET_DIR:-$DANGOFBT_SOCKET_DIR}"
exec /app/bin/DangoFBT.bin "$@"
EOF
  chmod 755 "$files/bin/DangoFBT"
  # hidraw and serial devices are not accessible through the USB portal.
  flatpak build-finish "$build" --command=DangoFBT --sdk="org.gnome.Sdk/$(flatpak --default-arch)/51" \
    --socket=wayland --socket=fallback-x11 --share=ipc --socket=pulseaudio \
    --share=network --device=all --filesystem=/run/udev:ro \
    --talk-name=org.kde.StatusNotifierWatcher \
    --filesystem=xdg-config/openvr \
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
elif [ -n "$format" ] && [ "$format" != "tar" ]; then
  echo "note: native $format package was written under $out_dir by nsh package (staged SteamVR helper/driver live in $app_dir and $tar_path)"
fi
