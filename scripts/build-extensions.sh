#!/usr/bin/env bash
# Type-checks, packages, and verifies DangoFBT's official NSH extensions.
#
#   scripts/build-extensions.sh --check
#       Run `nsh check` on official extensions and the starter plugin template.
#
#   scripts/build-extensions.sh --key <secret> --cert <cert> [--root <pub>] [--out <dir>]
#                               [--app-version <version>] [--build <build>]
#       Build and sign `.nshpkg` packages for every official extension under
#       `extensions/` via `nsh publish --extension --app .`, and verify each
#       package with `nsh verify --root <pub>` when `--root` is provided.
#       When `--app-version` / `--build` are provided, they override the version
#       and build from each extension's `nsh.json` (used by release pipelines so
#       Main/Beta/Stable bundled extensions match the release's monotonic build).
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OFFICIAL_EXTENSIONS=(
  "extensions/slimenrf-manager"
  "extensions/slimenrf-devtools"
)
CHECK_EXTENSIONS=(
  "extensions/slimenrf-manager"
  "extensions/slimenrf-devtools"
  "examples/plugin-template"
)

run_check=0
key_path=""
cert_path=""
root_path=""
out_dir="${REPO_ROOT}/dist/extensions"
app_version=""
has_app_version=0
build_num=""
has_build_num=0

usage() {
  sed -n '2,14p' "$0"
}

resolve_abs() {
  python3 -c 'import os, sys; print(os.path.abspath(sys.argv[1]))' "$1"
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --check)
      run_check=1
      shift
      ;;
    --key)
      [[ $# -ge 2 ]] || { echo "missing value for --key" >&2; exit 2; }
      key_path="$(resolve_abs "$2")"
      shift 2
      ;;
    --cert)
      [[ $# -ge 2 ]] || { echo "missing value for --cert" >&2; exit 2; }
      cert_path="$(resolve_abs "$2")"
      shift 2
      ;;
    --root)
      [[ $# -ge 2 ]] || { echo "missing value for --root" >&2; exit 2; }
      root_path="$(resolve_abs "$2")"
      shift 2
      ;;
    --out)
      [[ $# -ge 2 ]] || { echo "missing value for --out" >&2; exit 2; }
      out_dir="$(resolve_abs "$2")"
      shift 2
      ;;
    --app-version)
      [[ $# -ge 2 ]] || { echo "missing value for --app-version" >&2; exit 2; }
      app_version="$2"
      has_app_version=1
      shift 2
      ;;
    --build)
      [[ $# -ge 2 ]] || { echo "missing value for --build" >&2; exit 2; }
      build_num="$2"
      has_build_num=1
      shift 2
      ;;
    -h | --help)
      usage
      exit 0
      ;;
    *)
      echo "unknown flag: $1" >&2
      usage >&2
      exit 2
      ;;
  esac
done

run_publish=0
if [[ -n "$key_path" || -n "$cert_path" ]]; then
  if [[ -z "$key_path" || -z "$cert_path" ]]; then
    echo "both --key and --cert are required to publish extensions" >&2
    exit 2
  fi
  run_publish=1
fi

if [[ "$run_check" -eq 0 && "$run_publish" -eq 0 ]]; then
  usage >&2
  exit 2
fi

if [[ "$has_app_version" -eq 1 ]]; then
  if [[ -z "$app_version" || "$app_version" =~ [[:space:]] || "$app_version" == -* ]]; then
    echo "invalid --app-version: $app_version" >&2
    exit 2
  fi
fi

if [[ "$has_build_num" -eq 1 ]]; then
  if [[ ! "$build_num" =~ ^[1-9][0-9]{0,4}$ ]] || (( 10#$build_num > 65535 )); then
    echo "invalid --build (expected integer 1..65535): $build_num" >&2
    exit 2
  fi
fi

cd "$REPO_ROOT"

if [[ "$run_check" -eq 1 ]]; then
  for ext in "${CHECK_EXTENSIONS[@]}"; do
    printf '\n== nsh check %s ==\n' "$ext"
    nsh check "$ext"
  done
fi

if [[ "$run_publish" -eq 1 ]]; then
  mkdir -p "$out_dir"
  publish_args=(
    --extension
    --app "$REPO_ROOT"
    --source-map none
    --strip-debug
    --key "$key_path"
    --cert "$cert_path"
  )
  if [[ "$has_app_version" -eq 1 ]]; then
    publish_args+=(--app-version "$app_version")
  fi
  if [[ "$has_build_num" -eq 1 ]]; then
    publish_args+=(--build "$build_num")
  fi
  for ext in "${OFFICIAL_EXTENSIONS[@]}"; do
    ext_id="$(python3 -c 'import json, sys; print(json.load(open(sys.argv[1], encoding="utf-8"))["id"])' "${ext}/nsh.json")"
    pkg="${out_dir}/${ext_id}.nshpkg"
    printf '\n== nsh publish --extension %s -> %s ==\n' "$ext" "$pkg"
    nsh publish "${publish_args[@]}" -o "$pkg" "$ext"
    if [[ -n "$root_path" ]]; then
      printf '== nsh verify %s ==\n' "$pkg"
      nsh verify "$pkg" --root "$root_path"
    fi
  done
fi
