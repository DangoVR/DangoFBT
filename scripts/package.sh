#!/usr/bin/env bash
# Packages SlimeVR for Linux or macOS and bundles `slimevr-bindings-provider` on
# supported SteamVR platforms (Linux).
#
# Usage:
#   scripts/package.sh [--target linux|macos] [--out <dir>]
#
# Optional environment:
#   SLIMEVR_OPENVR_LIB=/path/to/libopenvr_api.so  stage OpenVR runtime alongside the helper
set -euo pipefail

cd "$(dirname "$0")/.."

target=""
out_dir=".nsh/out"
while [ "$#" -gt 0 ]; do
  case "$1" in
    --target)
      target="${2:-}"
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

step() { printf '\n\033[1m== %s\033[0m\n' "$*"; }

command -v nsh > /dev/null || { echo "nsh not on PATH" >&2; exit 1; }

step "nsh package . --target $target --out $out_dir"
nsh package . --target "$target" --out "$out_dir"

if [ "$target" != "linux" ]; then
  step "packaged $target (SteamVR bindings provider not applicable)"
  exit 0
fi

step "cargo build --release -p slimevr-bindings-provider"
cargo build --release -p slimevr-bindings-provider

target_dir="$(cargo metadata --format-version 1 --no-deps | python3 -c 'import json, sys; print(json.load(sys.stdin)["target_directory"])')"
helper_bin="$target_dir/release/slimevr-bindings-provider"
[ -f "$helper_bin" ] || { echo "missing built binary: $helper_bin" >&2; exit 1; }

# Locate the staged app directory produced by `nsh package --target linux`.
app_dir=""
for candidate in "$out_dir/SlimeVR" "$out_dir/slimevr"; do
  if [ -d "$candidate" ]; then
    app_dir="$candidate"
    break
  fi
done
[ -n "$app_dir" ] || { echo "could not find staged Linux app directory under $out_dir" >&2; exit 1; }
app_name="$(basename "$app_dir")"

step "stage slimevr-bindings-provider into $app_dir"
install -m 755 "$helper_bin" "$app_dir/slimevr-bindings-provider"

openvr_src="${SLIMEVR_OPENVR_LIB:-}"
if [ -z "$openvr_src" ] && [ -f "third_party/openvr/linux64/libopenvr_api.so" ]; then
  openvr_src="third_party/openvr/linux64/libopenvr_api.so"
fi
if [ -n "$openvr_src" ]; then
  [ -f "$openvr_src" ] || { echo "SLIMEVR_OPENVR_LIB not found: $openvr_src" >&2; exit 1; }
  install -m 755 "$openvr_src" "$app_dir/libopenvr_api.so"
  if [ -f "third_party/openvr/LICENSE" ]; then
    install -m 644 "third_party/openvr/LICENSE" "$app_dir/LICENSE-OPENVR.txt"
  fi
  echo "staged OpenVR runtime: $app_dir/libopenvr_api.so"
else
  echo "note: libopenvr_api.so not staged (set SLIMEVR_OPENVR_LIB to bundle it alongside slimevr-bindings-provider)"
fi

tar_path="$out_dir/$app_name.tar.gz"
step "rebuild $tar_path with bundled slimevr-bindings-provider"
tar -C "$out_dir" -czf "$tar_path" "$app_name"
echo "packaged: $app_dir and $tar_path"
