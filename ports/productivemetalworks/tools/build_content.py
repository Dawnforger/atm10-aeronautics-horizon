#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data declarations for Productive Metalworks.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/assets/.
- Wires the player's local jar via `content_converter.stage_use_jar()` with
  `--take assets/productivemetalworks` (client-only passive visual layer).
- Emits clean-room Horizon `data/productivemetalworks/` declarations (blocks, items,
  fluids, block/item tags, loot tables, and vanilla-only crafting/smelting/blasting recipes).
"""
from __future__ import annotations

import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/productivemetalworks-1.21.1-1.15.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "productivemetalworks"
DATA_DIR = MOD_DIR / "data" / NS

COLORS = [
    "black",
    "blue",
    "brown",
    "cyan",
    "gray",
    "green",
    "light_blue",
    "light_gray",
    "lime",
    "magenta",
    "orange",
    "pink",
    "purple",
    "red",
    "white",
    "yellow",
]

# 44 fluids with their exact ARGB tint values and emitted light level (0xAARRGGBB as decimal u32).
FLUIDS: list[tuple[str, int, int]] = [
    ("meat", 0xFFFD4E67, 0),
    ("molten_aluminum", 0xFFE3E3E3, 15),
    ("molten_amethyst", 0xFFCFA0F3, 15),
    ("molten_ancient_debris", 0xFF4A2C23, 15),
    ("molten_blaze", 0xFFFCC900, 15),
    ("molten_brass", 0xFFF4BA45, 15),
    ("molten_bronze", 0xFFD98A3D, 15),
    ("molten_carbon", 0xFF0C0001, 15),
    ("molten_constantan", 0xFFDAB38E, 15),
    ("molten_copper", 0xFFC66740, 15),
    ("molten_diamond", 0xFF4BEDE6, 15),
    ("molten_electrum", 0xFFEFE5B2, 15),
    ("molten_emerald", 0xFF17DD62, 15),
    ("molten_ender", 0xFF105E51, 15),
    ("molten_enderium", 0xFF0E6464, 15),
    ("molten_glass", 0xFFD0EAE9, 15),
    ("molten_glowstone", 0xFFFBDA74, 15),
    ("molten_gold", 0xFFE2B928, 15),
    ("molten_heavy_core", 0xFF636776, 15),
    ("molten_invar", 0xFFCFCFCF, 15),
    ("molten_iridium", 0xFFC0C0C0, 15),
    ("molten_iron", 0xFFC49C6D, 15),
    ("molten_lapis", 0xFF1C3890, 15),
    ("molten_lead", 0xFF7C8CC6, 15),
    ("molten_lumium", 0xFFFFDA7E, 15),
    ("molten_magma_cream", 0xFFE97823, 15),
    ("molten_netherite", 0xFF262626, 15),
    ("molten_nickel", 0xFFA9A984, 15),
    ("molten_obsidian", 0xFF100C1C, 15),
    ("molten_osmium", 0xFFC0C9DD, 15),
    ("molten_platinum", 0xFFB5B5FF, 15),
    ("molten_quartz", 0xFFEEE6DE, 15),
    ("molten_redstone", 0xFFA41808, 15),
    ("molten_refined_glowstone", 0xFFB1AA56, 15),
    ("molten_refined_obsidian", 0xFF654C89, 15),
    ("molten_shulker_shell", 0xFF956895, 15),
    ("molten_signalum", 0xFFDB7F15, 15),
    ("molten_silver", 0xFFA4E0E7, 15),
    ("molten_slime", 0xFF568F4E, 15),
    ("molten_steel", 0xFF696969, 15),
    ("molten_tin", 0xFF787878, 15),
    ("molten_uranium", 0xFF7EE778, 15),
    ("molten_wax", 0xFFFFB808, 15),
    ("molten_zinc", 0xFFB5B5B5, 15),
]

SIMPLE_ITEMS: list[tuple[str, str, int]] = [
    ("fire_brick", "minecraft:brick", 64),
    ("book", "minecraft:book", 1),
    ("meat_ingot", "minecraft:cooked_beef", 64),
    ("meat_nugget", "minecraft:cooked_beef", 64),
    ("shiny_meat_ingot", "minecraft:golden_carrot", 64),
    ("ingot_cast", "minecraft:gold_ingot", 1),
    ("nugget_cast", "minecraft:gold_nugget", 1),
    ("gear_cast", "minecraft:gold_ingot", 1),
    ("gem_cast", "minecraft:gold_ingot", 1),
    ("plate_cast", "minecraft:gold_ingot", 1),
    ("rod_cast", "minecraft:gold_ingot", 1),
]


FACING_PROPS: dict[str, dict] = {
    "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
}
FACING_DEFAULT: dict[str, str] = {"facing": "north"}

CONTROLLER_PROPS: dict[str, dict] = {
    "facing": {"type": "enum", "values": ["north", "south", "east", "west"]},
    "attached": {"type": "boolean"},
}
CONTROLLER_DEFAULT: dict[str, str] = {"facing": "north", "attached": "false"}

COIL_PROPS: dict[str, dict] = {
    "attached": {"type": "boolean"},
}
COIL_DEFAULT: dict[str, str] = {"attached": "false"}

MEAT_BLOCK_PROPS: dict[str, dict] = {
    "axis": {"type": "enum", "values": ["x", "y", "z"]},
    "meat_bites": {"type": "enum", "values": ["0", "1", "2", "3", "4", "5", "6", "7"]},
}
MEAT_BLOCK_DEFAULT: dict[str, str] = {"axis": "y", "meat_bites": "0"}


def write_block(
    block_id: str,
    template: str,
    props: dict,
    state_properties: dict | None = None,
    default_state: dict | None = None,
) -> None:
    decl: dict = {
        "template": template,
        "item": True,
        "properties": props,
    }
    if state_properties:
        decl["state_properties"] = state_properties
    if default_state:
        decl["default_state"] = default_state
    cc.write_json(DATA_DIR / "horizon" / "block" / f"{block_id}.json", decl)
    # Horizon 26.4.1 self-drop loot table
    cc.write_json(
        DATA_DIR / "loot_table" / "blocks" / f"{block_id}.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": f"{NS}:{block_id}",
                        }
                    ],
                }
            ],
            "random_sequence": f"{NS}:blocks/{block_id}",
        },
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


def write_clean_room_assets(all_block_ids: list[str]) -> tuple[int, int]:
    """Emit clean-room MC 26.4.1 item definitions, bare-parent aliases, and atlas manifest.

    Zero upstream ARR textures/models/sounds/lang files are copied.
    """
    item_defs = 0
    for bid in all_block_ids:
        write_item_def(bid, f"{NS}:item/{bid}")
        item_defs += 1
    for item_id, _template, _max_stack in SIMPLE_ITEMS:
        write_item_def(item_id, f"{NS}:item/{item_id}")
        item_defs += 1
    for fluid_id, _tint, _light in FLUIDS:
        bucket_model = "minecraft:item/bucket" if fluid_id == "meat" else "minecraft:item/lava_bucket"
        write_item_def(f"{fluid_id}_bucket", bucket_model)
        item_defs += 1

    # Upstream models reference bare "block/block" and "item/generated" (no minecraft: prefix).
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "block" / "block.json",
        {"parent": "minecraft:block/block"},
    )
    cc.write_json(
        MOD_DIR / "assets" / NS / "models" / "item" / "generated.json",
        {"parent": "minecraft:item/generated"},
    )

    # Register all non-GUI jar textures on the blocks atlas so Horizon resolves every sprite.
    sources: list[dict[str, str]] = []
    if JAR_PATH.exists():
        prefix = f"assets/{NS}/textures/"
        with zipfile.ZipFile(JAR_PATH, "r") as zf:
            for name in sorted(zf.namelist()):
                if (
                    name.startswith(prefix)
                    and name.endswith(".png")
                    and "/gui/" not in name
                ):
                    rel = name[len(prefix) : -4]
                    sources.append({"type": "minecraft:single", "resource": f"{NS}:{rel}"})
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": sources},
    )
    return item_defs, len(sources)


def write_tag(kind: str, tag_name: str, values: list[str]) -> None:
    cc.write_json(
        DATA_DIR / "tags" / kind / f"{tag_name}.json",
        {"replace": False, "values": values},
    )


def write_shaped(name: str, pattern: list[str], key: dict[str, str], result_id: str, count: int = 1) -> None:
    out: dict = {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": pattern,
        "key": key,
        "result": {"id": result_id, "count": count} if count != 1 else {"id": result_id},
    }
    cc.write_json(DATA_DIR / "recipe" / f"{name}.json", out)


def write_shapeless(name: str, ingredients: list[str], result_id: str, count: int = 1) -> None:
    cc.write_json(
        DATA_DIR / "recipe" / f"{name}.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": ingredients,
            "result": {"id": result_id, "count": count} if count != 1 else {"id": result_id},
        },
    )


def write_cooking(name: str, rtype: str, ingredient: str, result_id: str, cookingtime: int, experience: float) -> None:
    cc.write_json(
        DATA_DIR / "recipe" / f"{name}.json",
        {
            "type": rtype,
            "category": "misc",
            "ingredient": ingredient,
            "result": {"id": result_id},
            "cookingtime": cookingtime,
            "experience": experience,
        },
    )


def main() -> None:
    # Ensure ARR assets stay strictly empty in mod/assets/
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        for child in assets_dir.iterdir():
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    assets_dir.mkdir(parents=True, exist_ok=True)

    # Wire local jar passive visual layer via [[jar]] (idempotent)
    manifest = MOD_DIR / "horizon-mod.toml"
    manifest_text = manifest.read_text(encoding="utf-8") if manifest.exists() else ""
    if "[[jar]]" not in manifest_text and JAR_PATH.exists():
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[f"assets/{NS}"])

    # Clean data/<ns>/ before regenerating
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)

    # 1. Declare 16-color foundry multiblock blocks (96 blocks)
    brick_props = {
        "hardness": 2.0,
        "explosion_resistance": 6.0,
        "sounds": "minecraft:bricks",
        "requires_tool": True,
    }
    window_props = {
        "hardness": 1.5,
        "explosion_resistance": 6.0,
        "sounds": "minecraft:glass",
        "requires_tool": False,
        "occludes": False,
    }
    machine_props = {
        "hardness": 3.0,
        "explosion_resistance": 6.0,
        "sounds": "minecraft:stone",
        "requires_tool": True,
    }
    tank_props = {
        "hardness": 2.5,
        "explosion_resistance": 6.0,
        "sounds": "minecraft:glass",
        "requires_tool": False,
        "occludes": False,
    }

    fire_bricks = []
    controllers = []
    tanks = []
    capacitors = []
    drains = []
    windows = []

    all_block_ids: list[str] = []
    for color in COLORS:
        fb = f"{color}_fire_bricks"
        fc = f"{color}_foundry_controller"
        ft = f"{color}_foundry_tank"
        cap = f"{color}_foundry_capacitor"
        fd = f"{color}_foundry_drain"
        fw = f"{color}_foundry_window"

        # Match upstream blockstate properties exactly (no minecraft:furnace template fallback!).
        write_block(fb, "minecraft:bricks", brick_props, FACING_PROPS, FACING_DEFAULT)
        write_block(fc, "minecraft:stone", machine_props, CONTROLLER_PROPS, CONTROLLER_DEFAULT)
        write_block(ft, "minecraft:glass", tank_props, FACING_PROPS, FACING_DEFAULT)
        write_block(cap, "minecraft:iron_block", machine_props, FACING_PROPS, FACING_DEFAULT)
        write_block(fd, "minecraft:stone", machine_props, FACING_PROPS, FACING_DEFAULT)
        write_block(fw, "minecraft:glass", window_props, FACING_PROPS, FACING_DEFAULT)

        all_block_ids.extend([fb, fc, ft, cap, fd, fw])
        fire_bricks.append(f"{NS}:{fb}")
        controllers.append(f"{NS}:{fc}")
        tanks.append(f"{NS}:{ft}")
        capacitors.append(f"{NS}:{cap}")
        drains.append(f"{NS}:{fd}")
        windows.append(f"{NS}:{fw}")

    # 2. Declare 8 uncolored functional blocks
    write_block(
        "casting_table",
        "minecraft:stone",
        {"hardness": 2.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False},
        FACING_PROPS,
        FACING_DEFAULT,
    )
    write_block(
        "casting_basin",
        "minecraft:stone",
        {"hardness": 2.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True, "occludes": False},
        FACING_PROPS,
        FACING_DEFAULT,
    )
    write_block(
        "foundry_tap",
        "minecraft:stone",
        {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": False, "occludes": False},
        FACING_PROPS,
        FACING_DEFAULT,
    )
    write_block(
        "liquid_heating_coil",
        "minecraft:copper_block",
        {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:copper_block", "requires_tool": True},
        COIL_PROPS,
        COIL_DEFAULT,
    )
    write_block(
        "powered_heating_coil",
        "minecraft:iron_block",
        {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
        COIL_PROPS,
        COIL_DEFAULT,
    )
    write_block(
        "high_powered_heating_coil",
        "minecraft:iron_block",
        {"hardness": 4.0, "explosion_resistance": 12.0, "sounds": "minecraft:iron_block", "requires_tool": True},
        COIL_PROPS,
        COIL_DEFAULT,
    )
    write_block(
        "fire_clay",
        "minecraft:clay",
        {"hardness": 0.6, "explosion_resistance": 0.6, "sounds": "minecraft:clay", "requires_tool": False},
    )
    write_block(
        "meat_block",
        "minecraft:slime_block",
        {"hardness": 0.8, "explosion_resistance": 0.8, "sounds": "minecraft:slime_block", "requires_tool": False},
        MEAT_BLOCK_PROPS,
        MEAT_BLOCK_DEFAULT,
    )
    all_block_ids.extend([
        "casting_table",
        "casting_basin",
        "foundry_tap",
        "liquid_heating_coil",
        "powered_heating_coil",
        "high_powered_heating_coil",
        "fire_clay",
        "meat_block",
    ])

    # 3. Declare 11 non-block items
    for item_id, template, max_stack in SIMPLE_ITEMS:
        cc.write_json(
            DATA_DIR / "horizon" / "item" / f"{item_id}.json",
            {
                "template": template,
                "max_stack_size": max_stack,
            },
        )

    # 4. Declare 44 world fluids (auto-generates flowing_<id> and <id>_bucket)
    for fluid_id, tint, light in FLUIDS:
        cc.write_json(
            DATA_DIR / "horizon" / "fluid" / f"{fluid_id}.json",
            {
                "sprite": f"{NS}:block/fluid/molten_metal",
                "tint": tint,
                "light_level": light,
                "world": {
                    "tick_delay": 30 if fluid_id != "meat" else 10,
                    "drop_off": 2,
                    "slope_find_distance": 2,
                    "source_conversion": False,
                    "bucket": True,
                },
            },
        )

    # 5. Block & item tags (strictly under our own namespace)
    coils = [
        f"{NS}:liquid_heating_coil",
        f"{NS}:powered_heating_coil",
        f"{NS}:high_powered_heating_coil",
    ]
    write_tag("block", "fire_bricks", fire_bricks)
    write_tag("block", "foundry_controllers", controllers)
    write_tag("block", "foundry_tanks", tanks)
    write_tag("block", "foundry_capacitors", capacitors)
    write_tag("block", "foundry_drains", drains)
    write_tag("block", "foundry_windows", windows)
    write_tag("block", "heating_coils", coils)
    write_tag("block", "foundry_bottom_blocks", fire_bricks + coils)
    write_tag("block", "foundry_wall_blocks", fire_bricks + windows + drains + tanks + capacitors + controllers)

    write_tag("item", "fire_bricks", fire_bricks)
    write_tag("item", "foundry_controllers", controllers)
    write_tag("item", "foundry_tanks", tanks)
    write_tag("item", "foundry_capacitors", capacitors)
    write_tag("item", "foundry_drains", drains)
    write_tag("item", "foundry_windows", windows)

    # 6. Clean-room Horizon 26.4.1 vanilla-only recipes
    recipe_count = 0
    write_shaped("fire_clay", ["XOX", "OXO", "XOX"], {"X": "minecraft:clay_ball", "O": "minecraft:sand"}, f"{NS}:fire_clay", 4)
    write_cooking("smelting_fire_brick", "minecraft:smelting", f"{NS}:fire_clay", f"{NS}:fire_brick", 200, 0.4)
    write_cooking("blasting_fire_brick", "minecraft:blasting", f"{NS}:fire_clay", f"{NS}:fire_brick", 100, 0.4)
    write_shaped("black_fire_bricks", ["XX", "XX"], {"X": f"{NS}:fire_brick"}, f"{NS}:black_fire_bricks", 4)
    write_shaped("black_foundry_controller", ["XXX", "XOX", "XXX"], {"X": f"{NS}:fire_brick", "O": "minecraft:blast_furnace"}, f"{NS}:black_foundry_controller")
    write_shaped("black_foundry_drain", ["XXX", "X X", "XXX"], {"X": f"{NS}:fire_brick"}, f"{NS}:black_foundry_drain")
    write_shaped("black_foundry_tank", ["XXX", "XOX", "XXX"], {"X": f"{NS}:fire_brick", "O": "minecraft:glass"}, f"{NS}:black_foundry_tank")
    write_shaped("black_foundry_window", ["XOX"], {"X": f"{NS}:fire_brick", "O": "minecraft:glass"}, f"{NS}:black_foundry_window")
    write_shaped("black_foundry_capacitor", ["XXX", "XRX", "XXX"], {"X": f"{NS}:fire_brick", "R": "minecraft:redstone_block"}, f"{NS}:black_foundry_capacitor")
    write_shaped("casting_table", ["XXX", "X X", "X X"], {"X": f"{NS}:fire_brick"}, f"{NS}:casting_table")
    write_shaped("casting_basin", ["X X", "X X", "XXX"], {"X": f"{NS}:fire_brick"}, f"{NS}:casting_basin")
    write_shaped("foundry_tap", ["X X", " X "], {"X": f"{NS}:fire_brick"}, f"{NS}:foundry_tap")
    write_shaped("liquid_heating_coil", ["CCC", "CBC", "XXX"], {"C": "minecraft:copper_ingot", "B": "minecraft:bucket", "X": f"{NS}:fire_brick"}, f"{NS}:liquid_heating_coil")
    write_shaped("powered_heating_coil", ["CCC", "CAC", "XXX"], {"C": "minecraft:copper_ingot", "A": "minecraft:amethyst_block", "X": f"{NS}:fire_brick"}, f"{NS}:powered_heating_coil")
    write_shaped("meat_block", ["XXX", "XXX", "XXX"], {"X": f"{NS}:meat_ingot"}, f"{NS}:meat_block")
    write_shapeless("meat_ingot_from_block", [f"{NS}:meat_block"], f"{NS}:meat_ingot", 9)
    write_shaped("meat_ingot_from_nuggets", ["XXX", "XXX", "XXX"], {"X": f"{NS}:meat_nugget"}, f"{NS}:meat_ingot")
    write_shapeless("meat_nugget_from_ingot", [f"{NS}:meat_ingot"], f"{NS}:meat_nugget", 9)
    write_shapeless("guide_book", ["minecraft:book", f"{NS}:fire_brick"], f"{NS}:book")
    recipe_count += 19

    # Dye recipes for all 16 colors across the 6 dyeable foundry blocks
    for color in COLORS:
        dye = f"minecraft:{color}_dye"
        write_shaped(
            f"{color}_fire_bricks_from_dye",
            ["BBB", "BDB", "BBB"],
            {"B": f"#{NS}:fire_bricks", "D": dye},
            f"{NS}:{color}_fire_bricks",
            8,
        )
        write_shapeless(f"{color}_fire_bricks_from_dye_single", [f"#{NS}:fire_bricks", dye], f"{NS}:{color}_fire_bricks")
        write_shapeless(f"{color}_foundry_controller_from_dye", [f"#{NS}:foundry_controllers", dye], f"{NS}:{color}_foundry_controller")
        write_shapeless(f"{color}_foundry_tank_from_dye", [f"#{NS}:foundry_tanks", dye], f"{NS}:{color}_foundry_tank")
        write_shapeless(f"{color}_foundry_capacitor_from_dye", [f"#{NS}:foundry_capacitors", dye], f"{NS}:{color}_foundry_capacitor")
        write_shapeless(f"{color}_foundry_drain_from_dye", [f"#{NS}:foundry_drains", dye], f"{NS}:{color}_foundry_drain")
        write_shapeless(f"{color}_foundry_window_from_dye", [f"#{NS}:foundry_windows", dye], f"{NS}:{color}_foundry_window")
        recipe_count += 7

    item_defs, atlas_sources = write_clean_room_assets(all_block_ids)
    total_blocks = len(COLORS) * 6 + 8
    print(
        f"[ARR_USE_JAR] Generated clean-room data: blocks={total_blocks}, items={len(SIMPLE_ITEMS)}, "
        f"fluids={len(FLUIDS)}, recipes={recipe_count}, tags=15, item_defs={item_defs}, "
        f"atlas_sources={atlas_sources}, assets_copied=0"
    )


if __name__ == "__main__":
    main()
