#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data definitions for Ars Elemancy.

Asset policy: ARR_USE_JAR
- NEVER extracts or copies upstream textures, models, sounds, or lang files into
  mod/assets/ or .hmod.
- Client-side assets are layered passively from the player's local jar via
  `[[jar]]` in `mod/horizon-mod.toml` (`take = ["assets/ars_elemancy"]`).
- Data declarations (`data/ars_elemancy/horizon/item/*.json`, creative tab, and
  vanilla armor/enchantable tags) are generated clean-room from the exact item
  registry and numeric stats matching Ars Elemancy 1.18.3.
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"

# Exact 7 elemental schools from Ars Elemancy (ModItems / ArsNouveauRegistry)
SCHOOLS = [
    ("tempest", ("water", "air"), False),
    ("mire", ("water", "earth"), True),
    ("silt", ("earth", "air"), True),
    ("lava", ("fire", "earth"), True),
    ("vapor", ("fire", "water"), False),
    ("cinder", ("fire", "air"), False),
    ("elemancer", ("fire", "water", "earth", "air"), True),
]

# Armor tiers from AAMaterials + LightArmorE / MediumArmorE / HeavyArmorE
# (tier_id, dur_mult, ench, toughness, kb_earth, kb_other, protection[H,C,L,B], suffixes[H,C,L,B])
ARMOR_TIERS = [
    (
        "light",
        30,
        50,
        1.0,
        0.0,
        0.0,
        {"head": 2, "chest": 6, "legs": 5, "feet": 2},
        {"head": "hood", "chest": "tunic", "legs": "pants", "feet": "shoes"},
    ),
    (
        "medium",
        35,
        40,
        2.0,
        0.05,
        0.025,
        {"head": 3, "chest": 8, "legs": 6, "feet": 3},
        {"head": "hat", "chest": "robes", "legs": "leggings", "feet": "boots"},
    ),
    (
        "heavy",
        50,
        30,
        4.0,
        0.10,
        0.05,
        {"head": 4, "chest": 10, "legs": 7, "feet": 4},
        {"head": "helmet", "chest": "chestplate", "legs": "leggings_heavy", "feet": "boots_heavy"},
    ),
]

# Vanilla armor base durability per slot (ArmorItem.Type.getDurability)
SLOT_BASE_DUR = {"head": 11, "chest": 16, "legs": 15, "feet": 13}
SLOT_TEMPLATE = {
    "head": "minecraft:netherite_helmet",
    "chest": "minecraft:netherite_chestplate",
    "legs": "minecraft:netherite_leggings",
    "feet": "minecraft:netherite_boots",
}
SLOT_TAG_NAME = {
    "head": "head_armor",
    "chest": "chest_armor",
    "legs": "leg_armor",
    "feet": "foot_armor",
}
SLOT_EQUIP_GROUP = {
    "head": "head",
    "chest": "chest",
    "legs": "legs",
    "feet": "feet",
}


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def build_items() -> dict[str, list[str]]:
    item_root = DATA_DIR / "ars_elemancy" / "horizon" / "item"
    all_ids: list[str] = []
    by_slot: dict[str, list[str]] = {"head": [], "chest": [], "legs": [], "feet": []}

    # 1. 7 Fused Essences
    for school, _subs, _has_earth in SCHOOLS:
        item_id = f"{school}_essence"
        rarity = "rare" if school == "elemancer" else "uncommon"
        write_json(
            item_root / f"{item_id}.json",
            {
                "template": "minecraft:amethyst_shard",
                "max_stack_size": 64,
                "rarity": rarity,
            },
        )
        all_ids.append(f"ars_elemancy:{item_id}")

    # 2. 7 Elemental Foci
    for school, _subs, has_earth in SCHOOLS:
        item_id = f"{school}_focus"
        rarity = "epic" if school == "elemancer" else "rare"
        decl: dict[str, object] = {
            "template": "minecraft:amethyst_shard",
            "max_stack_size": 1,
            "rarity": rarity,
        }
        if has_earth:
            decl["components"] = {
                "minecraft:attribute_modifiers": [
                    {
                        "type": "minecraft:knockback_resistance",
                        "id": f"ars_elemancy:{item_id}_knockback_resistance",
                        "amount": 0.2,
                        "operation": "add_value",
                        "slot": "offhand",
                    }
                ]
            }
        write_json(item_root / f"{item_id}.json", decl)
        all_ids.append(f"ars_elemancy:{item_id}")

    # 3. 7 Elemental Bangles
    for school, _subs, _has_earth in SCHOOLS:
        item_id = f"{school}_bangle"
        rarity = "epic" if school == "elemancer" else "rare"
        write_json(
            item_root / f"{item_id}.json",
            {
                "template": "minecraft:amethyst_shard",
                "max_stack_size": 1,
                "rarity": rarity,
            },
        )
        all_ids.append(f"ars_elemancy:{item_id}")

    # 4. 84 Armor pieces (7 schools x 3 tiers x 4 slots)
    for school, _subs, has_earth in SCHOOLS:
        rarity = "epic" if school == "elemancer" else "rare"
        for tier_id, dur_mult, ench, toughness, kb_earth, kb_other, prot_map, suffix_map in ARMOR_TIERS:
            kb_res = kb_earth if has_earth else kb_other
            for slot in ("head", "chest", "legs", "feet"):
                item_id = f"{school}_{suffix_map[slot]}"
                max_damage = SLOT_BASE_DUR[slot] * dur_mult
                protection = prot_map[slot]
                modifiers = [
                    {
                        "type": "minecraft:armor",
                        "id": f"ars_elemancy:{item_id}_armor",
                        "amount": float(protection),
                        "operation": "add_value",
                        "slot": SLOT_EQUIP_GROUP[slot],
                    },
                    {
                        "type": "minecraft:armor_toughness",
                        "id": f"ars_elemancy:{item_id}_armor_toughness",
                        "amount": toughness,
                        "operation": "add_value",
                        "slot": SLOT_EQUIP_GROUP[slot],
                    },
                ]
                if kb_res > 0.0:
                    modifiers.append(
                        {
                            "type": "minecraft:knockback_resistance",
                            "id": f"ars_elemancy:{item_id}_knockback_resistance",
                            "amount": kb_res,
                            "operation": "add_value",
                            "slot": SLOT_EQUIP_GROUP[slot],
                        }
                    )
                write_json(
                    item_root / f"{item_id}.json",
                    {
                        "template": SLOT_TEMPLATE[slot],
                        "max_stack_size": 1,
                        "rarity": rarity,
                        "components": {
                            "minecraft:max_damage": max_damage,
                            "minecraft:enchantable": {"value": ench},
                            "minecraft:equippable": {"slot": SLOT_EQUIP_GROUP[slot]},
                            "minecraft:attribute_modifiers": modifiers,
                        },
                    },
                )
                fq = f"ars_elemancy:{item_id}"
                all_ids.append(fq)
                by_slot[slot].append(fq)

    return {"all": all_ids, **by_slot}


def build_tags(groups: dict[str, list[str]]) -> int:
    tag_root = DATA_DIR / "minecraft" / "tags" / "item"
    written = 0
    all_armor = sorted(groups["head"] + groups["chest"] + groups["legs"] + groups["feet"])
    for slot, tag_name in SLOT_TAG_NAME.items():
        vals = sorted(groups[slot])
        write_json(tag_root / f"{tag_name}.json", {"replace": False, "values": vals})
        write_json(tag_root / "enchantable" / f"{tag_name}.json", {"replace": False, "values": vals})
        written += 2
    for ench_tag in ("armor", "durability", "equippable"):
        write_json(tag_root / "enchantable" / f"{ench_tag}.json", {"replace": False, "values": all_armor})
        written += 1
    return written


def build_creative_tab(all_ids: list[str]) -> None:
    write_json(
        DATA_DIR / "ars_elemancy" / "horizon" / "creative_tab" / "ars_elemancy.json",
        {
            "title": "Ars Elemancy",
            "icon": "ars_elemancy:elemancer_focus",
            "items": all_ids,
        },
    )


def main() -> None:
    # Ensure ARR compliance: never retain upstream assets in mod/assets/
    if ASSETS_DIR.exists():
        for child in ASSETS_DIR.iterdir():
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    # Clean old generated data directories we own (never emit shared compat namespaces like curios)
    if DATA_DIR.exists():
        for child in DATA_DIR.iterdir():
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    DATA_DIR.mkdir(parents=True, exist_ok=True)

    groups = build_items()
    tag_count = build_tags(groups)
    build_creative_tab(groups["all"])

    print(
        f"[ARR_USE_JAR] Generated {len(groups['all'])} clean-room item defs, "
        f"{tag_count} minecraft item tags, 1 creative tab. "
        f"mod/assets/ kept empty (assets layered via [[jar]])."
    )


if __name__ == "__main__":
    main()
