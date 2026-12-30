#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions for Tempad (`tempad`).

Asset policy: ARR_USE_JAR
- Upstream textures, models, sounds, and lang files are NEVER copied into `mod/assets/` or `.hmod`.
- Client-only visuals are wired via `[[jar]]` in `mod/horizon-mod.toml` (`take = ["assets/tempad", "assets/tempad_static"]`).
- This script emits ONLY clean-room Horizon 26.4.1 registry declarations (`data/tempad/horizon/`),
  vanilla-compatible crafting recipes, block loot tables, tags, and minimal 26.4.1 item model
  definition wrappers (`assets/tempad/items/<id>.json`).
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "tempad"


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


# (id, template, hardness, resistance, light, item, occludes, state_properties, default_state)
FACING_PROP = {"type": "enum", "values": ["north", "south", "east", "west"]}
BOOL_PROP = {"type": "boolean"}

BLOCKS = [
    ("chronomark", "minecraft:iron_block", 3.0, 6.0, 0, True, False, {"up": BOOL_PROP}, {"up": "true"}),
    ("timedoor_marker", "minecraft:iron_block", 3.0, 6.0, 0, True, False, {"up": BOOL_PROP}, {"up": "true"}),
    (
        "timedoor_projector",
        "minecraft:iron_block",
        3.0,
        6.0,
        0,
        True,
        False,
        {"facing": FACING_PROP, "has_card": BOOL_PROP, "triggered": BOOL_PROP},
        {"facing": "north", "has_card": "false", "triggered": "false"},
    ),
    (
        "workstation",
        "minecraft:iron_block",
        3.0,
        1200.0,
        0,
        True,
        False,
        {"facing": FACING_PROP, "has_tape": BOOL_PROP},
        {"facing": "north", "has_tape": "false"},
    ),
    (
        "workstation_child",
        "minecraft:iron_block",
        3.0,
        1200.0,
        0,
        False,
        False,
        {"facing": FACING_PROP},
        {"facing": "north"},
    ),
    ("metronome", "minecraft:iron_block", 3.0, 1200.0, 0, True, True, {}, {}),
]

# (id, template, max_stack_size, rarity)
ITEMS = [
    ("tempad", "minecraft:iron_ingot", 1, "uncommon"),
    ("chronon_cell", "minecraft:iron_ingot", 1, "common"),
    ("chronon_battery", "minecraft:iron_ingot", 1, "uncommon"),
    ("chronon_generator", "minecraft:clock", 1, "common"),
    ("chronometer", "minecraft:clock", 1, "uncommon"),
    ("creative_chronometer", "minecraft:clock", 1, "epic"),
    ("time_twister", "minecraft:compass", 1, "rare"),
    ("location_card", "minecraft:paper", 16, "common"),
    ("card_wallet", "minecraft:leather", 1, "common"),
    ("location_broadcaster", "minecraft:compass", 1, "common"),
    ("screening_device", "minecraft:compass", 1, "common"),
    ("knowledge_projector", "minecraft:book", 1, "common"),
    ("time_steel", "minecraft:iron_ingot", 64, "common"),
    ("knowledge_repository_upgrade", "minecraft:paper", 1, "uncommon"),
    ("new_location_upgrade", "minecraft:paper", 1, "rare"),
    ("player_teleport_upgrade", "minecraft:paper", 1, "uncommon"),
]


def shaped(pattern: list[str], key: dict[str, str], result_id: str, count: int = 1) -> dict:
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "pattern": pattern,
        "key": key,
        "result": {"id": result_id, "count": count},
    }


def shapeless(ingredients: list[str], result_id: str, count: int = 1) -> dict:
    return {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": ingredients,
        "result": {"id": result_id, "count": count},
    }


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)


def build_blocks() -> int:
    for bid, template, hardness, resistance, light, has_item, occludes, props, default_state in BLOCKS:
        decl: dict = {
            "template": template,
            "properties": {
                "hardness": hardness,
                "explosion_resistance": resistance,
                "sounds": "minecraft:iron_block",
                "requires_tool": True,
                "light": light,
                "occludes": occludes,
            },
            "item": has_item,
        }
        if props:
            decl["state_properties"] = props
        if default_state:
            decl["default_state"] = default_state
        write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", decl)
    return len(BLOCKS)


def build_items() -> int:
    for iid, template, stack_size, rarity in ITEMS:
        decl = {
            "template": template,
            "max_stack_size": stack_size,
            "rarity": rarity,
        }
        write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json", decl)
    return len(ITEMS)


def build_item_defs() -> int:
    """Emit minimal 26.4.1 item model definition wrappers referencing `[[jar]]` item models."""
    all_item_ids = [iid for iid, *_ in ITEMS] + [b[0] for b in BLOCKS if b[5]]
    for iid in all_item_ids:
        write_json(
            MOD_DIR / "assets" / NS / "items" / f"{iid}.json",
            {"model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"}},
        )
    return len(all_item_ids)


def build_loot_tables() -> int:
    count = 0
    for b in BLOCKS:
        bid, has_item = b[0], b[5]
        if not has_item:
            continue
        table = {
            "type": "minecraft:block",
            "pools": [
                {
                    "condition": {"type": "minecraft:survives_explosion"},
                    "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                    "rolls": 1,
                }
            ],
            "random_sequence": f"{NS}:blocks/{bid}",
        }
        write_json(MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json", table)
        count += 1
    return count


def build_recipes() -> tuple[int, dict[str, dict]]:
    recipes = {
        "time_steel_shapeless": shapeless(
            [
                "minecraft:iron_ingot",
                "minecraft:netherite_scrap",
                "minecraft:netherite_scrap",
                "minecraft:iron_ingot",
            ],
            f"{NS}:time_steel",
            2,
        ),
        "card_cheap": shapeless(
            ["minecraft:iron_ingot", "#minecraft:dyes"],
            f"{NS}:location_card",
            4,
        ),
        "card_expensive": shapeless(
            [f"{NS}:time_steel", "#minecraft:dyes"],
            f"{NS}:location_card",
            16,
        ),
        "location_card_clean": shapeless([f"{NS}:location_card"], f"{NS}:location_card", 1),
        "chronomark_clean": shapeless([f"{NS}:chronomark"], f"{NS}:chronomark", 1),
        "timedoor_marker_clean": shapeless([f"{NS}:timedoor_marker"], f"{NS}:timedoor_marker", 1),
        "card_wallet": shaped(
            ["c c", "lpl", "ccc"],
            {"c": "minecraft:copper_ingot", "l": "minecraft:leather", "p": f"{NS}:location_card"},
            f"{NS}:card_wallet",
        ),
        "chronon_cell": shaped(
            ["ici", "rAr", "ici"],
            {
                "i": "minecraft:iron_ingot",
                "c": "minecraft:copper_ingot",
                "r": "minecraft:redstone",
                "A": "minecraft:amethyst_shard",
            },
            f"{NS}:chronon_cell",
        ),
        "chronon_battery": shaped(
            ["iTi", "CAC", "iTi"],
            {
                "i": "minecraft:iron_ingot",
                "T": f"{NS}:time_steel",
                "C": f"{NS}:chronon_cell",
                "A": "minecraft:amethyst_shard",
            },
            f"{NS}:chronon_battery",
        ),
        "chronon_generator": shaped(
            [" g ", "iKi", " C "],
            {
                "g": "minecraft:glass",
                "i": "minecraft:iron_ingot",
                "K": "minecraft:clock",
                "C": f"{NS}:chronon_cell",
            },
            f"{NS}:chronon_generator",
        ),
        "chronometer": shaped(
            [" G ", "TKT", " B "],
            {
                "G": "minecraft:tinted_glass",
                "T": f"{NS}:time_steel",
                "K": "minecraft:clock",
                "B": f"{NS}:chronon_battery",
            },
            f"{NS}:chronometer",
        ),
        "tempad": shaped(
            ["GGG", "QER", "TBT"],
            {
                "G": "minecraft:tinted_glass",
                "Q": "minecraft:quartz",
                "E": "minecraft:ender_pearl",
                "R": "minecraft:redstone_lamp",
                "T": f"{NS}:time_steel",
                "B": f"{NS}:chronon_battery",
            },
            f"{NS}:tempad",
        ),
        "time_twister": shaped(
            ["TG ", "BEG", "TG "],
            {
                "T": f"{NS}:time_steel",
                "G": "minecraft:tinted_glass",
                "B": f"{NS}:chronon_battery",
                "E": "minecraft:ender_pearl",
            },
            f"{NS}:time_twister",
        ),
        "metronome": shaped(
            ["ThT", "TBT", "TBT"],
            {"T": f"{NS}:time_steel", "h": "minecraft:ender_chest", "B": f"{NS}:chronon_battery"},
            f"{NS}:metronome",
        ),
        "workstation": shaped(
            ["GG ", "ccc", "TQT"],
            {
                "G": "minecraft:tinted_glass",
                "c": "minecraft:copper_ingot",
                "T": f"{NS}:time_steel",
                "Q": "minecraft:quartz",
            },
            f"{NS}:workstation",
        ),
        "timedoor_projector": shaped(
            ["cc ", "gEC", "III"],
            {
                "c": "minecraft:copper_ingot",
                "g": "minecraft:glass",
                "E": "minecraft:ender_pearl",
                "C": f"{NS}:chronon_cell",
                "I": "minecraft:iron_block",
            },
            f"{NS}:timedoor_projector",
        ),
        "timedoor_marker": shaped(
            ["igi", "iEi", "iIi"],
            {
                "i": "minecraft:iron_ingot",
                "g": "minecraft:glass",
                "E": "minecraft:ender_pearl",
                "I": "minecraft:iron_block",
            },
            f"{NS}:timedoor_marker",
        ),
        "chronomark": shaped(
            ["iGi", "TET", "iIi"],
            {
                "i": "minecraft:iron_ingot",
                "G": "minecraft:tinted_glass",
                "T": f"{NS}:time_steel",
                "E": "minecraft:ender_pearl",
                "I": "minecraft:iron_block",
            },
            f"{NS}:chronomark",
        ),
        "knowledge_projector": shaped(
            ["g", "o", "c"],
            {"g": "minecraft:glass", "o": "minecraft:book", "c": "minecraft:copper_ingot"},
            f"{NS}:knowledge_projector",
        ),
        "knowledge_repository_upgrade": shaped(
            ["kkk", "oHo", "kkk"],
            {"k": "minecraft:dried_kelp", "o": "minecraft:book", "H": f"{NS}:knowledge_projector"},
            f"{NS}:knowledge_repository_upgrade",
        ),
        "new_location_upgrade": shaped(
            ["kkk", "E*E", "kkk"],
            {"k": "minecraft:dried_kelp", "E": "minecraft:ender_pearl", "*": "minecraft:nether_star"},
            f"{NS}:new_location_upgrade",
        ),
        "player_teleport_upgrade": shaped(
            ["kkk", "ELE", "kkk"],
            {"k": "minecraft:dried_kelp", "E": "minecraft:ender_pearl", "L": f"{NS}:location_broadcaster"},
            f"{NS}:player_teleport_upgrade",
        ),
        "location_broadcaster": shaped(
            [" g ", "eDr", " i "],
            {
                "g": "minecraft:glass",
                "e": "minecraft:emerald_block",
                "D": "minecraft:compass",
                "r": "minecraft:redstone",
                "i": "minecraft:iron_ingot",
            },
            f"{NS}:location_broadcaster",
        ),
        "screening_device": shaped(
            [" G ", "eDr", " T "],
            {
                "G": "minecraft:tinted_glass",
                "e": "minecraft:emerald_block",
                "D": "minecraft:compass",
                "r": "minecraft:redstone",
                "T": f"{NS}:time_steel",
            },
            f"{NS}:screening_device",
        ),
    }
    for name, data in recipes.items():
        write_json(MOD_DIR / "data" / NS / "recipe" / f"{name}.json", data)
    return len(recipes), recipes


def build_advancements(recipes: dict[str, dict]) -> int:
    count = 0
    write_json(
        MOD_DIR / "data" / NS / "advancement" / "tempad.json",
        {
            "parent": "minecraft:nether/summon_wither",
            "display": {
                "icon": {"id": f"{NS}:tempad"},
                "title": "Tempad",
                "description": "Craft a Tempad to open Timedoors across dimensions.",
                "frame": "task",
                "show_toast": True,
                "announce_to_chat": True,
                "hidden": False,
            },
            "criteria": {
                "has_tempad": {
                    "trigger": "minecraft:inventory_changed",
                    "conditions": {
                        "items": [{"items": f"{NS}:tempad"}],
                    },
                }
            },
            "requirements": [["has_tempad"]],
        },
    )
    count += 1

    # Recipe unlock advancements using MC 26.4.1 schema (plural "recipes" field).
    for name, recipe in recipes.items():
        trigger_item = None
        if recipe.get("type") == "minecraft:crafting_shaped":
            key_vals = list(recipe.get("key", {}).values())
            for v in key_vals:
                if isinstance(v, str) and v.startswith(f"{NS}:"):
                    trigger_item = v
                    break
            if trigger_item is None and key_vals:
                trigger_item = key_vals[0]
        elif recipe.get("type") == "minecraft:crafting_shapeless":
            ings = recipe.get("ingredients", [])
            for v in ings:
                if isinstance(v, str) and v.startswith(f"{NS}:"):
                    trigger_item = v
                    break
            if trigger_item is None and ings:
                trigger_item = ings[0]

        criteria: dict = {
            "has_the_recipe": {
                "trigger": "minecraft:recipe_unlocked",
                "conditions": {"recipes": f"{NS}:{name}"},
            }
        }
        reqs = ["has_the_recipe"]
        if trigger_item:
            criteria["has_ingredient"] = {
                "trigger": "minecraft:inventory_changed",
                "conditions": {"items": [{"items": trigger_item}]},
            }
            reqs.append("has_ingredient")

        write_json(
            MOD_DIR / "data" / NS / "advancement" / "recipes" / "misc" / f"{name}.json",
            {
                "parent": "minecraft:recipes/root",
                "criteria": criteria,
                "requirements": [reqs],
                "rewards": {"recipes": [f"{NS}:{name}"]},
            },
        )
        count += 1
    return count


def build_tags() -> int:
    block_ids = [f"{NS}:{bid}" for bid, *_ in BLOCKS]
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": block_ids},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "needs_iron_tool.json",
        {"replace": False, "values": block_ids},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "auto_charge_blacklist.json",
        {
            "replace": False,
            "values": [f"{NS}:metronome", f"{NS}:chronometer", f"{NS}:chronon_generator"],
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "batteries.json",
        {
            "replace": False,
            "values": [
                f"{NS}:chronometer",
                f"{NS}:chronon_generator",
                f"{NS}:chronon_cell",
                f"{NS}:chronon_battery",
            ],
        },
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "item" / "chronon_generators.json",
        {"replace": False, "values": [f"{NS}:chronometer", f"{NS}:chronon_generator"]},
    )
    write_json(
        MOD_DIR / "data" / NS / "tags" / "entity_type" / "teleporting_not_supported.json",
        {
            "replace": False,
            "values": [
                {"id": "#c:bosses", "required": False},
                {"id": "#c:teleporting_not_supported", "required": False},
                "minecraft:end_crystal",
            ],
        },
    )
    return 6


def build_atlas() -> int:
    """Emit clean-room `assets/minecraft/atlases/blocks.json` listing all non-GUI `[[jar]]` textures."""
    import zipfile

    jar_path = Path("/home/dawn/Desktop/atm10A server files/mods/tempad-1.21.1-3.0.4-all.jar")
    resources: list[str] = []
    with zipfile.ZipFile(jar_path) as z:
        for name in sorted(z.namelist()):
            if not name.startswith(f"assets/{NS}/textures/") or not name.endswith(".png"):
                continue
            rel = name[len(f"assets/{NS}/textures/") : -4]
            if rel.startswith("gui/") or rel.startswith("widget/"):
                continue
            resources.append(f"{NS}:{rel}")
    write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "minecraft:single", "resource": r} for r in resources]},
    )
    return len(resources)


def main() -> None:
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")
    n_blocks = build_blocks()
    n_items = build_items()
    n_defs = build_item_defs()
    n_atlas = build_atlas()
    n_loot = build_loot_tables()
    n_recipes, recipes = build_recipes()
    n_adv = build_advancements(recipes)
    n_tags = build_tags()
    print(
        f"[ARR_USE_JAR clean-room] blocks={n_blocks} items={n_items} item_defs={n_defs} "
        f"atlas={n_atlas} loot={n_loot} recipes={n_recipes} advancements={n_adv} tags={n_tags}"
    )


if __name__ == "__main__":
    main()
