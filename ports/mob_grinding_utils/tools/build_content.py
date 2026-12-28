#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data declarations for Mob Grinding Utils.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Upstream visual/audio assets are layered passively from the player's local jar via
  `[[jar]]` in `mod/horizon-mod.toml` (`take = ["assets/mob_grinding_utils"]`).
- Emits minimal 26.4.1 `assets/mob_grinding_utils/items/<id>.json` item-model bindings
  (new 26.4.1 format absent from MC 1.21.1) referencing the jar's model ids.
- Emits clean-room Horizon registry declarations (`data/mob_grinding_utils/horizon/**`),
  self-drop block loot tables, vanilla-compatible crafting recipes, tags, and damage types.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "mob_grinding_utils"

# 20 blocks from Mob Grinding Utils (exact IDs verified against ModBlocks.class).
# Format: (id, template, sounds_block_id, hardness, explosion_resistance, occludes, random_ticks, light)
BLOCKS: list[tuple[str, str, str, float, float, bool, bool, int]] = [
    ("fan", "minecraft:dispenser", "minecraft:iron_block", 10.0, 2000.0, True, False, 0),
    ("saw", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("absorption_hopper", "minecraft:hopper", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("spikes", "minecraft:iron_block", "minecraft:iron_block", 5.0, 2000.0, False, False, 0),
    ("tank", "minecraft:glass", "minecraft:glass", 10.0, 2000.0, False, False, 0),
    ("tank_sink", "minecraft:glass", "minecraft:glass", 10.0, 2000.0, False, False, 0),
    ("jumbo_tank", "minecraft:glass", "minecraft:glass", 10.0, 2000.0, False, False, 0),
    ("xp_tap", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("wither_muffler", "minecraft:white_wool", "minecraft:white_wool", 10.0, 2000.0, True, False, 0),
    ("dragon_muffler", "minecraft:white_wool", "minecraft:white_wool", 10.0, 2000.0, True, False, 0),
    ("dark_oak_stone", "minecraft:stone", "minecraft:stone", 10.0, 2000.0, True, False, 0),
    ("entity_conveyor", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("ender_inhibitor_on", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 4),
    ("ender_inhibitor_off", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("tinted_glass", "minecraft:tinted_glass", "minecraft:glass", 10.0, 2000.0, False, False, 0),
    ("xpsolidifier", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, False, False, 0),
    ("dreadful_dirt", "minecraft:dirt", "minecraft:grass_block", 10.0, 2000.0, True, True, 0),
    ("delightful_dirt", "minecraft:dirt", "minecraft:grass_block", 10.0, 2000.0, True, True, 0),
    ("solid_xp_block", "minecraft:lime_stained_glass", "minecraft:slime_block", 10.0, 2000.0, True, False, 4),
    ("entity_spawner", "minecraft:iron_block", "minecraft:iron_block", 10.0, 2000.0, True, False, 0),
]

# 25 standalone items (fluid_xp_bucket is generated automatically by horizon/fluid/fluid_xp.json world.bucket=true).
ITEMS: list[dict] = [
    {"id": "fan_upgrade_width", "template": "minecraft:feather", "max_stack_size": 64},
    {"id": "fan_upgrade_height", "template": "minecraft:feather", "max_stack_size": 64},
    {"id": "fan_upgrade_speed", "template": "minecraft:feather", "max_stack_size": 64},
    {"id": "absorption_upgrade", "template": "minecraft:ender_pearl", "max_stack_size": 64},
    {"id": "saw_upgrade_arthropod", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_beheading", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_fire", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_looting", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_sharpness", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "saw_upgrade_smite", "template": "minecraft:paper", "max_stack_size": 10},
    {"id": "mob_swab", "template": "minecraft:stick", "max_stack_size": 1},
    {"id": "mob_swab_used", "template": "minecraft:stick", "max_stack_size": 1},
    {"id": "gm_chicken_feed", "template": "minecraft:wheat_seeds", "max_stack_size": 1},
    {"id": "gm_chicken_feed_cursed", "template": "minecraft:wheat_seeds", "max_stack_size": 1},
    {"id": "nutritious_chicken_feed", "template": "minecraft:wheat_seeds", "max_stack_size": 1},
    {"id": "null_sword", "template": "minecraft:iron_sword", "max_stack_size": 1},
    {"id": "rotten_egg", "template": "minecraft:egg", "max_stack_size": 16},
    {"id": "golden_egg", "template": "minecraft:egg", "max_stack_size": 16},
    {"id": "solid_xp_mould_blank", "template": "minecraft:clay_ball", "max_stack_size": 64},
    {"id": "solid_xp_mould_baby", "template": "minecraft:clay_ball", "max_stack_size": 64},
    {
        "id": "solid_xp_baby",
        "template": "minecraft:sweet_berries",
        "max_stack_size": 64,
        "components": {
            "minecraft:food": {"nutrition": 2, "saturation": 0.4, "can_always_eat": True},
        },
    },
    {"id": "xp_solidifier_upgrade", "template": "minecraft:sugar", "max_stack_size": 64},
    {"id": "spawner_upgrade_width", "template": "minecraft:blaze_powder", "max_stack_size": 64},
    {"id": "spawner_upgrade_height", "template": "minecraft:blaze_powder", "max_stack_size": 64},
    {"id": "monocle", "template": "minecraft:chainmail_helmet", "max_stack_size": 1},
]

# Clean-room crafting recipes matching gameplay behavior (custom mob_grinding_utils:fluid
# ingredients are adapted to mob_grinding_utils:fluid_xp_bucket for vanilla crafting compatibility).
SHAPED_RECIPES: dict[str, dict] = {
    "recipe_absorption_hopper": {
        "pattern": [" E ", " O ", "OHO"],
        "key": {"E": "minecraft:ender_eye", "O": "#c:obsidians", "H": "minecraft:hopper"},
        "result": (f"{NS}:absorption_hopper", 1),
    },
    "recipe_absorbtion_upgrade": {
        "pattern": [" E ", "ERE", "OHO"],
        "key": {"E": "#c:ender_pearls", "R": "#c:dusts/redstone", "O": "#c:obsidians", "H": "minecraft:hopper"},
        "result": (f"{NS}:absorption_upgrade", 1),
    },
    "recipe_cursed_feed": {
        "pattern": ["BEB", "RSX", "BGB"],
        "key": {
            "B": f"{NS}:fluid_xp_bucket",
            "E": "minecraft:spider_eye",
            "G": "#c:gunpowders",
            "R": "minecraft:rotten_flesh",
            "S": "#c:seeds",
            "X": "#c:bones",
        },
        "result": (f"{NS}:gm_chicken_feed_cursed", 1),
    },
    "recipe_nutritious_feed": {
        "pattern": ["BCB", "FSW", "BGB"],
        "key": {
            "B": f"{NS}:fluid_xp_bucket",
            "C": "minecraft:carrot",
            "F": "minecraft:apple",
            "W": "minecraft:wheat",
            "S": "#c:seeds",
            "G": "minecraft:gold_ingot",
        },
        "result": (f"{NS}:nutritious_chicken_feed", 1),
    },
    "recipe_dragon_muffler": {
        "pattern": ["WWW", "WEW", "WWW"],
        "key": {"W": "#minecraft:wool", "E": "minecraft:dragon_egg"},
        "result": (f"{NS}:dragon_muffler", 1),
    },
    "recipe_wither_muffler": {
        "pattern": ["WWW", "WSW", "WWW"],
        "key": {"W": "#minecraft:wool", "S": "minecraft:wither_skeleton_skull"},
        "result": (f"{NS}:wither_muffler", 1),
    },
    "recipe_ender_inhibitor": {
        "pattern": [" R ", "IEI", " G "],
        "key": {"R": "#c:dusts/redstone", "I": "#c:ingots/iron", "E": "minecraft:ender_eye", "G": "#c:dusts/glowstone"},
        "result": (f"{NS}:ender_inhibitor_on", 1),
    },
    "recipe_entity_conveyor": {
        "pattern": [" S ", "IRI", "ISI"],
        "key": {"S": "#c:slime_balls", "I": "#c:ingots/iron", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:entity_conveyor", 6),
    },
    "recipe_entity_spawner": {
        "pattern": ["EEE", "XRX", "IPI"],
        "key": {
            "E": "minecraft:ender_eye",
            "X": f"{NS}:solid_xp_block",
            "R": "#c:storage_blocks/redstone",
            "I": "#c:storage_blocks/iron",
            "P": "minecraft:piston",
        },
        "result": (f"{NS}:entity_spawner", 1),
    },
    "recipe_fan": {
        "pattern": ["SIS", "IRI", "SIS"],
        "key": {"S": "minecraft:stone_slab", "I": "#c:ingots/iron", "R": "#c:storage_blocks/redstone"},
        "result": (f"{NS}:fan", 1),
    },
    "recipe_fan_upgrade_height": {
        "pattern": ["IFI", " F ", "IFI"],
        "key": {"I": "#c:ingots/iron", "F": "#c:feathers"},
        "result": (f"{NS}:fan_upgrade_height", 1),
    },
    "recipe_fan_upgrade_speed": {
        "pattern": ["FIF", "IRI", "FIF"],
        "key": {"F": "#c:feathers", "I": "#c:ingots/iron", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:fan_upgrade_speed", 1),
    },
    "recipe_fan_upgrade_width": {
        "pattern": ["I I", "FFF", "I I"],
        "key": {"I": "#c:ingots/iron", "F": "#c:feathers"},
        "result": (f"{NS}:fan_upgrade_width", 1),
    },
    "recipe_saw": {
        "pattern": ["SDS", "VRV", "DID"],
        "key": {
            "S": "minecraft:iron_sword",
            "D": "minecraft:diamond_block",
            "V": f"{NS}:spikes",
            "R": "#c:storage_blocks/redstone",
            "I": "#c:storage_blocks/iron",
        },
        "result": (f"{NS}:saw", 1),
    },
    "recipe_saw_upgrade_arthropod": {
        "pattern": ["GSG", "SRS", "GSG"],
        "key": {"G": "#c:nuggets/gold", "S": "minecraft:spider_eye", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_arthropod", 1),
    },
    "recipe_saw_upgrade_beheading": {
        "pattern": ["GHG", "SRS", "GHG"],
        "key": {"G": "#c:nuggets/gold", "H": "minecraft:iron_helmet", "S": "minecraft:golden_helmet", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_beheading", 1),
    },
    "recipe_saw_upgrade_fire": {
        "pattern": ["GFG", "FRF", "GFG"],
        "key": {"G": "#c:nuggets/gold", "F": "minecraft:flint_and_steel", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_fire", 1),
    },
    "recipe_saw_upgrade_looting": {
        "pattern": ["GLG", "LRL", "GLG"],
        "key": {"G": "#c:nuggets/gold", "L": "minecraft:lapis_lazuli", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_looting", 1),
    },
    "recipe_saw_upgrade_sharpness": {
        "pattern": ["GSG", "SRS", "GSG"],
        "key": {"G": "#c:nuggets/gold", "S": "minecraft:iron_sword", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_sharpness", 1),
    },
    "recipe_saw_upgrade_smite": {
        "pattern": ["GSG", "SRS", "GSG"],
        "key": {"G": "#c:nuggets/gold", "S": "minecraft:rotten_flesh", "R": "#c:dusts/redstone"},
        "result": (f"{NS}:saw_upgrade_smite", 1),
    },
    "recipe_spikes": {
        "pattern": [" S ", "SIS"],
        "key": {"S": "minecraft:iron_sword", "I": "#c:storage_blocks/iron"},
        "result": (f"{NS}:spikes", 1),
    },
    "recipe_tank": {
        "pattern": ["IGI", "GGG", "IGI"],
        "key": {"I": "#c:ingots/iron", "G": "#c:glass_blocks"},
        "result": (f"{NS}:tank", 1),
    },
    "recipe_jumbotank": {
        "pattern": ["ITI", "T T", "ITI"],
        "key": {"I": "#c:ingots/iron", "T": f"{NS}:tank"},
        "result": (f"{NS}:jumbo_tank", 1),
    },
    "recipe_tank_sink": {
        "pattern": [" I ", "EHE", " T "],
        "key": {"I": "minecraft:iron_bars", "E": "minecraft:ender_eye", "H": "minecraft:hopper", "T": f"{NS}:tank"},
        "result": (f"{NS}:tank_sink", 1),
    },
    "recipe_xp_tap": {
        "pattern": ["O ", "II", "I "],
        "key": {"O": "#c:obsidians", "I": "#c:ingots/iron"},
        "result": (f"{NS}:xp_tap", 1),
    },
    "recipe_tintedglass": {
        "pattern": ["CGC", "GCG", "CGC"],
        "key": {"C": "#minecraft:coals", "G": "#c:glass_blocks"},
        "result": (f"{NS}:tinted_glass", 4),
    },
    "recipe_mob_swab": {
        "pattern": ["  W", " S ", "W  "],
        "key": {"W": "#minecraft:wool", "S": "#c:rods/wooden"},
        "result": (f"{NS}:mob_swab", 1),
    },
    "recipe_mould_blank": {
        "pattern": ["G G", "G G", "GGG"],
        "key": {"G": "minecraft:gold_ingot"},
        "result": (f"{NS}:solid_xp_mould_blank", 1),
    },
    "recipe_solidifier": {
        "pattern": [" P ", "CHC", " T "],
        "key": {"P": "minecraft:piston", "C": f"{NS}:entity_conveyor", "H": "minecraft:hopper", "T": f"{NS}:tank"},
        "result": (f"{NS}:xpsolidifier", 1),
    },
    "recipe_xpsolidifier_upgrade": {
        "pattern": ["SRS", "BXB", "SRS"],
        "key": {"S": "minecraft:sugar", "R": "#c:dusts/redstone", "B": "minecraft:blaze_powder", "X": f"{NS}:fluid_xp_bucket"},
        "result": (f"{NS}:xp_solidifier_upgrade", 1),
    },
    "recipe_spawner_upgrade_height": {
        "pattern": ["EBE", "EXE", "EBE"],
        "key": {"E": "minecraft:egg", "B": "minecraft:blaze_powder", "X": f"{NS}:fluid_xp_bucket"},
        "result": (f"{NS}:spawner_upgrade_height", 1),
    },
    "recipe_spawner_upgrade_width": {
        "pattern": ["EEE", "BXB", "EEE"],
        "key": {"E": "minecraft:egg", "B": "minecraft:blaze_powder", "X": f"{NS}:fluid_xp_bucket"},
        "result": (f"{NS}:spawner_upgrade_width", 1),
    },
}

SHAPELESS_RECIPES: dict[str, dict] = {
    "recipe_mould_baby_upgrade": {
        "ingredients": [f"{NS}:solid_xp_mould_blank", "minecraft:slime_ball"],
        "result": (f"{NS}:solid_xp_mould_baby", 1),
    },
    "recipe_mould_reset": {
        "ingredients": [f"{NS}:solid_xp_mould_baby"],
        "result": (f"{NS}:solid_xp_mould_blank", 1),
    },
    "recipe_xp_block": {
        "ingredients": [f"{NS}:solid_xp_baby"] * 9,
        "result": (f"{NS}:solid_xp_block", 1),
    },
    "recipe_xp_block_uncraft": {
        "ingredients": [f"{NS}:solid_xp_block"],
        "result": (f"{NS}:solid_xp_baby", 9),
    },
    "recipe_tank_reset": {
        "ingredients": [f"{NS}:tank"],
        "result": (f"{NS}:tank", 1),
    },
    "recipe_tank_sink_reset": {
        "ingredients": [f"{NS}:tank_sink"],
        "result": (f"{NS}:tank_sink", 1),
    },
    "recipe_jumbo_tank_reset": {
        "ingredients": [f"{NS}:jumbo_tank"],
        "result": (f"{NS}:jumbo_tank", 1),
    },
    "recipe_solidifier_reset": {
        "ingredients": [f"{NS}:xpsolidifier"],
        "result": (f"{NS}:xpsolidifier", 1),
    },
    "recipe_gm_chicken_feed_fallback": {
        "ingredients": ["#c:seeds", f"{NS}:mob_swab_used", f"{NS}:fluid_xp_bucket"],
        "result": (f"{NS}:gm_chicken_feed", 1),
    },
}


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    # Start clean so stale files never linger.
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    # 1. Blocks
    for bid, template, sounds, hardness, resistance, occludes, random_ticks, light in BLOCKS:
        props: dict = {
            "hardness": hardness,
            "explosion_resistance": resistance,
            "sounds": sounds,
            "requires_tool": False,
            "light": light,
            "occludes": occludes,
        }
        if random_ticks:
            props["random_ticks"] = True
        decl: dict = {
            "template": template,
            "item": True,
            "properties": props,
        }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", decl)
        # Self-drop loot table
        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "bonus_rolls": 0,
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                        "conditions": [{"condition": "minecraft:survives_explosion"}],
                    }
                ],
            },
        )
        # Minimal 26.4.1 item model binding referencing the jar layer's item model
        cc.write_item_definition(MOD_DIR, NS, bid, f"{NS}:item/{bid}")

    # 2. Fluid (creates mob_grinding_utils:fluid_xp + mob_grinding_utils:fluid_xp_bucket)
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "fluid" / "fluid_xp.json",
        {
            "tint": 0xFF66FF33,
            "world": {
                "tick_delay": 5,
                "drop_off": 1,
                "slope_find_distance": 4,
                "source_conversion": False,
                "bucket": True,
            },
        },
    )
    cc.write_item_definition(MOD_DIR, NS, "fluid_xp_bucket", f"{NS}:item/fluid_xp_bucket")

    # 3. Standalone items
    for spec in ITEMS:
        iid = spec["id"]
        decl = {k: v for k, v in spec.items() if k != "id"}
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json", decl)
        cc.write_item_definition(MOD_DIR, NS, iid, f"{NS}:item/{iid}")

    # 4. Creative tab
    tab_items = [f"{NS}:{b[0]}" for b in BLOCKS] + [f"{NS}:fluid_xp_bucket"] + [f"{NS}:{i['id']}" for i in ITEMS]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": f"itemGroup.{NS}",
            "icon": f"{NS}:saw",
            "items": tab_items,
        },
    )

    # 5. Clean-room recipes (26.4.1 format: flat ingredient strings or `#tag`? Let's use 26.4.1 object form compatible with Horizon's recipe reader)
    # In MC 1.21.1+ / 26.4.1, Horizon accepts `{"item": ...}` / `{"tag": ...}` OR string `"ns:item"` / `"#ns:tag"`.
    # Check occultism recipes format just in case — standard 1.21.2+/26.4.1 uses string ingredients (`"minecraft:foo"` / `"#c:bar"`).
    for rname, r in SHAPED_RECIPES.items():
        res_id, res_count = r["result"]
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{rname}.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": r["pattern"],
                "key": r["key"],
                "result": {"id": res_id, "count": res_count},
            },
        )
    for rname, r in SHAPELESS_RECIPES.items():
        res_id, res_count = r["result"]
        cc.write_json(
            MOD_DIR / "data" / NS / "recipe" / f"{rname}.json",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": r["ingredients"],
                "result": {"id": res_id, "count": res_count},
            },
        )

    # 6. Damage type
    cc.write_json(
        MOD_DIR / "data" / NS / "damage_type" / "spikes.json",
        {
            "exhaustion": 1.0,
            "message_id": "spikes",
            "scaling": "when_caused_by_living_non_player",
        },
    )

    # 7. Tags (own namespace + minecraft + c tags)
    block_ids = [f"{NS}:{b[0]}" for b in BLOCKS]
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "dragon_immune.json", {"values": block_ids})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "wither_immune.json", {"values": block_ids})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json", {"values": block_ids})
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "damage_type" / "bypasses_armor.json",
        {"values": [{"id": f"{NS}:spikes", "required": False}]},
    )
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "fluid" / "experience.json", {"values": [f"{NS}:fluid_xp"]})
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "fluid" / "xpjuice.json", {"values": [f"{NS}:fluid_xp"]})
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_swab.json",
        {"values": ["minecraft:wither", "minecraft:ender_dragon"]},
    )
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_spawn.json", {"values": []})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_dirt_spawn.json", {"values": []})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_dreadful_spawn.json", {"values": []})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "entity_type" / "no_delightful_spawn.json", {"values": []})
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "worldgen" / "biome" / "passive_override.json",
        {"values": ["#c:is_cave", "#minecraft:is_river"]},
    )
    cc.write_json(
        MOD_DIR / "data" / NS / "tags" / "worldgen" / "biome" / "hostile_override.json",
        {"values": []},
    )

    print(
        f"[ARR_USE_JAR] Generated clean-room content: blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"fluids=1 shaped={len(SHAPED_RECIPES)} shapeless={len(SHAPELESS_RECIPES)} "
        f"item_bindings={len(BLOCKS) + len(ITEMS) + 1} (zero upstream assets copied)"
    )


if __name__ == "__main__":
    main()
