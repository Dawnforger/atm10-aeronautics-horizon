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
python3 - "$HMOD" "$HERE/NOTICE" <<'PY'
import sys, zipfile
hmod, notice = sys.argv[1], sys.argv[2]
with zipfile.ZipFile(hmod, "r") as z:
    names = set(z.namelist())
if "NOTICE" not in names:
    with zipfile.ZipFile(hmod, "a", compression=zipfile.ZIP_DEFLATED) as z:
        z.write(notice, "NOTICE")
    print("bundled NOTICE into", hmod)
with zipfile.ZipFile(hmod, "r") as z:
    assert "NOTICE" in z.namelist(), "NOTICE missing from .hmod"
PY
"$CHM" horizon-mod check "$HMOD"
cp "$HMOD" "$DIST/epitaphs.hmod"
echo "OK: $DIST/epitaphs.hmod"
