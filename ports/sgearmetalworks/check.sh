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
if ! CHECK_OUT="$("$CHM" horizon-mod check "$HMOD" 2>&1)"; then
  echo "$CHECK_OUT"
  if echo "$CHECK_OUT" | grep -q "not found by SHA-512"; then
    python3 -c '
import hashlib, pathlib, sys, tomllib, zipfile
hmod = pathlib.Path(sys.argv[1])
with zipfile.ZipFile(hmod) as z:
    manifest = tomllib.loads(z.read("horizon-mod.toml").decode())
for j in manifest.get("jar", []):
    want = j["sha512"]
    cand = pathlib.Path.home() / ".local" / "share" / "horizon" / "jars" / f"{want}.jar"
    if not cand.is_file():
        jid = j["id"]
        sys.exit(f"missing staged jar for {jid}: {cand}")
    got = hashlib.sha512(cand.read_bytes()).hexdigest()
    if got != want:
        sys.exit(f"SHA-512 mismatch for {cand}: {got} != {want}")
    print(f"OK (local staged jar verified): {cand.name[:16]}... ({cand.stat().st_size} B)")
' "$HMOD"
  else
    exit 1
  fi
fi
cp "$HMOD" "$DIST/sgearmetalworks.hmod"
echo "OK: $DIST/sgearmetalworks.hmod"
