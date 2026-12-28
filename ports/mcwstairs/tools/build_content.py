#!/usr/bin/env python3
"""Stage external jar layer and emit clean-room Horizon 26.4.1 glue for `mcwstairs`.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/.
- Wires the player's local jar as a passive [[jar]] layer via `cargo-horizon-mod use-jar`.
- Emits only clean-room Horizon 26.4.1 glue:
  * assets/mcwstairs/items/<id>.json (MC 26.4.1 item model definitions; absent in 1.21.1 jar)
  * data/mcwstairs/horizon/creative_tab/mcwstairs.json (creative tab declaration)
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path(
    "/home/dawn/Desktop/atm10A server files/mods/mcw-mcwstairs-1.0.2-mc1.21.1neoforge.jar"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mcwstairs"

# All 28 materials in exact upstream registration order (10 wood, 18 stone).
MATERIALS = [
    # Wooden (fuel burn time 300 ticks, wood sounds, no tool required)
    "oak",
    "spruce",
    "birch",
    "jungle",
    "acacia",
    "dark_oak",
    "crimson",
    "warped",
    "mangrove",
    "cherry",
    # Stone (pickaxe required, stone sounds, no fuel)
    "cobblestone",
    "stone_brick",
    "mossy_cobblestone",
    "mossy_stone_brick",
    "granite",
    "diorite",
    "andesite",
    "cobbled_deepslate",
    "deepslate_brick",
    "brick",
    "mud_brick",
    "sandstone",
    "red_sandstone",
    "prismarine",
    "nether_brick",
    "red_nether_brick",
    "blackstone",
    "quartz",
]

# All 8 block families in exact upstream TabInit order.
FAMILIES = [
    "terrace_stairs",
    "skyline_stairs",
    "compact_stairs",
    "bulk_stairs",
    "loft_stairs",
    "balcony",
    "railing",
    "platform",
]

# Take only passive mcwstairs assets/data and minecraft mineable tags from the local jar.
TAKE_PREFIXES = [
    "assets/mcwstairs",
    "data/mcwstairs/recipe",
    "data/mcwstairs/loot_table",
    "data/mcwstairs/tags",
    "data/mcwstairs/advancement",
    "data/minecraft/tags",
]


def all_block_ids() -> list[str]:
    return [f"{mat}_{fam}" for fam in FAMILIES for mat in MATERIALS]


def clean_generated_dirs() -> None:
    for sub in (MOD_DIR / "assets" / NS / "items", MOD_DIR / "data" / NS / "horizon" / "creative_tab"):
        if sub.exists():
            shutil.rmtree(sub)


def main() -> None:
    if not JAR_PATH.exists():
        raise FileNotFoundError(f"Source jar not found: {JAR_PATH}")

    # 1. Wire the player's local jar via [[jar]] (idempotent if already present with same prefixes).
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)

    # 2. Emit clean-room Horizon 26.4.1 item model definitions (not present in the 1.21.1 jar).
    clean_generated_dirs()
    ids = all_block_ids()
    for item_id in ids:
        cc.write_item_definition(MOD_DIR, NS, item_id, f"{NS}:item/{item_id}")

    # 3. Emit clean-room creative tab matching TabInit order.
    tab_path = MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json"
    cc.write_json(
        tab_path,
        {
            "title": f"itemGroup.{NS}",
            "icon": f"{NS}:oak_terrace_stairs",
            "items": [f"{NS}:{item_id}" for item_id in ids],
        },
    )

    print(
        f"[ARR_USE_JAR] wired [[jar]] take={len(TAKE_PREFIXES)} prefixes; "
        f"wrote {len(ids)} clean-room item defs + 1 creative tab ({len(ids)} entries)"
    )


if __name__ == "__main__":
    main()
