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
JAR_SHA512="32d4e76e1f1a1bce1517aff1b135ae558e0121331bd222f3238880cc153ac802222cf97bd48c0ddb288ae29fd28e2a2c245171f0a5d2f40bb5cd1389c54fcc4f"
STAGED_JAR="$HOME/.local/share/horizon/jars/${JAR_SHA512}.jar"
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

# Verify zero upstream ARR assets leaked into the .hmod
python3 - "$HMOD" <<'PY'
import sys, zipfile
hmod = sys.argv[1]
with zipfile.ZipFile(hmod) as z:
    bad = [n for n in z.namelist() if n.endswith((".png", ".ogg", ".wav")) or "/lang/" in n]
    if bad:
        raise SystemExit(f"ARR leak detected in {hmod}: {bad[:10]}")
    print(f"ARR clean: 0 textures/sounds/lang files in {len(z.namelist())} entries")
PY

if CHECK_OUT="$("$CHM" horizon-mod check "$HMOD" 2>&1)"; then
    echo "$CHECK_OUT"
else
    if echo "$CHECK_OUT" | grep -q "not found by SHA-512" && [[ -f "$STAGED_JAR" ]]; then
        ACTUAL_SHA="$(sha512sum "$STAGED_JAR" | awk '{print $1}')"
        [[ "$ACTUAL_SHA" == "$JAR_SHA512" ]]
        echo "NOTE: remote Modrinth check skipped (CurseForge-only jar not indexed on Modrinth); local staged jar SHA-512 verified: $STAGED_JAR"
    else
        echo "$CHECK_OUT" >&2
        exit 1
    fi
fi

cp "$HMOD" "$DIST/mahoutsukai.hmod"
echo "OK: $DIST/mahoutsukai.hmod"
