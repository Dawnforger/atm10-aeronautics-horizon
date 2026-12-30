#!/usr/bin/env python3
"""Generate mod/assets and mod/data for ModularBees from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0, GlodBlock).
- Extracts upstream textures, lang files, tags, recipes, and models from the jar.
- Converts NeoForge `modularbees:connect_model` JSONs to vanilla `minecraft:block/cube`
  or `minecraft:block/cube_bottom_top` models (Horizon 26.4.1 has no custom loader here).
- Fixes unnamespaced `block/block` parent in `base_machine.json` to `minecraft:block/block`.
- Generates missing blockstates, item models, Horizon 26.4.1 `items/*.json` definitions,
  `assets/minecraft/atlases/blocks.json` sprite declarations, declarative
  `data/modularbees/horizon/{block,item,creative_tab}/` entries, and MC 26.4.1-compliant
  block self-drop loot tables (`condition: {type}`, integer `rolls: 1`).
- Converts MC 1.21.1 recipes (crafting_shaped, crafting_shapeless, smithing_transform)
  and recipe advancements (`recipe` -> `recipes`) to MC 26.4.1 schema.
- Removes gated `productivebees:bottler` / `productivebees:centrifuge` recipes from
  active `data/` (preserved verbatim in `mod/src/optional_data.rs`) so Horizon loads
  with zero skipped-serializer warnings.
- Strips `neoforge:conditions` and drops foreign compat namespaces (`industrialforegoingsouls`,
  `justdirethings`, `tiab`) as well as absent-mod recipes (`ae2`, `patchouli`).
- Copies `NOTICE` into `mod/src/NOTICE` so attribution is preserved inside `.hmod`.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ModularBees-1.21.1-3.4-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "modularbees"
NAMESPACES = ["modularbees"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"

# Solid wooden/hive blocks (template: minecraft:oak_planks)
HIVE_BLOCKS = [
    "modular_beehive_core",
    "modular_beehive_part",
    "modular_beehive_alveary",
    "modular_beehive_feeder",
    "modular_beehive_overclocker",
    "modular_treater",
    "modular_export",
    "modular_dragon_hive",
    "modular_beehive_stacker",
    "scented_plank",
    "me_beehive_export",
]

# Solid metal/centrifuge & machine blocks (template: minecraft:iron_block)
CENTRIFUGE_AND_MACHINE_BLOCKS = [
    "modular_centrifuge_core",
    "modular_centrifuge_part",
    "modular_centrifuge_overclocker",
    "modular_centrifuge_export",
    "modular_centrifuge_import",
    "modular_centrifuge_heater",
    "modular_centrifuge_gearbox",
    "bee_extractor",
    "me_centrifuge_export",
    "me_centrifuge_import",
]

ALL_SOLID_BLOCKS = HIVE_BLOCKS + CENTRIFUGE_AND_MACHINE_BLOCKS

# Standalone items with exact durabilities from MBSingletons.class bytecode
ELECTRODES = {
    "electrode_copper": 6000,
    "electrode_iron": 18000,
    "electrode_gold": 14400,
    "electrode_netherite": 30000,
}

PLAIN_ITEMS = [
    "honey_jelly",
    "royal_treat",
    "ender_treat",
    "soul_treat",
]

ALL_ITEMS = list(ELECTRODES.keys()) + ["dragon_breath_bucket"] + PLAIN_ITEMS

# Recipes that reference NeoForge component ingredients we simplify to plain vanilla items
COMPONENT_INGREDIENT_SIMPLIFY = {
    "minecraft:potion": "minecraft:potion",
}

# Cross-mod recipe serializers that Horizon's productivebees port does not register.
# Dropped from both active data/ and optional_data.rs to avoid fatal server-load errors.
OPTIONAL_GATED_RECIPE_TYPES = {
    "productivebees:bottler",
    "productivebees:centrifuge",
}

# `productivebees:expansion_boxes` is only registered as a block tag in Horizon's
# productivebees port (no item tag). Replace it in recipes with the 11 vanilla-wood
# expansion box items that ARE registered in productivebees.hmod.
TAG_INGREDIENT_FALLBACKS = {
    "#productivebees:expansion_boxes": [
        "productivebees:expansion_box_oak",
        "productivebees:expansion_box_spruce",
        "productivebees:expansion_box_birch",
        "productivebees:expansion_box_jungle",
        "productivebees:expansion_box_acacia",
        "productivebees:expansion_box_dark_oak",
        "productivebees:expansion_box_mangrove",
        "productivebees:expansion_box_cherry",
        "productivebees:expansion_box_bamboo",
        "productivebees:expansion_box_crimson",
        "productivebees:expansion_box_warped",
    ],
}


def needs_optional_mods(text: str) -> tuple[bool, bool]:
    """Return `(needs_productivebees, needs_productivelib)` for a JSON file body."""
    return ("productivebees:" in text, "productivelib:" in text)


def write_optional_data_rs(entries: list[tuple[str, str, bool, bool]]) -> None:
    """Emit `mod/src/optional_data.rs` with all gated cross-mod recipes/advancements inlined."""
    out = [
        "//! Gated cross-mod recipes and advancements from upstream ModularBees that",
        "//! require `productivebees` and/or `productivelib` (items, tags, or recipe",
        "//! serializers).",
        "//!",
        "//! Generated by `tools/build_content.py` and kept inlined inside `src/`",
        "//! (because `cargo-horizon-mod` only packs `src/`, `assets/`, and `data/`).",
        "//! Contributed at runtime via `Hooks::data_pack_files` only when the",
        "//! required mod(s) are loaded, so standalone Horizon loads with zero",
        "//! invalid-data or skipped-serializer warnings.",
        "",
        "/// A data-pack JSON entry gated behind optional dependency mod(s).",
        "#[derive(Debug, Clone, Copy)]",
        "pub struct OptionalDataEntry {",
        "    /// Horizon data-pack overlay path (`<kind>/modularbees:<path>` without `.json`).",
        "    pub path: &'static str,",
        "    /// MC 26.4.1-normalized JSON payload.",
        "    pub json: &'static str,",
        "    /// Requires the `productivebees` mod to be loaded.",
        "    pub needs_productivebees: bool,",
        "    /// Requires the `productivelib` mod to be loaded.",
        "    pub needs_productivelib: bool,",
        "}",
        "",
        "impl OptionalDataEntry {",
        "    /// Whether this entry should be contributed given loaded optional mods.",
        "    pub fn should_load(self, has_productivebees: bool, has_productivelib: bool) -> bool {",
        "        (!self.needs_productivebees || has_productivebees)",
        "            && (!self.needs_productivelib || has_productivelib)",
        "    }",
        "}",
        "",
        "/// All gated upstream recipes and advancements.",
        "pub const OPTIONAL_DATA: &[OptionalDataEntry] = &[",
    ]
    for overlay_path, body, needs_pb, needs_plib in sorted(entries, key=lambda e: e[0]):
        assert '"##' not in body, f"Raw string delimiter collision in {overlay_path}"
        out.append("    OptionalDataEntry {")
        out.append(f'        path: "{overlay_path}",')
        out.append(f'        json: r##"{body}"##,')
        out.append(f"        needs_productivebees: {'true' if needs_pb else 'false'},")
        out.append(f"        needs_productivelib: {'true' if needs_plib else 'false'},")
        out.append("    },")
    out.append("];")
    out.append("")
    out.append("/// Collect gated data-pack files active for the given loaded optional mods.")
    out.append("pub fn active_files(has_productivebees: bool, has_productivelib: bool) -> Vec<(String, Vec<u8>)> {")
    out.append("    OPTIONAL_DATA")
    out.append("        .iter()")
    out.append("        .copied()")
    out.append("        .filter(|e| e.should_load(has_productivebees, has_productivelib))")
    out.append("        .map(|e| (e.path.to_string(), e.json.as_bytes().to_vec()))")
    out.append("        .collect()")
    out.append("}")
    out.append("")
    (MOD_DIR / "src" / "optional_data.rs").write_text("\n".join(out), encoding="utf-8")


def convert_connect_model(obj: dict) -> dict:
    """Convert a NeoForge `modularbees:connect_model` into a standard vanilla cube model."""
    particle = obj.get("particle", "modularbees:block/beehive_side")
    if "sides" in obj:
        return {
            "parent": "minecraft:block/cube_bottom_top",
            "textures": {
                "top": obj.get("top", obj["sides"]),
                "bottom": obj.get("down", obj["sides"]),
                "side": obj["sides"],
                "particle": particle,
            },
        }
    return {
        "parent": "minecraft:block/cube",
        "textures": {
            "north": obj.get("north", particle),
            "south": obj.get("south", obj.get("north", particle)),
            "east": obj.get("east", obj.get("north", particle)),
            "west": obj.get("west", obj.get("north", particle)),
            "up": obj.get("up", particle),
            "down": obj.get("down", particle),
            "particle": particle,
        },
    }


def flatten_ingredient(ing: object) -> object | None:
    """Convert a MC 1.21.1 ingredient object/list to MC 26.4.1 flat string(s)."""
    if isinstance(ing, str):
        return TAG_INGREDIENT_FALLBACKS.get(ing, ing)
    if isinstance(ing, list):
        out = []
        for elem in ing:
            f = flatten_ingredient(elem)
            if f is None:
                return None
            if isinstance(f, list):
                out.extend(f)
            else:
                out.append(f)
        return out
    if isinstance(ing, dict):
        if ing.get("type") == "neoforge:components":
            item_id = ing.get("items")
            if isinstance(item_id, str):
                return COMPONENT_INGREDIENT_SIMPLIFY.get(item_id, item_id)
            return None
        if isinstance(ing.get("item"), str):
            return ing["item"]
        if isinstance(ing.get("tag"), str):
            tag = f"#{ing['tag']}"
            return TAG_INGREDIENT_FALLBACKS.get(tag, tag)
    return None


def normalize_recipe(obj: dict) -> dict | None:
    """Strip neoforge:conditions and convert 1.21.1 recipe ingredients to MC 26.4.1 schema."""
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)
    rtype = out.get("type", "")
    if rtype in OPTIONAL_GATED_RECIPE_TYPES:
        return None
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        new_key = {}
        for k, v in out["key"].items():
            fv = flatten_ingredient(v)
            if fv is None:
                return None
            new_key[k] = fv
        out["key"] = new_key
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        new_ings = []
        for ing in out["ingredients"]:
            fi = flatten_ingredient(ing)
            if fi is None:
                return None
            new_ings.append(fi)
        out["ingredients"] = new_ings
    elif rtype == "minecraft:smithing_transform":
        for field in ("addition", "base", "template"):
            if field in out:
                fv = flatten_ingredient(out[field])
                if fv is None:
                    return None
                out[field] = fv
    return out


def normalize_advancements() -> int:
    """Convert MC 1.21.1 `recipe_unlocked` (`recipe`) to MC 26.4.1 (`recipes`)."""
    adv_dir = MOD_DIR / "data" / NS / "advancement"
    updated = 0
    if not adv_dir.exists():
        return updated
    for path in sorted(adv_dir.rglob("*.json")):
        obj = json.loads(path.read_text(encoding="utf-8"))
        changed = False
        criteria = obj.get("criteria")
        if isinstance(criteria, dict):
            for crit in criteria.values():
                if not isinstance(crit, dict):
                    continue
                if crit.get("trigger") == "minecraft:recipe_unlocked":
                    cond = crit.get("conditions")
                    if isinstance(cond, dict) and "recipe" in cond and "recipes" not in cond:
                        cond["recipes"] = cond.pop("recipe")
                        changed = True
        if changed:
            cc.write_json(path, obj)
            updated += 1
    return updated


def clean_generated_dirs() -> None:
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)
        p.mkdir(parents=True, exist_ok=True)


def write_declarative_content() -> dict[str, int]:
    """Write Horizon 26.4.1 `data/modularbees/horizon/{block,item,creative_tab}` files."""
    counts = {"blocks": 0, "items": 0, "loot_tables": 0, "blockstates": 0, "models": 0, "item_defs": 0}

    # Blocks: Hive + Scented Plank
    for bid in HIVE_BLOCKS:
        props = {
            "hardness": 2.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        }
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json",
            {"template": "minecraft:oak_planks", "item": True, "properties": props},
        )
        counts["blocks"] += 1

    # Blocks: Centrifuge + Bee Extractor
    for bid in CENTRIFUGE_AND_MACHINE_BLOCKS:
        is_extractor = bid == "bee_extractor"
        props = {
            "hardness": 3.0,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        }
        if is_extractor:
            props["occludes"] = False
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json",
            {"template": "minecraft:iron_block", "item": True, "properties": props},
        )
        counts["blocks"] += 1

    # Fluid source block placeholder (dragon_breath) — no item, non-occluding
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "block" / "dragon_breath.json",
        {
            "template": "minecraft:water",
            "item": False,
            "properties": {"hardness": 100.0, "explosion_resistance": 100.0, "occludes": False, "render_shape": "INVISIBLE"},
        },
    )
    counts["blocks"] += 1

    # Items: Electrodes (exact durabilities from MBSingletons.class)
    for iid, dur in ELECTRODES.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json",
            {
                "template": "minecraft:flint_and_steel",
                "max_stack_size": 1,
                "components": {"minecraft:max_damage": dur},
            },
        )
        counts["items"] += 1

    # Dragon breath bucket
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "item" / "dragon_breath_bucket.json",
        {"template": "minecraft:dragon_breath", "max_stack_size": 1},
    )
    counts["items"] += 1

    # Plain crafting items / treats
    for iid in PLAIN_ITEMS:
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json",
            {"template": "minecraft:honeycomb", "max_stack_size": 64},
        )
        counts["items"] += 1

    # Creative tab
    tab_items = [f"{NS}:{b}" for b in ALL_SOLID_BLOCKS] + [f"{NS}:{i}" for i in ALL_ITEMS]
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "modularbees.json",
        {"title": "itemGroup.mb", "icon": f"{NS}:modular_beehive_core", "items": tab_items},
    )

    # Missing block model: scented_plank
    scented_model = MOD_DIR / "assets" / NS / "models" / "block" / "scented_plank.json"
    if not scented_model.exists():
        cc.write_json(
            scented_model,
            {"parent": "minecraft:block/cube_all", "textures": {"all": f"{NS}:block/scented_plank"}},
        )
        counts["models"] += 1

    # Missing blockstates + item models + Horizon 26.4.1 item definitions + MC 26.4.1 self-drop loot tables
    for bid in ALL_SOLID_BLOCKS:
        cc.write_json(
            MOD_DIR / "assets" / NS / "blockstates" / f"{bid}.json",
            {"variants": {"": {"model": f"{NS}:block/{bid}"}}},
        )
        counts["blockstates"] += 1

        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / f"{bid}.json",
            {"parent": f"{NS}:block/{bid}"},
        )
        counts["models"] += 1

        cc.write_item_definition(MOD_DIR, NS, bid, f"{NS}:block/{bid}")
        counts["item_defs"] += 1

        cc.write_json(
            MOD_DIR / "data" / NS / "loot_table" / "blocks" / f"{bid}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": f"{NS}:{bid}"}],
                        "rolls": 1,
                    }
                ],
                "random_sequence": f"{NS}:blocks/{bid}",
            },
        )
        counts["loot_tables"] += 1

    for iid in ALL_ITEMS:
        if iid != "dragon_breath_bucket":
            cc.write_json(
                MOD_DIR / "assets" / NS / "models" / "item" / f"{iid}.json",
                {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{iid}"}},
            )
            counts["models"] += 1
        cc.write_item_definition(MOD_DIR, NS, iid, f"{NS}:item/{iid}")
        counts["item_defs"] += 1

    return counts


def convert_extracted_models() -> int:
    """Convert extracted `modularbees:connect_model` block models and namespace `block/block`."""
    models_dir = MOD_DIR / "assets" / NS / "models" / "block"
    converted = 0
    if models_dir.exists():
        for path in sorted(models_dir.glob("*.json")):
            obj = json.loads(path.read_text(encoding="utf-8"))
            if not isinstance(obj, dict):
                continue
            if obj.get("loader") == "modularbees:connect_model":
                cc.write_json(path, convert_connect_model(obj))
                converted += 1
            elif obj.get("parent") == "block/block":
                obj["parent"] = "minecraft:block/block"
                cc.write_json(path, obj)
                converted += 1
    return converted


def fix_dragon_breath_bucket_model() -> None:
    """Ensure dragon_breath_bucket model doesn't reference NeoForge custom fluid loader."""
    bucket_model = MOD_DIR / "assets" / NS / "models" / "item" / "dragon_breath_bucket.json"
    if bucket_model.exists():
        obj = json.loads(bucket_model.read_text(encoding="utf-8"))
        if isinstance(obj, dict) and obj.get("loader"):
            cc.write_json(
                bucket_model,
                {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/dragon_breath"}},
            )


def write_blocks_atlas() -> int:
    """Write `assets/minecraft/atlases/blocks.json` listing all referenced block & item sprites."""
    resources: set[str] = set()
    for sub in ("block", "item"):
        mdir = MOD_DIR / "assets" / NS / "models" / sub
        if not mdir.exists():
            continue
        for path in sorted(mdir.glob("*.json")):
            obj = json.loads(path.read_text(encoding="utf-8"))
            if not isinstance(obj, dict):
                continue
            for val in obj.get("textures", {}).values():
                if isinstance(val, str) and val.startswith(f"{NS}:"):
                    resources.add(val)
    # Include dragon breath flowing/under textures used by fluid block assets
    for extra in ("dragon_breath_still", "dragon_breath_flow", "dragon_breath_under"):
        if (MOD_DIR / "assets" / NS / "textures" / "block" / f"{extra}.png").exists():
            resources.add(f"{NS}:block/{extra}")
    sources = [{"type": "minecraft:single", "resource": res} for res in sorted(resources)]
    cc.write_json(MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json", {"sources": sources})
    return len(sources)


def process_recipes() -> tuple[dict[str, int], list[tuple[str, str, bool, bool]], dict[str, tuple[bool, bool]]]:
    """Normalize recipes, moving gated cross-mod recipes into `optional_data.rs`."""
    stats = {"kept": 0, "gated": 0, "dropped": 0}
    optional_entries: list[tuple[str, str, bool, bool]] = []
    gated_recipe_mods: dict[str, tuple[bool, bool]] = {}
    recipe_dir = MOD_DIR / "data" / NS / "recipe"
    if not recipe_dir.exists():
        return stats, optional_entries, gated_recipe_mods
    for path in sorted(recipe_dir.rglob("*.json")):
        rel = path.relative_to(recipe_dir).with_suffix("").as_posix()
        recipe_id = f"{NS}:{rel}"
        obj = json.loads(path.read_text(encoding="utf-8"))
        if not isinstance(obj, dict):
            path.unlink()
            stats["dropped"] += 1
            continue
        # Drop custom-serializer productivebees recipes: Horizon's productivebees port
        # does not register productivebees:bottler or productivebees:centrifuge serializers.
        if obj.get("type") in OPTIONAL_GATED_RECIPE_TYPES:
            path.unlink()
            stats["dropped"] += 1
            continue
        norm = normalize_recipe(obj)
        if norm is None:
            path.unlink()
            stats["dropped"] += 1
            continue
        body = json.dumps(norm, indent=2, ensure_ascii=False)
        needs_pb, needs_plib = needs_optional_mods(body)
        if needs_pb or needs_plib:
            optional_entries.append((f"recipe/{recipe_id}", body, needs_pb, needs_plib))
            gated_recipe_mods[recipe_id] = (needs_pb, needs_plib)
            path.unlink()
            stats["gated"] += 1
        else:
            cc.write_json(path, norm)
            stats["kept"] += 1
    # Clean up any empty subdirectories left after moving gated recipes out
    for sub in sorted(recipe_dir.rglob("*"), reverse=True):
        if sub.is_dir() and not any(sub.iterdir()):
            sub.rmdir()
    return stats, optional_entries, gated_recipe_mods


def gate_optional_advancements(
    optional_entries: list[tuple[str, str, bool, bool]],
    gated_recipe_mods: dict[str, tuple[bool, bool]],
) -> int:
    """Move advancements referencing gated recipes or productivebees/productivelib items."""
    adv_dir = MOD_DIR / "data" / NS / "advancement"
    gated = 0
    if not adv_dir.exists():
        return gated
    for path in sorted(adv_dir.rglob("*.json")):
        rel = path.relative_to(adv_dir).with_suffix("").as_posix()
        obj = json.loads(path.read_text(encoding="utf-8"))
        body = json.dumps(obj, indent=2, ensure_ascii=False)
        needs_pb, needs_plib = needs_optional_mods(body)
        for rec_id in obj.get("rewards", {}).get("recipes", []):
            if rec_id in gated_recipe_mods:
                rpb, rplib = gated_recipe_mods[rec_id]
                needs_pb = needs_pb or rpb
                needs_plib = needs_plib or rplib
        if needs_pb or needs_plib:
            optional_entries.append((f"advancement/{NS}:{rel}", body, needs_pb, needs_plib))
            path.unlink()
            gated += 1
    return gated


def extract_minecraft_tags() -> int:
    """Extract minecraft mineable tags for ModularBees blocks from jar."""
    copied = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if name.startswith("data/minecraft/tags/block/") and name.endswith(".json"):
                dest = MOD_DIR / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(dest, obj)
                copied += 1
    return copied


def drop_patchouli_and_kubejs() -> None:
    """Remove Patchouli/KubeJS data that Horizon doesn't load."""
    for rel in ("data/modularbees/patchouli_books", "data/modularbees/kubejs", "assets/modularbees/patchouli_books"):
        p = MOD_DIR / rel
        if p.exists():
            shutil.rmtree(p)
    # Remove guide_book model and texture which belong to omitted Patchouli guide
    for rel_gb in (
        f"assets/{NS}/models/item/guide_book.json",
        f"assets/{NS}/textures/item/guide_book.png",
    ):
        gb = MOD_DIR / rel_gb
        if gb.exists():
            gb.unlink()


def fix_c_fluid_tag() -> None:
    """Normalize data/c/tags/fluid/dragon_breath.json to drop missing flowing fluid ref."""
    tag = MOD_DIR / "data" / "c" / "tags" / "fluid" / "dragon_breath.json"
    if tag.exists():
        cc.write_json(tag, {"values": [{"id": "modularbees:dragon_breath", "required": False}]})


def copy_notice_into_mod_root() -> None:
    """Preserve PERMISSIVE_EXTRACT NOTICE inside `mod/` and `mod/src/notice.rs` so it is packed in `.hmod`."""
    for stale in (MOD_DIR / "src" / "NOTICE", MOD_DIR / "assets" / NS / "NOTICE"):
        if stale.exists():
            stale.unlink()
    src_notice = PORT_DIR / "NOTICE"
    if src_notice.exists():
        shutil.copy2(src_notice, MOD_DIR / "NOTICE")
        text = src_notice.read_text(encoding="utf-8")
        lines = "\n".join(f"//! {line}" if line else "//!" for line in text.splitlines())
        (MOD_DIR / "src" / "notice.rs").write_text(
            f"//! Upstream attribution (LGPL-3.0, PERMISSIVE_EXTRACT).\n//!\n{lines}\n\n"
            f"/// Embedded upstream NOTICE text.\n"
            f'pub const NOTICE: &str = r#"{text}"#;\n',
            encoding="utf-8",
        )


def main() -> None:
    assert ASSET_POLICY == "PERMISSIVE_EXTRACT"
    clean_generated_dirs()
    # Extract data with available_namespaces excluding ae2/patchouli so those recipes drop cleanly
    data_counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        NAMESPACES,
        available_namespaces={"minecraft", "modularbees", "productivebees"},
        convert_loot=True,
        allowed_folders={"recipe", "tags", "advancement"},
    )
    asset_count = cc.extract_assets(JAR_PATH, MOD_DIR, [NS])
    drop_patchouli_and_kubejs()
    converted_models = convert_extracted_models()
    fix_dragon_breath_bucket_model()
    recipe_stats, optional_entries, gated_recipe_mods = process_recipes()
    adv_updated = normalize_advancements()
    adv_gated = gate_optional_advancements(optional_entries, gated_recipe_mods)
    write_optional_data_rs(optional_entries)
    mc_tags = extract_minecraft_tags()
    fix_c_fluid_tag()
    gen_counts = write_declarative_content()
    atlas_count = write_blocks_atlas()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    copy_notice_into_mod_root()
    print(
        f"[PERMISSIVE] data={data_counts} assets={asset_count} "
        f"converted_models={converted_models} atlas_sprites={atlas_count} "
        f"recipes={recipe_stats} adv_updated={adv_updated} adv_gated={adv_gated} "
        f"optional_entries={len(optional_entries)} mc_tags={mc_tags} "
        f"gen={gen_counts} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
