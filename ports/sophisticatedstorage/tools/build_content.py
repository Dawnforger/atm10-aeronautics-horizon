#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions for Sophisticated Storage.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Emits 100% clean-room data/<ns>/horizon/{block,item,creative_tab}/, loot_table/, recipe/, tags/.
- Wires the player's local jar via `content_converter.stage_use_jar()` for client-only assets
  (`assets/sophisticatedstorage`, `assets/minecraft/atlases`) so zero ARR bytes ship in `.hmod`.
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
    "wood":      {"prefix": "",           "hardness": 2.5,  "blast": 3.0,    "sound": "minecraft:oak_planks",     "tool": False, "fireproof": False},
    "copper":    {"prefix": "copper_",    "hardness": 3.0,  "blast": 6.0,    "sound": "minecraft:copper_block",   "tool": False, "fireproof": False},
    "iron":      {"prefix": "iron_",      "hardness": 4.0,  "blast": 6.0,    "sound": "minecraft:iron_block",     "tool": False, "fireproof": False},
    "gold":      {"prefix": "gold_",      "hardness": 4.0,  "blast": 6.0,    "sound": "minecraft:gold_block",     "tool": False, "fireproof": False},
    "diamond":   {"prefix": "diamond_",   "hardness": 5.0,  "blast": 6.0,    "sound": "minecraft:diamond_block",  "tool": False, "fireproof": False},
    "netherite": {"prefix": "netherite_", "hardness": 50.0, "blast": 1200.0, "sound": "minecraft:netherite_block","tool": False, "fireproof": True},
}

WOOD_VARIANTS = [
    "acacia", "bamboo", "birch", "cherry", "crimson", "dark_oak",
    "jungle", "mangrove", "oak", "spruce", "warped",
]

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


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_block(bid: str, template: str, hardness: float, blast: float, sound: str, *, requires_tool: bool = False, fireproof: bool = False, stack_size: int | None = None) -> None:
    obj: dict = {
        "template": template,
        "item": True,
        "properties": {
            "hardness": hardness,
            "explosion_resistance": blast,
            "sounds": sound,
            "requires_tool": requires_tool,
            "occludes": True,
        },
    }
    comps: dict = {}
    if fireproof:
        comps["minecraft:damage_resistant"] = {"types": "#minecraft:is_fire"}
    if stack_size is not None:
        comps["minecraft:max_stack_size"] = stack_size
    if comps:
        obj["components"] = comps
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", obj)


def write_self_loot(bid: str) -> None:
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


def build_blocks() -> tuple[list[str], list[str], list[str], list[str]]:
    all_blocks: list[str] = []
    barrels: list[str] = []
    chests: list[str] = []
    shulkers: list[str] = []

    for tier in TIERS:
        p = TIER_PROPS[tier]
        # Barrel
        bid = f"{p['prefix']}barrel"
        write_block(bid, "minecraft:barrel", p["hardness"], p["blast"], p["sound"], requires_tool=p["tool"], fireproof=p["fireproof"])
        write_self_loot(bid)
        all_blocks.append(bid)
        barrels.append(bid)

        # Chest
        cid = f"{p['prefix']}chest"
        write_block(cid, "minecraft:barrel", p["hardness"], p["blast"], p["sound"], requires_tool=p["tool"], fireproof=p["fireproof"])
        write_self_loot(cid)
        all_blocks.append(cid)
        chests.append(cid)

        # Shulker Box (max stack 1, fireproof if netherite)
        sid = f"{p['prefix']}shulker_box"
        sh_sound = "minecraft:netherite_block" if tier == "netherite" else "minecraft:shulker_box"
        write_block(sid, "minecraft:barrel", p["hardness"], p["blast"], sh_sound, requires_tool=True, fireproof=p["fireproof"], stack_size=1)
        write_self_loot(sid)
        all_blocks.append(sid)
        shulkers.append(sid)

        # Limited Barrels I-IV
        for n in (1, 2, 3, 4):
            lid = f"limited_{p['prefix']}barrel_{n}"
            write_block(lid, "minecraft:barrel", p["hardness"], p["blast"], p["sound"], requires_tool=p["tool"], fireproof=p["fireproof"])
            write_self_loot(lid)
            all_blocks.append(lid)
            barrels.append(lid)

    # 11 wood-variant storage connectors
    for wood in WOOD_VARIANTS:
        bid = f"{wood}_storage_connector"
        write_block(bid, "minecraft:oak_planks", 2.0, 3.0, "minecraft:oak_planks")
        write_self_loot(bid)
        all_blocks.append(bid)

    # 6 utility / network blocks
    for bid, tpl, hardness, blast, sound, req_tool in [
        ("controller", "minecraft:stone", 3.5, 6.0, "minecraft:stone", True),
        ("decoration_table", "minecraft:crafting_table", 2.5, 3.0, "minecraft:oak_planks", False),
        ("storage_input", "minecraft:stone", 3.0, 6.0, "minecraft:stone", True),
        ("storage_io", "minecraft:stone", 3.0, 6.0, "minecraft:stone", True),
        ("storage_link", "minecraft:stone", 2.5, 6.0, "minecraft:stone", True),
        ("storage_output", "minecraft:stone", 3.0, 6.0, "minecraft:stone", True),
    ]:
        write_block(bid, tpl, hardness, blast, sound, requires_tool=req_tool)
        write_self_loot(bid)
        all_blocks.append(bid)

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
    # Basic -> X
    for to_t in ("copper", "iron", "gold", "diamond", "netherite"):
        s(f"basic_to_{to_t}_tier_upgrade", ["MMM", "MBM", "MMM"], {"M": mat_ring[to_t], "B": f"{NS}:basic_tier_upgrade"}, f"{NS}:basic_to_{to_t}_tier_upgrade")
    # Step upgrades
    for from_t, to_t in [
        ("copper", "iron"), ("copper", "gold"), ("copper", "diamond"), ("copper", "netherite"),
        ("iron", "gold"), ("iron", "diamond"), ("iron", "netherite"),
        ("gold", "diamond"), ("gold", "netherite"),
        ("diamond", "netherite"),
    ]:
        sl(f"{from_t}_to_{to_t}_tier_upgrade", [f"{NS}:basic_to_{to_t}_tier_upgrade", "minecraft:redstone"], f"{NS}:{from_t}_to_{to_t}_tier_upgrade")

    # Direct barrel / chest / shulker tier upgrades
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


def build_tags(all_blocks: list[str], barrels: list[str], chests: list[str], shulkers: list[str]) -> None:
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "block" / "barrels.json", {"values": [f"{NS}:{b}" for b in barrels]})
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "item" / "barrels.json", {"values": [f"{NS}:{b}" for b in barrels]})
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "block" / "barrels" / "wooden.json", {"values": [f"{NS}:barrel"]})
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "item" / "barrels" / "wooden.json", {"values": [f"{NS}:barrel"]})
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "block" / "chests.json", {"values": [f"{NS}:{c}" for c in chests]})
    cc.write_json(MOD_DIR / "data" / "c" / "tags" / "item" / "chests.json", {"values": [f"{NS}:{c}" for c in chests]})

    axe_blocks = [f"{NS}:{b}" for b in all_blocks if b not in shulkers and b not in ("controller", "storage_input", "storage_io", "storage_link", "storage_output")]
    pick_blocks = [f"{NS}:{b}" for b in shulkers] + [f"{NS}:{b}" for b in ("controller", "storage_input", "storage_io", "storage_link", "storage_output")]
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json", {"values": axe_blocks})
    cc.write_json(MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json", {"values": pick_blocks})

    cc.write_json(MOD_DIR / "data" / NS / "tags" / "item" / "all_storage.json", {"values": [f"{NS}:{b}" for b in barrels + chests + shulkers]})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "item" / "base_tier_wooden_storage.json", {"values": [f"{NS}:barrel", f"{NS}:chest"]})
    cc.write_json(MOD_DIR / "data" / NS / "tags" / "item" / "upgrade.json", {"values": UPGRADE_TAG_ITEMS})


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
    # ARR rule: never copy upstream textures/models/sounds/lang into mod/assets/.
    clean_dir(MOD_DIR / "assets")

    all_blocks, barrels, chests, shulkers = build_blocks()
    items = build_items()
    recipes = build_recipes()
    build_tags(all_blocks, barrels, chests, shulkers)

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
        f"loot_tables={len(all_blocks)} use_jar={jar_status}"
    )


if __name__ == "__main__":
    main()
