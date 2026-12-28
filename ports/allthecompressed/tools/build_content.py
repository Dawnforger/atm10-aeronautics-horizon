#!/usr/bin/env python3
"""Generate mod/assets and mod/data for AllTheCompressed from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (upstream license: MIT, author: Pdiddy973).

What this script does:
- Extracts all assets from `assets/allthecompressed/` (blockstates, models, textures, lang)
  and generates Horizon 26.4.1 `assets/allthecompressed/items/<id>.json` item definitions
  for all 1,794 blocks.
- Generates `data/allthecompressed/horizon/block/<id>.json` for all 1,794 blocks
  (3 base blocks + 199 families x 9 tiers):
  - 92 vanilla parent families inherit exact properties from single-state safe vanilla
    templates (logs/pillars, falling blocks, snowy grass/dirt, oxidizing copper, and
    deepslate use single-state templates with matching hardness, resistance, sounds,
    map_color, and requires_tool so `variants: {"": ...}` blockstates load cleanly).
  - 3 self base blocks (`flint_block`, `blaze_rod_block`, `antimatter_block`) and their
    9x tiers match `ModRegistry.java` map colors.
  - 104 modded parent families use `OverlayEntry.java`'s `defaultProperties`
    (`MapColor.METAL`, `strength(1.0F)`, `sounds: "minecraft:stone"`).
  - `blaze_rod_block`..`5x` and `coal_block_1x`..`5x` carry MC 26.4.1
    `minecraft:cooking_fuel` components matching `data/neoforge/data_maps/item/furnace_fuels.json`.
- Converts all 3,588 shaped/shapeless crafting recipes from 1.21.1 `{"item": ...}`
  ingredients to Horizon 26.4.1 bare-string ingredients, strips self
  `mod_loaded: allthecompressed` conditions, preserves foreign `mod_loaded` conditions
  so modded families activate automatically when their parent mods are present, and skips
  the 16 `powah:energizing` recipes (unsupported recipe type until Powah is ported).
- Extracts & Horizon-normalizes all 1,794 block loot tables, 9 item tags, 11 minecraft
  block tags, and 3,588 recipe advancements.
- Emits `data/allthecompressed/horizon/creative_tab/allthecompressed.json`.
- Writes upstream MIT attribution note (`UPSTREAM-NOTICE.txt`) since the jar omits a LICENSE file.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/allthecompressed-1.21.1-4.4.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MOD_ID = "allthecompressed"
NAMESPACES = [MOD_ID]

# Exact furnace fuel burn times from `data/neoforge/data_maps/item/furnace_fuels.json`.
# All values fit in signed i32 (max 1,417,176,000 <= 2,147,483,647).
FURNACE_FUELS: dict[str, int] = {
    "blaze_rod_block": 24_000,
    "blaze_rod_block_1x": 216_000,
    "blaze_rod_block_2x": 1_944_000,
    "blaze_rod_block_3x": 17_496_000,
    "blaze_rod_block_4x": 157_464_000,
    "blaze_rod_block_5x": 1_417_176_000,
    "coal_block_1x": 144_000,
    "coal_block_2x": 1_296_000,
    "coal_block_3x": 11_664_000,
    "coal_block_4x": 104_976_000,
    "coal_block_5x": 944_784_000,
}

# Exact vanilla MapColor ids used by ModRegistry.java / OverlayEntry.java.
MAP_COLOR_GRASS = 1
MAP_COLOR_SAND = 2
MAP_COLOR_METAL = 6
MAP_COLOR_STONE = 11
MAP_COLOR_COLOR_ORANGE = 15
MAP_COLOR_COLOR_YELLOW = 18
MAP_COLOR_COLOR_PURPLE = 24
MAP_COLOR_GOLD = 30
MAP_COLOR_PODZOL = 34

# Base blocks registered directly in ModRegistry.java (plain Block with MapColor, default stone props).
BASE_BLOCK_DECLS: dict[str, dict] = {
    "flint_block": {
        "template": "minecraft:stone",
        "properties": {"map_color": MAP_COLOR_STONE, "sounds": "minecraft:stone"},
    },
    "blaze_rod_block": {
        "template": "minecraft:stone",
        "properties": {"map_color": MAP_COLOR_GOLD, "sounds": "minecraft:stone"},
    },
    "antimatter_block": {
        "template": "minecraft:stone",
        "properties": {"map_color": MAP_COLOR_COLOR_PURPLE, "sounds": "minecraft:stone"},
    },
}

# Vanilla parent blocks that have extra blockstate properties (axis/snowy), falling physics,
# or random oxidation — mapped to single-state safe templates while preserving exact sounds,
# hardness, resistance, map_color, tool requirement, and lava flammability.
SPECIAL_VANILLA_DECLS: dict[str, dict] = {
    "minecraft:acacia_log": {
        "template": "minecraft:acacia_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:acacia_log",
            "ignited_by_lava": True,
        },
    },
    "minecraft:birch_log": {
        "template": "minecraft:birch_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:birch_log",
            "ignited_by_lava": True,
        },
    },
    "minecraft:cherry_log": {
        "template": "minecraft:cherry_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:cherry_log",
            "ignited_by_lava": True,
        },
    },
    "minecraft:dark_oak_log": {
        "template": "minecraft:dark_oak_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:dark_oak_log",
            "ignited_by_lava": True,
        },
    },
    "minecraft:jungle_log": {
        "template": "minecraft:jungle_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:jungle_log",
            "ignited_by_lava": True,
        },
    },
    "minecraft:mangrove_log": {
        "template": "minecraft:mangrove_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:mangrove_log",
            "ignited_by_lava": True,
        },
    },
    "minecraft:oak_log": {
        "template": "minecraft:oak_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:oak_log",
            "ignited_by_lava": True,
        },
    },
    "minecraft:spruce_log": {
        "template": "minecraft:spruce_planks",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:spruce_log",
            "ignited_by_lava": True,
        },
    },
    "minecraft:basalt": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 1.25,
            "explosion_resistance": 4.2,
            "sounds": "minecraft:basalt",
            "requires_tool": True,
        },
    },
    "minecraft:bone_block": {
        "template": "minecraft:stone",
        "properties": {
            "hardness": 2.0,
            "explosion_resistance": 2.0,
            "sounds": "minecraft:bone_block",
            "map_color": MAP_COLOR_SAND,
            "requires_tool": True,
        },
    },
    "minecraft:deepslate": {
        "template": "minecraft:cobbled_deepslate",
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:deepslate",
            "requires_tool": True,
        },
    },
    "minecraft:hay_block": {
        "template": "minecraft:dirt",
        "properties": {
            "hardness": 0.5,
            "explosion_resistance": 0.5,
            "sounds": "minecraft:hay_block",
            "map_color": MAP_COLOR_COLOR_YELLOW,
            "ignited_by_lava": True,
        },
    },
    "minecraft:sand": {
        "template": "minecraft:dirt",
        "properties": {
            "hardness": 0.5,
            "explosion_resistance": 0.5,
            "sounds": "minecraft:sand",
            "map_color": MAP_COLOR_SAND,
        },
    },
    "minecraft:red_sand": {
        "template": "minecraft:dirt",
        "properties": {
            "hardness": 0.5,
            "explosion_resistance": 0.5,
            "sounds": "minecraft:red_sand",
            "map_color": MAP_COLOR_COLOR_ORANGE,
        },
    },
    "minecraft:gravel": {
        "template": "minecraft:dirt",
        "properties": {
            "hardness": 0.6,
            "explosion_resistance": 0.6,
            "sounds": "minecraft:gravel",
            "map_color": MAP_COLOR_STONE,
        },
    },
    "minecraft:grass_block": {
        "template": "minecraft:dirt",
        "properties": {
            "hardness": 0.6,
            "explosion_resistance": 0.6,
            "sounds": "minecraft:grass_block",
            "map_color": MAP_COLOR_GRASS,
        },
    },
    "minecraft:mycelium": {
        "template": "minecraft:dirt",
        "properties": {
            "hardness": 0.6,
            "explosion_resistance": 0.6,
            "sounds": "minecraft:mycelium",
            "map_color": MAP_COLOR_COLOR_PURPLE,
        },
    },
    "minecraft:podzol": {
        "template": "minecraft:dirt",
        "properties": {
            "hardness": 0.5,
            "explosion_resistance": 0.5,
            "sounds": "minecraft:podzol",
            "map_color": MAP_COLOR_PODZOL,
        },
    },
    "minecraft:copper_block": {
        "template": "minecraft:waxed_copper_block",
    },
}

# OverlayEntry.defaultProperties fallback for parent blocks from mods not bundled in Horizon.
MODDED_FALLBACK_DECL: dict = {
    "template": "minecraft:iron_block",
    "properties": {
        "hardness": 1.0,
        "explosion_resistance": 1.0,
        "map_color": MAP_COLOR_METAL,
        "sounds": "minecraft:stone",
    },
}


def convert_ingredient_26(val: object) -> object:
    """Convert a 1.21.1 recipe ingredient object to Horizon 26.4.1 bare string syntax."""
    if isinstance(val, str):
        return val
    if isinstance(val, dict):
        if "item" in val and isinstance(val["item"], str):
            return val["item"]
        if "tag" in val and isinstance(val["tag"], str):
            return f"#{val['tag']}"
    if isinstance(val, list):
        return [convert_ingredient_26(x) for x in val]
    return val


def filter_self_conditions(obj: dict) -> dict:
    """Remove redundant `mod_loaded: allthecompressed` conditions while keeping foreign ones."""
    conds = obj.get("neoforge:conditions")
    if not isinstance(conds, list):
        return obj
    kept = [
        c
        for c in conds
        if not (
            isinstance(c, dict)
            and c.get("type") in ("neoforge:mod_loaded", "forge:mod_loaded")
            and c.get("modid") == MOD_ID
        )
    ]
    out = dict(obj)
    if kept:
        out["neoforge:conditions"] = kept
    else:
        out.pop("neoforge:conditions", None)
    return out


def make_block_decl(block_name: str, parent_id: str | None) -> dict:
    """Build the Horizon `data/allthecompressed/horizon/block/<name>.json` declaration."""
    if block_name in BASE_BLOCK_DECLS:
        base = BASE_BLOCK_DECLS[block_name]
    elif parent_id is None:
        base = MODDED_FALLBACK_DECL
    elif parent_id.startswith(f"{MOD_ID}:"):
        self_base = parent_id.split(":", 1)[1]
        base = BASE_BLOCK_DECLS.get(self_base, MODDED_FALLBACK_DECL)
    elif parent_id in SPECIAL_VANILLA_DECLS:
        base = SPECIAL_VANILLA_DECLS[parent_id]
    elif parent_id.startswith("minecraft:"):
        base = {"template": parent_id}
    else:
        base = MODDED_FALLBACK_DECL

    decl = json.loads(json.dumps(base))
    if block_name in FURNACE_FUELS:
        decl.setdefault("components", {})["minecraft:cooking_fuel"] = {
            "burn_time": FURNACE_FUELS[block_name],
            "speed_multiplier": 1.0,
        }
    return decl


def parse_family_and_tier(name: str) -> tuple[str, int]:
    if len(name) >= 3 and name[-3] == "_" and name[-2].isdigit() and name[-1] == "x":
        tier = int(name[-2])
        if 1 <= tier <= 9:
            return name[:-3], tier
    return name, 0


def clean_generated_dirs() -> None:
    for rel in (
        f"assets/{MOD_ID}",
        f"data/{MOD_ID}",
        "data/minecraft",
    ):
        target = MOD_DIR / rel
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def write_attribution() -> None:
    copied = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    if not copied:
        notice = PORT_DIR / "UPSTREAM-ATTRIBUTION.md"
        notice.write_text(
            "# Upstream Attribution — AllTheCompressed\n\n"
            "- **Mod:** AllTheCompressed (`allthecompressed`) 4.4.0 for NeoForge 1.21.1\n"
            "- **Author:** Pdiddy973\n"
            "- **License:** MIT (declared in `META-INF/neoforge.mods.toml`; no standalone LICENSE file in jar)\n"
            "- **Source jar:** `allthecompressed-1.21.1-4.4.0.jar`\n"
            "- **Extracted assets:** `assets/allthecompressed/` (blockstates, models, textures, lang)\n"
            "- **Converted data:** `data/allthecompressed/` and `data/minecraft/tags/block/`\n",
            encoding="utf-8",
        )


def main() -> None:
    clean_generated_dirs()
    write_attribution()

    stats = {
        "assets": 0,
        "item_defs": 0,
        "blocks": 0,
        "recipes": 0,
        "recipes_skipped_powah": 0,
        "loot_tables": 0,
        "tags": 0,
        "advancements": 0,
    }

    family_parents: dict[str, str] = {}
    all_block_names: list[str] = []

    with zipfile.ZipFile(JAR_PATH) as z:
        names = sorted(z.namelist())

        # 1. Extract all mod assets (blockstates, models, textures, lang).
        for name in names:
            if name.startswith(f"assets/{MOD_ID}/") and not name.endswith("/"):
                dest = MOD_DIR / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(z.read(name))
                stats["assets"] += 1
                if name.startswith(f"assets/{MOD_ID}/blockstates/") and name.endswith(".json"):
                    all_block_names.append(Path(name).stem)

        # 2. Discover exact parent block id for every compressed family from its `_1x` compress recipe.
        for name in names:
            if name.startswith(f"data/{MOD_ID}/recipe/compress/") and name.endswith("_1x.json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                parent_id = obj.get("key", {}).get("#", {}).get("item")
                if isinstance(parent_id, str):
                    family = Path(name).stem[:-3]
                    family_parents[family] = parent_id

        # 3. Emit Horizon 26.4.1 item definitions (`assets/allthecompressed/items/<id>.json`)
        #    and block declarations (`data/allthecompressed/horizon/block/<id>.json`).
        for bname in sorted(all_block_names):
            cc.write_item_definition(MOD_DIR, MOD_ID, bname, f"{MOD_ID}:block/{bname}")
            stats["item_defs"] += 1

            family, tier = parse_family_and_tier(bname)
            parent_id = None if tier == 0 else family_parents.get(family)
            decl = make_block_decl(bname, parent_id)
            cc.write_json(MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{bname}.json", decl)
            stats["blocks"] += 1

        # 4. Convert recipes, loot tables, tags, and advancements.
        for name in names:
            if name.endswith("/") or not name.startswith("data/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns not in (MOD_ID, "minecraft"):
                continue
            if ns == "minecraft" and folder != "tags":
                continue

            if folder == "recipe" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                rtype = obj.get("type", "")
                if rtype == "powah:energizing":
                    stats["recipes_skipped_powah"] += 1
                    continue
                obj = filter_self_conditions(obj)
                if rtype == "minecraft:crafting_shaped" and isinstance(obj.get("key"), dict):
                    obj["key"] = {k: convert_ingredient_26(v) for k, v in obj["key"].items()}
                elif rtype == "minecraft:crafting_shapeless" and isinstance(obj.get("ingredients"), list):
                    obj["ingredients"] = [convert_ingredient_26(v) for v in obj["ingredients"]]
                cc.write_json(MOD_DIR / name, obj)
                stats["recipes"] += 1

            elif folder == "loot_table" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                obj = cc.convert_loot_table(obj)
                cc.write_json(MOD_DIR / name, obj)
                stats["loot_tables"] += 1

            elif folder == "tags" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                stats["tags"] += 1

            elif folder == "advancement" and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                obj = filter_self_conditions(obj)
                cc.write_json(MOD_DIR / name, obj)
                stats["advancements"] += 1

    # 5. Creative tab ordering: base blocks first, then families grouped by name and tier 1x..9x.
    def tab_sort_key(bname: str) -> tuple[int, str, int]:
        family, tier = parse_family_and_tier(bname)
        return (0 if tier == 0 else 1, family, tier)

    tab_items = [f"{MOD_ID}:{b}" for b in sorted(all_block_names, key=tab_sort_key)]
    cc.write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / f"{MOD_ID}.json",
        {
            "title": f"itemGroup.{MOD_ID}",
            "icon": f"{MOD_ID}:cobblestone_9x",
            "items": tab_items,
        },
    )

    print(f"[PERMISSIVE_EXTRACT] allthecompressed built: {stats}")


if __name__ == "__main__":
    main()
