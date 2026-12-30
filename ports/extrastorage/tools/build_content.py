#!/usr/bin/env python3
"""Generate mod/assets and mod/data for ExtraStorage from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (GNU AGPLv3)
Converts assets and data to Horizon 26.4.1 format and declares all 14 blocks,
18 standalone items, and creative tab under data/extrastorage/horizon/.
"""
from __future__ import annotations

import json
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ExtraStorage-1.21.1-5.1.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_NAMESPACES = ["extrastorage"]
# Horizon 0342a42 forbids writing files under foreign namespaces (carryon, mekanism,
# refinedstorage) without claiming ownership in `namespaces = [...]`, which would collide
# with those mods in ATM10A. Keep strictly `extrastorage` and document the 46 compat tags in gaps.
DATA_NAMESPACES = ["extrastorage"]

ITEM_STORAGE_TIERS = ["256k", "1024k", "4096k", "16384k"]
FLUID_STORAGE_TIERS = ["16384b_fluid", "65536b_fluid", "262144b_fluid", "1048576b_fluid"]
CRAFTER_TIERS = ["iron_crafter", "gold_crafter", "diamond_crafter", "netherite_crafter"]
CABLE_BLOCKS = ["advanced_exporter", "advanced_importer"]
STORAGE_BLOCKS = [f"block_{t}" for t in ITEM_STORAGE_TIERS + FLUID_STORAGE_TIERS]
ALL_BLOCKS = CRAFTER_TIERS + CABLE_BLOCKS + STORAGE_BLOCKS

DISKS = [f"disk_{t}" for t in ITEM_STORAGE_TIERS + FLUID_STORAGE_TIERS]
PARTS = [f"storagepart_{t}" for t in ITEM_STORAGE_TIERS + FLUID_STORAGE_TIERS]
PROCESSORS = ["raw_neural_processor", "neural_processor"]
ALL_ITEMS = PROCESSORS + DISKS + PARTS
DIRECTIONS = ["north", "east", "south", "west", "up", "down"]


# Rewrite ExtraStorage self-tags under refinedstorage: namespace to direct item ids
# since foreign tag files cannot be shipped without claiming namespace ownership.
RS_SELF_TAG_REMAP = {
    "#refinedstorage:parts/items/256k": "extrastorage:storagepart_256k",
    "#refinedstorage:parts/items/1024k": "extrastorage:storagepart_1024k",
    "#refinedstorage:parts/items/4096k": "extrastorage:storagepart_4096k",
    "#refinedstorage:parts/items/16384k": "extrastorage:storagepart_16384k",
    "#refinedstorage:parts/fluids/16384b": "extrastorage:storagepart_16384b_fluid",
    "#refinedstorage:parts/fluids/65536b": "extrastorage:storagepart_65536b_fluid",
    "#refinedstorage:parts/fluids/262144b": "extrastorage:storagepart_262144b_fluid",
    "#refinedstorage:parts/fluids/1048576b": "extrastorage:storagepart_1048576b_fluid",
    "#refinedstorage:disks/items/256k": "extrastorage:disk_256k",
    "#refinedstorage:disks/items/1024k": "extrastorage:disk_1024k",
    "#refinedstorage:disks/items/4096k": "extrastorage:disk_4096k",
    "#refinedstorage:disks/items/16384k": "extrastorage:disk_16384k",
    "#refinedstorage:disks/fluids/16384b": "extrastorage:disk_16384b_fluid",
    "#refinedstorage:disks/fluids/65536b": "extrastorage:disk_65536b_fluid",
    "#refinedstorage:disks/fluids/262144b": "extrastorage:disk_262144b_fluid",
    "#refinedstorage:disks/fluids/1048576b": "extrastorage:disk_1048576b_fluid",
    "#refinedstorage:storage_blocks/items/256k": "extrastorage:block_256k",
    "#refinedstorage:storage_blocks/items/1024k": "extrastorage:block_1024k",
    "#refinedstorage:storage_blocks/items/4096k": "extrastorage:block_4096k",
    "#refinedstorage:storage_blocks/items/16384k": "extrastorage:block_16384k",
    "#refinedstorage:storage_blocks/fluids/16384b": "extrastorage:block_16384b_fluid",
    "#refinedstorage:storage_blocks/fluids/65536b": "extrastorage:block_65536b_fluid",
    "#refinedstorage:storage_blocks/fluids/262144b": "extrastorage:block_262144b_fluid",
    "#refinedstorage:storage_blocks/fluids/1048576b": "extrastorage:block_1048576b_fluid",
}


def _convert_ingredient_26(ing):
    """Convert 1.21.1 ingredient object(s) to MC 26.4.1 flat format."""
    if isinstance(ing, str):
        return RS_SELF_TAG_REMAP.get(ing, ing)
    if isinstance(ing, list):
        return [_convert_ingredient_26(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            tag = f"#{ing['tag']}"
            return RS_SELF_TAG_REMAP.get(tag, tag)
    return ing


def normalize_recipes_26(data_dir: Path) -> int:
    """Convert vanilla recipe JSONs to MC 26.4.1 flat ingredient syntax."""
    recipe_root = data_dir / "extrastorage" / "recipe"
    if not recipe_root.exists():
        return 0
    count = 0
    for path in sorted(recipe_root.rglob("*.json")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        rtype = doc.get("type", "")
        if rtype == "extrastorage:upgrade_recipe":
            # Custom recipe serializer handled natively in Rust (UpgradeRecipeKind).
            # Resolve ExtraStorage self-tags inside base_disk while preserving schema.
            if isinstance(doc.get("base_disk"), list):
                new_bases = []
                for entry in doc["base_disk"]:
                    if isinstance(entry, dict) and "tag" in entry:
                        remapped = RS_SELF_TAG_REMAP.get(f"#{entry['tag']}")
                        if remapped:
                            new_bases.append({"item": remapped})
                            continue
                    new_bases.append(entry)
                doc["base_disk"] = new_bases
            path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
            count += 1
            continue
        if rtype == "minecraft:crafting_shaped" and isinstance(doc.get("key"), dict):
            doc["key"] = {k: _convert_ingredient_26(v) for k, v in doc["key"].items()}
        elif rtype == "minecraft:crafting_shapeless" and isinstance(doc.get("ingredients"), list):
            doc["ingredients"] = [_convert_ingredient_26(x) for x in doc["ingredients"]]
        elif rtype in ("minecraft:smelting", "minecraft:blasting", "minecraft:smoking", "minecraft:campfire_cooking"):
            if "ingredient" in doc:
                doc["ingredient"] = _convert_ingredient_26(doc["ingredient"])
        path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
        count += 1
    return count


def _convert_condition_26(cond: dict) -> dict:
    """Convert a single MC 1.21.1 loot condition to Horizon 26.4.1 `{type: ...}`."""
    out = dict(cond)
    if "condition" in out and "type" not in out:
        out["type"] = out.pop("condition")
    if "terms" in out and isinstance(out["terms"], list):
        out["terms"] = [_convert_condition_26(t) if isinstance(t, dict) else t for t in out["terms"]]
    if "term" in out and isinstance(out["term"], dict):
        out["term"] = _convert_condition_26(out["term"])
    return out


def _convert_loot_functions_26(funcs: list) -> list:
    """Strip extrastorage:* custom loot functions and convert `function` -> `type`."""
    kept = []
    for fn in funcs:
        if not isinstance(fn, dict):
            continue
        fid = fn.get("type") or fn.get("function", "")
        if fid.startswith("extrastorage:"):
            continue
        out = dict(fn)
        if "function" in out and "type" not in out:
            out["type"] = out.pop("function")
        if "conditions" in out and isinstance(out["conditions"], list):
            conds = [_convert_condition_26(c) for c in out.pop("conditions") if isinstance(c, dict)]
            if len(conds) == 1:
                out["condition"] = conds[0]
            elif len(conds) > 1:
                out["condition"] = {"type": "minecraft:all_of", "terms": conds}
        kept.append(out)
    return kept


def normalize_loot_tables(data_dir: Path) -> int:
    """Convert all loot tables to Horizon 26.4.1 schema (int rolls, condition:{type})."""
    loot_root = data_dir / "extrastorage" / "loot_table"
    if not loot_root.exists():
        return 0
    count = 0
    for path in sorted(loot_root.rglob("*.json")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        top_funcs = []
        if isinstance(doc.get("functions"), list):
            top_funcs = _convert_loot_functions_26(doc.pop("functions"))
        if isinstance(doc.get("pools"), list):
            new_pools = []
            for pool in doc["pools"]:
                if not isinstance(pool, dict):
                    continue
                p = dict(pool)
                if isinstance(p.get("rolls"), float) and p["rolls"].is_integer():
                    p["rolls"] = int(p["rolls"])
                if p.get("bonus_rolls") in (0, 0.0):
                    p.pop("bonus_rolls", None)
                if "conditions" in p and isinstance(p["conditions"], list):
                    conds = [_convert_condition_26(c) for c in p.pop("conditions") if isinstance(c, dict)]
                    if len(conds) == 1:
                        p["condition"] = conds[0]
                    elif len(conds) > 1:
                        p["condition"] = {"type": "minecraft:all_of", "terms": conds}
                elif isinstance(p.get("condition"), dict):
                    p["condition"] = _convert_condition_26(p["condition"])
                if isinstance(p.get("functions"), list):
                    kept = _convert_loot_functions_26(p["functions"])
                    if kept:
                        p["functions"] = kept
                    else:
                        p.pop("functions", None)
                if isinstance(p.get("entries"), list):
                    new_entries = []
                    for entry in p["entries"]:
                        if not isinstance(entry, dict):
                            continue
                        e = dict(entry)
                        if "conditions" in e and isinstance(e["conditions"], list):
                            conds = [_convert_condition_26(c) for c in e.pop("conditions") if isinstance(c, dict)]
                            if len(conds) == 1:
                                e["condition"] = conds[0]
                            elif len(conds) > 1:
                                e["condition"] = {"type": "minecraft:all_of", "terms": conds}
                        efuncs = []
                        if isinstance(e.get("functions"), list):
                            efuncs.extend(_convert_loot_functions_26(e["functions"]))
                        if top_funcs:
                            efuncs.extend(top_funcs)
                        if efuncs:
                            e["modifier"] = efuncs[0] if len(efuncs) == 1 else efuncs
                        e.pop("functions", None)
                        new_entries.append(e)
                    p["entries"] = new_entries
                new_pools.append(p)
            doc["pools"] = new_pools
        path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
        count += 1
    return count


def normalize_advancements_26(data_dir: Path) -> int:
    """Convert MC 1.21.1 `recipe_unlocked` `conditions.recipe` -> `conditions.recipes`."""
    adv_root = data_dir / "extrastorage" / "advancement"
    if not adv_root.exists():
        return 0
    count = 0
    for path in sorted(adv_root.rglob("*.json")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        criteria = doc.get("criteria")
        if isinstance(criteria, dict):
            for crit in criteria.values():
                if not isinstance(crit, dict):
                    continue
                if crit.get("trigger") == "minecraft:recipe_unlocked":
                    conds = crit.get("conditions")
                    if isinstance(conds, dict) and "recipe" in conds and "recipes" not in conds:
                        conds["recipes"] = conds.pop("recipe")
        path.write_text(json.dumps(doc, indent=2) + "\n", encoding="utf-8")
        count += 1
    return count


def _rust_raw_str(text: str) -> str:
    hashes = "#"
    while f'"{hashes}' in text:
        hashes += "#"
    return f'r{hashes}"{text}"{hashes}'


def gate_cross_mod_data(data_dir: Path, mod_src_dir: Path) -> tuple[int, int]:
    """Move `refinedstorage:` recipes & advancements into `mod/src/gated_data.rs`.

    Horizon 0342a42 logs errors for recipes/advancements referencing missing mods
    like `refinedstorage`; gating them via `Hooks::data_pack_files` loads them
    automatically when `refinedstorage` is present.
    """
    entries: list[tuple[str, str]] = []
    n_recipes = 0
    n_advs = 0
    for folder in ("recipe", "advancement"):
        root = data_dir / "extrastorage" / folder
        if not root.exists():
            continue
        for path in sorted(root.rglob("*.json")):
            txt = path.read_text(encoding="utf-8")
            if "refinedstorage:" not in txt:
                continue
            compact = json.dumps(json.loads(txt), separators=(",", ":"), sort_keys=True)
            rel = path.relative_to(root).with_suffix("").as_posix()
            overlay_path = f"{folder}/extrastorage:{rel}"
            entries.append((overlay_path, compact))
            path.unlink()
            if folder == "recipe":
                n_recipes += 1
            else:
                n_advs += 1
        # Prune empty subdirectories after moving gated JSONs.
        for d in sorted(root.rglob("*"), reverse=True):
            if d.is_dir() and not any(d.iterdir()):
                d.rmdir()

    lines = [
        "//! Generated by `tools/build_content.py` — do not edit by hand.",
        "//!",
        "//! Cross-mod recipes and recipe-unlock advancements referencing `refinedstorage`.",
        "//! Injected via `Hooks::data_pack_files` only when `refinedstorage` is loaded,",
        "//! so standalone Horizon produces zero missing-ingredient errors.",
        "",
        "/// Generated gated data pack entries `(overlay_path, json)`.",
        "pub const GATED_ENTRIES: &[(&str, &str)] = &[",
    ]
    for overlay_path, compact in entries:
        lines.append(f'    ("{overlay_path}", {_rust_raw_str(compact)}),')
    lines.extend([
        "];",
        "",
        "/// Return overlay `(path, bytes)` entries enabled when `refinedstorage` is loaded.",
        "pub fn collect_gated_files(has_refinedstorage: bool) -> Vec<(String, Vec<u8>)> {",
        "    if !has_refinedstorage {",
        "        return Vec::new();",
        "    }",
        "    GATED_ENTRIES",
        "        .iter()",
        "        .map(|(path, json)| ((*path).to_string(), json.as_bytes().to_vec()))",
        "        .collect()",
        "}",
        "",
    ])
    (mod_src_dir / "gated_data.rs").write_text("\n".join(lines), encoding="utf-8")
    return n_recipes, n_advs


def write_horizon_declarations(data_dir: Path) -> tuple[int, int]:
    """Emit data/extrastorage/horizon/{block,item,creative_tab}/ definitions."""
    horizon = data_dir / "extrastorage" / "horizon"
    block_dir = horizon / "block"
    item_dir = horizon / "item"
    tab_dir = horizon / "creative_tab"
    block_dir.mkdir(parents=True, exist_ok=True)
    item_dir.mkdir(parents=True, exist_ok=True)
    tab_dir.mkdir(parents=True, exist_ok=True)

    for b in CRAFTER_TIERS:
        spec = {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 3.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
            },
            "state_properties": {
                "direction": {"type": "enum", "values": DIRECTIONS},
                "active": {"type": "boolean"},
            },
            "default_state": {
                "direction": "north",
                "active": "false",
            },
        }
        (block_dir / f"{b}.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    for b in CABLE_BLOCKS:
        spec = {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 1.5,
                "sounds": "minecraft:stone",
                "requires_tool": False,
                "occludes": False,
            },
            "state_properties": {
                "direction": {"type": "enum", "values": DIRECTIONS},
            },
            "default_state": {
                "direction": "north",
            },
        }
        (block_dir / f"{b}.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    for b in STORAGE_BLOCKS:
        spec = {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 3.0,
                "explosion_resistance": 3.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
            },
        }
        (block_dir / f"{b}.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    for item in ALL_ITEMS:
        spec = {"template": "minecraft:iron_ingot"}
        (item_dir / f"{item}.json").write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")

    tab_items = [f"extrastorage:{x}" for x in (CRAFTER_TIERS + CABLE_BLOCKS + STORAGE_BLOCKS + ALL_ITEMS)]
    tab = {
        "title": "itemGroup.extrastorage.extrastorage",
        "icon": "extrastorage:iron_crafter",
        "items": tab_items,
    }
    (tab_dir / "extrastorage.json").write_text(json.dumps(tab, indent=2) + "\n", encoding="utf-8")
    return len(ALL_BLOCKS), len(ALL_ITEMS)


def _cutout_cube_model(emissive: bool) -> dict:
    """Self-contained replacement for refinedstorage:block/{emissive_,}sides_cutout.

    Omits `down` from the overlay cube because crafter models bind `cutout_down`
    to the fully opaque `base/bottom` texture (which otherwise Z-fights).
    """
    shade = not emissive
    overlay_faces = {
        "north": {"texture": "#cutout_north", "cullface": "north"},
        "south": {"texture": "#cutout_south", "cullface": "south"},
        "west": {"texture": "#cutout_west", "cullface": "west"},
        "east": {"texture": "#cutout_east", "cullface": "east"},
        "up": {"texture": "#cutout_up", "cullface": "up"},
    }
    if emissive:
        for face in overlay_faces.values():
            face["shade"] = False
            face["light_emission"] = 15
    return {
        "parent": "minecraft:block/block",
        "elements": [
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "faces": {
                    "north": {"texture": "#north", "cullface": "north"},
                    "south": {"texture": "#south", "cullface": "south"},
                    "west": {"texture": "#west", "cullface": "west"},
                    "east": {"texture": "#east", "cullface": "east"},
                    "up": {"texture": "#up", "cullface": "up"},
                    "down": {"texture": "#down", "cullface": "down"},
                },
            },
            {
                "from": [0, 0, 0],
                "to": [16, 16, 16],
                "shade": shade,
                "faces": overlay_faces,
            },
        ],
    }


def make_assets_self_contained(assets_dir: Path) -> None:
    """Replace external refinedstorage: model/texture refs with self-contained assets."""
    es = assets_dir / "extrastorage"
    block_models = es / "models" / "block"
    block_models.mkdir(parents=True, exist_ok=True)

    (block_models / "emissive_sides_cutout.json").write_text(
        json.dumps(_cutout_cube_model(emissive=True), indent=2) + "\n", encoding="utf-8"
    )
    (block_models / "sides_cutout.json").write_text(
        json.dumps(_cutout_cube_model(emissive=False), indent=2) + "\n", encoding="utf-8"
    )
    cable_core = {
        "textures": {"cable": "extrastorage:block/cable_part_border"},
        "elements": [
            {
                "from": [6, 6, 6],
                "to": [10, 10, 10],
                "faces": {
                    "north": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "east": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "south": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "west": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "up": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                    "down": {"uv": [6, 6, 10, 10], "texture": "#cable"},
                },
            }
        ],
    }
    (block_models / "cable_core.json").write_text(
        json.dumps(cable_core, indent=2) + "\n", encoding="utf-8"
    )

    for path in (es / "models" / "block" / "crafter").glob("*.json"):
        txt = path.read_text(encoding="utf-8")
        txt = txt.replace("refinedstorage:block/emissive_sides_cutout", "extrastorage:block/emissive_sides_cutout")
        txt = txt.replace("refinedstorage:block/sides_cutout", "extrastorage:block/sides_cutout")
        path.write_text(txt, encoding="utf-8")

    for name in ("advanced_importer.json", "advanced_exporter.json"):
        bs_path = es / "blockstates" / name
        if bs_path.exists():
            txt = bs_path.read_text(encoding="utf-8")
            txt = txt.replace("refinedstorage:block/cable/gray", "extrastorage:block/cable_core")
            bs_path.write_text(txt, encoding="utf-8")
        item_model = es / "models" / "item" / name
        if item_model.exists():
            txt = item_model.read_text(encoding="utf-8")
            txt = txt.replace("refinedstorage:block/cable/gray", "extrastorage:block/cable_part_border")
            txt = txt.replace('"parent": "block/block"', '"parent": "minecraft:block/block"')
            item_model.write_text(txt, encoding="utf-8")

    # MC 26.4.1 item model definitions (assets/extrastorage/items/<id>.json)
    items_def_dir = es / "items"
    items_def_dir.mkdir(parents=True, exist_ok=True)
    for item_id in ALL_BLOCKS + ALL_ITEMS:
        definition = {
            "model": {
                "type": "minecraft:model",
                "model": f"extrastorage:item/{item_id}",
            }
        }
        (items_def_dir / f"{item_id}.json").write_text(
            json.dumps(definition, indent=2) + "\n", encoding="utf-8"
        )

    # Emit assets/minecraft/atlases/blocks.json listing every block texture so
    # Horizon 0342a42 always stitches custom/nested block textures into the atlas.
    block_tex_dir = es / "textures" / "block"
    atlas_sources = []
    if block_tex_dir.exists():
        for png in sorted(block_tex_dir.rglob("*.png")):
            rel = png.relative_to(es / "textures").with_suffix("").as_posix()
            atlas_sources.append({
                "type": "minecraft:single",
                "resource": f"extrastorage:{rel}",
            })
    atlas_dir = assets_dir / "minecraft" / "atlases"
    atlas_dir.mkdir(parents=True, exist_ok=True)
    (atlas_dir / "blocks.json").write_text(
        json.dumps({"sources": atlas_sources}, indent=2) + "\n", encoding="utf-8"
    )

    # Ensure creative tab title is present in en_us.json
    en_us = es / "lang" / "en_us.json"
    if en_us.exists():
        lang = json.loads(en_us.read_text(encoding="utf-8"))
        lang.setdefault("itemGroup.extrastorage.extrastorage", "ExtraStorage")
        en_us.write_text(json.dumps(lang, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def main() -> None:
    import shutil

    # Start clean so stale foreign-namespace directories from previous runs are removed.
    for sub in ("data", "assets"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, DATA_NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, ASSET_NAMESPACES)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # Remove legacy duplicate `advancements/` dir (1.20 name alongside 1.21 `advancement/`)
    legacy_adv = MOD_DIR / "data" / "extrastorage" / "advancements"
    if legacy_adv.exists():
        shutil.rmtree(legacy_adv)

    data_dir = MOD_DIR / "data"
    assets_dir = MOD_DIR / "assets"

    n_recipes = normalize_recipes_26(data_dir)
    n_loot = normalize_loot_tables(data_dir)
    n_advs = normalize_advancements_26(data_dir)
    n_gated_recipes, n_gated_advs = gate_cross_mod_data(data_dir, MOD_DIR / "src")
    n_blocks, n_items = write_horizon_declarations(data_dir)
    make_assets_self_contained(assets_dir)

    # Bundle NOTICE inside mod/ so cargo-horizon-mod packs it into the .hmod.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")

    print(
        f"[PERMISSIVE] data={counts} assets={assets} "
        f"recipes={n_recipes} (gated_rs={n_gated_recipes}) advs={n_advs} (gated_rs={n_gated_advs}) "
        f"loot={n_loot} declared_blocks={n_blocks} declared_items={n_items}"
    )


if __name__ == "__main__":
    main()
