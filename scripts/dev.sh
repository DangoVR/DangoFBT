#!/usr/bin/env bash
set -euo pipefail
REPO_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$REPO_ROOT"
exec nsh run \
  --extension extensions/slimenrf-manager \
  --extension extensions/slimenrf-devtools \
  . "$@"
