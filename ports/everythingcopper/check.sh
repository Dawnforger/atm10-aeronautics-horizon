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
if CHECK_OUT="$("$CHM" horizon-mod check "$HMOD" 2>&1)"; then
  echo "$CHECK_OUT"
elif echo "$CHECK_OUT" | grep -q "not found by SHA-512"; then
  echo "[NOTE] $CHECK_OUT"
  echo "[NOTE] everythingcopper-1.21.1-2.4.5.jar is CurseForge-only (not on Modrinth). Verifying locally staged jar SHA-512..."
  EXPECTED_SHA="$(awk -F'"' '/^sha512 =/{print $2; exit}' "$HERE/mod/horizon-mod.toml")"
  STAGED_JAR="$HOME/.local/share/horizon/jars/${EXPECTED_SHA}.jar"
  test -f "$STAGED_JAR"
  ACTUAL_SHA="$(sha512sum "$STAGED_JAR" | awk '{print $1}')"
  test "$ACTUAL_SHA" = "$EXPECTED_SHA"
  echo "[OK] Locally staged jar matches SHA-512: $STAGED_JAR"
else
  echo "$CHECK_OUT" >&2
  exit 1
fi
cp "$HMOD" "$DIST/everythingcopper.hmod"
echo "OK: $DIST/everythingcopper.hmod"
