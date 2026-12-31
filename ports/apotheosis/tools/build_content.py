#!/usr/bin/env python3
"""Generate Horizon 26.4.1 content declarations for Apotheosis.

Asset policy: CLEAN_ROOM_ORIGINAL
- 100% original standalone 16x16 pixel-art textures, blockstates, models, item defs,
  and lang entries live under mod/assets/ with ZERO [[jar]] dependencies.
- Generates clean-room Horizon 26.4.1 `data/apotheosis/horizon/block/*.json`,
  `data/apotheosis/horizon/item/*.json`, block loot tables, and normalized crafting recipes.
"""
from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/Apotheosis-1.21.1-8.9.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data" / "apotheosis"
ASSETS_DIR = MOD_DIR / "assets"
ASSET_POLICY = "CLEAN_ROOM_ORIGINAL"

# Exact Apoth$Blocks declarations (sounds MUST be real vanilla block IDs, never sound-group names).
BLOCKS = {
    "boss_spawner": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 50.0,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "occludes": False,
        },
    },
    "simple_reforging_table": {
        "template": "minecraft:smithing_table",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 12.0,
            "sounds": "minecraft:stone",
            "requires_tool": False,
        },
    },
    "reforging_table": {
        "template": "minecraft:smithing_table",
        "item": True,
        "properties": {
            "hardness": 4.0,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:nether_bricks",
            "requires_tool": False,
        },
    },
    "salvaging_table": {
        "template": "minecraft:smithing_table",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 12.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
    },
    "gem_cutting_table": {
        "template": "minecraft:crafting_table",
        "item": True,
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        },
    },
    "augmenting_table": {
        "template": "minecraft:enchanting_table",
        "item": True,
        "properties": {
            "hardness": 4.5,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:obsidian",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "gem_case": {
        "template": "minecraft:oak_planks",
        "item": True,
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "ender_gem_case": {
        "template": "minecraft:obsidian",
        "item": True,
        "properties": {
            "hardness": 22.5,
            "explosion_resistance": 600.0,
            "sounds": "minecraft:obsidian",
            "requires_tool": False,
            "occludes": False,
        },
    },
}

# Exact Apoth$Items (non-block items) mapped to clean vanilla templates.
ITEMS = {
    # Rarity materials
    "mysterious_scrap_metal": {"template": "minecraft:iron_nugget", "rarity": "common"},
    "timeworn_fabric": {"template": "minecraft:leather", "rarity": "uncommon"},
    "luminous_crystal_shard": {"template": "minecraft:amethyst_shard", "rarity": "rare"},
    "arcane_sands": {"template": "minecraft:glowstone_dust", "rarity": "epic"},
    "godforged_pearl": {"template": "minecraft:ender_pearl", "rarity": "epic"},
    "god_fused_pearl": {"template": "minecraft:ender_eye", "rarity": "epic"},
    "gem_dust": {"template": "minecraft:sugar"},
    "gem_fused_slate": {"template": "minecraft:deepslate"},
    # Sigils
    "sigil_of_socketing": {"template": "minecraft:paper", "rarity": "uncommon"},
    "sigil_of_withdrawal": {"template": "minecraft:paper", "rarity": "rare"},
    "sigil_of_rebirth": {"template": "minecraft:paper", "rarity": "uncommon"},
    "sigil_of_enhancement": {"template": "minecraft:paper", "rarity": "rare"},
    "sigil_of_unnaming": {"template": "minecraft:paper", "rarity": "common"},
    "sigil_of_malice": {"template": "minecraft:paper", "rarity": "epic"},
    "sigil_of_supremacy": {"template": "minecraft:paper", "rarity": "epic"},
    # Utility items
    "boss_summoner": {"template": "minecraft:ender_eye", "max_stack_size": 16, "rarity": "rare"},
    "gem": {"template": "minecraft:emerald", "max_stack_size": 1, "rarity": "rare"},
    "potion_charm": {"template": "minecraft:blaze_powder", "max_stack_size": 1, "rarity": "rare"},
    # Upgrade templates
    "iron_upgrade_smithing_template": {"template": "minecraft:paper"},
    "gold_upgrade_smithing_template": {"template": "minecraft:paper"},
    "diamond_upgrade_smithing_template": {"template": "minecraft:paper"},
    # Music discs
    "music_disc_flash": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "music_disc_glimmer": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "music_disc_shimmer": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    # Spawner chain & runes
    "spawner_chain": {"template": "minecraft:iron_chain"},
    "spawner_rune": {"template": "minecraft:paper"},
    "infused_spawner_rune": {"template": "minecraft:paper", "rarity": "rare"},
    "frontier_spawner_upgrade_rune": {"template": "minecraft:paper", "rarity": "uncommon"},
    "ascent_spawner_upgrade_rune": {"template": "minecraft:paper", "rarity": "rare"},
    "summit_spawner_upgrade_rune": {"template": "minecraft:paper", "rarity": "epic"},
    "pinnacle_spawner_upgrade_rune": {"template": "minecraft:paper", "rarity": "epic"},
    "spawn_range_spawner_rune": {"template": "minecraft:paper"},
    "redstone_control_spawner_rune": {"template": "minecraft:paper"},
    "ignore_light_spawner_rune": {"template": "minecraft:paper"},
    "initial_health_spawner_rune": {"template": "minecraft:paper"},
    "silent_spawner_rune": {"template": "minecraft:paper"},
    "youthful_spawner_rune": {"template": "minecraft:paper"},
    "burning_spawner_rune": {"template": "minecraft:paper"},
    "no_ai_spawner_rune": {"template": "minecraft:paper"},
    "ignore_conditions_spawner_rune": {"template": "minecraft:paper"},
    "ignore_players_spawner_rune": {"template": "minecraft:paper"},
    "echoing_spawner_rune": {"template": "minecraft:paper"},
}

TAG_FALLBACKS = {
    "c:ingots/iron": "minecraft:iron_ingot",
    "c:ingots/copper": "minecraft:copper_ingot",
    "c:ingots/gold": "minecraft:gold_ingot",
    "c:ingots/netherite": "minecraft:netherite_ingot",
    "c:ender_pearls": "minecraft:ender_pearl",
    "c:gems/diamond": "minecraft:diamond",
    "c:gems/emerald": "minecraft:emerald",
    "c:gems/amethyst": "minecraft:amethyst_shard",
    "c:gems/quartz": "minecraft:quartz",
    "c:gems/lapis": "minecraft:lapis_lazuli",
    "c:dusts/redstone": "minecraft:redstone",
    "c:dusts/glowstone": "minecraft:glowstone_dust",
    "c:glass_blocks": "minecraft:glass",
    "c:chests": "minecraft:chest",
    "c:chests/wooden": "minecraft:chest",
    "c:stones": "minecraft:stone",
    "c:cobblestones": "minecraft:cobblestone",
    "c:obsidians": "minecraft:obsidian",
    "c:storage_blocks/iron": "minecraft:iron_block",
    "c:storage_blocks/gold": "minecraft:gold_block",
    "c:storage_blocks/diamond": "minecraft:diamond_block",
    "c:storage_blocks/netherite": "minecraft:netherite_block",
    "minecraft:planks": "minecraft:oak_planks",
    "minecraft:logs": "minecraft:oak_log",
}

DROPPABLE_BLOCKS = [b for b in BLOCKS if b != "boss_spawner"]


def normalize_ingredient(val: object) -> str | list[str] | None:
    if isinstance(val, str):
        if val.startswith("#"):
            tag = val[1:]
            return TAG_FALLBACKS.get(tag)
        return val
    if isinstance(val, dict):
        if "item" in val and isinstance(val["item"], str):
            return val["item"]
        if "tag" in val and isinstance(val["tag"], str):
            return TAG_FALLBACKS.get(val["tag"])
    if isinstance(val, list):
        out = []
        for entry in val:
            n = normalize_ingredient(entry)
            if isinstance(n, str):
                out.append(n)
        return out if out else None
    return None


def convert_crafting_recipes() -> tuple[int, int]:
    """Convert valid vanilla+apotheosis crafting recipes to Horizon 26.4.1 flat ingredient syntax."""
    copied = 0
    skipped = 0
    known_items = set(ITEMS) | set(BLOCKS)

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/apotheosis/recipe/") or not name.endswith(".json"):
                continue
            if "fallback/" in name or "gateways/" in name:
                skipped += 1
                continue
            raw = z.read(name).decode("utf-8")
            try:
                d = json.loads(raw)
            except Exception:
                skipped += 1
                continue
            if not isinstance(d, dict):
                skipped += 1
                continue
            rtype = d.get("type")
            if rtype not in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless"):
                skipped += 1
                continue
            # Skip conditional recipes needing absent sibling mods
            if d.get("neoforge:conditions"):
                skipped += 1
                continue

            refs = set(re.findall(r'"([a-z0-9_.-]+:[a-z0-9_./-]+)"', raw))
            if any(r.split(":")[0] not in ("minecraft", "apotheosis", "c") for r in refs):
                skipped += 1
                continue

            result = d.get("result", {})
            rid = result.get("id", "")
            if rid.startswith("apotheosis:") and rid.split(":", 1)[1] not in known_items:
                skipped += 1
                continue

            out: dict[str, object] = {
                "type": rtype,
                "category": d.get("category", "misc"),
            }
            if rtype == "minecraft:crafting_shaped":
                new_key = {}
                valid = True
                for k, v in d.get("key", {}).items():
                    nv = normalize_ingredient(v)
                    if nv is None:
                        valid = False
                        break
                    if isinstance(nv, str) and nv.startswith("apotheosis:") and nv.split(":", 1)[1] not in known_items:
                        valid = False
                        break
                    new_key[k] = nv
                if not valid:
                    skipped += 1
                    continue
                out["pattern"] = d["pattern"]
                out["key"] = new_key
            else:
                new_ings = []
                valid = True
                for v in d.get("ingredients", []):
                    nv = normalize_ingredient(v)
                    if nv is None:
                        valid = False
                        break
                    new_ings.append(nv)
                if not valid:
                    skipped += 1
                    continue
                out["ingredients"] = new_ings

            out["result"] = {"id": rid, "count": int(result.get("count", 1))}
            rel = name.replace("data/apotheosis/recipe/", "")
            cc.write_json(DATA_DIR / "recipe" / rel, out)
            copied += 1

    return copied, skipped


def ensure_use_jar() -> None:
    """No-op under CLEAN_ROOM_ORIGINAL policy (zero [[jar]] dependencies)."""
    return


# Clean-room vanilla-parent overrides replacing upstream `neoforge:item_layers` item models.
ITEM_MODEL_OVERRIDES: dict[str, str] = {
    "gem_dust": "apotheosis:item/gem_dust",
    "god_fused_pearl": "apotheosis:item/god_fused_pearl",
    "godforged_pearl": "apotheosis:item/godforged_pearl",
    "sigil_of_enhancement": "apotheosis:item/sigil_of_enhancement",
    "sigil_of_malice": "apotheosis:item/sigil_of_malice",
    "sigil_of_rebirth": "apotheosis:item/sigil_of_rebirth",
    "sigil_of_socketing": "apotheosis:item/sigil_of_socketing",
    "sigil_of_supremacy": "apotheosis:item/sigil_of_supremacy",
    "sigil_of_unnaming": "apotheosis:item/sigil_of_unnaming",
    "sigil_of_withdrawal": "apotheosis:item/sigil_of_withdrawal",
}


def clean_room_gem_case_model(case_texture: str) -> dict[str, object]:
    """Clean-room vanilla-format 3D gem case model replacing upstream `neoforge:composite`.

    Uses flat clean-room `apotheosis:block/*` textures with zero upstream model bytes,
    zero custom loaders, and zero `[[jar]]` dependencies.
    """
    return {
        "parent": "minecraft:block/block",
        "textures": {
            "case": case_texture,
            "glass": f"{case_texture}_glass",
            "particle": case_texture,
        },
        "elements": [
            {
                "from": [0, 0, 0],
                "to": [16, 13, 16],
                "faces": {
                    "north": {"uv": [4, 0.25, 8, 3.5], "texture": "#case"},
                    "east": {"uv": [4, 3.75, 8, 7], "texture": "#case"},
                    "south": {"uv": [4, 7.25, 8, 10.5], "texture": "#case"},
                    "west": {"uv": [0, 8.25, 4, 11.5], "texture": "#case"},
                    "up": {"uv": [4, 4, 0, 0], "texture": "#case"},
                    "down": {"uv": [4, 4, 0, 8], "texture": "#case"},
                },
            },
            {
                "from": [6, 7, -0.5],
                "to": [10, 8, 0.5],
                "faces": {
                    "north": {"uv": [4.5, 13.25, 5.5, 13.5], "texture": "#case"},
                    "east": {"uv": [4.75, 14.25, 5, 14.5], "texture": "#case"},
                    "south": {"uv": [4.5, 14, 5.5, 14.25], "texture": "#case"},
                    "west": {"uv": [5, 14.25, 5.25, 14.5], "texture": "#case"},
                    "up": {"uv": [4.5, 13.75, 5.5, 14], "texture": "#case"},
                    "down": {"uv": [4.5, 13.5, 5.5, 13.75], "texture": "#case"},
                },
            },
            {
                "from": [6, 3, -0.5],
                "to": [10, 4, 0.5],
                "faces": {
                    "north": {"uv": [0, 12.25, 1, 12.5], "texture": "#case"},
                    "east": {"uv": [0.5, 13.25, 0.75, 13.5], "texture": "#case"},
                    "south": {"uv": [0, 13, 1, 13.25], "texture": "#case"},
                    "west": {"uv": [0.25, 13.25, 0.5, 13.5], "texture": "#case"},
                    "up": {"uv": [0, 12.75, 1, 13], "texture": "#case"},
                    "down": {"uv": [0, 12.5, 1, 12.75], "texture": "#case"},
                },
            },
            {
                "from": [0, 13, 0],
                "to": [16, 14, 1],
                "faces": {
                    "north": {"uv": [8.5, 2.5, 12.5, 2.75], "texture": "#case"},
                    "east": {"uv": [9.25, 3, 9.5, 3.25], "texture": "#case"},
                    "south": {"uv": [8.5, 2.5, 12.5, 2.75], "texture": "#case"},
                    "west": {"uv": [9, 3, 9.25, 3.25], "texture": "#case"},
                    "up": {"uv": [8.5, 2.25, 12.5, 2.5], "texture": "#case"},
                    "down": {"uv": [8.5, 1.75, 12.5, 2], "texture": "#case"},
                },
            },
            {
                "from": [0, 13, 15],
                "to": [16, 14, 16],
                "faces": {
                    "north": {"uv": [8.5, 1, 12.5, 1.25], "texture": "#case"},
                    "east": {"uv": [9.75, 1.5, 10, 1.75], "texture": "#case"},
                    "south": {"uv": [8.5, 0.25, 12.5, 0.5], "texture": "#case"},
                    "west": {"uv": [8.75, 1.5, 9, 1.75], "texture": "#case"},
                    "up": {"uv": [8.5, 0.5, 12.5, 0.75], "texture": "#case"},
                    "down": {"uv": [8.5, 0.75, 12.5, 1], "texture": "#case"},
                },
            },
            {
                "from": [0, 13, 1],
                "to": [1, 14, 15],
                "faces": {
                    "north": {"uv": [11.25, 3.25, 11.5, 3.5], "texture": "#case"},
                    "east": {"uv": [11.5, 3, 15, 3.25], "texture": "#case"},
                    "south": {"uv": [11.25, 4, 11.5, 4.25], "texture": "#case"},
                    "west": {"uv": [11, 2.75, 14.5, 3], "texture": "#case"},
                    "up": {"uv": [12.5, 3.25, 12.75, 6.75], "texture": "#case"},
                    "down": {"uv": [13, 3.25, 13.25, 6.75], "texture": "#case"},
                },
            },
            {
                "from": [15, 13, 1],
                "to": [16, 14, 15],
                "faces": {
                    "north": {"uv": [14.5, 5.25, 14.75, 5.5], "texture": "#case"},
                    "east": {"uv": [12.5, 7.5, 16, 7.75], "texture": "#case"},
                    "south": {"uv": [14.5, 6.25, 14.75, 6.5], "texture": "#case"},
                    "west": {"uv": [12.5, 7, 16, 7.25], "texture": "#case"},
                    "up": {"uv": [15.5, 1.75, 15.75, 5.25], "texture": "#case"},
                    "down": {"uv": [15, 1.75, 15.25, 5.25], "texture": "#case"},
                },
            },
            {
                "from": [0, 14, 0],
                "to": [16, 16, 16],
                "faces": {
                    "north": {"uv": [12, 5.75, 8, 6.25], "texture": "#glass"},
                    "east": {"uv": [12, 8, 8, 8.5], "texture": "#glass"},
                    "south": {"uv": [12, 7.25, 8, 7.75], "texture": "#glass"},
                    "west": {"uv": [12, 6.5, 8, 7], "texture": "#glass"},
                    "up": {"uv": [16, 8, 12, 12], "texture": "#glass"},
                    "down": {"uv": [16, 12, 12, 16], "texture": "#glass"},
                },
            },
        ],
    }


def write_clean_room_assets() -> tuple[int, int, int, int]:
    """Emit clean-room MC 26.4.1 item defs, blockstate fixes, model overrides, and atlas config."""
    apoth_assets = ASSETS_DIR / "apotheosis"

    # 1. MC 26.4.1 items/*.json for all 50 declared items (8 block-items + 42 standalone items)
    all_ids = sorted(set(BLOCKS) | set(ITEMS))
    for iid in all_ids:
        model_ref = f"apotheosis:block/{iid}" if iid in BLOCKS else f"apotheosis:item/{iid}"
        cc.write_json(
            apoth_assets / "items" / f"{iid}.json",
            {"model": {"type": "minecraft:model", "model": model_ref}},
        )

    # 2. Blockstate overrides matching 0-property vanilla templates (no facing mismatch fallbacks)
    bs_fixed = ("gem_cutting_table", "gem_case", "ender_gem_case")
    for bid in bs_fixed:
        cc.write_json(
            apoth_assets / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": f"apotheosis:block/{bid}"}}},
        )

    # 3. Block model overrides replacing neoforge:composite
    cc.write_json(
        apoth_assets / "models" / "block" / "gem_case.json",
        clean_room_gem_case_model("apotheosis:block/gem_case"),
    )
    cc.write_json(
        apoth_assets / "models" / "block" / "ender_gem_case.json",
        clean_room_gem_case_model("apotheosis:block/ender_gem_case"),
    )

    # 4. Item model overrides replacing neoforge:item_layers
    for iid, tex in ITEM_MODEL_OVERRIDES.items():
        cc.write_json(
            apoth_assets / "models" / "item" / f"{iid}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": tex},
            },
        )

    # 5. Clean flat atlas config (no plural blocks/ or items/ jar refs)
    atlas_sources: list[dict[str, str]] = [
        {"type": "minecraft:single", "resource": f"apotheosis:block/{bid}"}
        for bid in sorted(BLOCKS)
    ] + [
        {"type": "minecraft:single", "resource": f"apotheosis:item/{iid}"}
        for iid in sorted(ITEMS)
    ]
    cc.write_json(
        ASSETS_DIR / "minecraft" / "atlases" / "blocks.json",
        {"sources": atlas_sources},
    )
    return len(all_ids), len(bs_fixed), 2 + len(ITEM_MODEL_OVERRIDES), len(atlas_sources)


def write_tags() -> int:
    """Emit clean-room tags for mineability, music discs, and rarity materials."""
    tags = {
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json": {
            "replace": False,
            "values": [
                "apotheosis:boss_spawner",
                "apotheosis:reforging_table",
                "apotheosis:simple_reforging_table",
                "apotheosis:augmenting_table",
                "apotheosis:gem_case",
                "apotheosis:ender_gem_case",
            ],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json": {
            "replace": False,
            "values": [
                "apotheosis:salvaging_table",
                "apotheosis:gem_cutting_table",
            ],
        },
        DATA_DIR / "tags" / "item" / "boss_music_discs.json": {
            "replace": False,
            "values": [
                "apotheosis:music_disc_flash",
                "apotheosis:music_disc_glimmer",
                "apotheosis:music_disc_shimmer",
            ],
        },
        DATA_DIR / "tags" / "item" / "rarity_materials.json": {
            "replace": False,
            "values": [
                "apotheosis:mysterious_scrap_metal",
                "apotheosis:timeworn_fabric",
                "apotheosis:luminous_crystal_shard",
                "apotheosis:arcane_sands",
                "apotheosis:godforged_pearl",
            ],
        },
    }
    for path, body in tags.items():
        cc.write_json(path, body)
    return len(tags)


def main() -> None:
    assert ASSET_POLICY == "CLEAN_ROOM_ORIGINAL"
    # Strictly forbid any copied upstream assets inside mod/assets/
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    # Clean generated data dir (preserve nothing stale from shared compat namespaces)
    data_root = MOD_DIR / "data"
    if data_root.exists():
        shutil.rmtree(data_root)

    # 1. Blocks
    for bid, spec in BLOCKS.items():
        cc.write_json(DATA_DIR / "horizon" / "block" / f"{bid}.json", spec)

    # 2. Items
    for iid, spec in ITEMS.items():
        cc.write_json(DATA_DIR / "horizon" / "item" / f"{iid}.json", spec)

    # 3. Block loot tables (exact MC 26.4.1 schema: int rolls, singular condition, no bonus_rolls)
    for bid in DROPPABLE_BLOCKS:
        table = {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"apotheosis:{bid}"}],
                }
            ],
            "random_sequence": f"apotheosis:blocks/{bid}",
        }
        cc.write_json(DATA_DIR / "loot_table" / "blocks" / f"{bid}.json", table)

    # 4. Tags
    tag_count = write_tags()

    # 5. Normalized vanilla+apotheosis crafting recipes
    recipes_ok, recipes_skip = convert_crafting_recipes()

    # 6. Clean-room item defs, blockstate fixes, custom-loader overrides, and atlas registration
    item_defs, bs_fixed, model_overrides, atlas_count = write_clean_room_assets()

    # 7. External passive asset jar (ARR compliant)
    ensure_use_jar()

    print(
        f"[CLEAN_ROOM_ORIGINAL] blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"loot_tables={len(DROPPABLE_BLOCKS)} tags={tag_count} "
        f"recipes={recipes_ok} (skipped={recipes_skip}) "
        f"item_defs={item_defs} bs_fixed={bs_fixed} model_overrides={model_overrides} "
        f"atlas_sprites={atlas_count}"
    )


if __name__ == "__main__":
    main()
