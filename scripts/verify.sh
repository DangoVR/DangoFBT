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

step "cargo clippy ext/dangofbt-native -D warnings"
cargo clippy --manifest-path ext/dangofbt-native/Cargo.toml --all-targets -- -D warnings

step "cargo test --workspace"
cargo test --workspace

step "cargo test -p dangofbt-host --features hid,serial"
cargo test -p dangofbt-host --features hid,serial

step "cargo test ext/dangofbt-native"
cargo test --manifest-path ext/dangofbt-native/Cargo.toml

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
  cargo fmt --manifest-path ext/dangofbt-native/Cargo.toml --check
fi

if [ "$run_nsh" = 1 ]; then
  command -v nsh > /dev/null || { echo "nsh not on PATH" >&2; exit 1; }
  step "nsh check . ($(nsh --version))"
  nsh check .

  step "Windowless NSH overlay and timer"
  nsh check crates/dangofbt-overlay/ui
  cargo test -p dangofbt-overlay --lib --features panel -- --ignored --skip gpu_guide --skip x11_client_pixels_input_resize_and_unmap
  if [ "$(uname)" = Linux ] && command -v xvfb-run > /dev/null; then
    xvfb-run -a cargo test -p dangofbt-overlay --lib x11_client_pixels_input_resize_and_unmap -- --ignored
    GDK_BACKEND=x11 xvfb-run -a cargo test --manifest-path ext/dangofbt-native/Cargo.toml --lib x11_dashboard_click_reaches_gtk -- --ignored
  fi
  nsh check crates/nsh-overlay/examples/timer
  cargo clippy --manifest-path crates/nsh-overlay/Cargo.toml --all-targets -- -D warnings
  cargo test --manifest-path crates/nsh-overlay/Cargo.toml --lib --test timer -- --include-ignored

  # DANGOFBT_CONFIG_DIR keeps the live ~/.config/dangofbt
  # ui_preferences.json out of the headless run.
  config_dir="$(mktemp -d "${TMPDIR:-/tmp}/dangofbt-verify.XXXXXX")"
  trap 'rm -rf "$config_dir"' EXIT
  step "nsh test . (config: $config_dir)"
  DANGOFBT_CONFIG_DIR="$config_dir" \
    DANGOFBT_DISABLE_IPC=1 \
    DANGOFBT_DISABLE_HID=1 \
    DANGOFBT_UDP_PORT=0 \
    DANGOFBT_BIND_LOOPBACK=1 nsh test .
fi

if [ "$run_package" = 1 ]; then
  step "scripts/package.sh"
  bash scripts/package.sh
fi

step "all requested checks passed"
