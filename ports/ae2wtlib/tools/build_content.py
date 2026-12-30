#!/usr/bin/env python3
"""Generate mod/assets and mod/data for AE2WTLib from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license, mari_023 & Ridanisaurus).
"""
from __future__ import annotations

import io
import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ae2wtlib-19.5.1.jar")
API_JAR_MEMBER = "META-INF/jarjar/de.mari_023.ae2wtlib_api-19.5.1.jar"
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["ae2wtlib"]
ITEMS = [
    "magnet_card",
    "quantum_bridge_card",
    "wireless_pattern_access_terminal",
    "wireless_pattern_encoding_terminal",
    "wireless_universal_terminal",
]

# Upstream advancements in ae2wtlib-19.5.1.jar contain mismatched recipe IDs
# that do not match the actual recipe JSON paths. Fix them deterministically.
ADVANCEMENT_RECIPE_FIXES: dict[str, str] = {
    "ae2wtlib:wireless_pattern_access_terminal": "ae2wtlib:pattern_access/wireless_pattern_access_terminal",
    "ae2wtlib:wireless_pattern_encoding_terminal": "ae2wtlib:pattern_encoding/wireless_pattern_encoding_terminal",
    "ae2wtlib:wireless_universal_terminal/ip": "ae2wtlib:wireless_universal_terminal/ae",
    "ae2wtlib:wireless_universal_terminal/ci": "ae2wtlib:wireless_universal_terminal/ca",
    "ae2wtlib:wireless_universal_terminal/cp": "ae2wtlib:wireless_universal_terminal/ce",
    "ae2wtlib:wireless_universal_terminal/upgrade_interface": "ae2wtlib:wireless_universal_terminal/upgrade_pattern_acces",
    "ae2wtlib:wireless_universal_terminal/upgrade_pattern": "ae2wtlib:wireless_universal_terminal/upgrade_pattern_encoding",
}


def _ingredient_to_26_4(obj: object) -> object:
    """Convert MC 1.21.1 recipe ingredient objects to MC 26.4.1 bare-string form."""
    if isinstance(obj, dict):
        if "item" in obj and isinstance(obj["item"], str):
            return obj["item"]
        if "tag" in obj and isinstance(obj["tag"], str):
            t = obj["tag"]
            return t if t.startswith("#") else f"#{t}"
    if isinstance(obj, list):
        return [_ingredient_to_26_4(x) for x in obj]
    return obj


def _references_ae2(obj: object) -> bool:
    """Return True if any string inside a JSON document references the `ae2:` namespace."""
    if isinstance(obj, str):
        return obj.startswith("ae2:") or obj.startswith("#ae2:")
    if isinstance(obj, dict):
        return any(_references_ae2(v) for v in obj.values())
    if isinstance(obj, list):
        return any(_references_ae2(v) for v in obj)
    return False


def _normalize_advancement(doc: dict) -> dict:
    """Convert legacy MC 1.20.4 advancement schemas to MC 26.4.1 and fix recipe IDs."""
    rewards = doc.get("rewards")
    if isinstance(rewards, dict) and isinstance(rewards.get("recipes"), list):
        rewards["recipes"] = [
            ADVANCEMENT_RECIPE_FIXES.get(r, r) if isinstance(r, str) else r
            for r in rewards["recipes"]
        ]
    criteria = doc.get("criteria")
    if isinstance(criteria, dict):
        for crit in criteria.values():
            if not isinstance(crit, dict):
                continue
            conds = crit.get("conditions")
            if not isinstance(conds, dict):
                continue
            if crit.get("trigger") == "minecraft:recipe_unlocked":
                raw_recipe = conds.pop("recipe", None)
                if raw_recipe is None:
                    raw_recipe = conds.get("recipes")
                if isinstance(raw_recipe, str):
                    conds["recipes"] = ADVANCEMENT_RECIPE_FIXES.get(raw_recipe, raw_recipe)
            items = conds.get("items")
            if isinstance(items, list):
                new_items = []
                for pred in items:
                    if isinstance(pred, dict) and "item" in pred and "items" not in pred:
                        fixed = dict(pred)
                        fixed["items"] = fixed.pop("item")
                        new_items.append(fixed)
                    else:
                        new_items.append(pred)
                conds["items"] = new_items
    return doc


def _write_blocks_atlas(mod_dir: Path) -> None:
    """Register all ae2wtlib item sprites in assets/minecraft/atlases/blocks.json."""
    atlas_path = mod_dir / "assets" / "minecraft" / "atlases" / "blocks.json"
    atlas = {
        "sources": [
            {"type": "minecraft:single", "resource": f"ae2wtlib:item/{item_id}"}
            for item_id in ITEMS
        ]
    }
    cc.write_json(atlas_path, atlas)


def _partition_optional_data(data_dir: Path, out_rs: Path) -> tuple[int, int]:
    """Move `ae2:`-dependent recipes/advancements out of mod/data into optional_data.rs."""
    gated: list[tuple[str, str]] = []
    ae2_recipe_ids: set[str] = set()

    # Pass 1: recipes
    recipe_root = data_dir / "ae2wtlib" / "recipe"
    if recipe_root.exists():
        for path in sorted(recipe_root.rglob("*.json")):
            doc = json.loads(path.read_text(encoding="utf-8"))
            rel = path.relative_to(recipe_root).with_suffix("").as_posix()
            rid = f"ae2wtlib:{rel}"
            if _references_ae2(doc):
                ae2_recipe_ids.add(rid)
                key = f"recipe/{rid}"
                gated.append((key, json.dumps(doc, indent=2, ensure_ascii=False) + "\n"))
                path.unlink()

    # Pass 2: advancements (normalize ALL, gate ones referencing ae2 items or gated recipes)
    adv_root = data_dir / "ae2wtlib" / "advancement"
    if adv_root.exists():
        for path in sorted(adv_root.rglob("*.json")):
            doc = _normalize_advancement(json.loads(path.read_text(encoding="utf-8")))
            rel = path.relative_to(adv_root).with_suffix("").as_posix()
            reward_recipes = (doc.get("rewards") or {}).get("recipes") or []
            if _references_ae2(doc) or any(r in ae2_recipe_ids for r in reward_recipes):
                key = f"advancement/ae2wtlib:{rel}"
                gated.append((key, json.dumps(doc, indent=2, ensure_ascii=False) + "\n"))
                path.unlink()
            else:
                cc.write_json(path, doc)

    # Prune empty directories left under data_dir
    for d in sorted(data_dir.rglob("*"), reverse=True):
        if d.is_dir() and not any(d.iterdir()):
            d.rmdir()

    # Emit Rust module
    lines = [
        "//! AE2-gated data pack entries generated by `tools/build_content.py`.",
        "//!",
        "//! Emitted via `Hooks::data_pack_files` ONLY when the `ae2` mod is loaded.",
        "",
        "/// `(overlay_key, json_content)` pairs gated on `ae2` presence.",
        "pub const AE2_GATED_FILES: &[(&str, &str)] = &[",
    ]
    for key, body in gated:
        lines.append(f'    ("{key}", r##"{body}"##),')
    lines.extend([
        "];",
        "",
        "/// Collect AE2-gated data pack entries when `ae2_available` is true.",
        "pub fn entries(ae2_available: bool) -> Vec<(String, Vec<u8>)> {",
        "    if !ae2_available {",
        "        return Vec::new();",
        "    }",
        "    AE2_GATED_FILES",
        "        .iter()",
        "        .map(|(k, v)| ((*k).to_string(), v.as_bytes().to_vec()))",
        "        .collect()",
        "}",
        "",
    ])
    out_rs.write_text("\n".join(lines), encoding="utf-8")
    n_rec = sum(1 for k, _ in gated if k.startswith("recipe/"))
    n_adv = sum(1 for k, _ in gated if k.startswith("advancement/"))
    return n_rec, n_adv


def _normalize_recipes(data_dir: Path) -> dict[str, int]:
    """Normalize extracted recipe JSONs to Horizon / MC 26.4.1 format."""
    stats = {"shaped": 0, "shapeless": 0, "combine": 0, "upgrade": 0, "other": 0}
    recipe_root = data_dir / "ae2wtlib" / "recipe"
    if not recipe_root.exists():
        return stats

    for path in sorted(recipe_root.rglob("*.json")):
        doc = json.loads(path.read_text(encoding="utf-8"))
        doc = cc.strip_neoforge_conditions(doc)
        rtype = doc.get("type", "")
        if rtype == "minecraft:crafting_shaped":
            if "key" in doc and isinstance(doc["key"], dict):
                doc["key"] = {k: _ingredient_to_26_4(v) for k, v in doc["key"].items()}
            doc.setdefault("category", "misc")
            stats["shaped"] += 1
        elif rtype == "minecraft:crafting_shapeless":
            if "ingredients" in doc and isinstance(doc["ingredients"], list):
                doc["ingredients"] = [_ingredient_to_26_4(v) for v in doc["ingredients"]]
            doc.setdefault("category", "misc")
            stats["shapeless"] += 1
        elif rtype == "ae2wtlib:combine":
            if "terminalA" in doc:
                doc["terminalA"] = _ingredient_to_26_4(doc["terminalA"])
            if "terminalB" in doc:
                doc["terminalB"] = _ingredient_to_26_4(doc["terminalB"])
            stats["combine"] += 1
        elif rtype == "ae2wtlib:upgrade":
            if "terminal" in doc:
                doc["terminal"] = _ingredient_to_26_4(doc["terminal"])
            stats["upgrade"] += 1
        else:
            stats["other"] += 1
        cc.write_json(path, doc)
    return stats


def _merge_api_lang(jar_path: Path, mod_dir: Path) -> int:
    """Merge ae2wtlib_api lang keys (chat.ae2wtlib.*) into ae2wtlib lang files."""
    merged = 0
    with zipfile.ZipFile(jar_path) as outer:
        if API_JAR_MEMBER not in outer.namelist():
            return 0
        raw_api = outer.read(API_JAR_MEMBER)
    with zipfile.ZipFile(io.BytesIO(raw_api)) as api:
        for member in sorted(api.namelist()):
            if not (member.startswith("assets/ae2wtlib_api/lang/") and member.endswith(".json")):
                continue
            locale = Path(member).name
            target = mod_dir / "assets" / "ae2wtlib" / "lang" / locale
            api_keys = json.loads(api.read(member).decode("utf-8"))
            existing = {}
            if target.exists():
                existing = json.loads(target.read_text(encoding="utf-8"))
            for k, v in api_keys.items():
                if k not in existing:
                    existing[k] = v
                    merged += 1
            cc.write_json(target, existing)
    return merged


def main() -> None:
    # Clean previously generated content so reruns are deterministic.
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    recipes = _normalize_recipes(MOD_DIR / "data")
    gated_rec, gated_adv = _partition_optional_data(
        MOD_DIR / "data", MOD_DIR / "src" / "optional_data.rs"
    )
    merged_lang = _merge_api_lang(JAR_PATH, MOD_DIR)

    # Generate MC 26.4.1 item model definitions (assets/ae2wtlib/items/<id>.json).
    for item_id in ITEMS:
        cc.write_item_definition(MOD_DIR, "ae2wtlib", item_id)

    _write_blocks_atlas(MOD_DIR)

    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Keep NOTICE inside mod/ so cargo-horizon-mod packs attribution into .hmod.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.is_file():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")

    print(
        f"[PERMISSIVE] data={counts} assets={assets} "
        f"recipes={recipes} gated={{recipes:{gated_rec}, advancements:{gated_adv}}} "
        f"api_lang_merged={merged_lang} item_defs={len(ITEMS)} "
        f"atlas_sprites={len(ITEMS)} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
