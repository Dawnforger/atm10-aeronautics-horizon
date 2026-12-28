#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Apothic Attributes from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT License, Shadows_of_Fire).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ApothicAttributes-1.21.1-2.11.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["apothic_attributes"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"

# Exact definitions from dev.shadowsoffire.apothic_attributes.mob_effect.* bytecode.
MOB_EFFECTS = {
    "bleeding": {
        "category": "harmful",
        "color": 9109504,
    },
    "detonation": {
        "category": "harmful",
        "color": 16766976,
    },
    "grievous": {
        "category": "harmful",
        "color": 11141120,  # ChatFormatting.DARK_RED
        "attribute_modifiers": [
            {
                "attribute": "apothic_attributes:healing_received",
                "id": "apothic_attributes:grievous_wounds",
                "amount": -0.4,
                "operation": "add_value",
            }
        ],
    },
    "knowledge": {
        "category": "beneficial",
        "color": 16051778,
        "attribute_modifiers": [
            {
                "attribute": "apothic_attributes:experience_gained",
                "id": "apothic_attributes:ancient_knowledge",
                # Upstream formula: knowledgeMultiplier (4.0) * (amp + 1) - 1.0
                # Horizon scales `amount` by (amp + 1): +3.0 gives 4.0x at amp 0.
                "amount": 3.0,
                "operation": "add_multiplied_total",
            }
        ],
    },
    "sundering": {
        "category": "harmful",
        "color": 10000536,
    },
    "vitality": {
        "category": "beneficial",
        "color": 16733525,  # ChatFormatting.RED
        "attribute_modifiers": [
            {
                "attribute": "apothic_attributes:healing_received",
                "id": "apothic_attributes:bursting_vitality",
                "amount": 0.2,
                "operation": "add_value",
            }
        ],
    },
    "flying": {
        "category": "beneficial",
        "color": 16733525,  # ChatFormatting.RED
    },
}

# Exact definitions from dev.shadowsoffire.apothic_attributes.api.ALObjects$Potions bytecode.
POTIONS: list[tuple[str, str, str, int, int]] = [
    # (potion_id, lang_name, effect_id, duration_ticks, amplifier)
    ("resistance", "minecraft.resistance", "minecraft:resistance", 3600, 0),
    ("long_resistance", "minecraft.resistance", "minecraft:resistance", 9600, 0),
    ("strong_resistance", "minecraft.resistance", "minecraft:resistance", 1800, 1),
    ("absorption", "minecraft.absorption", "minecraft:absorption", 1200, 1),
    ("long_absorption", "minecraft.absorption", "minecraft:absorption", 3600, 1),
    ("strong_absorption", "minecraft.absorption", "minecraft:absorption", 600, 3),
    ("haste", "minecraft.haste", "minecraft:haste", 3600, 0),
    ("long_haste", "minecraft.haste", "minecraft:haste", 9600, 0),
    ("strong_haste", "minecraft.haste", "minecraft:haste", 1800, 1),
    ("fatigue", "minecraft.mining_fatigue", "minecraft:mining_fatigue", 3600, 0),
    ("long_fatigue", "minecraft.mining_fatigue", "minecraft:mining_fatigue", 9600, 0),
    ("strong_fatigue", "minecraft.mining_fatigue", "minecraft:mining_fatigue", 1800, 1),
    ("wither", "minecraft.wither", "minecraft:wither", 3600, 0),
    ("long_wither", "minecraft.wither", "minecraft:wither", 9600, 0),
    ("strong_wither", "minecraft.wither", "minecraft:wither", 1800, 1),
    ("sundering", "apothic_attributes.sundering", "apothic_attributes:sundering", 3600, 0),
    ("long_sundering", "apothic_attributes.sundering", "apothic_attributes:sundering", 9600, 0),
    ("strong_sundering", "apothic_attributes.sundering", "apothic_attributes:sundering", 1800, 1),
    ("knowledge", "apothic_attributes.knowledge", "apothic_attributes:knowledge", 2400, 0),
    ("long_knowledge", "apothic_attributes.knowledge", "apothic_attributes:knowledge", 4800, 0),
    ("strong_knowledge", "apothic_attributes.knowledge", "apothic_attributes:knowledge", 1200, 3),
    ("vitality", "apothic_attributes.vitality", "apothic_attributes:vitality", 4800, 0),
    ("long_vitality", "apothic_attributes.vitality", "apothic_attributes:vitality", 14400, 0),
    ("strong_vitality", "apothic_attributes.vitality", "apothic_attributes:vitality", 3600, 1),
    ("grievous", "apothic_attributes.grievous", "apothic_attributes:grievous", 4800, 0),
    ("long_grievous", "apothic_attributes.grievous", "apothic_attributes:grievous", 14400, 0),
    ("strong_grievous", "apothic_attributes.grievous", "apothic_attributes:grievous", 3600, 1),
    ("levitation", "minecraft.levitation", "minecraft:levitation", 2400, 0),
    ("flying", "apothic_attributes.flying", "apothic_attributes:flying", 9600, 0),
    ("long_flying", "apothic_attributes.flying", "apothic_attributes:flying", 18000, 0),
    ("extra_long_flying", "apothic_attributes.flying", "apothic_attributes:flying", 36000, 0),
]


def clean_generated_dirs() -> None:
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def extract_assets_no_patchouli() -> int:
    """Extract assets/apothic_attributes/ skipping patchouli_books/ (compat namespace not loaded)."""
    copied = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if not name.startswith("assets/apothic_attributes/") or name.endswith("/"):
                continue
            if "/patchouli_books/" in name:
                continue
            dest = MOD_DIR / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(z.read(name))
            copied += 1
    return copied


def emit_mob_effects() -> int:
    count = 0
    for effect_id, spec in MOB_EFFECTS.items():
        cc.write_json(
            MOD_DIR / "data" / "apothic_attributes" / "horizon" / "mob_effect" / f"{effect_id}.json",
            spec,
        )
        count += 1
    return count


def emit_potions() -> int:
    count = 0
    for potion_id, lang_name, effect_id, duration, amplifier in POTIONS:
        eff: dict[str, object] = {"id": effect_id, "duration": duration}
        if amplifier > 0:
            eff["amplifier"] = amplifier
        cc.write_json(
            MOD_DIR / "data" / "apothic_attributes" / "horizon" / "potion" / f"{potion_id}.json",
            {"name": lang_name, "effects": [eff]},
        )
        count += 1
    return count


def emit_brewing_recipes() -> int:
    """Convert upstream data/apothic_attributes/brewing_mixes/*.json to Horizon 26.4.1 minecraft:brewing recipes."""
    count = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/apothic_attributes/brewing_mixes/") or not name.endswith(".json"):
                continue
            mix = json.loads(z.read(name).decode("utf-8"))
            if mix.get("mix_type") != "potion":
                continue
            from_potion = mix["from"]
            to_potion = mix["to"]
            ingredient = mix["ingredient"]
            reagent = ingredient.get("item") if isinstance(ingredient, dict) else None
            if not reagent:
                continue
            stem = Path(name).stem
            cc.write_json(
                MOD_DIR / "data" / "apothic_attributes" / "recipe" / f"{stem}.json",
                {
                    "type": "minecraft:brewing",
                    "input": {
                        "item": "minecraft:potion",
                        "potion_contents": {"potions": from_potion},
                    },
                    "reagent": {"item": reagent},
                    "output": {
                        "id": "minecraft:potion",
                        "components": {"minecraft:potion_contents": {"potion": to_potion}},
                    },
                },
            )
            count += 1

    # Horizon docs: gunpowder (splash) and dragon's breath (lingering) need explicit brewing recipes.
    for potion_id, _lang, _eff, _dur, _amp in POTIONS:
        full = f"apothic_attributes:{potion_id}"
        cc.write_json(
            MOD_DIR / "data" / "apothic_attributes" / "recipe" / f"splash_{potion_id}.json",
            {
                "type": "minecraft:brewing",
                "input": {
                    "item": "minecraft:potion",
                    "potion_contents": {"potions": full},
                },
                "reagent": {"item": "minecraft:gunpowder"},
                "output": {
                    "id": "minecraft:splash_potion",
                    "components": {"minecraft:potion_contents": {"potion": full}},
                },
            },
        )
        cc.write_json(
            MOD_DIR / "data" / "apothic_attributes" / "recipe" / f"lingering_{potion_id}.json",
            {
                "type": "minecraft:brewing",
                "input": {
                    "item": "minecraft:splash_potion",
                    "potion_contents": {"potions": full},
                },
                "reagent": {"item": "minecraft:dragon_breath"},
                "output": {
                    "id": "minecraft:lingering_potion",
                    "components": {"minecraft:potion_contents": {"potion": full}},
                },
            },
        )
        count += 2
    return count


def emit_damage_types_and_tags() -> dict[str, int]:
    """Extract apothic_attributes damage_type definitions and safe tags (no shared/neoforge namespace collisions)."""
    counts = {"damage_type": 0, "tags": 0}
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.startswith("data/apothic_attributes/damage_type/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                counts["damage_type"] += 1
            elif name.startswith("data/apothic_attributes/tags/damage_type/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                # Normalize legacy/neoforge tag refs to avoid unresolved tag warnings in standalone Horizon
                if "values" in obj and isinstance(obj["values"], list):
                    cleaned = []
                    for v in obj["values"]:
                        if isinstance(v, str) and v.startswith("#neoforge:"):
                            continue
                        if v == "#bypasses_invulnerability":
                            v = "#minecraft:bypasses_invulnerability"
                        elif v == "#is_fire":
                            v = "#minecraft:is_fire"
                        elif v == "#is_explosion":
                            v = "#minecraft:is_explosion"
                        elif v == "#is_lightning":
                            v = "#minecraft:is_lightning"
                        elif v == "#is_freezing":
                            v = "#minecraft:is_freezing"
                        cleaned.append(v)
                    obj["values"] = cleaned
                cc.write_json(MOD_DIR / name, obj)
                counts["tags"] += 1
    return counts


def patch_lang_attributes() -> None:
    """Add Horizon attribute translation keys (`attribute.name.apothic_attributes.<path>`) alongside upstream keys."""
    lang_path = MOD_DIR / "assets" / "apothic_attributes" / "lang" / "en_us.json"
    if not lang_path.exists():
        return
    data = json.loads(lang_path.read_text(encoding="utf-8"))
    additions = {}
    for k, v in list(data.items()):
        if k.startswith("apothic_attributes:") and not k.endswith(".desc"):
            path = k.split(":", 1)[1]
            hk = f"attribute.name.apothic_attributes.{path}"
            if hk not in data:
                additions[hk] = v
    if additions:
        data.update(additions)
        cc.write_json(lang_path, data)


def main() -> None:
    assert ASSET_POLICY == "PERMISSIVE_EXTRACT"
    clean_generated_dirs()
    assets = extract_assets_no_patchouli()
    patch_lang_attributes()
    effects = emit_mob_effects()
    potions = emit_potions()
    brewing = emit_brewing_recipes()
    dt = emit_damage_types_and_tags()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    print(
        f"[PERMISSIVE] assets={assets} mob_effects={effects} potions={potions} "
        f"brewing_recipes={brewing} damage_types={dt['damage_type']} tags={dt['tags']} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
