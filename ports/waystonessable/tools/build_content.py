#!/usr/bin/env python3
"""Generate mod/assets and mod/data for WaystonesSable from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT licensed, attribution kept in NOTICE).

Note on namespaces:
  - Upstream ships `assets/waystones/textures/gui/sprites/groups/sable.png`.
    To avoid declaring the foreign parent-mod namespace `waystones` in
    `horizon-mod.toml` (which collides with Waystones itself), we relocate
    that MIT-licensed sprite into `mod/assets/waystonessable/textures/gui/sprites/groups/sable.png`.
  - Upstream `data/waystonessable/structure/*.gravity.nbt` contains 5 NeoForge
    GameTest template structures; they are not gameplay/worldgen data and are
    intentionally omitted from runtime `.hmod` assets.
"""
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/waystonessable-1.0.7.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
OWN_NAMESPACE = "waystonessable"
ASSET_POLICY = "PERMISSIVE_EXTRACT"


def relocate_group_sprite(jar_path: Path, mod_dir: Path) -> int:
    src = "assets/waystones/textures/gui/sprites/groups/sable.png"
    dst = mod_dir / "assets" / OWN_NAMESPACE / "textures" / "gui" / "sprites" / "groups" / "sable.png"
    with zipfile.ZipFile(jar_path, "r") as zf:
        if src not in zf.namelist():
            return 0
        dst.parent.mkdir(parents=True, exist_ok=True)
        with zf.open(src) as inp, open(dst, "wb") as out:
            shutil.copyfileobj(inp, out)
    return 1


def clean_foreign_dirs(mod_dir: Path) -> None:
    for kind in ("assets", "data"):
        foreign = mod_dir / kind / "waystones"
        if foreign.exists():
            shutil.rmtree(foreign)
    gametest_structures = mod_dir / "data" / OWN_NAMESPACE / "structure"
    if gametest_structures.exists():
        shutil.rmtree(gametest_structures)


def sync_notice(port_dir: Path, mod_dir: Path) -> bool:
    src = port_dir / "NOTICE"
    dst = mod_dir / "NOTICE"
    if not src.exists():
        return False
    shutil.copy2(src, dst)
    return True


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        clean_foreign_dirs(MOD_DIR)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, [OWN_NAMESPACE])
        sprite_count = relocate_group_sprite(JAR_PATH, MOD_DIR)
        cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        notice_ok = sync_notice(PORT_DIR, MOD_DIR)
        print(
            f"[PERMISSIVE] own_assets={assets} relocated_group_sprite={sprite_count} "
            f"notice_bundled={notice_ok} "
            f"(omitted 5 NeoForge GameTest template structures and foreign `waystones` namespace)"
        )
    else:
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}.")


if __name__ == "__main__":
    main()
