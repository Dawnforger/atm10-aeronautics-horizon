#!/usr/bin/env python3
"""Generate clean-room mod/assets and mod/data for Relics (Horizon 26.4.1).

Asset policy: ARR_USE_JAR
STRICT COMPLIANCE: This script NEVER reads or copies textures, models, sounds,
shaders, or lang files from the upstream Relics jar. Instead, `horizon-mod.toml`
layers the player's local `relics-1.21.1-0.12.11.jar` via `[[jar]] take = ["assets/relics"]`.
This script emits ONLY:
- Clean-room MC 26.4.1 `assets/relics/items/<id>.json` definitions (25 registered items)
- `data/relics/horizon/item/*.json` declarations (non-placeable templates + edible food components)
- `data/relics/horizon/creative_tab/relics.json`
- `data/relics/recipe/*.json` (5 recipes in Horizon 26.4.1 flat string format)
- `data/{relics,minecraft}/tags/item/*.json` (4 item tags; zero foreign namespaces)
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# All 20 Relics: (id, display_name, slot)
RELIC_ITEMS = [
    # Back (mantles)
    ("leafy_mantle", "Leafy Mantle", "back"),
    ("midnight_mantle", "Midnight Mantle", "back"),
    ("glitchy_mantle", "Glitchy Mantle", "back"),
    ("ghostly_mantle", "Ghostly Mantle", "back"),
    # Belt
    ("kinetic_belt", "Kinetic Belt", "belt"),
    ("hunting_belt", "Hunting Belt", "belt"),
    # Charm
    ("experience_disperser", "Experience Disperser", "charm"),
    # Feet
    ("springy_boot", "Springy Boot", "feet"),
    ("roller_skate", "Roller Skate", "feet"),
    ("cut_glass_boot", "Cut Glass Boot", "feet"),
    # Head
    ("piglin_mask", "Piglin Mask", "head"),
    ("chef_hat", "Chef's Hat", "head"),
    # Necklace
    ("reflective_necklace", "Reflective Necklace", "necklace"),
    ("jellyfish_necklace", "Jellyfish Necklace", "necklace"),
    # Ring
    ("ring_of_the_seven_deadly_sins", "Ring of the Seven Deadly Sins", "ring"),
    # Active / Handheld
    ("chorus_staff", "Chorus Staff", "hand"),
    ("clot_of_time", "Clot of Time", "hand"),
    ("rider_flute", "Rider Flute", "hand"),
    ("shield_of_retaliation", "Shield of Retaliation", "hand"),
    ("sphere_of_self_sacrifice", "Sphere of Self-Sacrifice", "hand"),
]

# 5 Misc / Food items: (id, display_name, template, rarity, food)
MISC_ITEMS = [
    ("relic_experience_bottle", "Relic Experience Bottle", "minecraft:experience_bottle", "uncommon", None),
    ("golden_tooth", "Golden Tooth", "minecraft:paper", "uncommon", None),
    ("pet_bone", "Pet Bone", "minecraft:paper", "common", None),
    ("raw_meatball", "Raw Meatball", "minecraft:paper", "common", {"nutrition": 3, "saturation": 1.8}),
    ("cooked_meatball", "Cooked Meatball", "minecraft:paper", "common", {"nutrition": 8, "saturation": 12.8}),
]


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def main() -> None:
    # Start clean so no stale/shadowing files or foreign namespaces ever remain
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)

    # 1. Generate all 20 relics (non-placeable template; max_stack_size=1; uncommon rarity)
    for rid, _display_name, _slot in RELIC_ITEMS:
        write_json(
            MOD_DIR / f"data/relics/horizon/item/{rid}.json",
            {
                "template": "minecraft:paper",
                "max_stack_size": 1,
                "rarity": "uncommon",
            },
        )
        # Clean-room MC 26.4.1 item definition pointing to upstream [[jar]] model `relics:item/<rid>`
        write_json(
            MOD_DIR / f"assets/relics/items/{rid}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"relics:item/{rid}",
                }
            },
        )

    # 2. Generate all 5 misc/food items
    for rid, _display_name, template, rarity, food in MISC_ITEMS:
        decl: dict[str, object] = {
            "template": template,
            "rarity": rarity,
        }
        if food is not None:
            # MC 26.4.1 requires minecraft:consumable alongside minecraft:food to be edible
            decl["components"] = {
                "minecraft:food": food,
                "minecraft:consumable": {"sound": "minecraft:entity.generic.eat"},
            }
        write_json(MOD_DIR / f"data/relics/horizon/item/{rid}.json", decl)
        write_json(
            MOD_DIR / f"assets/relics/items/{rid}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"relics:item/{rid}",
                }
            },
        )

    # 3. Creative tab (matches upstream RelicsCreativeTabs: icon midnight_mantle, title itemGroup.relics)
    all_item_ids = [f"relics:{rid}" for rid, *_ in MISC_ITEMS] + [f"relics:{rid}" for rid, *_ in RELIC_ITEMS]
    write_json(
        MOD_DIR / "data/relics/horizon/creative_tab/relics.json",
        {
            "title": "itemGroup.relics",
            "icon": "relics:midnight_mantle",
            "items": all_item_ids,
        },
    )

    # 4. Convert the 5 Relics recipes to Horizon 26.4.1 format (flat string ingredients)
    recipes = {
        "cooked_meatball_from_campfire_cooking_raw_meatball": {
            "type": "minecraft:campfire_cooking",
            "category": "food",
            "ingredient": "relics:raw_meatball",
            "result": {"id": "relics:cooked_meatball", "count": 1},
            "experience": 0.35,
            "cookingtime": 600,
        },
        "cooked_meatball_from_smelting_raw_meatball": {
            "type": "minecraft:smelting",
            "category": "food",
            "ingredient": "relics:raw_meatball",
            "result": {"id": "relics:cooked_meatball", "count": 1},
            "experience": 0.35,
            "cookingtime": 200,
        },
        "cooked_meatball_from_smoking_raw_meatball": {
            "type": "minecraft:smoking",
            "category": "food",
            "ingredient": "relics:raw_meatball",
            "result": {"id": "relics:cooked_meatball", "count": 1},
            "experience": 0.35,
            "cookingtime": 100,
        },
        "gold_ingot_from_golden_tooth": {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": [
                "relics:golden_tooth",
                "relics:golden_tooth",
                "relics:golden_tooth",
            ],
            "result": {"id": "minecraft:gold_ingot", "count": 1},
        },
        "gold_nugget_from_golden_tooth": {
            "type": "minecraft:crafting_shapeless",
            "category": "misc",
            "ingredients": ["relics:golden_tooth"],
            "result": {"id": "minecraft:gold_nugget", "count": 3},
        },
    }
    for name, body in recipes.items():
        write_json(MOD_DIR / f"data/relics/recipe/{name}.json", body)

    # 5. Tags (relics own namespace + minecraft item tags only; NO foreign namespaces)
    write_json(
        MOD_DIR / "data/relics/tags/item/relic.json",
        {"replace": False, "values": [f"relics:{rid}" for rid, *_ in RELIC_ITEMS]},
    )
    write_json(
        MOD_DIR / "data/minecraft/tags/item/meat.json",
        {"replace": False, "values": ["relics:raw_meatball", "relics:cooked_meatball"]},
    )
    write_json(
        MOD_DIR / "data/minecraft/tags/item/wolf_food.json",
        {"replace": False, "values": ["relics:raw_meatball", "relics:cooked_meatball"]},
    )
    write_json(
        MOD_DIR / "data/minecraft/tags/item/piglin_loved.json",
        {"replace": False, "values": ["relics:golden_tooth"]},
    )

    print(
        f"[ARR_USE_JAR] relics: items={len(all_item_ids)} "
        f"(relics={len(RELIC_ITEMS)}, misc={len(MISC_ITEMS)}), "
        f"item_defs={len(all_item_ids)}, creative_tab=1, recipes={len(recipes)}, tags=4"
    )


if __name__ == "__main__":
    main()
