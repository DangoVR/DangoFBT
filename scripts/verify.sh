#!/usr/bin/env bash
# Verifies DangoFBT on macOS or Linux.
#
#   scripts/verify.sh              core Rust: check, clippy, tests (workspace, host hid+serial, native)
#   scripts/verify.sh --nsh        + nsh check and headless nsh test (isolated config dir)
#   scripts/verify.sh --package    + nsh package for the host platform (macOS .app / Linux)
#   scripts/verify.sh --fmt        + cargo fmt --check
#
# Flags combine. Uses rust-toolchain.toml via rustup; put rustup's bin directory ahead of
# any Homebrew/distro rustc on PATH.
set -euo pipefail

cd "$(dirname "$0")/.."

run_nsh=0 run_package=0 run_fmt=0
for arg in "$@"; do
  case "$arg" in
    --nsh) run_nsh=1 ;;
    --package) run_nsh=1 run_package=1 ;;
    --fmt) run_fmt=1 ;;
    -h | --help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "unknown flag: $arg" >&2; exit 2 ;;
  esac
done

step() { printf '\n\033[1m== %s\033[0m\n' "$*"; }

rustc_path="$(command -v rustc || true)"
case "$rustc_path" in
  "${CARGO_HOME:-$HOME/.cargo}/bin/rustc") ;;
  *) echo "warning: rustc resolves to '${rustc_path:-nothing}'; check that rustup is using rust-toolchain.toml" >&2 ;;
esac
step "toolchain: $(rustc --version)"

step "cargo check --workspace --all-targets"
cargo check --workspace --all-targets

step "cargo clippy --workspace --all-targets -D warnings"
cargo clippy --workspace --all-targets -- -D warnings

for manifest in ext/*/Cargo.toml; do
  step "cargo clippy ${manifest%/Cargo.toml} -D warnings"
  cargo clippy --manifest-path "$manifest" --all-targets -- -D warnings
done

step "cargo test --workspace"
cargo test --workspace

step "cargo test -p dangofbt-host --features hid,serial,transport-hid-forward"
cargo test -p dangofbt-host --features hid,serial,transport-hid-forward

for manifest in ext/*/Cargo.toml; do
  step "cargo test ${manifest%/Cargo.toml}"
  cargo test --manifest-path "$manifest"
done

step "cargo test tools/dangofbt-release"
cargo test --manifest-path tools/dangofbt-release/Cargo.toml

if [[ $(uname -s) == Darwin ]]; then
  step "SlimeNRF DriverKit user-client protocol"
  (
    test_dir="$(mktemp -d "${TMPDIR:-/tmp}/dangofbt-hid.XXXXXX")"
    trap 'rm -rf "$test_dir"' EXIT
    xcrun clang++ -std=c++20 -Wall -Wextra -Werror ios/tests/ProtocolTests.cpp -o "$test_dir/protocol"
    "$test_dir/protocol"
  )
fi

if command -v python3 > /dev/null; then
  step "boundary checks (scripts/check_boundaries.py)"
  python3 -m unittest scripts/test_check_boundaries.py
  python3 scripts/check_boundaries.py

  step "i18n checks (scripts/i18n_tool.py)"
  python3 -m unittest scripts/test_i18n_tool.py
  python3 scripts/i18n_tool.py check --strict
  python3 scripts/i18n_tool.py scan-hardcoded --strict
fi

if [ "$run_fmt" = 1 ]; then
  step "cargo fmt --check"
  cargo fmt --all --check
  for manifest in ext/*/Cargo.toml; do
    cargo fmt --manifest-path "$manifest" --check
  done
fi

if [ "$run_nsh" = 1 ]; then
  command -v nsh > /dev/null || { echo "nsh not on PATH" >&2; exit 1; }
  step "nsh check . ($(nsh --version))"
  nsh check .

  step "DangoFBT SteamVR overlay"
  nsh check crates/dangofbt-overlay/ui
  cargo test -p dangofbt-overlay --lib --features panel -- --ignored --skip gpu_guide --skip live_room_view_matches_raw_head
  if [ "$(uname)" = Linux ] && command -v xvfb-run > /dev/null; then
    GDK_BACKEND=x11 xvfb-run -a cargo test --manifest-path ext/dangofbt-native/Cargo.toml --lib x11_dashboard_click_reaches_gtk -- --ignored
  fi

  # DANGOFBT_CONFIG_DIR keeps the live ~/.config/dangofbt out of headless runs,
  # and gives App.test.tsx (which mutates persisted setup state) its own profile dir.
  config_dir="$(mktemp -d "${TMPDIR:-/tmp}/dangofbt-verify.XXXXXX")"
  trap 'rm -rf "$config_dir"' EXIT
  mkdir -p "$config_dir/app" "$config_dir/suite"
  step "nsh test App.test.tsx (config: $config_dir/app)"
  DANGOFBT_CONFIG_DIR="$config_dir/app" \
    DANGOFBT_DISABLE_IPC=1 \
    DANGOFBT_DISABLE_HID=1 \
    DANGOFBT_UDP_PORT=0 \
    DANGOFBT_BIND_LOOPBACK=1 nsh test App.test.tsx
  step "nsh test src/**/*.test.{ts,tsx} (config: $config_dir/suite)"
  src_tests=()
  while IFS= read -r test_file; do
    src_tests+=("$test_file")
  done < <(find src -type f \( -name '*.test.tsx' -o -name '*.test.ts' \) | sort)
  [ "${#src_tests[@]}" -gt 0 ] || { echo "no test files found under src/" >&2; exit 1; }
  DANGOFBT_CONFIG_DIR="$config_dir/suite" \
    DANGOFBT_DISABLE_IPC=1 \
    DANGOFBT_DISABLE_HID=1 \
    DANGOFBT_UDP_PORT=0 \
    DANGOFBT_BIND_LOOPBACK=1 nsh test "${src_tests[@]}"
  step "nsh test crates/dangofbt-overlay/ui"
  DANGOFBT_CONFIG_DIR="$config_dir/suite" \
    DANGOFBT_DISABLE_IPC=1 \
    DANGOFBT_DISABLE_HID=1 \
    DANGOFBT_UDP_PORT=0 \
    DANGOFBT_BIND_LOOPBACK=1 nsh test crates/dangofbt-overlay/ui
fi

if [ "$run_package" = 1 ]; then
  step "scripts/package.sh"
  bash scripts/package.sh
fi

step "all requested checks passed"
