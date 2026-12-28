#!/usr/bin/env bash
set -euo pipefail

export DISPLAY="${DISPLAY:-:0}"
export WAYLAND_DISPLAY="${WAYLAND_DISPLAY:-wayland-1}"
export XDG_RUNTIME_DIR="${XDG_RUNTIME_DIR:-/run/user/1000}"

INSTANCES_JSON="$HOME/.local/share/horizon-launcher/instances.json"
VERSIONS_DIR="$HOME/.local/share/horizon-launcher/versions"
BASE_VER="nightly-2026-12-25-0342a42"
DEFAULT_VER="native-0342a42-0eae9b5630e2"

VER="$(python3 -c '
import json, sys
try:
    d = json.load(open(sys.argv[1]))
    print(d["instances"]["atm10a-live"]["version"])
except Exception:
    print(sys.argv[2])
' "$INSTANCES_JSON" "$DEFAULT_VER")"

CLIENT="$VERSIONS_DIR/$VER/horizon-client"
RES="$VERSIONS_DIR/$BASE_VER/.local/horizon-client/26.4.1"
GDIR="$HOME/.local/share/horizon/instances/atm10a-live"
SOCK="/tmp/atm10a-live.sock"

WORLD="atm10a_live"
if [[ $# -gt 0 && "${1:-}" != -* ]]; then
  WORLD="$1"
  shift
fi

rm -f "$SOCK"
exec "$CLIENT" \
  --resources "$RES" \
  --game-dir "$GDIR" \
  --home "$HOME/.local/share/horizon" \
  --world "$WORLD" \
  --creative \
  --no-experimental-warning \
  --control \
  --control-socket "$SOCK" \
  "$@"
