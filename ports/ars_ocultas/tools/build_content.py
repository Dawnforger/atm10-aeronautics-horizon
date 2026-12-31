#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions for Ars Ocultas.

Asset policy: COPY_ASSETS
- Upstream jar (`ars_ocultas-1.21.1-2.6.2.jar`) is LGPL-3.0-only with no ARR asset restriction.
- Assets under `mod/assets/ars_ocultas/` are legally inlined (preserving Horizon 26.4.1 overrides);
  no `[[jar]]` section is used in `horizon-mod.toml`.
- Authors clean-room Horizon 26.4.1 block/menu/item-def/loot/tag/recipe declarations in mod/.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
ASSET_POLICY = "COPY_ASSETS"


def ensure_clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_clean_room_data() -> dict[str, int]:
    """Emit clean-room Horizon 26.4.1 data & item-definition JSON files (preserving inlined assets)."""
    ensure_clean_dir(MOD_DIR / "data")
    (MOD_DIR / "assets").mkdir(parents=True, exist_ok=True)

    counts = {"block": 0, "menu": 0, "item_def": 0, "loot": 0, "tag": 0, "recipe": 0}

    # Horizon 26.4.1 block declaration (sounds must be a real block ID, not sound-group name)
    cc.write_json(
        MOD_DIR / "data/ars_ocultas/horizon/block/altar.json",
        {
            "template": "minecraft:stone",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:stone",
                "requires_tool": True,
            },
        },
    )
    counts["block"] += 1

    # Horizon 26.4.1 menu declaration: 27 slots (3x9), 2 integer data slots (status, source)
    cc.write_json(
        MOD_DIR / "data/ars_ocultas/horizon/menu/altar.json",
        {
            "slots": 27,
            "data_slots": 2,
        },
    )
    counts["menu"] += 1

    # Horizon 26.4.1 item model definition (did not exist in 1.21.1; resolves jar block model)
    cc.write_item_definition(MOD_DIR, "ars_ocultas", "altar", "ars_ocultas:block/altar")
    counts["item_def"] += 1

    # Clean-room block model override: upstream jar uses `minecraft:block/cube_top`,
    # which Horizon 0342a42 does not ship; `minecraft:block/cube_bottom_top` is present.
    cc.write_json(
        MOD_DIR / "assets/ars_ocultas/models/block/altar.json",
        {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "top": "ars_ocultas:block/altar_top",
                "bottom": "ars_ocultas:block/altar_side",
                "side": "ars_ocultas:block/altar_side",
            },
        },
    )

    # Clean-room block atlas entries for textures referenced by jar model `ars_ocultas:block/altar`
    cc.write_json(
        MOD_DIR / "assets/minecraft/atlases/blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": "ars_ocultas:block/altar_side"},
                {"type": "minecraft:single", "resource": "ars_ocultas:block/altar_top"},
            ]
        },
    )

    # Standard self-drop block loot table (Horizon 26.4.1 schema: int rolls, no bonus_rolls,
    # singular pool-level `condition: { "type": ... }`)
    cc.write_json(
        MOD_DIR / "data/ars_ocultas/loot_table/blocks/altar.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": "ars_ocultas:altar"}],
                }
            ],
            "random_sequence": "ars_ocultas:blocks/altar",
        },
    )
    counts["loot"] += 1

    # Tool tags matching upstream mineable/pickaxe + needs_iron_tool
    cc.write_json(
        MOD_DIR / "data/minecraft/tags/block/mineable/pickaxe.json",
        {"values": ["ars_ocultas:altar"]},
    )
    cc.write_json(
        MOD_DIR / "data/minecraft/tags/block/needs_iron_tool.json",
        {"values": ["ars_ocultas:altar"]},
    )
    counts["tag"] += 2

    # Clean-room crafting fallback for `ars_ocultas:altar`.
    # The upstream cross-mod serializer recipes (`ars_nouveau:enchanting_apparatus`,
    # `ars_nouveau:imbuement`, `occultism:ritual`) remain documented in `src/rules.rs`
    # (`UPSTREAM_RECIPES`), and are omitted from `data/ars_ocultas/recipe/` because their
    # parent serializers are not registered in Horizon.
    recipes = {
        "altar": {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "A": "minecraft:amethyst_shard",
                "B": "minecraft:bowl",
                "G": "minecraft:gold_ingot",
                "I": "minecraft:iron_ingot",
                "S": "minecraft:deepslate",
            },
            "pattern": [
                "AGA",
                "IBI",
                "SSS",
            ],
            "result": {"id": "ars_ocultas:altar", "count": 1},
        },
    }
    for name, body in recipes.items():
        cc.write_json(MOD_DIR / "data/ars_ocultas/recipe" / f"{name}.json", body)
        counts["recipe"] += 1

    return counts


def main() -> None:
    assert ASSET_POLICY == "COPY_ASSETS"
    counts = write_clean_room_data()
    print(f"[COPY_ASSETS] Horizon 26.4.1 data={counts} (inlined LGPL-3.0 assets preserved; no [[jar]])")


if __name__ == "__main__":
    main()
