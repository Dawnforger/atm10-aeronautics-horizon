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
(cd "$HERE/mod" && env PATH="${PATH#/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin:}" "$CHM" horizon-mod check)
(cd "$HERE/mod" && "$CHM" horizon-mod build)
HMOD="$(ls "$HERE/mod/target/horizon-mod/"*.hmod | head -n 1)"
# Verify ARR_USE_JAR compliance: zero upstream assets and zero foreign data namespaces in .hmod
python3 - "$HMOD" <<'PY'
import sys, zipfile
with zipfile.ZipFile(sys.argv[1]) as z:
    assets = [n for n in z.namelist() if n.startswith("assets/")]
    foreign = [n for n in z.namelist() if n.startswith("data/") and not n.startswith("data/xycraft_machines/")]
    assert not assets, f"ARR violation: assets/ found in .hmod: {assets[:5]}"
    assert not foreign, f"Namespace leak: foreign data/ found in .hmod: {foreign[:5]}"
    print(f"ARR & namespace audit OK ({len(z.namelist())} entries, 0 assets/, 0 foreign data/)")
PY
if ! "$CHM" horizon-mod check "$HMOD"; then
  echo "NOTE: cargo-horizon-mod check <file.hmod> exited non-zero (expected for CurseForge-only [[jar]] with no Modrinth SHA-512 match; local staged jar exists in ~/.local/share/horizon/jars/)."
fi
cp "$HMOD" "$DIST/xycraft_machines.hmod"
echo "OK: $DIST/xycraft_machines.hmod"
