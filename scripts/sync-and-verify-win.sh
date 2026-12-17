#!/usr/bin/env bash
# Syncs the DangoFBT Linux repo to the Windows mirror, stamps
# .dangofbt-git-sha, and sequentially runs Windows clippy, tests, isolated nsh
# checks/tests, and package-windows.ps1 from WSL.
#
#   scripts/sync-and-verify-win.sh                sync + verify + package
#   scripts/sync-and-verify-win.sh --sync-only    sync + stamp SHA only (doc-only updates)
#   scripts/sync-and-verify-win.sh --clear-ffi    also clear target/*/nsh-app-* before building
#   scripts/sync-and-verify-win.sh --no-package   sync + verify without package-windows.ps1
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
win_mirror="${DANGOFBT_WIN_MIRROR:-${SLIMEVR_WIN_MIRROR:?Set a dedicated Windows mirror directory}}"
win_mirror_ps="${DANGOFBT_WIN_MIRROR_PS:-${SLIMEVR_WIN_MIRROR_PS:-$(wslpath -w "$win_mirror")}}"
rustup_toolchain="${DANGOFBT_WIN_RUSTUP_TOOLCHAIN:-${SLIMEVR_WIN_RUSTUP_TOOLCHAIN:-1.100.0-x86_64-pc-windows-msvc}}"

sync_only=0
clear_ffi=0
run_package=1

for arg in "$@"; do
  case "$arg" in
    --sync-only) sync_only=1 ;;
    --clear-ffi) clear_ffi=1 ;;
    --no-package) run_package=0 ;;
    -h | --help) sed -n '2,10p' "$0"; exit 0 ;;
    *) echo "unknown flag: $arg" >&2; exit 2 ;;
  esac
done

step() { printf '\n\033[1m== %s\033[0m\n' "$*"; }

step "rsync -> $win_mirror"
rsync -a --delete \
  --exclude "target" \
  --exclude ".nsh" \
  --exclude ".git" \
  --exclude "node_modules" \
  "$repo_root/" "$win_mirror/"

git -C "$repo_root" rev-parse --short HEAD > "$win_mirror/.dangofbt-git-sha"
echo "Stamped .dangofbt-git-sha: $(cat "$win_mirror/.dangofbt-git-sha")"

if [ "$clear_ffi" = 1 ]; then
  step "clear FFI build cache ($win_mirror/target/*/nsh-app-*)"
  rm -rf "$win_mirror"/target/*/nsh-app-*
fi

if [ "$sync_only" = 1 ]; then
  step "sync complete (--sync-only)"
  exit 0
fi

run_ps() {
  local seconds="$1"
  local body="$2"
  timeout "${seconds}s" powershell.exe -NoLogo -NoProfile -NonInteractive -Command "
    \$ErrorActionPreference = 'Stop'
    \$env:Path = [Environment]::GetEnvironmentVariable('Path','Machine') + ';' +
                [Environment]::GetEnvironmentVariable('Path','User') + ';' +
                \"\$env:USERPROFILE\\.cargo\\bin\"
    \$env:RUSTUP_TOOLCHAIN = '$rustup_toolchain'
    Set-Location '$win_mirror_ps'
    $body
  " < /dev/null
}

python3 "$repo_root/scripts/prepare-nsh-reactivity.py"
rsync -a "$repo_root/target/nsh-reactivity" "$repo_root/target/nsh-reactivity.toml" "$win_mirror/target/"

step "Windows cargo clippy & test (sequential, isolated %TEMP%)"
run_ps 600 "
  cargo.exe clippy --workspace --all-targets -- -D warnings
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  cargo.exe clippy --manifest-path ext\\dangofbt-native\\Cargo.toml --all-targets -- -D warnings
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  \$origTemp = \$env:TEMP
  \$cargoTmp = Join-Path \$origTemp ('dft-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
  New-Item -ItemType Directory -Force -Path \$cargoTmp | Out-Null
  try {
    \$env:TEMP = \$cargoTmp
    \$env:TMP = \$cargoTmp
    \$env:DANGOFBT_BIND_LOOPBACK = '1'
    cargo.exe test --workspace
    if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
    cargo.exe test --manifest-path ext\\dangofbt-native\\Cargo.toml
    if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  } finally {
    \$env:TEMP = \$origTemp
    \$env:TMP = \$origTemp
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue \$cargoTmp
  }
"

step "Windows windowless NSH overlay and timer"
run_ps 600 "
  nsh.exe check crates\dangofbt-overlay\ui
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  cargo.exe test -p dangofbt-overlay --lib --features panel -- --ignored --skip gpu_guide --skip captures_live_dangofbt_client
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  nsh.exe check crates\nsh-overlay\examples\timer
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  cargo.exe clippy --manifest-path crates\nsh-overlay\Cargo.toml --all-targets -- -D warnings
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  cargo.exe test --manifest-path crates\nsh-overlay\Cargo.toml --lib --test timer -- --include-ignored --skip shared_frames
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
"

step "Windows nsh check & isolated nsh test"
run_ps 600 "
  nsh.exe check .
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  \$origTemp = \$env:TEMP
  \$tmp = Join-Path \$origTemp ('dfn-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
  \$appData = Join-Path \$tmp 'appdata'
  \$localAppData = Join-Path \$tmp 'localappdata'
  New-Item -ItemType Directory -Force -Path \$appData, \$localAppData | Out-Null
  try {
    \$env:TEMP = \$tmp
    \$env:TMP = \$tmp
    \$env:APPDATA = \$appData
    \$env:LOCALAPPDATA = \$localAppData
    \$env:DANGOFBT_BIND_LOOPBACK = '1'
    \$env:DANGOFBT_DISABLE_IPC = '1'
    \$env:DANGOFBT_DISABLE_HID = '1'
    \$env:DANGOFBT_UDP_PORT = '0'
    nsh.exe test .
    if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  } finally {
    \$env:TEMP = \$origTemp
    \$env:TMP = \$origTemp
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue \$tmp
  }
"

if [ "$run_package" = 1 ]; then
  step "Windows package (scripts/package-windows.ps1)"
  run_ps 600 ".\\scripts\\package-windows.ps1"
fi

step "Windows mirror verification complete"
