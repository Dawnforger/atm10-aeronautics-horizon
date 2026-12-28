#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions and wire client jar assets
for XyCraft Override (`xycraft_override`).

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into
  `mod/assets/` or the `.hmod`.
- Wires the player's local jar passively via `[[jar]]` with
  `take = ["assets/xycraft_override"]` (client-only passive asset layer).
- Emits clean-room Horizon 26.4.1 registry declarations (`data/xycraft_override/horizon/block/`),
  drop-self loot tables, vanilla block tags (`data/minecraft/tags/block/`), mod tags
  (`data/xycraft_override/tags/block/`), shaped/stonecutting recipes, and minimal
  26.4.1 `assets/xycraft_override/items/<id>.json` model-pointer definitions.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/xycraft_override-0.7.53.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"
MOD_ID = "xycraft_override"

COLORS = ("blue", "green", "red", "dark", "light")

# Exact 28 block families verified against OverrideContent$Block bytecode in
# xycraft_override-0.7.53.jar.
# Tuple: (base_id, template_block, kind, recipe_ingredient, is_colored)
#   kind in {"connected", "colored", "pillar_oak", "pillar_purpur", "crying_obsidian", "magma"}
FAMILIES = [
    ("smooth_smooth_stone", "minecraft:smooth_stone", "connected", "minecraft:smooth_stone", False),
    ("smooth_polished_tuff", "minecraft:polished_tuff", "connected", "minecraft:polished_tuff", False),
    ("stone_bricks", "minecraft:stone_bricks", "colored", "minecraft:stone_bricks", True),
    ("mossy_stone_bricks", "minecraft:mossy_stone_bricks", "colored", "minecraft:mossy_stone_bricks", True),
    ("chiseled_stone_bricks", "minecraft:chiseled_stone_bricks", "colored", "minecraft:chiseled_stone_bricks", True),
    ("chiseled_sandstone", "minecraft:chiseled_sandstone", "colored", "minecraft:chiseled_sandstone", True),
    ("chiseled_red_sandstone", "minecraft:chiseled_red_sandstone", "colored", "minecraft:chiseled_red_sandstone", True),
    ("prismarine_bricks", "minecraft:prismarine_bricks", "colored", "minecraft:prismarine_bricks", True),
    ("mud_bricks", "minecraft:mud_bricks", "colored", "minecraft:mud_bricks", True),
    ("bricks", "minecraft:bricks", "colored", "minecraft:bricks", True),
    ("chiseled_wood_pillar", "minecraft:oak_planks", "pillar_oak", "#minecraft:planks", True),
    ("polished_blackstone_bricks", "minecraft:polished_blackstone", "colored", "minecraft:polished_blackstone", True),
    ("deepslate_bricks", "minecraft:deepslate_bricks", "colored", "minecraft:polished_deepslate", True),
    ("deepslate_tiles", "minecraft:deepslate_tiles", "colored", "minecraft:deepslate_tiles", True),
    ("chiseled_deepslate", "minecraft:chiseled_deepslate", "colored", "minecraft:chiseled_deepslate", True),
    ("chiseled_nether_bricks", "minecraft:chiseled_nether_bricks", "colored", "minecraft:chiseled_nether_bricks", True),
    ("chiseled_polished_blackstone", "minecraft:chiseled_polished_blackstone", "colored", "minecraft:chiseled_polished_blackstone", True),
    ("gilded_blackstone", "minecraft:gilded_blackstone", "colored", "minecraft:gilded_blackstone", True),
    ("end_stone_bricks", "minecraft:end_stone_bricks", "colored", "minecraft:end_stone_bricks", True),
    ("purpur_pillar", "minecraft:purpur_pillar", "pillar_purpur", "minecraft:purpur_pillar", True),
    ("crying_obsidian", "minecraft:crying_obsidian", "crying_obsidian", "minecraft:crying_obsidian", True),
    ("purpur_block", "minecraft:purpur_block", "colored", "minecraft:purpur_block", True),
    ("quartz_bricks", "minecraft:quartz_bricks", "colored", "minecraft:quartz_bricks", True),
    ("nether_bricks", "minecraft:nether_bricks", "colored", "minecraft:nether_bricks", True),
    ("red_nether_bricks", "minecraft:red_nether_bricks", "colored", "minecraft:red_nether_bricks", True),
    ("magma", "minecraft:magma_block", "magma", "minecraft:magma_block", True),
    ("chiseled_tuff", "minecraft:chiseled_tuff", "colored", "minecraft:chiseled_tuff", True),
    ("chiseled_tuff_bricks", "minecraft:chiseled_tuff_bricks", "colored", "minecraft:chiseled_tuff_bricks", True),
]

STONE_BRICK_BASES = {"stone_bricks", "mossy_stone_bricks", "chiseled_stone_bricks"}
PURPUR_BASES = {"purpur_block", "purpur_pillar"}

MEKANISM_CONNECTED_TAGS = {
    "boiler": ["mekanism:boiler_casing", "mekanism:boiler_valve"],
    "evaporation": [
        "mekanism:thermal_evaporation_block",
        "mekanism:thermal_evaporation_controller",
        "mekanism:thermal_evaporation_valve",
    ],
    "induction_frame": ["mekanism:induction_casing", "mekanism:induction_port"],
    "induction_internal": [
        "mekanism:basic_induction_cell",
        "mekanism:advanced_induction_cell",
        "mekanism:elite_induction_cell",
        "mekanism:ultimate_induction_cell",
        "mekanism:basic_induction_provider",
        "mekanism:advanced_induction_provider",
        "mekanism:elite_induction_provider",
        "mekanism:ultimate_induction_provider",
    ],
    "sps": ["mekanism:sps_casing", "mekanism:sps_port"],
}


def iter_blocks():
    for base, template, kind, ingredient, is_colored in FAMILIES:
        if is_colored:
            for color in COLORS:
                yield f"{base}_{color}", base, template, kind, ingredient, color
        else:
            yield base, base, template, kind, ingredient, None


def block_decl(template: str, kind: str) -> dict:
    decl: dict = {
        "template": template,
        "item": True,
    }
    if kind == "pillar_oak":
        decl["state_properties"] = {
            "allow_spawns": {"type": "boolean"},
            "axis": {"type": "enum", "values": ["x", "y", "z"]},
        }
        decl["default_state"] = {
            "allow_spawns": "false",
            "axis": "y",
        }
    elif kind == "pillar_purpur":
        # minecraft:purpur_pillar already defines `axis` (x/y/z).
        decl["state_properties"] = {
            "allow_spawns": {"type": "boolean"},
        }
        decl["default_state"] = {
            "allow_spawns": "false",
        }
    elif kind == "magma":
        # minecraft:magma_block template already randomly ticks natively.
        pass
    return decl


def drop_self_loot_table(block_name: str) -> dict:
    full_id = f"{MOD_ID}:{block_name}"
    return {
        "type": "minecraft:block",
        "pools": [
            {
                "bonus_rolls": 0.0,
                "conditions": [{"condition": "minecraft:survives_explosion"}],
                "entries": [{"type": "minecraft:item", "name": full_id}],
                "rolls": 1.0,
            }
        ],
        "random_sequence": f"{MOD_ID}:blocks/{block_name}",
    }


JAR_URL = "https://mediafilez.forgecdn.net/files/6872/531/xycraft_override-0.7.53.jar"

def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Warning: source jar not found at {JAR_PATH}; skipping use-jar staging.")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/xycraft_override"])
    updated = manifest.read_text(encoding="utf-8")
    if 'url = "' not in updated:
        updated = updated.replace(
            'take = ["assets/xycraft_override"]',
            f'url = "{JAR_URL}"\ntake = ["assets/xycraft_override"]',
        )
        manifest.write_text(updated, encoding="utf-8")
    print(f"[ARR] Wired client-only [[jar]] layer for assets/xycraft_override from {JAR_PATH.name}")


def clean_generated_dirs() -> None:
    for sub in (
        MOD_DIR / "data" / MOD_ID,
        MOD_DIR / "data" / "minecraft",
        MOD_DIR / "assets" / MOD_ID,
    ):
        if sub.exists():
            shutil.rmtree(sub)


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    clean_generated_dirs()
    ensure_use_jar()

    pickaxe: list[str] = []
    needs_diamond: list[str] = []
    dragon_immune: list[str] = []
    infiniburn: list[str] = []
    stone_bricks_tag: list[str] = []
    purpur_tag: list[str] = []
    tuff_group: list[str] = ["minecraft:polished_tuff"]
    smooth_stone_group: list[str] = ["minecraft:smooth_stone"]

    block_count = 0
    recipe_count = 0

    for name, base, template, kind, ingredient, color in iter_blocks():
        full_id = f"{MOD_ID}:{name}"
        block_count += 1

        # 1. Clean-room Horizon 26.4.1 block declaration
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{name}.json",
            block_decl(template, kind),
        )

        # 2. Clean-room 26.4.1 item model pointer (no upstream model/texture bytes copied)
        cc.write_item_definition(MOD_DIR, MOD_ID, name, model_id=f"{MOD_ID}:block/{name}")

        # 3. Clean-room drop-self loot table
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "loot_table" / "blocks" / f"{name}.json",
            drop_self_loot_table(name),
        )

        # 4. Tag memberships (matching jar tags exactly)
        pickaxe.append(full_id)
        if base == "crying_obsidian":
            needs_diamond.append(full_id)
            dragon_immune.append(full_id)
        if base == "magma":
            infiniburn.append(full_id)
        if base in STONE_BRICK_BASES:
            stone_bricks_tag.append(full_id)
        if base in PURPUR_BASES:
            purpur_tag.append(full_id)
        if name == "smooth_polished_tuff":
            tuff_group.insert(0, full_id)
        if name == "smooth_smooth_stone":
            smooth_stone_group.insert(0, full_id)

        # 5. Clean-room recipes in MC 26.4.1 format (flat string keys, no neoforge:difference)
        if color is not None:
            gem = f"xycraft_world:xychorium_gem_{color}"
            cc.write_json(
                MOD_DIR / "data" / MOD_ID / "recipe" / "shaped" / f"{name}.json",
                {
                    "type": "minecraft:crafting_shaped",
                    "category": "building",
                    "key": {"1": gem, "2": ingredient},
                    "pattern": ["12", "21"],
                    "result": {"count": 2, "id": full_id},
                },
            )
            recipe_count += 1
            if base == "chiseled_wood_pillar":
                # Mirror recipe matching upstream chiseled_wood_pillar_*_r.json
                cc.write_json(
                    MOD_DIR / "data" / MOD_ID / "recipe" / "shaped" / f"{name}_r.json",
                    {
                        "type": "minecraft:crafting_shaped",
                        "category": "building",
                        "key": {"1": ingredient, "2": gem},
                        "pattern": ["12", "21"],
                        "result": {"count": 2, "id": full_id},
                    },
                )
                recipe_count += 1
        else:
            # Bidirectional stonecutting matching upstream xycraft_world stonecutting recipes
            # using plain vanilla ingredients (avoids neoforge:difference and foreign namespaces).
            cc.write_json(
                MOD_DIR / "data" / MOD_ID / "recipe" / "stonecutting" / f"{name}.json",
                {
                    "type": "minecraft:stonecutting",
                    "ingredient": ingredient,
                    "result": {"count": 1, "id": full_id},
                },
            )
            cc.write_json(
                MOD_DIR / "data" / MOD_ID / "recipe" / "stonecutting" / f"{name}_to_vanilla.json",
                {
                    "type": "minecraft:stonecutting",
                    "ingredient": full_id,
                    "result": {"count": 1, "id": ingredient},
                },
            )
            recipe_count += 2

    # Vanilla block tags (allowed namespace: minecraft)
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json", {"values": pickaxe})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "needs_diamond_tool.json", {"values": needs_diamond})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "dragon_immune.json", {"values": dragon_immune})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "infiniburn_overworld.json", {"values": infiniburn})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "stone_bricks.json", {"values": stone_bricks_tag})

    # Mod-owned tags (moved from legacy plural `tags/blocks/` and foreign `xycraft` namespace)
    cc.write_json(MOD_DIR / "data" / MOD_ID / "tags" / "block" / "purpur_blocks.json", {"values": purpur_tag})
    cc.write_json(MOD_DIR / "data" / MOD_ID / "tags" / "item" / "crafting_groups" / "tuff.json", {"values": tuff_group})
    cc.write_json(MOD_DIR / "data" / MOD_ID / "tags" / "item" / "groupings" / "smooth_stone.json", {"values": smooth_stone_group})
    for tag_name, members in MEKANISM_CONNECTED_TAGS.items():
        cc.write_json(
            MOD_DIR / "data" / MOD_ID / "tags" / "block" / "connected" / "mekanism" / f"{tag_name}.json",
            {"values": [{"id": m, "required": False} for m in members]},
        )

    print(
        f"[ARR_USE_JAR] Generated {block_count} blocks, {block_count} item defs, "
        f"{block_count} loot tables, {recipe_count} recipes, 5 minecraft tags, 8 mod tags "
        f"(zero upstream assets copied)."
    )


if __name__ == "__main__":
    main()
