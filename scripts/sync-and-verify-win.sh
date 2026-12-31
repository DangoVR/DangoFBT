#!/usr/bin/env bash
# Set DANGOFBT_WIN_MIRROR to the absolute WSL path of a dedicated Windows build
# directory. Start with an empty directory or reuse a stamped DangoFBT mirror.
# DANGOFBT_WIN_MIRROR_PS overrides the Windows path reported by wslpath -w.
# DANGOFBT_WIN_RUSTUP_TOOLCHAIN overrides the Windows Rust toolchain.
#
#   scripts/sync-and-verify-win.sh                         sync + verify + package
#   scripts/sync-and-verify-win.sh --sync-only             sync + stamp SHA only (doc-only updates)
#   scripts/sync-and-verify-win.sh --clear-ffi             also clear target/*/nsh-app-* before building
#   scripts/sync-and-verify-win.sh --no-package            sync + verify without package-windows.ps1
#   scripts/sync-and-verify-win.sh --no-bundled-extensions skip bundling official .nshpkg extensions
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd -P)"
win_mirror="${DANGOFBT_WIN_MIRROR:-${SLIMEVR_WIN_MIRROR:-}}"
win_mirror_ps="${DANGOFBT_WIN_MIRROR_PS:-${SLIMEVR_WIN_MIRROR_PS:-}}"
rustup_toolchain="${DANGOFBT_WIN_RUSTUP_TOOLCHAIN:-${SLIMEVR_WIN_RUSTUP_TOOLCHAIN:-1.101.0-x86_64-pc-windows-msvc}}"

sync_only=0
clear_ffi=0
run_package=1
bundle_extensions=1

for arg in "$@"; do
  case "$arg" in
    --sync-only) sync_only=1 ;;
    --clear-ffi) clear_ffi=1 ;;
    --no-package) run_package=0 ;;
    --no-bundled-extensions) bundle_extensions=0 ;;
    -h | --help) sed -n '2,11p' "$0"; exit 0 ;;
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
git -C "$repo_root" ls-files -z --cached --others --exclude-standard \
  | python3 -c 'import sys; sys.stdout.buffer.write(b"".join(p + b"\0" for p in sys.stdin.buffer.read().split(b"\0") if p and not p.lower().endswith(b".secret")))' \
  | LC_ALL=C sort -zu > "$files"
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
  --exclude=target --exclude=.nsh --exclude=node_modules --exclude='*.secret' \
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
  staged_ext_dir="$win_mirror/.nsh/bundled-extensions"
  use_bundled_ext=0
  same_ext_dir=0
  if [ -n "${DANGOFBT_BUNDLED_EXTENSIONS_DIR:-}" ]; then
    staged_ext_real="$(realpath -m -- "$staged_ext_dir")"
    src_ext_real="$(realpath -m -- "$DANGOFBT_BUNDLED_EXTENSIONS_DIR")"
    if [ "$src_ext_real" = "$staged_ext_real" ]; then
      same_ext_dir=1
    fi
  fi
  if [ "$same_ext_dir" = 0 ]; then
    rm -rf -- "$staged_ext_dir"
  fi

  if [ "$bundle_extensions" = 1 ]; then
    if [ -n "${DANGOFBT_BUNDLED_EXTENSIONS_DIR:-}" ]; then
      if [ "$same_ext_dir" = 1 ]; then
        step "validate pre-built bundled extensions in place -> $staged_ext_dir"
      else
        step "stage pre-built bundled extensions -> $staged_ext_dir"
      fi
      python3 - "$DANGOFBT_BUNDLED_EXTENSIONS_DIR" "$staged_ext_dir" "$same_ext_dir" <<'PY'
import os, re, shutil, stat, sys
from pathlib import Path

STEM_RE = re.compile(r"^dev\.dangovr\.dangofbt\.[A-Za-z0-9._-]+$")
src_dir = Path(sys.argv[1])
dest_dir = Path(sys.argv[2])
same_dir = sys.argv[3] == "1"
try:
    src_st = os.lstat(src_dir)
except FileNotFoundError:
    sys.exit(f"error: DANGOFBT_BUNDLED_EXTENSIONS_DIR not found: {src_dir}")
if stat.S_ISLNK(src_st.st_mode) or not stat.S_ISDIR(src_st.st_mode):
    sys.exit(f"error: DANGOFBT_BUNDLED_EXTENSIONS_DIR must be a non-symlink directory: {src_dir}")
if same_dir:
    try:
        dest_st = os.lstat(dest_dir)
    except FileNotFoundError:
        sys.exit(f"error: staged bundled extensions directory not found: {dest_dir}")
    if stat.S_ISLNK(dest_st.st_mode) or not stat.S_ISDIR(dest_st.st_mode):
        sys.exit(f"error: staged bundled extensions directory must be a non-symlink directory: {dest_dir}")

pkgs = []
for name in sorted(os.listdir(src_dir)):
    entry = src_dir / name
    st = os.lstat(entry)
    if stat.S_ISLNK(st.st_mode) or not stat.S_ISREG(st.st_mode):
        sys.exit(f"error: bundled extensions directory must contain only regular non-symlink .nshpkg files: {name}")
    if not name.endswith(".nshpkg"):
        sys.exit(f"error: unexpected file in DANGOFBT_BUNDLED_EXTENSIONS_DIR: {name}")
    stem = name[:-7]
    if not STEM_RE.fullmatch(stem) or ".." in stem or stem.endswith("."):
        sys.exit(f"error: invalid bundled extension filename: {name}")
    if st.st_size < 4:
        sys.exit(f"error: bundled extension package is empty or truncated: {name}")
    with open(entry, "rb") as fh:
        if fh.read(4) != b"NSHP":
            sys.exit(f"error: invalid bundled extension package magic in {name}")
    pkgs.append(entry)

if not pkgs:
    sys.exit(f"error: DANGOFBT_BUNDLED_EXTENSIONS_DIR contains no *.nshpkg files: {src_dir}")

if same_dir:
    for pkg in pkgs:
        print(f"validated bundled extension in place: {pkg}")
else:
    dest_dir.mkdir(parents=True, exist_ok=True)
    for pkg in pkgs:
        shutil.copyfile(pkg, dest_dir / pkg.name)
        os.chmod(dest_dir / pkg.name, 0o644)
        print(f"staged bundled extension: {dest_dir / pkg.name}")
PY
      use_bundled_ext=1
    else
      ext_key="${HOME}/.dangofbt-keys/extensions/issued/dev.dangovr.dangofbt.official.secret"
      ext_cert_dir="${HOME}/.dangofbt-keys/extensions/issued"
      ext_root="${HOME}/.dangofbt-keys/extensions/root.pub"
      ext_cert=""
      if [ -d "$ext_cert_dir" ]; then
        ext_cert="$(python3 - "$ext_cert_dir" <<'PY'
import datetime, re, sys
from pathlib import Path

cert_dir = Path(sys.argv[1])
name_re = re.compile(r"^dev\.dangovr\.dangofbt\.official-([0-9]{4})([0-9]{2})([0-9]{2})\.cert$")
candidates = []
for p in cert_dir.iterdir():
    if p.is_symlink() or not p.is_file() or p.stat().st_size == 0:
        continue
    m = name_re.fullmatch(p.name)
    if not m:
        continue
    try:
        issued = datetime.date(int(m.group(1)), int(m.group(2)), int(m.group(3)))
    except ValueError:
        continue
    candidates.append((issued, p))
if candidates:
    candidates.sort(key=lambda item: item[0], reverse=True)
    print(candidates[0][1])
PY
        )"
      fi

      if [ ! -L "$ext_key" ] && [ -f "$ext_key" ] && [ -r "$ext_key" ] && [ -s "$ext_key" ] && \
         [ -n "$ext_cert" ] && [ ! -L "$ext_cert" ] && [ -f "$ext_cert" ] && [ -r "$ext_cert" ] && [ -s "$ext_cert" ] && \
         [ ! -L "$ext_root" ] && [ -f "$ext_root" ] && [ -r "$ext_root" ] && [ -s "$ext_root" ]; then
        if python3 - "$repo_root/nsh.json" "$ext_root" <<'PY'
import json, sys
from pathlib import Path

nsh_json = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
roots = [
    r.strip()
    for r in (nsh_json.get("extensions") or {}).get("roots") or []
    if isinstance(r, str) and r.strip()
]
root_pub = Path(sys.argv[2]).read_text(encoding="utf-8").strip()
sys.exit(0 if root_pub and root_pub in roots else 1)
PY
        then
          step "build signed official extensions -> $staged_ext_dir"
          ext_path="$PATH"
          if ! command -v nsh >/dev/null 2>&1 && [ -x "${HOME}/.local/bin/nsh" ]; then
            ext_path="${HOME}/.local/bin:${ext_path}"
          fi
          PATH="$ext_path" "$repo_root/scripts/build-extensions.sh" \
            --key "$ext_key" \
            --cert "$ext_cert" \
            --root "$ext_root" \
            --out "$staged_ext_dir"
          use_bundled_ext=1
        else
          echo "warning: local extension root public key (${ext_root}) is not trusted by ${repo_root}/nsh.json extensions.roots; skipping automatic bundled extensions" >&2
          rm -rf -- "$staged_ext_dir"
        fi
      else
        echo "note: offline extension signing keys/cert not found under ~/.dangofbt-keys/extensions; packaging Windows without bundled extensions"
        rm -rf -- "$staged_ext_dir"
      fi
    fi
  fi

  step "Windows package (scripts/package-windows.ps1)"
  if [ "$use_bundled_ext" = 1 ]; then
    run_ps 600 "\$env:DANGOFBT_BUNDLED_EXTENSIONS_DIR = ''; .\\scripts\\package-windows.ps1 -BundledExtensionsDir '.nsh\\bundled-extensions'"
  else
    run_ps 600 "\$env:DANGOFBT_BUNDLED_EXTENSIONS_DIR = ''; .\\scripts\\package-windows.ps1"
  fi
fi

step "Windows mirror verification complete"
