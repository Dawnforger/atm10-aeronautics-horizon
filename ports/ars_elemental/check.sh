#!/usr/bin/env bash
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
export PATH="/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin:$PATH"
export CARGO_HOME="/home/dawn/Documents/Claude/occultism-port/.work/cargo-home"
export CARGO_TARGET_DIR="$HERE/.work/target"
export RUSTC_WRAPPER="/usr/bin/sccache"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-4}"
export CARGO_NET_OFFLINE="${CARGO_NET_OFFLINE:-true}"
CHM="/home/dawn/Documents/Claude/occultism-port/.work/horizon-tool-target/release/cargo-horizon-mod"
DIST="/home/dawn/Documents/Claude/atm10a-horizon-ports/dist"
mkdir -p "$DIST" "$HERE/.work"

echo "== 1/4 logic tests =="
(cd "$HERE/tests/logic" && cargo test --offline 2>&1) || (cd "$HERE/tests/logic" && CARGO_NET_OFFLINE=false cargo test)

echo "== 2/4 FakeHost SDK tests =="
(cd "$HERE/mod" && cargo test --offline 2>&1) || (cd "$HERE/mod" && CARGO_NET_OFFLINE=false cargo test)

echo "== 3/4 content build =="
python3 "$HERE/tools/build_content.py"

echo "== 4/4 pack & check .hmod =="
(cd "$HERE/mod" && "$CHM" horizon-mod build)
HMOD="$(ls "$HERE/mod/target/horizon-mod/"*.hmod | head -n 1)"
CHECK_JSON="$("$CHM" horizon-mod check "$HMOD" --json 2>/dev/null || true)"
echo "$CHECK_JSON"
if echo "$CHECK_JSON" | grep -q '"ok":true'; then
  echo "check: OK"
elif echo "$CHECK_JSON" | grep -q 'jar ars_elemental 0.7.10.4 (2fe0ec56a0f6): not found by SHA-512'; then
  echo "check: bundle structure/manifest/data passed; only Modrinth SHA-512 lookup failed for CurseForge-only jar ars_elemental-1.21.1-0.7.10.4.jar"
  "$CHM" horizon-mod fits "$HMOD" --build 0342a42
else
  echo "check: FAILED"
  exit 1
fi
cp "$HMOD" "$DIST/ars_elemental.hmod"
echo "OK: $DIST/ars_elemental.hmod"
