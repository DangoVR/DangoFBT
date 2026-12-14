#!/usr/bin/env bash
# Compiles android/java/src into android/libs/dangofbt-android-glue.jar against an installed Android SDK android.jar.
set -euo pipefail

repo_root="$(cd "$(dirname "$0")/.." && pwd)"
src_dir="$repo_root/android/java/src"
out_jar="$repo_root/android/libs/dangofbt-android-glue.jar"

find_android_jar() {
  local candidates=()
  if [ -n "${ANDROID_JAR:-}" ] && [ -f "$ANDROID_JAR" ]; then
    echo "$ANDROID_JAR"
    return 0
  fi
  for sdk_root in "${ANDROID_HOME:-}" "${ANDROID_SDK_ROOT:-}" \
    "$HOME/Android/Sdk" "$HOME/Library/Android/sdk"; do
    [ -n "$sdk_root" ] && [ -d "$sdk_root/platforms" ] || continue
    while IFS= read -r jar; do
      candidates+=("$jar")
    done < <(find "$sdk_root/platforms" -maxdepth 2 -name android.jar 2>/dev/null | sort -V)
  done
  if [ "${#candidates[@]}" -gt 0 ]; then
    echo "${candidates[-1]}"
    return 0
  fi
  return 1
}

android_jar="$(find_android_jar)" || {
  echo "error: could not locate Android SDK android.jar (set ANDROID_HOME or ANDROID_JAR)" >&2
  exit 1
}

tmp_classes="$(mktemp -d)"
trap 'rm -rf "$tmp_classes"' EXIT

mkdir -p "$(dirname "$out_jar")"
mapfile -t java_files < <(find "$src_dir" -type f -name '*.java' | sort)
if [ "${#java_files[@]}" -eq 0 ]; then
  echo "error: no Java sources under $src_dir" >&2
  exit 1
fi

if javac --help 2>&1 | grep -q -- '--release'; then
  javac --release 11 -classpath "$android_jar" -d "$tmp_classes" "${java_files[@]}"
else
  javac -source 8 -target 8 -classpath "$android_jar" -d "$tmp_classes" "${java_files[@]}"
fi
jar cf "$out_jar" -C "$tmp_classes" .
echo "Built $out_jar against $android_jar"
