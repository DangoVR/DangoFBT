#!/usr/bin/env bash
# Builds and archives the headless dangofbt-server binary as a tar.gz + .sha256.
#
# Usage:
#   scripts/package-server.sh [--out <dir>] [--target <rust-triple>]
set -euo pipefail

_SERVER_WORK_DIR=""
cleanup_server_work() {
  if [ -n "${_SERVER_WORK_DIR:-}" ] && [ -d "$_SERVER_WORK_DIR" ]; then
    rm -rf "$_SERVER_WORK_DIR"
  fi
}

detect_os_arch() {
  local rust_target="${1:-}"
  local os="" arch=""
  if [ -n "$rust_target" ]; then
    case "$rust_target" in
      *-linux-*) os="linux" ;;
      *-apple-darwin*) os="macos" ;;
      *-windows-*) os="windows" ;;
      *) echo "unsupported target triple OS: $rust_target" >&2; return 2 ;;
    esac
    arch="${rust_target%%-*}"
  else
    case "$(uname -s)" in
      Linux) os="linux" ;;
      Darwin) os="macos" ;;
      MINGW* | MSYS* | CYGWIN*) os="windows" ;;
      *) echo "unsupported host OS: $(uname -s)" >&2; return 1 ;;
    esac
    arch="$(uname -m)"
  fi

  case "$arch" in
    x86_64 | amd64) arch="x86_64" ;;
    aarch64 | arm64) arch="aarch64" ;;
  esac
  printf '%s %s\n' "$os" "$arch"
}

write_sha256_file() {
  local archive_path="$1"
  local sha_path="${archive_path}.sha256"
  local archive_name
  archive_name="$(basename "$archive_path")"
  python3 - "$archive_path" "$sha_path" "$archive_name" <<'PY'
import hashlib
import sys
from pathlib import Path

archive_path = Path(sys.argv[1])
sha_path = Path(sys.argv[2])
archive_name = sys.argv[3]

digest = hashlib.sha256()
with archive_path.open("rb") as fh:
    for chunk in iter(lambda: fh.read(1024 * 1024), b""):
        digest.update(chunk)
sha_path.write_text(f"{digest.hexdigest()}  {archive_name}\n", encoding="utf-8")
PY
}

extract_built_binary_from_cargo_json() {
  local json_log="$1"
  local bin_name="$2"
  python3 - "$json_log" "$bin_name" <<'PY'
import json
import sys
from pathlib import Path

log_path = Path(sys.argv[1])
bin_name = sys.argv[2]
found = ""
for raw_line in log_path.read_text(encoding="utf-8").splitlines():
    line = raw_line.strip()
    if not line.startswith("{"):
        continue
    try:
        msg = json.loads(line)
    except json.JSONDecodeError:
        continue
    if msg.get("reason") != "compiler-artifact":
        continue
    target = msg.get("target") or {}
    kinds = target.get("kind") or []
    exe = msg.get("executable")
    if target.get("name") == bin_name and "bin" in kinds and isinstance(exe, str) and exe:
        found = exe

if not found:
    sys.exit(f"cargo build did not report an executable artifact for bin '{bin_name}'")
print(found)
PY
}

main() {
  local repo_root
  repo_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  cd "$repo_root"

  local out_dir=".nsh/out"
  local rust_target=""
  while [ "$#" -gt 0 ]; do
    case "$1" in
      --out)
        [ "$#" -ge 2 ] || { echo "--out requires a value" >&2; exit 2; }
        out_dir="$2"
        shift 2
        ;;
      --target)
        [ "$#" -ge 2 ] || { echo "--target requires a value" >&2; exit 2; }
        rust_target="$2"
        shift 2
        ;;
      -h | --help)
        sed -n '2,5p' "${BASH_SOURCE[0]}"
        exit 0
        ;;
      *)
        echo "unknown argument: $1" >&2
        exit 2
        ;;
    esac
  done

  local version os arch
  version="$(python3 -c 'import json; print(json.load(open("nsh.json", encoding="utf-8"))["version"])')"
  read -r os arch < <(detect_os_arch "$rust_target")

  local work
  work="$(mktemp -d)"
  _SERVER_WORK_DIR="$work"
  trap cleanup_server_work EXIT

  local cargo_args=(
    build --locked --release -p dangofbt-host --features hid,serial,transport-hid-forward
    --bin dangofbt-server --message-format=json-render-diagnostics
  )
  if [ -n "$rust_target" ]; then
    cargo_args+=(--target "$rust_target")
  fi

  printf '\n\033[1m== cargo %s\033[0m\n' "${cargo_args[*]}"
  local cargo_json="$work/cargo-artifacts.jsonl"
  cargo "${cargo_args[@]}" > "$cargo_json"

  local bin_path bin_ext=""
  bin_path="$(extract_built_binary_from_cargo_json "$cargo_json" "dangofbt-server")"
  [ -s "$bin_path" ] || { echo "missing built binary: $bin_path" >&2; exit 1; }
  if [ "$os" = "windows" ]; then
    bin_ext=".exe"
  fi

  local root_name stage archive_name archive_path
  root_name="dangofbt-server-${version}-${os}-${arch}"
  stage="$work/$root_name"
  mkdir -p "$stage" "$out_dir"

  install -m 755 "$bin_path" "$stage/dangofbt-server${bin_ext}"
  install -m 644 "LICENSE-MIT" "$stage/LICENSE-MIT"
  install -m 644 "LICENSE-APACHE" "$stage/LICENSE-APACHE"
  if [ "$os" = "linux" ] && [ -f "packaging/linux/99-dangofbt.rules" ]; then
    install -m 644 "packaging/linux/99-dangofbt.rules" "$stage/99-dangofbt.rules"
  fi

  archive_name="${root_name}.tar.gz"
  archive_path="$out_dir/$archive_name"
  rm -f "$archive_path" "${archive_path}.sha256"
  # Keep macOS extended attributes and AppleDouble files out of the portable server archive.
  if [ "$(uname -s)" = "Darwin" ]; then
    COPYFILE_DISABLE=1 tar --no-xattrs --no-mac-metadata -czf "$archive_path" -C "$work" "$root_name"
  else
    tar -czf "$archive_path" -C "$work" "$root_name"
  fi
  write_sha256_file "$archive_path"

  echo "packaged: $archive_path"
  echo "checksum: ${archive_path}.sha256"
}

if [[ "${BASH_SOURCE[0]}" == "$0" ]]; then
  main "$@"
fi
