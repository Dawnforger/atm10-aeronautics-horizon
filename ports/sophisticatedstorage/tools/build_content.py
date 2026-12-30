#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data and model shims for Sophisticated Storage.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, PNGs, sounds, or byte-identical jar files into mod/assets/ or .hmod.
- Emits 100% clean-room data/<ns>/horizon/{block,item,creative_tab}/, loot_table/, recipe/, tags/.
- Emits clean-room vanilla-parent blockstates, block/item models, MC 26.4.1 items/*.json,
  blocks.json atlas entries, and missing/placeholder-free lang keys referencing real [[jar]] textures.
- Layers upstream textures/standalone item models through `[[jar]]` (`assets/sophisticatedstorage`,
  `assets/minecraft/atlases`) pinned to the exact ATM10A jar SHA-512.
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/sophisticatedstorage-1.21.1-1.6.10.2206.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "sophisticatedstorage"
ASSET_POLICY = "ARR_USE_JAR"

TIERS = ["wood", "copper", "iron", "gold", "diamond", "netherite"]

TIER_PROPS = {
    "wood": {
        "prefix": "",
        "display": "",
        "template": "minecraft:oak_planks",
        "hardness": 2.5,
        "blast": 3.0,
        "sound": "minecraft:oak_planks",
        "tool": False,
        "fireproof": False,
    },
    "copper": {
        "prefix": "copper_",
        "display": "Copper ",
        "template": "minecraft:copper_block",
        "hardness": 3.0,
        "blast": 6.0,
        "sound": "minecraft:copper_block",
        "tool": False,
        "fireproof": False,
    },
    "iron": {
        "prefix": "iron_",
        "display": "Iron ",
        "template": "minecraft:iron_block",
        "hardness": 4.0,
        "blast": 6.0,
        "sound": "minecraft:iron_block",
        "tool": False,
        "fireproof": False,
    },
    "gold": {
        "prefix": "gold_",
        "display": "Gold ",
        "template": "minecraft:gold_block",
        "hardness": 4.0,
        "blast": 6.0,
        "sound": "minecraft:gold_block",
        "tool": False,
        "fireproof": False,
    },
    "diamond": {
        "prefix": "diamond_",
        "display": "Diamond ",
        "template": "minecraft:diamond_block",
        "hardness": 5.0,
        "blast": 6.0,
        "sound": "minecraft:diamond_block",
        "tool": False,
        "fireproof": False,
    },
    "netherite": {
        "prefix": "netherite_",
        "display": "Netherite ",
        "template": "minecraft:netherite_block",
        "hardness": 50.0,
        "blast": 1200.0,
        "sound": "minecraft:netherite_block",
        "tool": False,
        "fireproof": True,
    },
}

WOOD_VARIANTS = [
    "acacia", "bamboo", "birch", "cherry", "crimson", "dark_oak",
    "jungle", "mangrove", "oak", "spruce", "warped",
]

WOOD_DISPLAY = {
    "acacia": "Acacia",
    "bamboo": "Bamboo",
    "birch": "Birch",
    "cherry": "Cherry",
    "crimson": "Crimson",
    "dark_oak": "Dark Oak",
    "jungle": "Jungle",
    "mangrove": "Mangrove",
    "oak": "Oak",
    "spruce": "Spruce",
    "warped": "Warped",
}

FACING_6 = {
    "facing": {
        "type": "enum",
        "values": ["north", "south", "east", "west", "up", "down"],
    }
}

FACING_4 = {
    "facing": {
        "type": "enum",
        "values": ["north", "south", "east", "west"],
    }
}

ROMAN = {1: "I", 2: "II", 3: "III", 4: "IV"}

# All 79 standalone non-block items matching Sophisticated Storage 1.6.10.
STANDALONE_ITEMS: list[tuple[str, str, int]] = [
    # Tool & utility items (template, stack_size)
    ("storage_tool", "minecraft:stick", 1),
    ("debug_tool", "minecraft:stick", 1),
    ("paintbrush", "minecraft:brush", 1),
    ("packing_tape", "minecraft:paper", 1),
    ("super_packing_tape", "minecraft:paper", 1),
    ("upgrade_base", "minecraft:paper", 64),
    # 16 tier upgrades
    ("basic_tier_upgrade", "minecraft:paper", 64),
    ("basic_to_copper_tier_upgrade", "minecraft:paper", 64),
    ("basic_to_iron_tier_upgrade", "minecraft:paper", 64),
    ("basic_to_gold_tier_upgrade", "minecraft:paper", 64),
    ("basic_to_diamond_tier_upgrade", "minecraft:paper", 64),
    ("basic_to_netherite_tier_upgrade", "minecraft:paper", 64),
    ("copper_to_iron_tier_upgrade", "minecraft:paper", 64),
    ("copper_to_gold_tier_upgrade", "minecraft:paper", 64),
    ("copper_to_diamond_tier_upgrade", "minecraft:paper", 64),
    ("copper_to_netherite_tier_upgrade", "minecraft:paper", 64),
    ("iron_to_gold_tier_upgrade", "minecraft:paper", 64),
    ("iron_to_diamond_tier_upgrade", "minecraft:paper", 64),
    ("iron_to_netherite_tier_upgrade", "minecraft:paper", 64),
    ("gold_to_diamond_tier_upgrade", "minecraft:paper", 64),
    ("gold_to_netherite_tier_upgrade", "minecraft:paper", 64),
    ("diamond_to_netherite_tier_upgrade", "minecraft:paper", 64),
    # Stack upgrades & downgrades (10)
    ("stack_downgrade_tier_1", "minecraft:paper", 64),
    ("stack_downgrade_tier_2", "minecraft:paper", 64),
    ("stack_downgrade_tier_3", "minecraft:paper", 64),
    ("stack_upgrade_tier_1", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_plus", "minecraft:paper", 64),
    ("stack_upgrade_tier_2", "minecraft:paper", 64),
    ("stack_upgrade_tier_3", "minecraft:paper", 64),
    ("stack_upgrade_tier_4", "minecraft:paper", 64),
    ("stack_upgrade_tier_5", "minecraft:paper", 64),
    ("stack_upgrade_omega_tier", "minecraft:nether_star", 64),
    # Stack upgrade conversion items (15)
    ("stack_upgrade_tier_1_to_tier_1_plus_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_to_tier_2_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_to_tier_3_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_to_tier_4_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_to_tier_5_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_plus_to_tier_2_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_plus_to_tier_3_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_plus_to_tier_4_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_1_plus_to_tier_5_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_2_to_tier_3_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_2_to_tier_4_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_2_to_tier_5_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_3_to_tier_4_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_3_to_tier_5_conversion", "minecraft:paper", 64),
    ("stack_upgrade_tier_4_to_tier_5_conversion", "minecraft:paper", 64),
    # Functional upgrades (32)
    ("pickup_upgrade", "minecraft:paper", 64),
    ("advanced_pickup_upgrade", "minecraft:paper", 64),
    ("filter_upgrade", "minecraft:paper", 64),
    ("advanced_filter_upgrade", "minecraft:paper", 64),
    ("magnet_upgrade", "minecraft:paper", 64),
    ("advanced_magnet_upgrade", "minecraft:paper", 64),
    ("feeding_upgrade", "minecraft:paper", 64),
    ("advanced_feeding_upgrade", "minecraft:paper", 64),
    ("compacting_upgrade", "minecraft:paper", 64),
    ("advanced_compacting_upgrade", "minecraft:paper", 64),
    ("compression_upgrade", "minecraft:paper", 64),
    ("void_upgrade", "minecraft:paper", 64),
    ("advanced_void_upgrade", "minecraft:paper", 64),
    ("hopper_upgrade", "minecraft:paper", 64),
    ("advanced_hopper_upgrade", "minecraft:paper", 64),
    ("smelting_upgrade", "minecraft:paper", 64),
    ("auto_smelting_upgrade", "minecraft:paper", 64),
    ("smoking_upgrade", "minecraft:paper", 64),
    ("auto_smoking_upgrade", "minecraft:paper", 64),
    ("blasting_upgrade", "minecraft:paper", 64),
    ("auto_blasting_upgrade", "minecraft:paper", 64),
    ("crafting_upgrade", "minecraft:paper", 64),
    ("stonecutter_upgrade", "minecraft:paper", 64),
    ("pump_upgrade", "minecraft:paper", 64),
    ("advanced_pump_upgrade", "minecraft:paper", 64),
    ("xp_pump_upgrade", "minecraft:paper", 64),
    ("jukebox_upgrade", "minecraft:paper", 64),
    ("advanced_jukebox_upgrade", "minecraft:paper", 64),
    ("alchemy_upgrade", "minecraft:paper", 64),
    ("advanced_alchemy_upgrade", "minecraft:paper", 64),
    ("infinity_upgrade", "minecraft:nether_star", 64),
    ("survival_infinity_upgrade", "minecraft:nether_star", 64),
]

UPGRADE_TAG_ITEMS = [
    f"{NS}:{item}"
    for item, _, _ in STANDALONE_ITEMS
    if item.endswith("_upgrade") and not item.endswith("_tier_upgrade")
]

CHEST_DISPLAY = {
    "gui": {"rotation": [30, 45, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
    "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
    "head": {"rotation": [0, 180, 0], "translation": [0, 0, 0], "scale": [1, 1, 1]},
    "fixed": {"rotation": [0, 180, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
    "thirdperson_righthand": {"rotation": [75, 315, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
    "firstperson_righthand": {"rotation": [0, 315, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
}

LINK_DISPLAY = {
    "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 1.5], "scale": [0.375, 0.375, 0.375]},
    "thirdperson_lefthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 1.5], "scale": [0.375, 0.375, 0.375]},
    "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [2.75, 1.25, 0], "scale": [0.4, 0.4, 0.4]},
    "firstperson_lefthand": {"rotation": [0, 45, 0], "translation": [2.75, 1.25, 0], "scale": [0.4, 0.4, 0.4]},
    "ground": {"translation": [0, -1, 0], "scale": [0.25, 0.25, 0.25]},
    "gui": {"rotation": [30, 225, 0], "scale": [0.625, 0.625, 0.625]},
    "fixed": {"rotation": [-90, 0, 0], "translation": [0, 0.25, -3.75], "scale": [0.5, 0.5, 0.5]},
}


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_block(
    bid: str,
    template: str,
    hardness: float,
    blast: float,
    sound: str,
    *,
    requires_tool: bool = False,
    fireproof: bool = False,
    stack_size: int | None = None,
    occludes: bool = True,
    state_properties: dict | None = None,
    default_state: dict | None = None,
) -> None:
    obj: dict = {
        "template": template,
        "item": True,
        "properties": {
            "hardness": hardness,
            "explosion_resistance": blast,
            "sounds": sound,
            "requires_tool": requires_tool,
            "occludes": occludes,
        },
    }
    if state_properties:
        obj["state_properties"] = state_properties
    if default_state:
        obj["default_state"] = default_state
    comps: dict = {}
    if fireproof:
        comps["minecraft:damage_resistant"] = {"types": "#minecraft:is_fire"}
    if stack_size is not None:
        comps["minecraft:max_stack_size"] = stack_size
    if comps:
        obj["components"] = comps
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", obj)


def write_self_loot(bid: str) -> None:
    """Emit MC 26.4.1 / Horizon block loot table (singular condition, int rolls, no bonus_rolls)."""
    cc.write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                }
            ],
            "random_sequence": f"{NS}:blocks/{bid}",
        },
    )


def write_blockstate_static(bid: str) -> None:
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json",
        {"variants": {"": {"model": f"{NS}:block/{bid}"}}},
    )


def write_blockstate_facing_4(bid: str) -> None:
    model = f"{NS}:block/{bid}"
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json",
        {
            "variants": {
                "facing=north": {"model": model},
                "facing=south": {"model": model, "y": 180},
                "facing=east": {"model": model, "y": 90},
                "facing=west": {"model": model, "y": 270},
            }
        },
    )


def write_blockstate_facing_6(bid: str) -> None:
    model = f"{NS}:block/{bid}"
    cc.write_json(
        MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json",
        {
            "variants": {
                "facing=up": {"model": model},
                "facing=down": {"model": model, "x": 180},
                "facing=north": {"model": model, "x": 90},
                "facing=south": {"model": model, "x": 90, "y": 180},
                "facing=east": {"model": model, "x": 90, "y": 90},
                "facing=west": {"model": model, "x": 90, "y": 270},
            }
        },
    )


def full_box_faces(top_key: str, bottom_key: str, side_key: str, *, cull: bool = False) -> dict:
    def face(key: str, direction: str) -> dict:
        f: dict = {"uv": [0, 0, 16, 16], "texture": key}
        if cull:
            f["cullface"] = direction
        return f

    return {
        "up": face(top_key, "up"),
        "down": face(bottom_key, "down"),
        "north": face(side_key, "north"),
        "south": face(side_key, "south"),
        "east": face(side_key, "east"),
        "west": face(side_key, "west"),
    }


def write_barrel_model(
    bid: str,
    tier: str,
    top_tex: str,
    atlas_sprites: set[str],
) -> None:
    """Clean-room vanilla-parent barrel model with optional metal tier trim overlay."""
    textures = {
        "particle": top_tex,
        "top": top_tex,
        "bottom": f"{NS}:block/oak_barrel_bottom",
        "side": f"{NS}:block/oak_barrel_side",
    }
    atlas_sprites.update(textures.values())
    elements: list[dict] = [
        {
            "from": [0, 0, 0],
            "to": [16, 16, 16],
            "faces": full_box_faces("#top", "#bottom", "#side", cull=True),
        }
    ]
    if tier != "wood":
        tt = f"{NS}:block/{tier}_barrel_top"
        tb = f"{NS}:block/{tier}_barrel_bottom"
        ts = f"{NS}:block/{tier}_barrel_side"
        textures["trim_top"] = tt
        textures["trim_bottom"] = tb
        textures["trim_side"] = ts
        atlas_sprites.update((tt, tb, ts))
        elements.append(
            {
                "from": [-0.02, -0.02, -0.02],
                "to": [16.02, 16.02, 16.02],
                "faces": full_box_faces("#trim_top", "#trim_bottom", "#trim_side", cull=False),
            }
        )
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / f"{bid}.json",
        {
            "parent": "minecraft:block/block",
            "textures": textures,
            "elements": elements,
        },
    )


def chest_base_faces(tex_ref: str) -> dict:
    # Vanilla 64x64 chest bottom UV scaled by 1/4 into 0..16 model UV space.
    return {
        "up": {"uv": [3.5, 4.75, 7.0, 8.25], "texture": tex_ref},
        "down": {"uv": [7.0, 4.75, 10.5, 8.25], "texture": tex_ref},
        "north": {"uv": [3.5, 8.25, 7.0, 10.75], "texture": tex_ref},
        "south": {"uv": [10.5, 8.25, 14.0, 10.75], "texture": tex_ref},
        "west": {"uv": [0.0, 8.25, 3.5, 10.75], "texture": tex_ref},
        "east": {"uv": [7.0, 8.25, 10.5, 10.75], "texture": tex_ref},
    }


def chest_lid_faces(tex_ref: str) -> dict:
    # Vanilla 64x64 chest lid UV scaled by 1/4 into 0..16 model UV space.
    return {
        "up": {"uv": [3.5, 0.0, 7.0, 3.5], "texture": tex_ref},
        "down": {"uv": [7.0, 0.0, 10.5, 3.5], "texture": tex_ref},
        "north": {"uv": [3.5, 3.5, 7.0, 4.75], "texture": tex_ref},
        "south": {"uv": [10.5, 3.5, 14.0, 4.75], "texture": tex_ref},
        "west": {"uv": [0.0, 3.5, 3.5, 4.75], "texture": tex_ref},
        "east": {"uv": [7.0, 3.5, 10.5, 4.75], "texture": tex_ref},
    }


def chest_latch_faces(tex_ref: str) -> dict:
    # Vanilla 64x64 chest latch (2x4x1) UV scaled by 1/4 into 0..16 model UV space.
    return {
        "up": {"uv": [0.25, 0.0, 0.75, 0.25], "texture": tex_ref},
        "down": {"uv": [0.75, 0.0, 1.25, 0.25], "texture": tex_ref},
        "north": {"uv": [0.25, 0.25, 0.75, 1.25], "texture": tex_ref},
        "south": {"uv": [1.0, 0.25, 1.5, 1.25], "texture": tex_ref},
        "west": {"uv": [0.0, 0.25, 0.25, 1.25], "texture": tex_ref},
        "east": {"uv": [0.75, 0.25, 1.0, 1.25], "texture": tex_ref},
    }


def write_chest_model(bid: str, tier: str, atlas_sprites: set[str]) -> None:
    """Clean-room 3D chest model using real [[jar]] 64x64 entity/chest textures."""
    base_tex = f"{NS}:entity/chest/oak"
    trim_tex = f"{NS}:entity/chest/{tier}_tier"
    particle_tex = f"{NS}:block/oak_barrel_side"
    atlas_sprites.update((base_tex, trim_tex, particle_tex))

    elements: list[dict] = [
        {"from": [1, 0, 1], "to": [15, 10, 15], "faces": chest_base_faces("#base")},
        {"from": [1, 9, 1], "to": [15, 14, 15], "faces": chest_lid_faces("#base")},
        {"from": [7, 7, 0], "to": [9, 11, 1], "faces": chest_latch_faces("#trim")},
    ]
    if tier != "wood":
        elements.extend([
            {"from": [0.97, -0.03, 0.97], "to": [15.03, 10.03, 15.03], "faces": chest_base_faces("#trim")},
            {"from": [0.97, 8.97, 0.97], "to": [15.03, 14.03, 15.03], "faces": chest_lid_faces("#trim")},
        ])

    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / f"{bid}.json",
        {
            "parent": "minecraft:block/block",
            "texture_size": [64, 64],
            "textures": {
                "particle": particle_tex,
                "base": base_tex,
                "trim": trim_tex,
            },
            "display": CHEST_DISPLAY,
            "elements": elements,
        },
    )


def shulker_base_faces(tex_ref: str) -> dict:
    # Bottom visible band y=0..4 of a closed shulker box (maps to texture y=48..52 -> 12..13).
    return {
        "down": {"uv": [8.0, 7.0, 12.0, 11.0], "texture": tex_ref},
        "north": {"uv": [4.0, 12.0, 8.0, 13.0], "texture": tex_ref},
        "east": {"uv": [8.0, 12.0, 12.0, 13.0], "texture": tex_ref},
        "south": {"uv": [12.0, 12.0, 16.0, 13.0], "texture": tex_ref},
        "west": {"uv": [0.0, 12.0, 4.0, 13.0], "texture": tex_ref},
    }


def shulker_lid_faces(tex_ref: str) -> dict:
    # Lid y=4..16 of a closed shulker box (maps to texture y=16..28 -> 4..7).
    return {
        "up": {"uv": [4.0, 0.0, 8.0, 4.0], "texture": tex_ref},
        "down": {"uv": [8.0, 0.0, 12.0, 4.0], "texture": tex_ref},
        "north": {"uv": [4.0, 4.0, 8.0, 7.0], "texture": tex_ref},
        "east": {"uv": [8.0, 4.0, 12.0, 7.0], "texture": tex_ref},
        "south": {"uv": [12.0, 4.0, 16.0, 7.0], "texture": tex_ref},
        "west": {"uv": [0.0, 4.0, 4.0, 7.0], "texture": tex_ref},
    }


def write_shulker_model(bid: str, tier: str, atlas_sprites: set[str]) -> None:
    """Clean-room closed shulker box model using real [[jar]] 64x64 entity/shulker_box textures."""
    base_tex = f"{NS}:entity/shulker_box/no_tint"
    textures = {"particle": base_tex, "base": base_tex}
    atlas_sprites.add(base_tex)
    elements: list[dict] = [
        {"from": [0, 0, 0], "to": [16, 4, 16], "faces": shulker_base_faces("#base")},
        {"from": [0, 4, 0], "to": [16, 16, 16], "faces": shulker_lid_faces("#base")},
    ]
    if tier != "wood":
        trim_tex = f"{NS}:entity/shulker_box/{tier}_tier"
        textures["trim"] = trim_tex
        atlas_sprites.add(trim_tex)
        elements.extend([
            {"from": [-0.02, -0.02, -0.02], "to": [16.02, 4.0, 16.02], "faces": shulker_base_faces("#trim")},
            {"from": [-0.02, 3.98, -0.02], "to": [16.02, 16.02, 16.02], "faces": shulker_lid_faces("#trim")},
        ])

    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / f"{bid}.json",
        {
            "parent": "minecraft:block/block",
            "texture_size": [64, 64],
            "textures": textures,
            "display": CHEST_DISPLAY,
            "elements": elements,
        },
    )


def write_cube_bottom_top_model(bid: str, top: str, side: str, atlas_sprites: set[str]) -> None:
    atlas_sprites.update((top, side))
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / f"{bid}.json",
        {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "top": top,
                "bottom": top,
                "side": side,
            },
        },
    )


def write_cube_all_model(bid: str, tex: str, atlas_sprites: set[str]) -> None:
    atlas_sprites.add(tex)
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / f"{bid}.json",
        {
            "parent": "minecraft:block/cube_all",
            "textures": {"all": tex},
        },
    )


def write_storage_link_model(atlas_sprites: set[str]) -> None:
    top = f"{NS}:block/storage_link_top"
    bottom = f"{NS}:block/storage_link_bottom"
    side = f"{NS}:block/storage_link_side"
    atlas_sprites.update((top, bottom, side))
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "storage_link.json",
        {
            "parent": "minecraft:block/block",
            "textures": {
                "particle": top,
                "top": top,
                "bottom": bottom,
                "side": side,
            },
            "display": LINK_DISPLAY,
            "elements": [
                {
                    "from": [1, 0, 1],
                    "to": [15, 2, 15],
                    "faces": {
                        "north": {"uv": [0, 0, 14, 2], "texture": "#side"},
                        "east": {"uv": [0, 0, 14, 2], "texture": "#side"},
                        "south": {"uv": [0, 0, 14, 2], "texture": "#side"},
                        "west": {"uv": [0, 0, 14, 2], "texture": "#side"},
                        "up": {"uv": [0, 0, 14, 14], "texture": "#top"},
                        "down": {"uv": [0, 0, 14, 14], "texture": "#bottom"},
                    },
                }
            ],
        },
    )


def write_block_item_model(bid: str) -> None:
    if bid == "decoration_table":
        return  # Upstream jar already provides clean parent: sophisticatedstorage:block/decoration_table
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / f"{bid}.json",
        {"parent": f"{NS}:block/{bid}"},
    )


def write_item_def(item_id: str, model_ref: str) -> None:
    cc.write_json(
        MOD_DIR / "assets" / NS / "items" / f"{item_id}.json",
        {
            "model": {
                "type": "minecraft:model",
                "model": model_ref,
            }
        },
    )


def write_blocks_atlas(atlas_sprites: set[str]) -> None:
    """Keep vanilla default sources and register every referenced non-GUI mod sprite via single."""
    sources: list[dict] = [
        {"type": "minecraft:directory", "source": "block", "prefix": "block/"},
        {"type": "minecraft:directory", "source": "entity/conduit", "prefix": "entity/conduit/"},
        {"type": "minecraft:single", "resource": "minecraft:entity/bell/bell_body"},
        {"type": "minecraft:single", "resource": "minecraft:entity/enchantment/enchanting_table_book"},
    ]
    for sprite in sorted(atlas_sprites):
        if sprite.startswith("minecraft:"):
            continue
        sources.append({"type": "minecraft:single", "resource": sprite})
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": sources},
    )


def title_case_id(name: str) -> str:
    """Clean-room human display name derived strictly from an identifier."""
    special = {
        "io": "I/O",
        "xp": "XP",
        "omega": "Omega",
        "plus": "Plus",
    }
    words = []
    for part in name.split("_"):
        words.append(special.get(part, part.capitalize()))
    return " ".join(words)


def write_lang(all_blocks: list[str], items: list[str]) -> None:
    """Clean-room lang entries for all 59 blocks, 79 items, and creative tab."""
    entries: dict[str, str] = {
        "itemGroup.sophisticatedstorage": "Sophisticated Storage",
        f"block.{NS}.controller": "Storage Controller",
        f"block.{NS}.decoration_table": "Decoration Table",
        f"block.{NS}.storage_input": "Storage Input",
        f"block.{NS}.storage_io": "Storage I/O",
        f"block.{NS}.storage_link": "Storage Link",
        f"block.{NS}.storage_output": "Storage Output",
    }
    for wood in WOOD_VARIANTS:
        entries[f"block.{NS}.{wood}_storage_connector"] = f"{WOOD_DISPLAY[wood]} Storage Connector"
    for tier in TIERS:
        p = TIER_PROPS[tier]
        entries[f"block.{NS}.{p['prefix']}barrel"] = f"{p['display']}Barrel"
        entries[f"block.{NS}.{p['prefix']}chest"] = f"{p['display']}Chest"
        entries[f"block.{NS}.{p['prefix']}shulker_box"] = f"{p['display']}Shulker Box"
        for n in (1, 2, 3, 4):
            entries[f"block.{NS}.limited_{p['prefix']}barrel_{n}"] = (
                f"Limited {p['display']}Barrel {ROMAN[n]}"
            )
    for bid in all_blocks:
        entries.setdefault(f"block.{NS}.{bid}", title_case_id(bid))
    for iid in items:
        entries[f"item.{NS}.{iid}"] = title_case_id(iid)
    cc.write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", entries)


def shaped(name: str, pattern: list[str], key: dict[str, str], result: str, count: int = 1) -> None:
    cc.write_json(
        MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": pattern,
            "key": key,
            "result": {"id": result, "count": count},
        },
    )


def shapeless(name: str, ingredients: list[str], result: str, count: int = 1) -> None:
    cc.write_json(
        MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": ingredients,
            "result": {"id": result, "count": count},
        },
    )


def build_blocks(atlas_sprites: set[str]) -> tuple[list[str], list[str], list[str], list[str]]:
    all_blocks: list[str] = []
    barrels: list[str] = []
    chests: list[str] = []
    shulkers: list[str] = []

    for tier in TIERS:
        p = TIER_PROPS[tier]
        # Barrel (6-way facing, solid tier template)
        bid = f"{p['prefix']}barrel"
        write_block(
            bid, p["template"], p["hardness"], p["blast"], p["sound"],
            requires_tool=p["tool"], fireproof=p["fireproof"],
            occludes=True, state_properties=FACING_6, default_state={"facing": "up"},
        )
        write_self_loot(bid)
        write_blockstate_facing_6(bid)
        write_barrel_model(bid, tier, f"{NS}:block/oak_barrel_top", atlas_sprites)
        write_block_item_model(bid)
        write_item_def(bid, f"{NS}:block/{bid}")
        all_blocks.append(bid)
        barrels.append(bid)

        # Chest (4-way horizontal facing, non-occluding 3D chest model)
        cid = f"{p['prefix']}chest"
        write_block(
            cid, p["template"], p["hardness"], p["blast"], p["sound"],
            requires_tool=p["tool"], fireproof=p["fireproof"],
            occludes=False, state_properties=FACING_4, default_state={"facing": "north"},
        )
        write_self_loot(cid)
        write_blockstate_facing_4(cid)
        write_chest_model(cid, tier, atlas_sprites)
        write_block_item_model(cid)
        write_item_def(cid, f"{NS}:block/{cid}")
        all_blocks.append(cid)
        chests.append(cid)

        # Shulker Box (6-way facing, max stack 1, fireproof if netherite)
        sid = f"{p['prefix']}shulker_box"
        sh_sound = "minecraft:netherite_block" if tier == "netherite" else "minecraft:shulker_box"
        write_block(
            sid, p["template"], p["hardness"], p["blast"], sh_sound,
            requires_tool=True, fireproof=p["fireproof"], stack_size=1,
            occludes=True, state_properties=FACING_6, default_state={"facing": "up"},
        )
        write_self_loot(sid)
        write_blockstate_facing_6(sid)
        write_shulker_model(sid, tier, atlas_sprites)
        write_block_item_model(sid)
        write_item_def(sid, f"{NS}:block/{sid}")
        all_blocks.append(sid)
        shulkers.append(sid)

        # Limited Barrels I-IV (6-way facing, compartment tops)
        for n in (1, 2, 3, 4):
            lid = f"limited_{p['prefix']}barrel_{n}"
            write_block(
                lid, p["template"], p["hardness"], p["blast"], p["sound"],
                requires_tool=p["tool"], fireproof=p["fireproof"],
                occludes=True, state_properties=FACING_6, default_state={"facing": "up"},
            )
            write_self_loot(lid)
            write_blockstate_facing_6(lid)
            write_barrel_model(lid, tier, f"{NS}:block/limited_oak_barrel_{n}_top", atlas_sprites)
            write_block_item_model(lid)
            write_item_def(lid, f"{NS}:block/{lid}")
            all_blocks.append(lid)
            barrels.append(lid)

    # 11 wood-variant storage connectors
    for wood in WOOD_VARIANTS:
        bid = f"{wood}_storage_connector"
        write_block(bid, "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks", occludes=True)
        write_self_loot(bid)
        write_blockstate_static(bid)
        write_cube_all_model(bid, f"{NS}:block/{wood}_storage_connector", atlas_sprites)
        write_block_item_model(bid)
        write_item_def(bid, f"{NS}:block/{bid}")
        all_blocks.append(bid)

    # 4 full-cube network blocks (controller, storage_input, storage_io, storage_output)
    for bid, hardness, blast in [
        ("controller", 3.5, 6.0),
        ("storage_input", 3.0, 6.0),
        ("storage_io", 3.0, 6.0),
        ("storage_output", 3.0, 6.0),
    ]:
        write_block(bid, "minecraft:stone", hardness, blast, "minecraft:stone", requires_tool=True, occludes=True)
        write_self_loot(bid)
        write_blockstate_static(bid)
        write_cube_bottom_top_model(bid, f"{NS}:block/{bid}_top", f"{NS}:block/{bid}_side", atlas_sprites)
        write_block_item_model(bid)
        write_item_def(bid, f"{NS}:block/{bid}")
        all_blocks.append(bid)

    # storage_link (6-way facing, flat plate, non-occluding)
    write_block(
        "storage_link", "minecraft:stone", 2.5, 6.0, "minecraft:stone",
        requires_tool=True, occludes=False,
        state_properties=FACING_6, default_state={"facing": "up"},
    )
    write_self_loot("storage_link")
    write_blockstate_facing_6("storage_link")
    write_storage_link_model(atlas_sprites)
    write_block_item_model("storage_link")
    write_item_def("storage_link", f"{NS}:block/storage_link")
    all_blocks.append("storage_link")

    # decoration_table (4-way facing, non-occluding; uses jar's vanilla minecraft:block/block model)
    write_block(
        "decoration_table", "minecraft:oak_planks", 2.5, 3.0, "minecraft:oak_planks",
        requires_tool=False, occludes=False,
        state_properties=FACING_4, default_state={"facing": "north"},
    )
    write_self_loot("decoration_table")
    write_blockstate_facing_4("decoration_table")
    atlas_sprites.add(f"{NS}:block/decoration_table")
    write_item_def("decoration_table", f"{NS}:block/decoration_table")
    all_blocks.append("decoration_table")

    return all_blocks, barrels, chests, shulkers


def build_items() -> list[str]:
    item_ids: list[str] = []
    for iid, template, max_stack in STANDALONE_ITEMS:
        obj: dict = {"template": template}
        if max_stack != 64:
            obj["max_stack_size"] = max_stack
        if iid == "packing_tape":
            obj["components"] = {"minecraft:max_damage": 8}
        elif iid == "super_packing_tape":
            obj["components"] = {"minecraft:max_damage": 32}
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json", obj)
        # Standalone items point to upstream jar's clean item/generated or minecraft:item/handheld models.
        write_item_def(iid, f"{NS}:item/{iid}")
        item_ids.append(iid)
    return item_ids


def build_recipes() -> int:
    count = 0

    def s(*args, **kw):
        nonlocal count
        shaped(*args, **kw)
        count += 1

    def sl(*args, **kw):
        nonlocal count
        shapeless(*args, **kw)
        count += 1

    # Base wooden storages
    s("barrel", ["PSP", "R R", "PSP"], {"P": "#minecraft:planks", "S": "#minecraft:wooden_slabs", "R": "minecraft:redstone_torch"}, f"{NS}:barrel")
    s("chest", ["PPP", "PRP", "PPP"], {"P": "#minecraft:planks", "R": "minecraft:redstone_torch"}, f"{NS}:chest")
    s("shulker_box", ["SSS", "SRS", "SSS"], {"S": "minecraft:shulker_shell", "R": "minecraft:redstone_torch"}, f"{NS}:shulker_box")
    s("limited_barrel_1", ["PSP", "PBP", "PSP"], {"P": "#minecraft:planks", "S": "#minecraft:wooden_slabs", "B": f"{NS}:barrel"}, f"{NS}:limited_barrel_1")
    s("limited_barrel_2", ["PSP", "SPS", "PBP"], {"P": "#minecraft:planks", "S": "#minecraft:wooden_slabs", "B": f"{NS}:barrel"}, f"{NS}:limited_barrel_2")
    s("limited_barrel_3", ["SPS", "PBP", "PSP"], {"P": "#minecraft:planks", "S": "#minecraft:wooden_slabs", "B": f"{NS}:barrel"}, f"{NS}:limited_barrel_3")
    s("limited_barrel_4", ["SSS", "PBP", "SSS"], {"P": "#minecraft:planks", "S": "#minecraft:wooden_slabs", "B": f"{NS}:barrel"}, f"{NS}:limited_barrel_4")

    # Utility & network blocks
    s("controller", ["SCS", "PBP", "SCS"], {"S": "minecraft:stone", "C": "minecraft:comparator", "P": "#minecraft:planks", "B": f"{NS}:barrel"}, f"{NS}:controller")
    s("storage_input", ["SGS", "RBR", "SPS"], {"S": "minecraft:stone", "G": "minecraft:gold_ingot", "R": "minecraft:repeater", "B": f"{NS}:barrel", "P": "#minecraft:planks"}, f"{NS}:storage_input")
    s("storage_output", ["SPS", "RBR", "SGS"], {"S": "minecraft:stone", "G": "minecraft:gold_ingot", "R": "minecraft:repeater", "B": f"{NS}:barrel", "P": "#minecraft:planks"}, f"{NS}:storage_output")
    s("storage_io", ["SGS", "IBI", "SPS"], {"S": "minecraft:stone", "G": "minecraft:gold_ingot", "I": "minecraft:iron_ingot", "B": f"{NS}:barrel", "P": "#minecraft:planks"}, f"{NS}:storage_io")
    s("storage_link", [" S ", "RCR", " S "], {"S": "minecraft:stone", "R": "minecraft:repeater", "C": "minecraft:ender_pearl"}, f"{NS}:storage_link")
    s("decoration_table", ["PPP", "RBR", "P P"], {"P": "#minecraft:planks", "R": "minecraft:redstone", "B": "minecraft:crafting_table"}, f"{NS}:decoration_table")

    # 11 wood-variant connectors
    wood_planks = {
        "acacia": "minecraft:acacia_planks",
        "bamboo": "minecraft:bamboo_planks",
        "birch": "minecraft:birch_planks",
        "cherry": "minecraft:cherry_planks",
        "crimson": "minecraft:crimson_planks",
        "dark_oak": "minecraft:dark_oak_planks",
        "jungle": "minecraft:jungle_planks",
        "mangrove": "minecraft:mangrove_planks",
        "oak": "minecraft:oak_planks",
        "spruce": "minecraft:spruce_planks",
        "warped": "minecraft:warped_planks",
    }
    for wood, plank in wood_planks.items():
        s(f"{wood}_storage_connector", ["PRP", "RCR", "PRP"], {"P": plank, "R": "minecraft:redstone", "C": "minecraft:comparator"}, f"{NS}:{wood}_storage_connector", count=4)

    # Tools & base
    s("storage_tool", [" EI", " SR", "S  "], {"E": "minecraft:ender_pearl", "I": "minecraft:iron_ingot", "R": "minecraft:redstone_torch", "S": "minecraft:stick"}, f"{NS}:storage_tool")
    s("paintbrush", [" W ", " S ", " P "], {"W": "minecraft:white_wool", "S": "minecraft:stick", "P": "#minecraft:planks"}, f"{NS}:paintbrush")
    sl("packing_tape", ["minecraft:slime_ball", "minecraft:paper"], f"{NS}:packing_tape")
    sl("super_packing_tape", [f"{NS}:packing_tape", "minecraft:diamond_block"], f"{NS}:super_packing_tape")
    s("upgrade_base", ["SPS", "PLP", "SPS"], {"S": "minecraft:string", "P": "#minecraft:planks", "L": "minecraft:leather"}, f"{NS}:upgrade_base")

    # Tier upgrades (all 16)
    s("basic_tier_upgrade", [" P ", "PRP", " P "], {"P": "#minecraft:planks", "R": "minecraft:redstone_torch"}, f"{NS}:basic_tier_upgrade")
    mat_ring = {
        "copper": "minecraft:copper_ingot",
        "iron": "minecraft:iron_ingot",
        "gold": "minecraft:gold_ingot",
        "diamond": "minecraft:diamond_block",
        "netherite": "minecraft:netherite_ingot",
    }
    for to_t in ("copper", "iron", "gold", "diamond", "netherite"):
        s(f"basic_to_{to_t}_tier_upgrade", ["MMM", "MBM", "MMM"], {"M": mat_ring[to_t], "B": f"{NS}:basic_tier_upgrade"}, f"{NS}:basic_to_{to_t}_tier_upgrade")
    for from_t, to_t in [
        ("copper", "iron"), ("copper", "gold"), ("copper", "diamond"), ("copper", "netherite"),
        ("iron", "gold"), ("iron", "diamond"), ("iron", "netherite"),
        ("gold", "diamond"), ("gold", "netherite"),
        ("diamond", "netherite"),
    ]:
        sl(f"{from_t}_to_{to_t}_tier_upgrade", [f"{NS}:basic_to_{to_t}_tier_upgrade", "minecraft:redstone"], f"{NS}:{from_t}_to_{to_t}_tier_upgrade")

    # Direct barrel / chest / shulker / limited barrel tier upgrades
    tier_chain = [("wood", "copper"), ("copper", "iron"), ("iron", "gold"), ("gold", "diamond"), ("diamond", "netherite")]
    for from_t, to_t in tier_chain:
        fp = TIER_PROPS[from_t]["prefix"]
        tp = TIER_PROPS[to_t]["prefix"]
        mat = mat_ring[to_t]
        s(f"{tp}barrel", ["MMM", "MBM", "MMM"], {"M": mat, "B": f"{NS}:{fp}barrel"}, f"{NS}:{tp}barrel")
        s(f"{tp}chest", ["MMM", "MBM", "MMM"], {"M": mat, "B": f"{NS}:{fp}chest"}, f"{NS}:{tp}chest")
        s(f"{tp}shulker_box", ["MMM", "MBM", "MMM"], {"M": mat, "B": f"{NS}:{fp}shulker_box"}, f"{NS}:{tp}shulker_box")
        for n in (1, 2, 3, 4):
            s(f"limited_{tp}barrel_{n}", ["MMM", "MBM", "MMM"], {"M": mat, "B": f"{NS}:limited_{fp}barrel_{n}"}, f"{NS}:limited_{tp}barrel_{n}")

    # Stack upgrades & downgrades
    s("stack_upgrade_tier_1", ["LLL", "LBL", "LLL"], {"L": "#minecraft:logs", "B": f"{NS}:upgrade_base"}, f"{NS}:stack_upgrade_tier_1")
    s("stack_upgrade_tier_1_plus", ["CCC", "CBC", "CCC"], {"C": "minecraft:copper_block", "B": f"{NS}:stack_upgrade_tier_1"}, f"{NS}:stack_upgrade_tier_1_plus")
    s("stack_upgrade_tier_2", ["III", "IBI", "III"], {"I": "minecraft:iron_block", "B": f"{NS}:stack_upgrade_tier_1"}, f"{NS}:stack_upgrade_tier_2")
    s("stack_upgrade_tier_3", ["GGG", "GBG", "GGG"], {"G": "minecraft:gold_block", "B": f"{NS}:stack_upgrade_tier_2"}, f"{NS}:stack_upgrade_tier_3")
    s("stack_upgrade_tier_4", ["DDD", "DBD", "DDD"], {"D": "minecraft:diamond_block", "B": f"{NS}:stack_upgrade_tier_3"}, f"{NS}:stack_upgrade_tier_4")
    s("stack_upgrade_tier_5", ["NNN", "NBN", "NNN"], {"N": "minecraft:netherite_block", "B": f"{NS}:stack_upgrade_tier_4"}, f"{NS}:stack_upgrade_tier_5")
    s("stack_upgrade_omega_tier", ["NNN", "NSN", "NNN"], {"N": f"{NS}:stack_upgrade_tier_5", "S": "minecraft:nether_star"}, f"{NS}:stack_upgrade_omega_tier")
    s("stack_downgrade_tier_1", ["CCC", "CBC", "CCC"], {"C": "minecraft:flint", "B": f"{NS}:upgrade_base"}, f"{NS}:stack_downgrade_tier_1")
    s("stack_downgrade_tier_2", ["CCC", "CBC", "CCC"], {"C": "minecraft:flint", "B": f"{NS}:stack_downgrade_tier_1"}, f"{NS}:stack_downgrade_tier_2")
    s("stack_downgrade_tier_3", ["CCC", "CBC", "CCC"], {"C": "minecraft:flint", "B": f"{NS}:stack_downgrade_tier_2"}, f"{NS}:stack_downgrade_tier_3")

    # Core functional upgrades
    base = f"{NS}:upgrade_base"
    s("pickup_upgrade", [" P ", "SBS", " R "], {"P": "minecraft:sticky_piston", "S": "minecraft:string", "B": base, "R": "minecraft:redstone"}, f"{NS}:pickup_upgrade")
    s("filter_upgrade", ["RIR", "IBI", "RIR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "B": base}, f"{NS}:filter_upgrade")
    s("magnet_upgrade", ["EIE", "IBI", "RIR"], {"E": "minecraft:ender_pearl", "I": "minecraft:iron_ingot", "B": f"{NS}:pickup_upgrade", "R": "minecraft:redstone"}, f"{NS}:magnet_upgrade")
    s("void_upgrade", [" O ", "GBG", " R "], {"O": "minecraft:obsidian", "G": "minecraft:gold_ingot", "B": base, "R": "minecraft:redstone"}, f"{NS}:void_upgrade")
    s("hopper_upgrade", [" H ", "RBR", " H "], {"H": "minecraft:hopper", "R": "minecraft:redstone", "B": base}, f"{NS}:hopper_upgrade")
    s("compacting_upgrade", ["IPI", "PBP", "IRI"], {"I": "minecraft:iron_ingot", "P": "minecraft:piston", "B": base, "R": "minecraft:redstone"}, f"{NS}:compacting_upgrade")
    s("compression_upgrade", ["CPC", "PBP", "CRC"], {"C": "minecraft:comparator", "P": "minecraft:piston", "B": base, "R": "minecraft:redstone"}, f"{NS}:compression_upgrade")
    s("feeding_upgrade", [" G ", "ABA", " R "], {"G": "minecraft:golden_carrot", "A": "minecraft:golden_apple", "B": base, "R": "minecraft:redstone"}, f"{NS}:feeding_upgrade")
    s("smelting_upgrade", ["RIR", "IBI", "RFR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "B": base, "F": "minecraft:furnace"}, f"{NS}:smelting_upgrade")
    s("smoking_upgrade", ["RIR", "IBI", "RFR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "B": base, "F": "minecraft:smoker"}, f"{NS}:smoking_upgrade")
    s("blasting_upgrade", ["RIR", "IBI", "RFR"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "B": base, "F": "minecraft:blast_furnace"}, f"{NS}:blasting_upgrade")
    s("crafting_upgrade", [" T ", "IBI", " R "], {"T": "minecraft:crafting_table", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:redstone"}, f"{NS}:crafting_upgrade")
    s("stonecutter_upgrade", [" T ", "IBI", " R "], {"T": "minecraft:stonecutter", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:redstone"}, f"{NS}:stonecutter_upgrade")
    s("pump_upgrade", [" G ", "PBP", " R "], {"G": "minecraft:glass", "P": "minecraft:piston", "B": base, "R": "minecraft:redstone"}, f"{NS}:pump_upgrade")
    s("xp_pump_upgrade", [" E ", "PBP", " R "], {"E": "minecraft:experience_bottle", "P": "minecraft:piston", "B": f"{NS}:pump_upgrade", "R": "minecraft:redstone"}, f"{NS}:xp_pump_upgrade")
    s("jukebox_upgrade", [" J ", "IBI", " R "], {"J": "minecraft:jukebox", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:redstone"}, f"{NS}:jukebox_upgrade")
    s("alchemy_upgrade", [" A ", "IBI", " R "], {"A": "minecraft:brewing_stand", "I": "minecraft:iron_ingot", "B": base, "R": "minecraft:redstone"}, f"{NS}:alchemy_upgrade")

    for adv_base in [
        "pickup_upgrade", "filter_upgrade", "magnet_upgrade", "void_upgrade",
        "hopper_upgrade", "compacting_upgrade", "feeding_upgrade", "pump_upgrade",
        "jukebox_upgrade", "alchemy_upgrade",
    ]:
        s(f"advanced_{adv_base}", [" D ", "GBG", " R "], {"D": "minecraft:diamond_block", "G": "minecraft:gold_ingot", "B": f"{NS}:{adv_base}", "R": "minecraft:redstone"}, f"{NS}:advanced_{adv_base}")

    for auto_base in ["smelting_upgrade", "smoking_upgrade", "blasting_upgrade"]:
        s(f"auto_{auto_base}", [" D ", "HBH", " R "], {"D": "minecraft:diamond_block", "H": "minecraft:hopper", "B": f"{NS}:{auto_base}", "R": "minecraft:redstone"}, f"{NS}:auto_{auto_base}")

    return count


def build_tags(all_blocks: list[str], barrels: list[str], chests: list[str], shulkers: list[str]) -> int:
    tags = [
        (MOD_DIR / "data" / "c" / "tags" / "block" / "barrels.json", [f"{NS}:{b}" for b in barrels]),
        (MOD_DIR / "data" / "c" / "tags" / "item" / "barrels.json", [f"{NS}:{b}" for b in barrels]),
        (MOD_DIR / "data" / "c" / "tags" / "block" / "barrels" / "wooden.json", [f"{NS}:barrel"]),
        (MOD_DIR / "data" / "c" / "tags" / "item" / "barrels" / "wooden.json", [f"{NS}:barrel"]),
        (MOD_DIR / "data" / "c" / "tags" / "block" / "chests.json", [f"{NS}:{c}" for c in chests]),
        (MOD_DIR / "data" / "c" / "tags" / "item" / "chests.json", [f"{NS}:{c}" for c in chests]),
        (MOD_DIR / "data" / "minecraft" / "tags" / "block" / "guarded_by_piglins.json", [f"{NS}:{b}" for b in barrels + chests + shulkers]),
        (
            MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
            [f"{NS}:{b}" for b in all_blocks if b not in shulkers and b not in ("controller", "storage_input", "storage_io", "storage_link", "storage_output")],
        ),
        (
            MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
            [f"{NS}:{b}" for b in shulkers] + [f"{NS}:{b}" for b in ("controller", "storage_input", "storage_io", "storage_link", "storage_output")],
        ),
        (MOD_DIR / "data" / NS / "tags" / "item" / "all_storage.json", [f"{NS}:{b}" for b in barrels + chests + shulkers]),
        (MOD_DIR / "data" / NS / "tags" / "item" / "base_tier_wooden_storage.json", [f"{NS}:barrel", f"{NS}:chest"]),
        (MOD_DIR / "data" / NS / "tags" / "item" / "upgrade.json", UPGRADE_TAG_ITEMS),
    ]
    for path, values in tags:
        cc.write_json(path, {"replace": False, "values": values})
    return len(tags)


def ensure_use_jar() -> str:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        return "already_configured"
    if not JAR_PATH.exists():
        return "jar_missing"
    try:
        cc.stage_use_jar(
            MOD_DIR,
            JAR_PATH,
            take_prefixes=["assets/sophisticatedstorage", "assets/minecraft/atlases"],
        )
        return "staged"
    except Exception as exc:
        print(f"[ARR] use-jar staging note: {exc}", file=sys.stderr)
        return f"skipped:{exc}"


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    atlas_sprites: set[str] = set()
    all_blocks, barrels, chests, shulkers = build_blocks(atlas_sprites)
    items = build_items()
    recipes = build_recipes()
    tag_count = build_tags(all_blocks, barrels, chests, shulkers)
    write_blocks_atlas(atlas_sprites)
    write_lang(all_blocks, items)

    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "main.json",
        {
            "title": "itemGroup.sophisticatedstorage",
            "icon": f"{NS}:diamond_barrel",
            "items": [f"{NS}:{b}" for b in all_blocks] + [f"{NS}:{i}" for i in items],
        },
    )

    jar_status = ensure_use_jar()
    print(
        f"[ARR_USE_JAR] blocks={len(all_blocks)} items={len(items)} recipes={recipes} "
        f"loot_tables={len(all_blocks)} tags={tag_count} atlas_sprites={len(atlas_sprites)} use_jar={jar_status}"
    )


if __name__ == "__main__":
    main()
