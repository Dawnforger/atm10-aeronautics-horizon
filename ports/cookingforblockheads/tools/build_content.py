#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data & item definitions for Cooking for Blockheads.

Asset policy: ARR_USE_JAR
- NEVER extracts textures, models, sounds, or lang files from the upstream jar.
- Upstream assets are layered client-only via [[jar]] in mod/horizon-mod.toml
  with `take = ["assets/cookingforblockheads"]`.
- All Horizon registry declarations, loot tables, tags, core/dye recipes, and
  26.4.1 item-definition pointers below are generated cleanly from scratch.
"""
from __future__ import annotations

import json
import shutil
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "cookingforblockheads"

DYE_COLORS = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
]

STANDALONE_ITEMS = [
    ("no_filter_edition", "minecraft:book"),
    ("recipe_book", "minecraft:book"),
    ("crafting_book", "minecraft:book"),
    ("heating_unit", "minecraft:iron_ingot"),
    ("ice_unit", "minecraft:packed_ice"),
    ("preservation_chamber", "minecraft:iron_ingot"),
]

FACING_PROP = {
    "type": "enum",
    "values": ["north", "south", "east", "west"],
}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixel_fn) -> None:
    """Write a clean-room RGBA PNG using Python stdlib only."""
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type 0 (None)
        for x in range(width):
            r, g, b, a = pixel_fn(x, y)
            raw.extend((r & 0xFF, g & 0xFF, b & 0xFF, a & 0xFF))

    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    data = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(data)


def build_parent_placeholder_textures() -> int:
    """Generate clean-room 16x16 placeholder PNGs for abstract upstream parent models.

    Upstream jar models `block/fridge`, `block/fridge_large_lower`,
    `block/fridge_large_upper`, `block/kitchen_floor`, `item/fridge`, and
    `item/oven` declare unprefixed placeholder texture paths that do not exist
    as PNGs in the jar (every concrete dyed child model overrides them with its
    own `<color>_*` texture from `[[jar]]`). Supplying clean-room neutral PNGs
    for these 10 unprefixed names keeps model baking and static texture audits
    100% clean with zero ARR files copied from the jar.
    """
    tex_dir = MOD_DIR / "assets" / NS / "textures" / "block"

    def framed(bg: tuple[int, int, int], edge: tuple[int, int, int]):
        def fn(x: int, y: int) -> tuple[int, int, int, int]:
            if x in (0, 15) or y in (0, 15):
                return (*edge, 255)
            return (*bg, 255)
        return fn

    def oven_front(active: bool):
        def fn(x: int, y: int) -> tuple[int, int, int, int]:
            if x in (0, 15) or y in (0, 15):
                return (180, 182, 186, 255)
            if 3 <= x <= 12 and 6 <= y <= 13:
                if active:
                    return (235, 130, 45, 255) if y >= 10 else (210, 95, 35, 255)
                return (70, 74, 80, 255)
            if y in (2, 3) and x in (3, 6, 9, 12):
                return (100, 104, 110, 255)
            return (225, 227, 230, 255)
        return fn

    def oven_top(x: int, y: int) -> tuple[int, int, int, int]:
        if x in (0, 15) or y in (0, 15):
            return (175, 178, 182, 255)
        for cx, cy in ((4, 4), (11, 4), (4, 11), (11, 11)):
            if (x - cx) ** 2 + (y - cy) ** 2 <= 4:
                return (55, 58, 62, 255)
        return (215, 218, 222, 255)

    def checker(x: int, y: int) -> tuple[int, int, int, int]:
        return (232, 232, 232, 255) if ((x // 8) + (y // 8)) % 2 == 0 else (188, 190, 194, 255)

    specs = {
        "fridge_side": framed((228, 230, 234), (190, 194, 200)),
        "fridge_top": framed((236, 238, 240), (192, 196, 202)),
        "fridge_back": framed((206, 209, 214), (168, 172, 178)),
        "fridge_inside": framed((196, 210, 222), (160, 172, 184)),
        "kitchen_floor": checker,
        "oven_side": framed((222, 224, 228), (182, 184, 188)),
        "oven_front": oven_front(False),
        "oven_front_active": oven_front(True),
        "oven_top": oven_top,
        "oven_bottom": framed((196, 198, 202), (160, 162, 166)),
    }
    for name, fn in specs.items():
        write_png_rgba(tex_dir / f"{name}.png", 16, 16, fn)
    return len(specs)


def build_oven_blockstate_overrides() -> int:
    """Fix upstream CFB 21.1.24 inverted active=false/true oven blockstates.

    All 16 upstream `<color>_oven.json` blockstates map `active=false` to
    `<color>_oven_active` (glowing) and `active=true` to `<color>_oven` (unlit).
    These clean-room overrides restore the expected cold/lit visual states.
    """
    rotations = {"north": None, "east": 90, "south": 180, "west": 270}
    for c in DYE_COLORS:
        variants: dict[str, dict[str, object]] = {}
        for active_val, suffix in (("false", ""), ("true", "_active")):
            model = f"{NS}:block/{c}_oven{suffix}"
            for facing, y_rot in rotations.items():
                entry: dict[str, object] = {"model": model}
                if y_rot is not None:
                    entry["y"] = y_rot
                variants[f"active={active_val},facing={facing}"] = entry
        write_json(MOD_DIR / "assets" / NS / "blockstates" / f"{c}_oven.json", {"variants": variants})
    return len(DYE_COLORS)


def write_item_def(item_id: str) -> None:
    """Clean-room Horizon 26.4.1 item model definition pointing at the jar model id."""
    write_json(
        MOD_DIR / "assets" / NS / "items" / f"{item_id}.json",
        {"model": {"type": "minecraft:model", "model": f"{NS}:item/{item_id}"}},
    )


def write_block(block_id: str, spec: dict) -> None:
    write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{block_id}.json", spec)
    write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{block_id}.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{block_id}"}],
                }
            ],
            "random_sequence": f"{NS}:blocks/{block_id}",
        },
    )
    write_item_def(block_id)


def shaped(name: str, pattern: list[str], key: dict[str, str], result_id: str, count: int = 1, category: str = "misc") -> None:
    res = {"id": result_id} if count == 1 else {"id": result_id, "count": count}
    write_json(
        MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": category,
            "pattern": pattern,
            "key": key,
            "result": res,
        },
    )


def shapeless(name: str, ingredients: list[str], result_id: str, count: int = 1, category: str = "misc") -> None:
    res = {"id": result_id} if count == 1 else {"id": result_id, "count": count}
    write_json(
        MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
        {
            "type": "minecraft:crafting_shapeless",
            "category": category,
            "ingredients": ingredients,
            "result": res,
        },
    )


def smelting(name: str, ingredient: str, result_id: str, xp: float = 0.15, cookingtime: int = 200) -> None:
    write_json(
        MOD_DIR / "data" / NS / "recipe" / f"{name}.json",
        {
            "type": "minecraft:smelting",
            "category": "misc",
            "cookingtime": cookingtime,
            "experience": xp,
            "ingredient": ingredient,
            "result": {"id": result_id},
        },
    )


def tag_file(rel: str, values: list[str]) -> None:
    write_json(MOD_DIR / "data" / rel, {"values": values})


def block_spec(
    template: str,
    sounds: str,
    hardness: float,
    resistance: float,
    *,
    occludes: bool = True,
    state_properties: dict | None = None,
    default_state: dict | None = None,
    shapes: dict | None = None,
) -> dict:
    spec: dict = {
        "template": template,
        "item": True,
        "properties": {
            "hardness": hardness,
            "explosion_resistance": resistance,
            "sounds": sounds,
            "occludes": occludes,
        },
    }
    if state_properties:
        spec["state_properties"] = state_properties
    if default_state:
        spec["default_state"] = default_state
    if shapes:
        spec["shapes"] = shapes
    return spec


def build_blocks() -> tuple[list[str], list[str], list[str]]:
    all_blocks: list[str] = []
    axe_blocks: list[str] = []
    pickaxe_blocks: list[str] = []

    def add(block_id: str, spec: dict, tool: str = "pickaxe") -> None:
        write_block(block_id, spec)
        all_blocks.append(f"{NS}:{block_id}")
        if tool == "axe":
            axe_blocks.append(f"{NS}:{block_id}")
        else:
            pickaxe_blocks.append(f"{NS}:{block_id}")

    # Non-dyed utility / decor blocks (7)
    add(
        "tool_rack",
        block_spec(
            "minecraft:oak_planks",
            "minecraft:oak_planks",
            2.0,
            3.0,
            occludes=False,
            state_properties={"facing": FACING_PROP},
            default_state={"facing": "north"},
            shapes={"default": [[0.0, 0.375, 0.0, 1.0, 0.875, 1.0]]},
        ),
        tool="axe",
    )
    add(
        "spice_rack",
        block_spec(
            "minecraft:oak_planks",
            "minecraft:oak_planks",
            2.0,
            3.0,
            occludes=False,
            state_properties={"facing": FACING_PROP},
            default_state={"facing": "north"},
            shapes={"default": [[0.0, 0.125, 0.0, 1.0, 0.875, 1.0]]},
        ),
        tool="axe",
    )
    add(
        "fruit_basket",
        block_spec(
            "minecraft:oak_planks",
            "minecraft:oak_planks",
            1.5,
            2.5,
            occludes=False,
            state_properties={"facing": FACING_PROP},
            default_state={"facing": "north"},
            shapes={"default": [[0.125, 0.0, 0.125, 0.875, 0.375, 0.875]]},
        ),
        tool="axe",
    )
    add(
        "cutting_board",
        block_spec(
            "minecraft:oak_planks",
            "minecraft:oak_planks",
            1.5,
            2.5,
            occludes=False,
            state_properties={"facing": FACING_PROP},
            default_state={"facing": "north"},
            shapes={"default": [[0.125, 0.0, 0.125, 0.875, 0.0625, 0.875]]},
        ),
        tool="axe",
    )
    add(
        "toaster",
        block_spec(
            "minecraft:iron_block",
            "minecraft:iron_block",
            2.5,
            4.0,
            occludes=False,
            state_properties={"facing": FACING_PROP, "active": {"type": "boolean"}},
            default_state={"facing": "north", "active": "false"},
            shapes={"default": [[0.25, 0.0, 0.25, 0.75, 0.4375, 0.75]]},
        ),
    )
    add(
        "milk_jar",
        block_spec(
            "minecraft:glass",
            "minecraft:glass",
            0.5,
            0.5,
            occludes=False,
            state_properties={"facing": FACING_PROP},
            default_state={"facing": "north"},
            shapes={"default": [[0.25, 0.0, 0.25, 0.75, 0.75, 0.75]]},
        ),
    )
    add(
        "cow_jar",
        block_spec(
            "minecraft:glass",
            "minecraft:glass",
            0.8,
            1.0,
            occludes=False,
            state_properties={"facing": FACING_PROP},
            default_state={"facing": "north"},
            shapes={"default": [[0.25, 0.0, 0.25, 0.75, 0.75, 0.75]]},
        ),
    )

    # Undyed + 16 colors (5 * 17 = 85 blocks)
    for prefix in [""] + [f"{c}_" for c in DYE_COLORS]:
        add(
            f"{prefix}cooking_table",
            block_spec(
                "minecraft:stone",
                "minecraft:stone",
                2.5,
                6.0,
                state_properties={"facing": FACING_PROP},
                default_state={"facing": "north"},
            ),
        )
        add(
            f"{prefix}counter",
            block_spec(
                "minecraft:stone",
                "minecraft:stone",
                2.5,
                6.0,
                state_properties={"facing": FACING_PROP},
                default_state={"facing": "north"},
            ),
        )
        add(
            f"{prefix}cabinet",
            block_spec(
                "minecraft:stone",
                "minecraft:stone",
                2.5,
                6.0,
                state_properties={"facing": FACING_PROP},
                default_state={"facing": "north"},
            ),
        )
        add(
            f"{prefix}connector",
            block_spec(
                "minecraft:oak_stairs",
                "minecraft:stone",
                2.0,
                5.0,
                occludes=False,
            ),
        )
        add(
            f"{prefix}sink",
            block_spec(
                "minecraft:stone",
                "minecraft:stone",
                2.5,
                6.0,
                state_properties={"facing": FACING_PROP, "flipped": {"type": "boolean"}},
                default_state={"facing": "north", "flipped": "false"},
            ),
        )

    # 16 dye colors only (3 * 16 = 48 blocks)
    for c in DYE_COLORS:
        add(
            f"{c}_fridge",
            block_spec(
                "minecraft:iron_block",
                "minecraft:iron_block",
                3.0,
                6.0,
                state_properties={
                    "facing": FACING_PROP,
                    "model": {"type": "enum", "values": ["small", "large_lower", "large_upper"]},
                },
                default_state={"facing": "north", "model": "small"},
            ),
        )
        add(
            f"{c}_oven",
            block_spec(
                "minecraft:iron_block",
                "minecraft:iron_block",
                3.5,
                6.0,
                state_properties={"facing": FACING_PROP, "active": {"type": "boolean"}},
                default_state={"facing": "north", "active": "false"},
            ),
        )
        add(
            f"{c}_kitchen_floor",
            block_spec(
                "minecraft:white_terracotta",
                "minecraft:stone",
                1.5,
                4.2,
            ),
        )

    return all_blocks, axe_blocks, pickaxe_blocks


def build_items() -> list[str]:
    out = []
    for item_id, template in STANDALONE_ITEMS:
        write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json",
            {"template": template, "max_stack_size": 1 if "book" in item_id or "edition" in item_id else 64},
        )
        write_item_def(item_id)
        out.append(f"{NS}:{item_id}")
    return out


def build_tags(axe_blocks: list[str], pickaxe_blocks: list[str]) -> None:
    cooking_tables = [f"{NS}:cooking_table"] + [f"{NS}:{c}_cooking_table" for c in DYE_COLORS]
    counters = [f"{NS}:counter"] + [f"{NS}:{c}_counter" for c in DYE_COLORS]
    cabinets = [f"{NS}:cabinet"] + [f"{NS}:{c}_cabinet" for c in DYE_COLORS]
    connectors = [f"{NS}:connector"] + [f"{NS}:{c}_connector" for c in DYE_COLORS]
    sinks = [f"{NS}:sink"] + [f"{NS}:{c}_sink" for c in DYE_COLORS]
    fridges = [f"{NS}:{c}_fridge" for c in DYE_COLORS]
    ovens = [f"{NS}:{c}_oven" for c in DYE_COLORS]
    floors = [f"{NS}:{c}_kitchen_floor" for c in DYE_COLORS]

    tag_file(f"{NS}/tags/block/cooking_tables.json", cooking_tables)
    tag_file(f"{NS}/tags/block/counters.json", counters)
    tag_file(f"{NS}/tags/block/cabinets.json", cabinets)
    tag_file(f"{NS}/tags/block/connectors.json", connectors)
    tag_file(f"{NS}/tags/block/sinks.json", sinks)
    tag_file(f"{NS}/tags/block/fridges.json", fridges)
    tag_file(f"{NS}/tags/block/ovens.json", ovens)
    tag_file(f"{NS}/tags/block/kitchen_floors.json", floors)
    tag_file(f"{NS}/tags/block/kitchen_connectors.json", connectors + floors)
    tag_file(
        f"{NS}/tags/block/kitchen_item_providers.json",
        counters + cabinets + fridges + sinks + [
            f"{NS}:tool_rack",
            f"{NS}:spice_rack",
            f"{NS}:fruit_basket",
            f"{NS}:cutting_board",
            f"{NS}:milk_jar",
            f"{NS}:cow_jar",
        ],
    )
    tag_file(f"{NS}/tags/block/kitchen_item_processors.json", ovens + [f"{NS}:toaster"])
    tag_file("minecraft/tags/block/mineable/axe.json", axe_blocks)
    tag_file("minecraft/tags/block/mineable/pickaxe.json", pickaxe_blocks)

    # Item tags for dyeing / undyeing recipes
    for name, members in [
        ("cooking_tables", cooking_tables),
        ("counters", counters),
        ("cabinets", cabinets),
        ("connectors", connectors),
        ("sinks", sinks),
        ("fridges", fridges),
        ("ovens", ovens),
        ("kitchen_floors", floors),
        ("dyed_cooking_tables", [f"{NS}:{c}_cooking_table" for c in DYE_COLORS]),
        ("dyed_counters", [f"{NS}:{c}_counter" for c in DYE_COLORS]),
        ("dyed_cabinets", [f"{NS}:{c}_cabinet" for c in DYE_COLORS]),
        ("dyed_connectors", [f"{NS}:{c}_connector" for c in DYE_COLORS]),
        ("dyed_sinks", [f"{NS}:{c}_sink" for c in DYE_COLORS]),
        ("dyed_fridges", fridges),
        ("dyed_ovens", ovens),
    ]:
        tag_file(f"{NS}/tags/item/{name}.json", members)

    tag_file(f"{NS}/tags/entity_type/cows.json", ["minecraft:cow", "minecraft:mooshroom"])
    tag_file(f"{NS}/tags/item/milk.json", ["minecraft:milk_bucket"])
    tag_file(f"{NS}/tags/item/water.json", ["minecraft:water_bucket"])
    tag_file(f"{NS}/tags/item/utensils.json", ["minecraft:bucket"])


def build_recipes() -> int:
    count = 0

    def s(*args, **kwargs):
        nonlocal count
        shaped(*args, **kwargs)
        count += 1

    def sl(*args, **kwargs):
        nonlocal count
        shapeless(*args, **kwargs)
        count += 1

    def sm(*args, **kwargs):
        nonlocal count
        smelting(*args, **kwargs)
        count += 1

    # Books (matched to CFB 21.1.24 recipes)
    sl("no_filter_edition", [f"{NS}:recipe_book"], f"{NS}:no_filter_edition")
    sm("recipe_book", "minecraft:book", f"{NS}:recipe_book", xp=0.15, cookingtime=200)
    sm("recipe_book_from_smelting_no_filter_edition", f"{NS}:no_filter_edition", f"{NS}:recipe_book", xp=0.0, cookingtime=200)
    s("crafting_book", [" D ", "CBC", " D "], {"D": "minecraft:diamond_block", "C": "minecraft:crafting_table", "B": f"{NS}:recipe_book"}, f"{NS}:crafting_book")

    # Core blocks (matched to CFB 21.1.24 recipes using vanilla items/tags)
    s("cooking_table", ["SSS", "CBC", "CCC"], {"S": "minecraft:stone", "C": "minecraft:terracotta", "B": f"{NS}:crafting_book"}, f"{NS}:cooking_table", category="building")
    s("sink", ["III", "CBC", "CCC"], {"I": "minecraft:iron_ingot", "C": "minecraft:terracotta", "B": "minecraft:water_bucket"}, f"{NS}:sink", category="building")
    s("counter", ["SSS", "CBC", "CCC"], {"S": "minecraft:stone", "C": "minecraft:terracotta", "B": "minecraft:chest"}, f"{NS}:counter", category="building")
    s("cabinet", ["CCC", "CBC"], {"C": "minecraft:terracotta", "B": "minecraft:chest"}, f"{NS}:cabinet", category="building")
    s("connector", ["SSS", "CCC", "CCC"], {"S": "minecraft:stone", "C": "minecraft:terracotta"}, f"{NS}:connector", count=1, category="building")
    sl("white_fridge", ["minecraft:chest", "minecraft:iron_door"], f"{NS}:white_fridge", category="building")
    s("white_oven", ["GGG", "IFI", "III"], {"G": "minecraft:black_stained_glass", "I": "minecraft:iron_ingot", "F": "minecraft:furnace"}, f"{NS}:white_oven", category="building")
    s("toaster", ["  B", "IDI", "ILI"], {"B": "minecraft:stone_button", "I": "minecraft:iron_ingot", "D": "minecraft:iron_trapdoor", "L": "minecraft:lava_bucket"}, f"{NS}:toaster")
    s("milk_jar", ["GPG", "GMG", "GGG"], {"G": "minecraft:glass", "P": "#minecraft:planks", "M": "minecraft:milk_bucket"}, f"{NS}:milk_jar")
    s("tool_rack", ["SSS", "I I"], {"S": "#minecraft:wooden_slabs", "I": "minecraft:iron_nugget"}, f"{NS}:tool_rack")
    s("spice_rack", ["SS"], {"S": "#minecraft:wooden_slabs"}, f"{NS}:spice_rack")
    s("fruit_basket", ["SPS"], {"S": "#minecraft:wooden_slabs", "P": "#minecraft:wooden_pressure_plates"}, f"{NS}:fruit_basket")
    s("cutting_board", ["A", "S"], {"A": "minecraft:iron_axe", "S": "#minecraft:wooden_slabs"}, f"{NS}:cutting_board")

    # Upgrades (matched to CFB 21.1.24 recipes)
    s("heating_unit", ["NNN", "ICI"], {"N": "minecraft:iron_nugget", "I": "minecraft:iron_ingot", "C": "minecraft:comparator"}, f"{NS}:heating_unit")
    s("ice_unit", ["SSS", "ICI"], {"S": "minecraft:snowball", "I": "minecraft:iron_ingot", "C": "minecraft:comparator"}, f"{NS}:ice_unit")
    s("preservation_chamber", ["RRR", "ICI"], {"R": "minecraft:redstone", "I": "minecraft:iron_ingot", "C": "minecraft:comparator"}, f"{NS}:preservation_chamber")

    # Kitchen floors (matched to CFB 21.1.24 recipes)
    s("kitchen_floor_from_concrete", ["BW", "WB"], {"B": "minecraft:white_concrete", "W": "minecraft:black_concrete"}, f"{NS}:white_kitchen_floor", count=4, category="building")
    s("white_kitchen_floor", ["BW", "WB"], {"B": "minecraft:coal_block", "W": "minecraft:quartz_block"}, f"{NS}:white_kitchen_floor", count=12, category="building")
    for c in DYE_COLORS:
        if c == "white":
            continue
        s(f"{c}_kitchen_floor", ["FFF", "FDF", "FFF"], {"D": f"minecraft:{c}_dye", "F": f"{NS}:white_kitchen_floor"}, f"{NS}:{c}_kitchen_floor", count=8, category="building")

    # Dye recipes (16 colors x 7 families)
    families = [
        ("cooking_table", "cooking_tables"),
        ("counter", "counters"),
        ("cabinet", "cabinets"),
        ("connector", "connectors"),
        ("sink", "sinks"),
        ("fridge", "fridges"),
        ("oven", "ovens"),
    ]
    for c in DYE_COLORS:
        for base, tag_name in families:
            sl(f"dye_{c}_{base}", [f"#{NS}:{tag_name}", f"minecraft:{c}_dye"], f"{NS}:{c}_{base}", category="building")

    # Remove-dye recipes (5 undyeable families, bone_meal per CFB 21.1.24)
    for base, tag_name in [
        ("cooking_table", "dyed_cooking_tables"),
        ("counter", "dyed_counters"),
        ("cabinet", "dyed_cabinets"),
        ("connector", "dyed_connectors"),
        ("sink", "dyed_sinks"),
    ]:
        sl(f"remove_dye_from_{base}", [f"#{NS}:{tag_name}", "minecraft:bone_meal"], f"{NS}:{base}", category="building")

    return count


def main() -> None:
    # Clean generated subdirectories so stale files never linger
    for sub in [
        MOD_DIR / "data" / NS,
        MOD_DIR / "data" / "minecraft",
        MOD_DIR / "assets" / NS,
    ]:
        if sub.exists():
            shutil.rmtree(sub)

    all_blocks, axe_blocks, pickaxe_blocks = build_blocks()
    all_items = build_items()
    build_tags(axe_blocks, pickaxe_blocks)
    recipe_count = build_recipes()
    placeholder_count = build_parent_placeholder_textures()
    oven_override_count = build_oven_blockstate_overrides()

    # Creative tab containing all 146 mod items
    write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": "itemGroup.cookingforblockheads.cookingforblockheads",
            "icon": f"{NS}:recipe_book",
            "items": all_items + all_blocks,
        },
    )

    print(
        f"[ARR_CLEAN_ROOM] blocks={len(all_blocks)} items={len(all_items)} "
        f"recipes={recipe_count} item_defs={len(all_blocks) + len(all_items)} "
        f"placeholders={placeholder_count} oven_bs_fixes={oven_override_count}"
    )


if __name__ == "__main__":
    main()
