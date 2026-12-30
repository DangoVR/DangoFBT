#!/usr/bin/env bash
# Set DANGOFBT_WIN_MIRROR to the absolute WSL path of a dedicated Windows build
# directory. Start with an empty directory or reuse a stamped DangoFBT mirror.
# DANGOFBT_WIN_MIRROR_PS overrides the Windows path reported by wslpath -w.
# DANGOFBT_WIN_RUSTUP_TOOLCHAIN overrides the Windows Rust toolchain.
#
#   scripts/sync-and-verify-win.sh                sync + verify + package
#   scripts/sync-and-verify-win.sh --sync-only    sync + stamp SHA only (doc-only updates)
#   scripts/sync-and-verify-win.sh --clear-ffi    also clear target/*/nsh-app-* before building
#   scripts/sync-and-verify-win.sh --no-package   sync + verify without package-windows.ps1
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd -P)"
win_mirror="${DANGOFBT_WIN_MIRROR:-${SLIMEVR_WIN_MIRROR:-}}"
win_mirror_ps="${DANGOFBT_WIN_MIRROR_PS:-${SLIMEVR_WIN_MIRROR_PS:-}}"
rustup_toolchain="${DANGOFBT_WIN_RUSTUP_TOOLCHAIN:-${SLIMEVR_WIN_RUSTUP_TOOLCHAIN:-1.101.0-x86_64-pc-windows-msvc}}"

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

if [[ "$win_mirror" != /* ]]; then
  echo "Set DANGOFBT_WIN_MIRROR to an absolute WSL path for a dedicated Windows build directory (see --help)." >&2
  exit 2
fi
win_mirror="$(realpath -m -- "$win_mirror")"
if [[ "$win_mirror" == / || "$win_mirror" == /mnt/[a-zA-Z] ||
      "$win_mirror/" == "$repo_root/"* || "$repo_root/" == "$win_mirror/"* ||
      -e "$win_mirror/.git" ]]; then
  echo "Unsafe mirror: $win_mirror. Use a dedicated directory outside the checkout." >&2
  exit 2
fi

stamp="$win_mirror/.dangofbt-git-sha"
if [[ -d "$win_mirror" && ( ! -f "$stamp" || ! -f "$win_mirror/nsh.json" ) &&
      -n "$(find "$win_mirror" -mindepth 1 -maxdepth 1 -print -quit)" ]]; then
  echo "Not a DangoFBT mirror: $win_mirror. Choose an empty directory." >&2
  exit 2
fi

mkdir -p "$win_mirror"
if [[ "$sync_only" == 0 && -z "$win_mirror_ps" ]]; then
  win_mirror_ps="$(wslpath -w "$win_mirror")" || {
    echo "Cannot convert the mirror path. Set DANGOFBT_WIN_MIRROR_PS to its Windows path." >&2
    exit 2
  }
fi

step "rsync -> $win_mirror"
sha="$(git -C "$repo_root" rev-parse HEAD)"
# Only remove previously synced sources and the retired NSH packaging overrides.
manifest="$win_mirror/.dangofbt-mirror-files"
files="$(mktemp)"
trap 'rm -f "$files"' EXIT
git -C "$repo_root" ls-files -z --cached --others --exclude-standard | LC_ALL=C sort -zu > "$files"
if [[ -f "$manifest" ]]; then
  # A retired source may still exist locally as an ignored file.
  LC_ALL=C comm -z -23 "$manifest" "$files" | while IFS= read -r -d '' path; do
    if [[ "$path" == /* || "/$path/" == */../* ]]; then
      echo "Invalid relative path in $manifest: $path" >&2
      exit 2
    fi
    rm -f -- "$win_mirror/$path"
  done
fi
rsync -a --from0 --files-from="$files" --delete-missing-args \
  --exclude=.git --exclude=.codegraph --exclude=.dangofbt-mirror-files \
  --exclude=target --exclude=.nsh --exclude=node_modules \
  "$repo_root/" "$win_mirror/"
rm -rf -- "$win_mirror/target/nsh-gpu"
rm -f -- "$win_mirror/target/nsh-gpu.toml"
cp "$files" "$manifest"
echo "$sha" > "$stamp"
echo "Stamped .dangofbt-git-sha: $sha"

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
    Set-Location -LiteralPath '${win_mirror_ps//\'/\'\'}'
    $body
  " < /dev/null
}

rm -rf "$win_mirror/target/nsh-reactivity" "$win_mirror/target/nsh-reactivity.toml"

step "Windows cargo clippy & test (sequential, isolated %TEMP%)"
run_ps 600 "
  \$extManifests = @('ext\\dangofbt-native\\Cargo.toml', 'ext\\dangofbt-viewport-nshm\\Cargo.toml', 'ext\\dangofbt-steamvr-nshm\\Cargo.toml', 'ext\\dangofbt-devices-nshm\\Cargo.toml', 'ext\\dangofbt-devtools-nshm\\Cargo.toml', 'ext\\dangofbt-desktop-nshm\\Cargo.toml')
  cargo.exe clippy --workspace --all-targets -- -D warnings
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  foreach (\$manifest in \$extManifests) {
    cargo.exe clippy --manifest-path \$manifest --all-targets -- -D warnings
    if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  }
  cargo.exe clippy --locked --manifest-path ext/dangofbt-native/Cargo.toml --features windows-desktop --all-targets -- -D warnings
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
    foreach (\$manifest in \$extManifests) {
      cargo.exe test --manifest-path \$manifest
      if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
    }
    cargo.exe test --locked --manifest-path ext/dangofbt-native/Cargo.toml --features windows-desktop
    if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  } finally {
    \$env:TEMP = \$origTemp
    \$env:TMP = \$origTemp
    Remove-Item -Recurse -Force -ErrorAction SilentlyContinue \$cargoTmp
  }
"

step "Windows DangoFBT SteamVR overlay"
run_ps 600 "
  nsh.exe check crates\dangofbt-overlay\ui
  if (\$LASTEXITCODE -ne 0) { exit \$LASTEXITCODE }
  cargo.exe test -p dangofbt-overlay --lib --features panel -- --ignored --skip gpu_guide --skip captures_live_dangofbt_client --skip live_room_view_matches_raw_head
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
