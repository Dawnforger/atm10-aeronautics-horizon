#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data/ and asset overrides for Starbunclemania.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local jar via `[[jar]]` (`take = ["assets/starbunclemania"]`)
  so upstream bytes stay outside the repo and .hmod.
- Emits clean-room MC 26.4.1 `items/*.json`, blockstate overrides matching Horizon
  template properties, clean-room replacement models for foreign/custom-loader/
  builtin-entity entries, `assets/minecraft/atlases/blocks.json`, and a minimal
  2-key clean-room `lang/en_us.json` overlay for missing glyph item names.
- Emits clean-room MC 26.4.1 block/item declarations, loot tables, pickaxe tag,
  and fluid sourcelink / standalone crafting recipes.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/starbunclemania-1.21.1-1.5.9.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "starbunclemania"

# All 9 blocks with real vanilla block IDs for template & sounds.
# `smelting_wixie_cauldron` uses `minecraft:stone` (NOT `minecraft:furnace`) so it
# has no mismatched lit/facing properties and does not inherit vanilla furnace GUI.
BLOCKS = [
    ("fluid_jar", "minecraft:glass", 0.6, 1.0, "minecraft:glass", False, True),
    ("fluid_sourcelink", "minecraft:gold_block", 2.0, 6.0, "minecraft:gold_block", False, True),
    ("source_condenser", "minecraft:amethyst_block", 2.0, 6.0, "minecraft:amethyst_block", False, True),
    ("mixer_wixie_cauldron", "minecraft:cauldron", 2.0, 6.0, "minecraft:iron_block", False, True),
    ("smelting_wixie_cauldron", "minecraft:stone", 3.5, 3.5, "minecraft:stone", False, True),
    ("stonecutting_wixie_cauldron", "minecraft:stonecutter", 3.5, 3.5, "minecraft:stone", False, True),
    ("cooking_pot_wixie_cauldron", "minecraft:iron_block", 2.0, 6.0, "minecraft:iron_block", False, True),
    ("cutting_wixie_cauldron", "minecraft:oak_planks", 2.0, 2.0, "minecraft:oak_planks", False, True),
    ("crucible_wixie_cauldron", "minecraft:cauldron", 2.0, 6.0, "minecraft:iron_block", False, True),
]

# Blockstate overrides for blocks whose upstream blockstate uses NeoForge/Ars/FD
# properties absent from the declared Horizon block template (or foreign models).
# `stonecutting_wixie_cauldron` keeps the jar's `facing=north/south/east/west`
# blockstate because `minecraft:stonecutter` has `facing`.
# `fluid_jar` keeps the jar's `""` blockstate pointing to our clean-room model override.
BLOCKSTATE_OVERRIDES = {
    "fluid_jar": f"{NS}:block/fluid_jar",
    "fluid_sourcelink": f"{NS}:block/fluid_sourcelink",
    "source_condenser": f"{NS}:block/source_condenser",
    "mixer_wixie_cauldron": f"{NS}:block/wixie_mixer",
    "smelting_wixie_cauldron": f"{NS}:block/wixie_grill_full",
    "cooking_pot_wixie_cauldron": f"{NS}:block/wixie_cooking_pot",
    "cutting_wixie_cauldron": f"{NS}:block/wixie_cutting_board",
    "crucible_wixie_cauldron": f"{NS}:block/crucible_wixie_cauldron",
    # Also override unused/legacy jar blockstates so zero ars_nouveau refs remain reachable.
    "source_fluid_block": f"{NS}:block/source_fluid_block",
    "fluid_mix_wixie_cauldron": f"{NS}:block/fluid_jar",
}

# Standalone loot drop target (matching upstream where vanilla/self exists,
# avoiding dangling refs to absent optional mods like FD/Eidolon).
BLOCK_DROPS = {
    "fluid_jar": "starbunclemania:fluid_jar",
    "fluid_sourcelink": "starbunclemania:fluid_sourcelink",
    "source_condenser": "starbunclemania:source_condenser",
    "mixer_wixie_cauldron": "starbunclemania:fluid_jar",
    "smelting_wixie_cauldron": "minecraft:furnace",
    "stonecutting_wixie_cauldron": "minecraft:stonecutter",
    "cooking_pot_wixie_cauldron": "starbunclemania:cooking_pot_wixie_cauldron",
    "cutting_wixie_cauldron": "starbunclemania:cutting_wixie_cauldron",
    "crucible_wixie_cauldron": "starbunclemania:crucible_wixie_cauldron",
}

# All 23 standalone items (blocks already generate block items via "item": true)
ITEMS = [
    ("direction_scroll", "minecraft:paper", 1),
    ("fluid_scroll_allow", "minecraft:paper", 1),
    ("fluid_scroll_deny", "minecraft:paper", 1),
    ("star_bucket", "minecraft:bucket", 16),
    ("star_battery", "minecraft:copper_ingot", 16),
    ("star_balloon", "minecraft:white_wool", 16),
    ("star_bin", "minecraft:iron_ingot", 16),
    ("star_miner", "minecraft:iron_helmet", 16),
    ("star_build", "minecraft:dispenser", 16),
    ("robin_mask", "minecraft:green_wool", 16),
    ("wyrm_degree", "minecraft:black_wool", 16),
    ("star_saddle", "minecraft:saddle", 1),
    ("star_sword", "minecraft:iron_sword", 1),
    ("star_wand", "minecraft:stick", 1),
    ("glyph_pickup_fluid", "minecraft:paper", 64),
    ("glyph_place_fluid", "minecraft:paper", 64),
    ("star_hat", "minecraft:leather_helmet", 1),
    ("chef_hat", "minecraft:white_wool", 1),
    ("alak_hat", "minecraft:sandstone", 1),
    ("drygmy_horns", "minecraft:brown_wool", 1),
    ("sea_bunny", "minecraft:white_wool", 1),
    ("starby_ears", "minecraft:light_blue_wool", 1),
    ("whirli_prop", "minecraft:green_wool", 1),
]

# Standalone crafting recipes using vanilla + starbunclemania items (no dangling parent-mod refs)
CRAFTING_RECIPES = {
    "fluid_jar": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" I ", "GWG", "CCC"],
        "key": {
            "I": "minecraft:gold_ingot",
            "G": "minecraft:glass",
            "W": "minecraft:water_bucket",
            "C": "minecraft:oak_log",
        },
        "result": {"id": "starbunclemania:fluid_jar", "count": 1},
    },
    "fluid_sourcelink": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" S ", "GBG", " S "],
        "key": {
            "S": "minecraft:amethyst_shard",
            "G": "minecraft:gold_ingot",
            "B": "minecraft:bucket",
        },
        "result": {"id": "starbunclemania:fluid_sourcelink", "count": 1},
    },
    "source_condenser": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["starbunclemania:fluid_jar", "minecraft:amethyst_block"],
        "result": {"id": "starbunclemania:source_condenser", "count": 1},
    },
    "direction_scroll": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:compass"],
        "result": {"id": "starbunclemania:direction_scroll", "count": 1},
    },
    "fluid_scroll_allow": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:water_bucket"],
        "result": {"id": "starbunclemania:fluid_scroll_allow", "count": 1},
    },
    "fluid_scroll_deny": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:water_bucket", "minecraft:cobblestone"],
        "result": {"id": "starbunclemania:fluid_scroll_deny", "count": 1},
    },
    "clear_fluid_allow": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["starbunclemania:fluid_scroll_allow"],
        "result": {"id": "starbunclemania:fluid_scroll_allow", "count": 1},
    },
    "clear_fluid_deny": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["starbunclemania:fluid_scroll_deny"],
        "result": {"id": "starbunclemania:fluid_scroll_deny", "count": 1},
    },
    "star_battery": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" N ", "CRC", "CRC"],
        "key": {
            "N": "minecraft:gold_nugget",
            "C": "minecraft:copper_ingot",
            "R": "minecraft:redstone",
        },
        "result": {"id": "starbunclemania:star_battery", "count": 1},
    },
    "star_bin": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" N ", "I I", "NIN"],
        "key": {"I": "minecraft:iron_ingot", "N": "minecraft:iron_nugget"},
        "result": {"id": "starbunclemania:star_bin", "count": 1},
    },
    "star_build": {
        "type": "minecraft:crafting_shaped",
        "pattern": ["GGG", "GDG"],
        "key": {"G": "minecraft:gold_nugget", "D": "minecraft:dispenser"},
        "result": {"id": "starbunclemania:star_build", "count": 1},
    },
    "star_miner": {
        "type": "minecraft:crafting_shaped",
        "pattern": ["III", "ILI", "GGG"],
        "key": {
            "I": "minecraft:iron_ingot",
            "L": "minecraft:leather_helmet",
            "G": "minecraft:gold_nugget",
        },
        "result": {"id": "starbunclemania:star_miner", "count": 1},
    },
    "star_bucket": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" G ", "GJG", " G "],
        "key": {"G": "minecraft:gold_nugget", "J": "starbunclemania:fluid_jar"},
        "result": {"id": "starbunclemania:star_bucket", "count": 1},
    },
    "wyrm_degree": {
        "type": "minecraft:crafting_shaped",
        "pattern": ["CCC", " W "],
        "key": {"C": "minecraft:black_carpet", "W": "minecraft:black_wool"},
        "result": {"id": "starbunclemania:wyrm_degree", "count": 1},
    },
    "chef_hat": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" W ", "WHW", " W "],
        "key": {"W": "minecraft:white_wool", "H": "starbunclemania:star_hat"},
        "result": {"id": "starbunclemania:chef_hat", "count": 1},
    },
    "star_hat": {
        "type": "minecraft:crafting_shaped",
        "pattern": [" S ", "SWS", " S "],
        "key": {"S": "minecraft:string", "W": "minecraft:black_wool"},
        "result": {"id": "starbunclemania:star_hat", "count": 1},
    },
}

# Fluid sourcelink recipes matching upstream data/starbunclemania/recipe/fluid/*.json
FLUID_RECIPES = {
    "lava_to_source": ("minecraft:lava", 1.6),
    "milk_to_source": ("minecraft:milk", 0.05),
    "source_reverse": ("starbunclemania:source_fluid", 0.9),
}

# Textures from the [[jar]] layer (and clean-room block/item models) that must
# be stitched into `assets/minecraft/atlases/blocks.json` for Horizon 0342a42.
ATLAS_TEXTURES = [
    f"{NS}:block/stonecutter_saw",
    f"{NS}:block/stonecutter_side",
    f"{NS}:block/stonecutter_top",
    f"{NS}:block/wixie_cooking_pot_gold",
    f"{NS}:block/wixie_cooking_pot_grate",
    f"{NS}:block/wixie_cooking_pot_side",
    f"{NS}:block/wixie_cooking_pot_spoon",
    f"{NS}:block/wixie_cooking_pot_top",
    f"{NS}:block/wixie_cooking_pot_tray_side",
    f"{NS}:block/wixie_grill",
    f"{NS}:block/wixie_mixer",
    f"{NS}:item/_glyph_template_augment",
    f"{NS}:item/_glyph_template_component",
    f"{NS}:item/_glyph_template_form",
    f"{NS}:item/alakarkinos",
    f"{NS}:item/balloon_string",
    f"{NS}:item/blank_parchment",
    f"{NS}:item/builder_hat",
    f"{NS}:item/chef_hat",
    f"{NS}:item/drygmy",
    f"{NS}:item/ds/direction_scroll_down",
    f"{NS}:item/ds/direction_scroll_east",
    f"{NS}:item/ds/direction_scroll_north",
    f"{NS}:item/ds/direction_scroll_south",
    f"{NS}:item/ds/direction_scroll_up",
    f"{NS}:item/ds/direction_scroll_west",
    f"{NS}:item/fluid_scroll",
    f"{NS}:item/fluid_scroll_allow",
    f"{NS}:item/fluid_scroll_deny",
    f"{NS}:item/glass_shades",
    f"{NS}:item/miner_hat",
    f"{NS}:item/prof_hat",
    f"{NS}:item/robin_mask",
    f"{NS}:item/star_battery",
    f"{NS}:item/star_bin",
    f"{NS}:item/star_hat",
    f"{NS}:item/starbuncle",
    f"{NS}:item/whirlisprig",
    f"{NS}:item/whirlisprig_fall",
    f"{NS}:item/wyrm_degree",
]

# Clean-room lang map covering all 9 blocks + 23 standalone items + block-item override.
# Horizon overlays/replaces `assets/<ns>/lang/en_us.json`, so listing all declared
# blocks and items prevents missing translation keys without copying upstream's 150-key file.
CLEAN_ROOM_LANG_OVERLAY = {
    "itemGroup.starbunclemania": "Starbunclemania",
    "block.starbunclemania.fluid_jar": "Fluid Containment Jar",
    "block.starbunclemania.fluid_sourcelink": "Fluid Sourcelink",
    "block.starbunclemania.source_condenser": "Source Condenser",
    "block.starbunclemania.mixer_wixie_cauldron": "Wixie's Mixer",
    "block.starbunclemania.smelting_wixie_cauldron": "Wixie's Furnace",
    "block.starbunclemania.stonecutting_wixie_cauldron": "Wixie's Stonecutter",
    "block.starbunclemania.cooking_pot_wixie_cauldron": "Wixie's Cooking Pot",
    "block.starbunclemania.cutting_wixie_cauldron": "Wixie's Cutting Board",
    "block.starbunclemania.crucible_wixie_cauldron": "Wixie's Crucible",
    "item.starbunclemania.fluid_jar": "Fluid Jar",
    "item.starbunclemania.direction_scroll": "Direction Scroll",
    "item.starbunclemania.fluid_scroll_allow": "Fluid Scroll: Allow",
    "item.starbunclemania.fluid_scroll_deny": "Fluid Scroll: Deny",
    "item.starbunclemania.star_bucket": "Starbucket",
    "item.starbunclemania.star_battery": "StarbAttery",
    "item.starbunclemania.star_balloon": "Starballoon",
    "item.starbunclemania.star_bin": "StarBin",
    "item.starbunclemania.star_miner": "Starminer",
    "item.starbunclemania.star_build": "Starbuilder",
    "item.starbunclemania.robin_mask": "Square Robin Mask",
    "item.starbunclemania.wyrm_degree": "Wyrm Degree",
    "item.starbunclemania.star_saddle": "Starddle",
    "item.starbunclemania.star_sword": "Sword of the Starb",
    "item.starbunclemania.star_wand": "Wand of Sacred Nug",
    "item.starbunclemania.glyph_pickup_fluid": "Glyph: Pickup Fluid",
    "item.starbunclemania.glyph_place_fluid": "Glyph: Place Fluid",
    "item.starbunclemania.star_hat": "Blues Hat",
    "item.starbunclemania.chef_hat": "Chef Hat",
    "item.starbunclemania.alak_hat": "Alakakrinos Hat",
    "item.starbunclemania.drygmy_horns": "Drygmy Horns",
    "item.starbunclemania.sea_bunny": "Sea Bunny",
    "item.starbunclemania.starby_ears": "Starby Ears",
    "item.starbunclemania.whirli_prop": "Whirli Propeller",
}


def box_all(frm: list[float], to: list[float], tex: str) -> dict:
    face = {"texture": tex}
    return {
        "from": frm,
        "to": to,
        "faces": {
            "north": face,
            "east": face,
            "south": face,
            "west": face,
            "up": face,
            "down": face,
        },
    }


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" in manifest:
        print("[ARR] [[jar]] already declared in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR] WARN: source jar missing at {JAR_PATH}; skipping use-jar")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])
    print(f"[ARR] Wired [[jar]] via use-jar --take assets/{NS}")


def build_data() -> None:
    data_root = MOD_DIR / "data"
    if data_root.exists():
        shutil.rmtree(data_root)

    # Blocks + MC 26.4.1 loot tables
    for bid, template, hardness, resistance, sounds, occludes, item in BLOCKS:
        cc.write_json(
            data_root / NS / "horizon" / "block" / f"{bid}.json",
            {
                "template": template,
                "item": item,
                "properties": {
                    "hardness": hardness,
                    "explosion_resistance": resistance,
                    "sounds": sounds,
                    "requires_tool": False,
                    "occludes": occludes,
                },
            },
        )
        drop_id = BLOCK_DROPS[bid]
        cc.write_json(
            data_root / NS / "loot_table" / "blocks" / f"{bid}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": drop_id}],
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            },
        )

    # Standalone items
    for iid, template, max_stack in ITEMS:
        cc.write_json(
            data_root / NS / "horizon" / "item" / f"{iid}.json",
            {
                "template": template,
                "max_stack_size": max_stack,
            },
        )

    # Recipes (vanilla crafting + fluid_sourcelink)
    for rname, recipe in CRAFTING_RECIPES.items():
        cc.write_json(data_root / NS / "recipe" / f"{rname}.json", recipe)
    for rname, (fluid, ratio) in FLUID_RECIPES.items():
        cc.write_json(
            data_root / NS / "recipe" / "fluid" / f"{rname}.json",
            {
                "type": "starbunclemania:fluid_sourcelink",
                "fluid": fluid,
                "mb_to_source_ratio": ratio,
            },
        )

    # Pickaxe mineable tag (matching upstream data/minecraft/tags/block/mineable/pickaxe.json)
    cc.write_json(
        data_root / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {
            "replace": False,
            "values": [
                "starbunclemania:source_condenser",
                "starbunclemania:fluid_sourcelink",
                "starbunclemania:fluid_jar",
            ],
        },
    )

    print(
        f"[ARR] Built clean-room data: {len(BLOCKS)} blocks, {len(ITEMS)} items, "
        f"{len(CRAFTING_RECIPES)} crafting + {len(FLUID_RECIPES)} fluid_sourcelink recipes"
    )


def build_clean_room_assets() -> None:
    """Emit clean-room MC 26.4.1 asset overrides without copying any upstream bytes."""
    assets_root = MOD_DIR / "assets"
    if assets_root.exists():
        shutil.rmtree(assets_root)

    ns_assets = assets_root / NS

    # 1. MC 26.4.1 item definitions (`items/*.json`) for all 32 expected items only.
    expected_items = [b[0] for b in BLOCKS if b[6]] + [i[0] for i in ITEMS]
    for iid in expected_items:
        cc.write_json(
            ns_assets / "items" / f"{iid}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"{NS}:item/{iid}",
                }
            },
        )

    # 2. Blockstate overrides matching Horizon template properties.
    for bid, model_ref in BLOCKSTATE_OVERRIDES.items():
        cc.write_json(
            ns_assets / "blockstates" / f"{bid}.json",
            {
                "variants": {
                    "": {"model": model_ref},
                }
            },
        )

    # 3. Clean-room block model overrides (zero foreign refs and zero jar-only texture
    # refs inside .hmod block models so Horizon's pre-pack sprite pass emits 0 warnings).
    block_models = {
        "fluid_jar": {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "minecraft:block/glass",
                "glass": "minecraft:block/glass",
                "gold": "minecraft:block/gold_block",
                "base": "minecraft:block/dark_oak_planks",
                "source": "minecraft:block/magenta_stained_glass",
            },
            "elements": [
                box_all([3, 0, 3], [13, 1, 13], "#base"),
                box_all([3, 1, 3], [13, 12, 13], "#glass"),
                box_all([4, 2, 4], [12, 9, 12], "#source"),
                box_all([4, 12, 4], [12, 14, 12], "#gold"),
                box_all([5, 14, 5], [11, 16, 11], "#base"),
            ],
        },
        "fluid_sourcelink": {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "minecraft:block/gold_block",
                "gold": "minecraft:block/gold_block",
                "amethyst": "minecraft:block/amethyst_block",
                "source": "minecraft:block/purple_stained_glass",
            },
            "elements": [
                box_all([2, 0, 2], [14, 2, 14], "#gold"),
                box_all([4, 2, 4], [12, 6, 12], "#amethyst"),
                box_all([5, 6, 5], [11, 12, 11], "#source"),
                box_all([3, 12, 3], [13, 14, 13], "#gold"),
                box_all([6, 14, 6], [10, 16, 10], "#amethyst"),
            ],
        },
        "source_condenser": {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "minecraft:block/amethyst_block",
                "amethyst": "minecraft:block/amethyst_block",
                "gold": "minecraft:block/gold_block",
                "glass": "minecraft:block/glass",
                "source": "minecraft:block/magenta_stained_glass",
            },
            "elements": [
                box_all([2, 0, 2], [14, 3, 14], "#amethyst"),
                box_all([3, 3, 3], [13, 12, 13], "#glass"),
                box_all([5, 4, 5], [11, 10, 11], "#source"),
                box_all([2, 12, 2], [14, 14, 14], "#gold"),
                box_all([5, 14, 5], [11, 16, 11], "#amethyst"),
            ],
        },
        "crucible_wixie_cauldron": {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "minecraft:block/cauldron_side",
                "side": "minecraft:block/cauldron_side",
                "bottom": "minecraft:block/cauldron_bottom",
                "source": "minecraft:block/purple_stained_glass",
            },
            "elements": [
                box_all([2, 0, 2], [14, 3, 14], "#bottom"),
                box_all([2, 3, 2], [14, 13, 4], "#side"),
                box_all([2, 3, 12], [14, 13, 14], "#side"),
                box_all([2, 3, 4], [4, 13, 12], "#side"),
                box_all([12, 3, 4], [14, 13, 12], "#side"),
                box_all([4, 9, 4], [12, 11, 12], "#source"),
            ],
        },
        "wixie_cutting_board": {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "minecraft:block/oak_planks",
                "top": "minecraft:block/oak_planks",
                "edge": "minecraft:block/dark_oak_planks",
            },
            "elements": [
                box_all([1, 0, 2], [15, 1, 14], "#top"),
                box_all([1, 0, 13], [15, 1.2, 14], "#edge"),
            ],
        },
        "source_fluid_block": {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "minecraft:block/magenta_stained_glass",
                "all": "minecraft:block/magenta_stained_glass",
            },
            "elements": [
                box_all([0, 0, 0], [16, 14, 16], "#all"),
            ],
        },
    }
    for name, model in block_models.items():
        cc.write_json(ns_assets / "models" / "block" / f"{name}.json", model)

    # 4. Clean-room item model overrides (zero custom loaders, zero foreign refs, zero builtin/entity).
    item_models = {
        "wyrm_degree": {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": f"{NS}:item/wyrm_degree"},
        },
        "alak_hat": {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": f"{NS}:item/alakarkinos",
                "hat": f"{NS}:item/alakarkinos",
            },
            "elements": [
                box_all([2, 6, 2], [14, 9, 14], "#hat"),
                box_all([4, 9, 4], [12, 14, 12], "#hat"),
            ],
        },
        "glyph_pickup_fluid": {
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": f"{NS}:item/_glyph_template_component",
                "layer1": "minecraft:item/bucket",
            },
        },
        "glyph_place_fluid": {
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": f"{NS}:item/_glyph_template_component",
                "layer1": "minecraft:item/water_bucket",
            },
        },
        "star_wand": {
            "parent": "minecraft:item/handheld",
            "textures": {"layer0": "minecraft:item/blaze_rod"},
        },
        "star_sword": {
            "parent": "minecraft:item/handheld",
            "textures": {"layer0": "minecraft:item/golden_sword"},
        },
        "star_balloon": {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": "minecraft:block/magenta_wool",
                "wool": "minecraft:block/magenta_wool",
                "string": f"{NS}:item/balloon_string",
            },
            "elements": [
                box_all([7.5, 0, 7.5], [8.5, 6, 8.5], "#string"),
                box_all([4, 6, 4], [12, 15, 12], "#wool"),
            ],
        },
        "fluid_jar": {"parent": f"{NS}:block/fluid_jar"},
        "fluid_sourcelink": {"parent": f"{NS}:block/fluid_sourcelink"},
        "source_condenser": {"parent": f"{NS}:block/source_condenser"},
        "crucible_wixie_cauldron": {"parent": f"{NS}:block/crucible_wixie_cauldron"},
        # Override legacy/unused jar item models so zero foreign/missing refs remain reachable.
        "fluid_jar_old": {"parent": f"{NS}:block/fluid_jar"},
        "star_balloon_old": {"parent": f"{NS}:item/star_balloon"},
        "source_fluid_bucket": {
            "parent": "minecraft:item/generated",
            "textures": {"layer0": "minecraft:item/water_bucket"},
        },
    }
    for name, model in item_models.items():
        cc.write_json(ns_assets / "models" / "item" / f"{name}.json", model)

    # 5. Texture atlas definition so Horizon stitches all referenced textures.
    cc.write_json(
        assets_root / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": res}
                for res in ATLAS_TEXTURES
            ]
        },
    )

    # 6. Minimal clean-room lang overlay for the 2 missing glyph item keys.
    cc.write_json(ns_assets / "lang" / "en_us.json", CLEAN_ROOM_LANG_OVERLAY)

    print(
        f"[ARR] Built clean-room assets: {len(expected_items)} item defs, "
        f"{len(BLOCKSTATE_OVERRIDES)} blockstate overrides, "
        f"{len(block_models)} block + {len(item_models)} item models, "
        f"{len(ATLAS_TEXTURES)} atlas entries, {len(CLEAN_ROOM_LANG_OVERLAY)} lang overlay keys"
    )


def main() -> None:
    ensure_use_jar()
    build_data()
    build_clean_room_assets()


if __name__ == "__main__":
    main()
