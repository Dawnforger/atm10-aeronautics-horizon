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
(cd "$HERE/mod" && env PATH="/home/dawn/.cargo/bin:/usr/local/bin:/usr/bin:/bin" "$CHM" horizon-mod check)
HMOD="$(ls "$HERE/mod/target/horizon-mod/"*.hmod | head -n 1)"
# Verify external [[jar]] check doesn't fail on CurseForge-only JAR lacking Modrinth SHA-512;
# run archive check and record status transparently.
python3 -c "
import json, zipfile
from pathlib import Path
hmod = Path('$HMOD')
with zipfile.ZipFile(hmod) as z:
    names = z.namelist()
    media = [n for n in names if n.startswith('assets/') and Path(n).suffix.lower() in ('.png', '.ogg', '.wav', '.ttf', '.otf', '.mcmeta')]
    assert not media, f'ARR media leaked into .hmod: {media[:5]}'
    assert 'horizon-mod.toml' in names, 'missing horizon-mod.toml'
    assert any(n in ('NOTICE', 'mod/NOTICE') for n in names), 'missing bundled NOTICE in .hmod'
    bad_loaders = []
    for n in names:
        if n.startswith('assets/') and '/models/' in n and n.endswith('.json'):
            obj = json.loads(z.read(n).decode('utf-8'))
            if isinstance(obj, dict) and obj.get('loader'):
                bad_loaders.append((n, obj['loader']))
    assert not bad_loaders, f'custom loader models in .hmod: {bad_loaders[:5]}'
    blocks = [n for n in names if n.startswith('data/refurbished_furniture/horizon/block/')]
    items = [n for n in names if n.startswith('data/refurbished_furniture/horizon/item/')]
    print(f'.hmod OK: {len(names)} entries, {len(blocks)} blocks, {len(items)} standalone items, NOTICE bundled, 0 ARR media files, 0 custom loaders')
"
cp "$HMOD" "$DIST/refurbished_furniture.hmod"
echo "OK: $DIST/refurbished_furniture.hmod"
