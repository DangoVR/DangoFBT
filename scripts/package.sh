#!/usr/bin/env bash
# Packages SlimeVR for Linux or macOS and bundles `slimevr-bindings-provider` on
# supported SteamVR platforms (Linux).
#
# Usage:
#   scripts/package.sh [--target linux|macos] [--format tar|deb|rpm|appimage|flatpak] [--out <dir>]
#
# Optional environment:
#   SLIMEVR_OPENVR_LIB=/path/to/libopenvr_api.so  stage OpenVR runtime alongside the helper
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

if [ -z "${SLIMEVR_BUILD_TIME_UTC:-}" ]; then
  export SLIMEVR_BUILD_TIME_UTC="$(date -u +%Y-%m-%dT%H:%M:%SZ)"
fi
if [ -z "${SLIMEVR_BUILD_GIT_SHA:-}" ]; then
  resolved_sha=""
  if [ -e .git ] && command -v git > /dev/null; then
    resolved_sha="$(git rev-parse --short HEAD 2>/dev/null || true)"
  elif [ -f .slimevr-git-sha ]; then
    resolved_sha="$(tr -d '[:space:]' < .slimevr-git-sha || true)"
  fi
  if [ -n "$resolved_sha" ]; then
    export SLIMEVR_BUILD_GIT_SHA="$resolved_sha"
  fi
fi
echo "build metadata: gitSha=${SLIMEVR_BUILD_GIT_SHA:-unknown} buildTime=${SLIMEVR_BUILD_TIME_UTC}"

pkg_args=(. --target "$target" --out "$out_dir")
if [ -n "$format" ] && [ "$format" != "tar" ]; then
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
helper_bin="$target_dir/release/slimevr-bindings-provider"
driver_lib="$target_dir/release/libslimevr_openvr_driver.so"
[ -f "$helper_bin" ] || { echo "missing built binary: $helper_bin" >&2; exit 1; }
[ -f "$driver_lib" ] || { echo "missing built driver: $driver_lib" >&2; exit 1; }

# Locate the staged app directory produced by `nsh package --target linux`.
manifest_name="$(python3 -c 'import json; print(json.load(open("nsh.json"))["name"])')"
manifest_lower="$(printf '%s' "$manifest_name" | tr '[:upper:]' '[:lower:]')"
app_dir=""
for candidate in "$out_dir/$manifest_name" "$out_dir/$manifest_lower" "$out_dir/SlimeVR" "$out_dir/slimevr"; do
  if [ -d "$candidate" ]; then
    app_dir="$candidate"
    break
  fi
done
[ -n "$app_dir" ] || { echo "could not find staged Linux app directory under $out_dir" >&2; exit 1; }
app_name="$(basename "$app_dir")"

step "stage slimevr-bindings-provider and slimevr_rust OpenVR driver into $app_dir"
install -m 755 "$helper_bin" "$app_dir/slimevr-bindings-provider"
install -m 755 "scripts/steamvr-driver.sh" "$app_dir/steamvr-driver.sh"

driver_stage="$app_dir/drivers/slimevr_rust"
rm -rf "$driver_stage"
mkdir -p "$driver_stage/bin/linux64"
install -m 644 "crates/slimevr-openvr-driver/resources/driver.vrdrivermanifest" "$driver_stage/driver.vrdrivermanifest"
cp -R "crates/slimevr-openvr-driver/resources/resources" "$driver_stage/resources"
install -m 755 "$driver_lib" "$driver_stage/bin/linux64/driver_slimevr_rust.so"

if [ -f "third_party/openvr/LICENSE" ]; then
  install -m 644 "third_party/openvr/LICENSE" "$app_dir/LICENSE-OPENVR.txt"
fi

if [ -f "packaging/linux/io.slimevr_rust.SlimeVR.desktop" ]; then
  mkdir -p "$app_dir/share/applications"
  install -m 644 "packaging/linux/io.slimevr_rust.SlimeVR.desktop" "$app_dir/share/applications/io.slimevr_rust.SlimeVR.desktop"
fi
if [ -f "packaging/linux/99-slimevr-rust.rules" ]; then
  mkdir -p "$app_dir/share/udev/rules.d"
  install -m 644 "packaging/linux/99-slimevr-rust.rules" "$app_dir/share/udev/rules.d/99-slimevr-rust.rules"
fi

openvr_src="${SLIMEVR_OPENVR_LIB:-}"
if [ -z "$openvr_src" ] && [ -f "third_party/openvr/linux64/libopenvr_api.so" ]; then
  openvr_src="third_party/openvr/linux64/libopenvr_api.so"
fi
if [ -n "$openvr_src" ]; then
  [ -f "$openvr_src" ] || { echo "SLIMEVR_OPENVR_LIB not found: $openvr_src" >&2; exit 1; }
  install -m 755 "$openvr_src" "$app_dir/libopenvr_api.so"
  echo "staged OpenVR runtime: $app_dir/libopenvr_api.so"
else
  echo "note: libopenvr_api.so not staged (set SLIMEVR_OPENVR_LIB to bundle it alongside slimevr-bindings-provider)"
fi

tar_path="$out_dir/$app_name.tar.gz"
step "rebuild $tar_path with bundled slimevr-bindings-provider"
tar -C "$out_dir" -czf "$tar_path" "$app_name"
echo "packaged: $app_dir and $tar_path"
if [ -n "$format" ] && [ "$format" != "tar" ]; then
  echo "note: native $format package was written under $out_dir by nsh package (staged SteamVR helper/driver live in $app_dir and $tar_path)"
fi
