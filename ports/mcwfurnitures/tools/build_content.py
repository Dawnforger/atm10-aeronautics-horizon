#!/usr/bin/env python3
"""Generate clean-room Horizon metadata & wire ARR external jar layer for Macaw's Furniture.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or the .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` layer).
- Generates clean-room Horizon 26.4.1 metadata (menu descriptor, c:chests/wooden tag, and
  minimal 1-line item model binding JSON pointers referencing the jar's model ids).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mcw-furniture-3.4.1-mc1.21.1neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"

# Only take Macaw's Furniture's own assets/data plus the vanilla axe-mineable block tag.
TAKE_PREFIXES = [
    "assets/mcwfurnitures",
    "data/mcwfurnitures/recipe",
    "data/mcwfurnitures/loot_table",
    "data/mcwfurnitures/tags",
    "data/mcwfurnitures/advancement",
    "data/minecraft/tags/block/mineable/axe.json",
]


def read_item_ids_from_jar(jar_path: Path) -> list[str]:
    """Read only item ID names (filenames) from the jar's recipe/blockstate listings."""
    ids: set[str] = set()
    with zipfile.ZipFile(jar_path) as z:
        for name in z.namelist():
            if name.startswith("data/mcwfurnitures/recipe/") and name.endswith(".json"):
                ids.add(Path(name).stem)
            elif name.startswith("assets/mcwfurnitures/blockstates/") and name.endswith(".json"):
                ids.add(Path(name).stem)
    return sorted(ids)


def clean_generated_dirs() -> None:
    """Keep generated dirs strictly free of any stale upstream files."""
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def write_cleanroom_metadata() -> int:
    # 27-slot menu descriptor matching StorageTileEntity
    cc.write_json(
        MOD_DIR / "data" / "mcwfurnitures" / "horizon" / "menu" / "storage.json",
        {"slots": 27, "data_slots": 0, "results": []},
    )
    # Ensure #c:chests/wooden resolves standalone in recipe crafting
    cc.write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "chests" / "wooden.json",
        {"replace": False, "values": ["minecraft:chest", "minecraft:trapped_chest"]},
    )
    # Minimal Horizon 26.4.1 item model definitions (pointers only; zero upstream assets copied)
    item_ids = read_item_ids_from_jar(JAR_PATH)
    for item_id in item_ids:
        cc.write_item_definition(MOD_DIR, "mcwfurnitures", item_id)
    return len(item_ids)


def ensure_use_jar() -> bool:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        return False
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    return True


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR", "mcwfurnitures must stay ARR_USE_JAR"
    clean_generated_dirs()
    item_defs = write_cleanroom_metadata()
    staged = ensure_use_jar()
    print(
        f"[ARR_USE_JAR] menu=storage.json c_tag=chests/wooden item_defs={item_defs} "
        f"jar_staged={'yes' if staged else 'already_present'}"
    )


if __name__ == "__main__":
    main()
