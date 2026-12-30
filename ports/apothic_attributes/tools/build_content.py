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


RECIPES: dict[str, dict] = {}


def put_recipe(name: str, obj: dict) -> None:
    """Brewing recipes are NOT written under `data/<mod>/recipe/` (Horizon's generic recipe validator
    rejects `reagent` objects there); they are inlined into `mod/src/optional_data.rs` and emitted
    through `Hooks::data_pack_files` as `recipe/minecraft:brewing/apothic_attributes_<name>`."""
    RECIPES[name] = obj


# Reagents that are not already in vanilla's `minecraft:brewing_reagent` property set.
VANILLA_REAGENTS = {
    "minecraft:redstone", "minecraft:glowstone_dust", "minecraft:fermented_spider_eye",
    "minecraft:gunpowder", "minecraft:dragon_breath", "minecraft:nether_wart",
}


def write_optional_data_rs() -> int:
    """Generate `mod/src/optional_data.rs` (inline data; no `include_bytes!`)."""
    reagents = sorted({r["reagent"]["item"] for r in RECIPES.values()} - VANILLA_REAGENTS)
    out = [
        "//! GENERATED by `tools/build_content.py` - do not edit by hand.",
        "//!",
        "//! The 99 `minecraft:brewing` recipes (37 upstream mixes + 31 splash + 31 lingering) live here,",
        "//! not in `data/apothic_attributes/recipe/`: Horizon's `Brewing::load` only reads",
        "//! `recipe/minecraft:brewing/*` overlay entries and the generic mod recipe validator rejects",
        "//! `reagent` objects (`reagent: invalid ingredient null`).",
        "",
        "/// `(file stem, JSON)` for every brewing recipe.",
        "pub const BREWING_RECIPES: &[(&str, &str)] = &[",
    ]
    for name in sorted(RECIPES):
        body = json.dumps(RECIPES[name], separators=(",", ":"), sort_keys=True)
        assert '"##' not in body
        out.append(f'    ("{name}", r##"{body}"##),')
    out += [
        "];",
        "",
        "/// Non-vanilla brewing reagents to add to the `minecraft:brewing_reagent` recipe property set.",
        "pub const EXTRA_BREWING_REAGENTS: &[&str] = &[",
    ]
    out += [f'    "{r}",' for r in reagents]
    out += [
        "];",
        "",
        "/// `Hooks::data_pack_files` entries (`recipe/minecraft:brewing/apothic_attributes_<stem>`).",
        "pub fn build_data_pack_files() -> Vec<(String, Vec<u8>)> {",
        "    BREWING_RECIPES",
        "        .iter()",
        "        .map(|(name, json)| {",
        '            (format!("recipe/minecraft:brewing/apothic_attributes_{name}"), json.as_bytes().to_vec())',
        "        })",
        "        .collect()",
        "}",
        "",
        "#[cfg(test)]",
        "mod tests {",
        "    use super::*;",
        "",
        "    #[test]",
        "    fn emits_99_unique_brewing_recipes_under_the_brewing_overlay() {",
        "        let files = build_data_pack_files();",
        "        assert_eq!(files.len(), 99);",
        "        let mut keys: Vec<&str> = files.iter().map(|(k, _)| k.as_str()).collect();",
        "        keys.sort_unstable();",
        "        keys.dedup();",
        "        assert_eq!(keys.len(), 99);",
        '        assert!(keys.iter().all(|k| k.starts_with("recipe/minecraft:brewing/apothic_attributes_")));',
        "        for (_, body) in &files {",
        "            let text = std::str::from_utf8(body).unwrap();",
        '            assert!(text.contains(r#""type":"minecraft:brewing""#));',
        '            assert!(text.contains(r#""reagent":{"item":"minecraft:"#));',
        '            assert!(!text.contains("#c:") && !text.contains("neoforge:"));',
        "        }",
        "    }",
        "",
        "    #[test]",
        "    fn extra_reagents_exclude_vanilla_ones_and_are_item_ids() {",
        "        assert!(!EXTRA_BREWING_REAGENTS.is_empty());",
        "        for r in EXTRA_BREWING_REAGENTS {",
        '            assert!(r.starts_with("minecraft:"));',
        '            assert!(!matches!(*r, "minecraft:redstone" | "minecraft:gunpowder" | "minecraft:dragon_breath"));',
        "        }",
        "    }",
        "}",
        "",
    ]
    (MOD_DIR / "src" / "optional_data.rs").write_text("\n".join(out), encoding="utf-8")
    return len(RECIPES)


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
            put_recipe(f"{stem}",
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
        put_recipe(f"splash_{potion_id}",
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
        put_recipe(f"lingering_{potion_id}",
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


# `#neoforge:*` / bare (`#is_fire`) refs in upstream tags do not resolve in standalone Horizon.
# Bare vanilla tags are namespaced; NeoForge compat tags are replaced by the vanilla damage types
# they hold (+ this mod's own types from data/neoforge/tags/damage_type/is_magic.json).
TAG_REF_FIXES = {
    "#bypasses_invulnerability": "#minecraft:bypasses_invulnerability",
    "#is_fire": "#minecraft:is_fire",
    "#is_explosion": "#minecraft:is_explosion",
    "#is_lightning": "#minecraft:is_lightning",
    "#is_freezing": "#minecraft:is_freezing",
}
NEOFORGE_TAG_SUBSTITUTES = {
    "#neoforge:is_magic": ["minecraft:magic", "minecraft:indirect_magic"],
    "#neoforge:is_poison": [],
    "#neoforge:is_wither": ["minecraft:wither", "minecraft:wither_skull"],
}


OPTIONAL_EXTERNAL_TAG_REFS = {"#minecraft:is_fire"}


def optionalize_own_types(values: list) -> list:
    """Horizon resolves damage tags before mod damage types are registered ("damage tag ... has
    unresolved required entries" -> the whole tag, and `minecraft:bypasses_shield` which includes
    `#minecraft:bypasses_armor`, fails to load). Own damage-type ids (and `#minecraft:is_fire`,
    which can fail to resolve if a third-party mod injects a broken fire entry) are therefore
    `required: false`."""
    out: list = []
    for v in values:
        if isinstance(v, str) and (
            v.startswith("apothic_attributes:") or v in OPTIONAL_EXTERNAL_TAG_REFS
        ):
            out.append({"id": v, "required": False})
        else:
            out.append(v)
    return out


def emit_damage_types_and_tags() -> dict[str, int]:
    """Extract apothic_attributes damage types + tags (no foreign-namespace tag refs).

    Also ships `data/minecraft/tags/damage_type/bypasses_armor.json` (merge tag, `replace: false`)
    so bleeding/detonation/fire_damage/cold_damage ignore armor exactly as upstream.
    """
    counts = {"damage_type": 0, "tags": 0, "minecraft_tags": 0}
    with zipfile.ZipFile(JAR_PATH) as z:
        magic_types: list[str] = []
        for name in sorted(z.namelist()):
            if name == "data/neoforge/tags/damage_type/is_magic.json":
                magic_types = json.loads(z.read(name).decode("utf-8"))["values"]
        for name in sorted(z.namelist()):
            if name.startswith("data/apothic_attributes/damage_type/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                counts["damage_type"] += 1
            elif name.startswith("data/apothic_attributes/tags/damage_type/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cleaned: list[str] = []
                for v in obj.get("values", []):
                    if isinstance(v, str) and v in NEOFORGE_TAG_SUBSTITUTES:
                        extra = list(NEOFORGE_TAG_SUBSTITUTES[v])
                        if v == "#neoforge:is_magic":
                            extra = magic_types + extra
                        cleaned.extend(x for x in extra if x not in cleaned)
                        continue
                    v = TAG_REF_FIXES.get(v, v)
                    if isinstance(v, str) and v.startswith("#neoforge:"):
                        continue
                    if v not in cleaned:
                        cleaned.append(v)
                obj["values"] = optionalize_own_types(cleaned)
                cc.write_json(MOD_DIR / name, obj)
                counts["tags"] += 1
            elif name == "data/minecraft/tags/damage_type/bypasses_armor.json":
                obj = json.loads(z.read(name).decode("utf-8"))
                obj["values"] = optionalize_own_types(obj["values"])
                cc.write_json(MOD_DIR / name, obj)
                counts["minecraft_tags"] += 1
    return counts


NOTICE_TEXT = """Apothic Attributes Horizon Port
Original mod: Apothic Attributes (apothic_attributes) 2.11.0
Authors: Shadows_of_Fire
License: MIT License
Asset policy: PERMISSIVE_EXTRACT

Assets (textures, sounds, lang, particles) and data (damage types, tags, brewing mixes)
under mod/assets/apothic_attributes and mod/data/apothic_attributes are extracted from the
upstream Apothic Attributes jar and remain (c) Shadows_of_Fire, licensed under the MIT License.
The upstream jar ships no LICENSE file; its neoforge.mods.toml declares `MIT License`.
The Rust code is a clean-room Horizon re-implementation by Dawnforger.

MIT License

Permission is hereby granted, free of charge, to any person obtaining a copy of this software
and associated documentation files (the "Software"), to deal in the Software without
restriction, including without limitation the rights to use, copy, modify, merge, publish,
distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the
Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or
substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING
BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND
NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM,
DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
"""


def write_bundled_notice() -> None:
    """`mod/NOTICE` is packed into the .hmod (PERMISSIVE_EXTRACT attribution requirement)."""
    (MOD_DIR / "NOTICE").write_text(NOTICE_TEXT, encoding="utf-8")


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
    assert write_optional_data_rs() == brewing
    dt = emit_damage_types_and_tags()
    write_bundled_notice()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    print(
        f"[PERMISSIVE] assets={assets} mob_effects={effects} potions={potions} "
        f"brewing_recipes={brewing} damage_types={dt['damage_type']} tags={dt['tags']} "
        f"minecraft_tags={dt['minecraft_tags']} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
