#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data for Everything is Copper.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into mod/.
- Wires the player's local jar via `[[jar]]` with `--take assets/everythingcopper`
  (client-only passive asset layer; servers and headless runs never require the jar).
- Generates clean-room Horizon 26.4.1 data (damage types, tags, loot tables, recipes).
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/everythingcopper-1.21.1-2.4.5.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "everythingcopper"

STATES = ["", "exposed_", "weathered_", "oxidized_"]
FAMILIES = [
    "copper_bars",
    "copper_pressure_plate",
    "copper_hopper",
    "copper_lantern",
    "copper_soul_lantern",
    "copper_anvil",
    "chipped_copper_anvil",
    "damaged_copper_anvil",
    "copper_chain",
    "copper_rail",
    "copper_ladder",
    "copper_button",
]


def block_path(family: str, state: str, waxed: bool) -> str:
    wax = "waxed_" if waxed else ""
    if family.startswith("chipped_"):
        return f"{wax}chipped_{state}{family[len('chipped_'):]}"
    if family.startswith("damaged_"):
        return f"{wax}damaged_{state}{family[len('damaged_'):]}"
    return f"{wax}{state}{family}"


def all_block_paths() -> list[str]:
    out = ["weathering_station"]
    for fam in FAMILIES:
        for waxed in (False, True):
            for st in STATES:
                out.append(block_path(fam, st, waxed))
    return out


def family_ids(families: list[str]) -> list[str]:
    out = []
    for fam in families:
        for waxed in (False, True):
            for st in STATES:
                out.append(f"{NS}:{block_path(fam, st, waxed)}")
    return out


def ensure_use_jar() -> None:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        print("[ARR] [[jar]] already wired in horizon-mod.toml")
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar missing at {JAR_PATH}; skipping use-jar")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/everythingcopper"])
    print("[ARR] Wired [[jar]] with --take assets/everythingcopper")


def write_damage_types() -> int:
    count = 0
    for suffix in ("", "1", "2", "3"):
        name = f"copper_poisoning{suffix}"
        cc.write_json(
            MOD_DIR / "data" / NS / "damage_type" / f"{name}.json",
            {
                "exhaustion": 0.0,
                "message_id": f"{NS}.{name}",
                "scaling": "when_caused_by_living_non_player",
            },
        )
        count += 1
    return count


def write_tags() -> int:
    tags: dict[Path, dict] = {
        MOD_DIR / "data" / NS / "tags" / "item" / "waxing_items.json": {
            "replace": False,
            "values": [
                "minecraft:honeycomb",
                {"id": "productivebees:wax", "required": False},
            ],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "nuggets.json": {
            "replace": False,
            "values": ["#c:nuggets/copper"],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "nuggets" / "copper.json": {
            "replace": False,
            "values": [f"{NS}:copper_nugget"],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "tools" / "melee_weapon.json": {
            "replace": False,
            "values": [f"{NS}:copper_sword"],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "tools" / "mining_tool.json": {
            "replace": False,
            "values": [f"{NS}:copper_pickaxe"],
        },
        MOD_DIR / "data" / "c" / "tags" / "item" / "tools" / "shear.json": {
            "replace": False,
            "values": [f"{NS}:copper_shears"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "anvil.json": {
            "replace": False,
            "values": family_ids(["copper_anvil", "chipped_copper_anvil", "damaged_copper_anvil"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "climbable.json": {
            "replace": False,
            "values": family_ids(["copper_ladder"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "pressure_plates.json": {
            "replace": False,
            "values": family_ids(["copper_pressure_plate"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "rails.json": {
            "replace": False,
            "values": family_ids(["copper_rail"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json": {
            "replace": False,
            "values": [f"{NS}:weathering_station"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json": {
            "replace": False,
            "values": family_ids(FAMILIES),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "anvil.json": {
            "replace": False,
            "values": family_ids(["copper_anvil", "chipped_copper_anvil", "damaged_copper_anvil"]),
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "swords.json": {
            "replace": False,
            "values": [f"{NS}:copper_sword"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "pickaxes.json": {
            "replace": False,
            "values": [f"{NS}:copper_pickaxe"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "axes.json": {
            "replace": False,
            "values": [f"{NS}:copper_axe"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "shovels.json": {
            "replace": False,
            "values": [f"{NS}:copper_shovel"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "hoes.json": {
            "replace": False,
            "values": [f"{NS}:copper_hoe"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "head_armor.json": {
            "replace": False,
            "values": [f"{NS}:copper_helmet"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "chest_armor.json": {
            "replace": False,
            "values": [f"{NS}:copper_chestplate"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "leg_armor.json": {
            "replace": False,
            "values": [f"{NS}:copper_leggings"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "foot_armor.json": {
            "replace": False,
            "values": [f"{NS}:copper_boots"],
        },
        MOD_DIR / "data" / "minecraft" / "tags" / "item" / "trimmable_armor.json": {
            "replace": False,
            "values": [
                f"{NS}:copper_helmet",
                f"{NS}:copper_chestplate",
                f"{NS}:copper_leggings",
                f"{NS}:copper_boots",
            ],
        },
    }
    for path, data in tags.items():
        cc.write_json(path, data)
    return len(tags)


def write_loot_tables() -> int:
    loot_dir = MOD_DIR / "data" / NS / "loot_table" / "blocks"
    count = 0
    for bp in all_block_paths():
        cc.write_json(
            loot_dir / f"{bp}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "bonus_rolls": 0,
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{bp}"}],
                        "conditions": [{"condition": "minecraft:survives_explosion"}],
                    }
                ],
            },
        )
        count += 1
    return count


def shaped(pattern: list[str], key: dict[str, str], result_id: str, count: int = 1, category: str = "misc") -> dict:
    return {
        "type": "minecraft:crafting_shaped",
        "category": category,
        "key": key,
        "pattern": pattern,
        "result": {"id": result_id, "count": count},
    }


def shapeless(ingredients: list[str], result_id: str, count: int = 1, category: str = "misc") -> dict:
    return {
        "type": "minecraft:crafting_shapeless",
        "category": category,
        "ingredients": ingredients,
        "result": {"id": result_id, "count": count},
    }


def write_recipes() -> int:
    rdir = MOD_DIR / "data" / NS / "recipe"
    c = "minecraft:copper_ingot"
    n = f"{NS}:copper_nugget"
    s = "minecraft:stick"
    b = "minecraft:copper_block"
    recipes: dict[str, dict] = {
        "copper_nugget": shapeless([c], n, 9),
        "copper_ingot_from_nuggets": shaped(["###", "###", "###"], {"#": n}, c, 1),
        "copper_sword": shaped(["#", "#", "S"], {"#": c, "S": s}, f"{NS}:copper_sword", 1, "equipment"),
        "copper_shovel": shaped(["#", "S", "S"], {"#": c, "S": s}, f"{NS}:copper_shovel", 1, "equipment"),
        "copper_pickaxe": shaped(["###", " S ", " S "], {"#": c, "S": s}, f"{NS}:copper_pickaxe", 1, "equipment"),
        "copper_axe": shaped(["##", "#S", " S"], {"#": c, "S": s}, f"{NS}:copper_axe", 1, "equipment"),
        "copper_hoe": shaped(["##", " S", " S"], {"#": c, "S": s}, f"{NS}:copper_hoe", 1, "equipment"),
        "copper_helmet": shaped(["###", "# #"], {"#": c}, f"{NS}:copper_helmet", 1, "equipment"),
        "copper_chestplate": shaped(["# #", "###", "###"], {"#": c}, f"{NS}:copper_chestplate", 1, "equipment"),
        "copper_leggings": shaped(["###", "# #", "# #"], {"#": c}, f"{NS}:copper_leggings", 1, "equipment"),
        "copper_boots": shaped(["# #", "# #"], {"#": c}, f"{NS}:copper_boots", 1, "equipment"),
        "copper_shears": shaped([" #", "# "], {"#": c}, f"{NS}:copper_shears", 1, "equipment"),
        "copper_bars": shaped(["###", "###"], {"#": c}, f"{NS}:copper_bars", 16),
        "copper_pressure_plate": shaped(["##"], {"#": c}, f"{NS}:copper_pressure_plate", 1, "redstone"),
        "copper_button": shapeless([c], f"{NS}:copper_button", 1, "redstone"),
        "copper_chain": shaped(["N", "#", "N"], {"N": n, "#": c}, f"{NS}:copper_chain", 1),
        "copper_lantern": shaped(["NNN", "NTN", "NNN"], {"N": n, "T": "minecraft:torch"}, f"{NS}:copper_lantern", 1),
        "copper_soul_lantern": shaped(["NNN", "NTN", "NNN"], {"N": n, "T": "minecraft:soul_torch"}, f"{NS}:copper_soul_lantern", 1),
        "copper_hopper": shaped(["# #", "#C#", " # "], {"#": c, "C": "minecraft:chest"}, f"{NS}:copper_hopper", 1, "redstone"),
        "copper_anvil": shaped(["BBB", " # ", "###"], {"B": b, "#": c}, f"{NS}:copper_anvil", 1),
        "copper_rail": shaped(["# #", "#S#", "# #"], {"#": c, "S": s}, f"{NS}:copper_rail", 16),
        "copper_ladder": shaped(["# #", "###", "# #"], {"#": c}, f"{NS}:copper_ladder", 3),
        "weathering_station": shaped(
            ["# #", "W W", "WWW"],
            {"#": c, "W": "#minecraft:planks"},
            f"{NS}:weathering_station",
            1,
        ),
    }

    # Smelting & blasting copper gear into copper nuggets.
    gear = [
        f"{NS}:copper_pickaxe",
        f"{NS}:copper_shovel",
        f"{NS}:copper_axe",
        f"{NS}:copper_hoe",
        f"{NS}:copper_sword",
        f"{NS}:copper_shears",
        f"{NS}:copper_helmet",
        f"{NS}:copper_chestplate",
        f"{NS}:copper_leggings",
        f"{NS}:copper_boots",
        f"{NS}:copper_horse_armor",
    ]
    recipes["copper_nugget_from_smelting"] = {
        "type": "minecraft:smelting",
        "ingredient": gear,
        "result": {"id": n},
        "experience": 0.1,
        "cookingtime": 200,
    }
    recipes["copper_nugget_from_blasting"] = {
        "type": "minecraft:blasting",
        "ingredient": gear,
        "result": {"id": n},
        "experience": 0.1,
        "cookingtime": 100,
    }

    # Waxing recipes for all 48 unwaxed weatherable blocks.
    for fam in FAMILIES:
        for st in STATES:
            unwaxed = block_path(fam, st, False)
            waxed = block_path(fam, st, True)
            recipes[f"{waxed}_from_honeycomb"] = shapeless(
                [f"{NS}:{unwaxed}", "minecraft:honeycomb"],
                f"{NS}:{waxed}",
                1,
            )

    for name, obj in recipes.items():
        cc.write_json(rdir / f"{name}.json", obj)
    return len(recipes)


def main() -> None:
    # Ensure mod/assets stays completely empty (ARR_USE_JAR policy).
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        for child in list(assets_dir.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    assets_dir.mkdir(parents=True, exist_ok=True)

    # Clean & regenerate clean-room mod/data/.
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    data_dir.mkdir(parents=True, exist_ok=True)

    ensure_use_jar()
    n_dmg = write_damage_types()
    n_tags = write_tags()
    n_loot = write_loot_tables()
    n_recipes = write_recipes()
    print(f"[ARR clean-room] damage_types={n_dmg} tags={n_tags} loot_tables={n_loot} recipes={n_recipes}")


if __name__ == "__main__":
    main()
