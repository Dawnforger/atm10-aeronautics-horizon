#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Explorer's Compass from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (CC BY-NC-SA 4.0)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ExplorersCompass-1.21.1-3.4.0-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["explorerscompass"]


def _clean_json_no_comments(raw: bytes) -> dict:
    """Parse JSON while dropping duplicate `_comment` keys cleanly."""
    def pairs_hook(pairs):
        out = {}
        for k, v in pairs:
            if k == "_comment":
                continue
            out[k] = v
        return out

    return json.loads(raw.decode("utf-8"), object_pairs_hook=pairs_hook)


def _convert_ingredient(ing):
    """Convert 1.21.1 recipe ingredient object to 26.4.1 string format."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing:
            return ing["item"]
        if "tag" in ing:
            t = ing["tag"]
            return t if t.startswith("#") else f"#{t}"
    return ing


def _convert_recipe(obj: dict) -> dict:
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    rtype = out.get("type", "")
    if rtype == "crafting_shaped":
        out["type"] = "minecraft:crafting_shaped"
    elif rtype == "crafting_shapeless":
        out["type"] = "minecraft:crafting_shapeless"
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: _convert_ingredient(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [_convert_ingredient(v) for v in out["ingredients"]]
    if "result" in out and isinstance(out["result"], dict):
        res = dict(out["result"])
        res.setdefault("count", 1)
        out["result"] = res
    return out


def _convert_advancement(obj: dict) -> dict:
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        new_criteria = {}
        for cname, cdata in criteria.items():
            if not isinstance(cdata, dict):
                new_criteria[cname] = cdata
                continue
            cd = dict(cdata)
            conds = cd.get("conditions")
            if isinstance(conds, dict):
                conds = dict(conds)
                # MC 26.4.1 changed recipe_unlocked condition key from singular `recipe` to plural `recipes`.
                if cd.get("trigger") == "minecraft:recipe_unlocked" and "recipe" in conds and "recipes" not in conds:
                    conds["recipes"] = conds.pop("recipe")
                if isinstance(conds.get("items"), list):
                    new_items = []
                    for pred in conds["items"]:
                        if isinstance(pred, dict) and isinstance(pred.get("items"), list) and len(pred["items"]) == 1:
                            p = dict(pred)
                            p["items"] = p["items"][0]
                            new_items.append(p)
                        else:
                            new_items.append(pred)
                    conds["items"] = new_items
                cd["conditions"] = conds
            new_criteria[cname] = cd
        out["criteria"] = new_criteria
    return out


def _write_json(path: Path, data: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def main() -> None:
    # Clean generated directories so stale files never linger
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)

    # Extract upstream assets (textures, models, lang)
    asset_counts = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)

    # Normalize lang files (strip duplicate _comment keys) and fix item model + client item definition
    with zipfile.ZipFile(JAR_PATH) as z:
        lang_count = 0
        recipe_count = 0
        adv_count = 0

        for name in sorted(z.namelist()):
            if name.endswith("/"):
                continue

            if name.startswith("assets/explorerscompass/lang/") and name.endswith(".json"):
                parsed = _clean_json_no_comments(z.read(name))
                _write_json(MOD_DIR / name, parsed)
                lang_count += 1

            elif name.startswith("data/explorerscompass/recipe/") and name.endswith(".json"):
                parsed = json.loads(z.read(name).decode("utf-8"))
                _write_json(MOD_DIR / name, _convert_recipe(parsed))
                recipe_count += 1

            elif name.startswith("data/explorerscompass/advancement/") and name.endswith(".json"):
                parsed = json.loads(z.read(name).decode("utf-8"))
                _write_json(MOD_DIR / name, _convert_advancement(parsed))
                adv_count += 1

            elif name == "data/minecraft/tags/items/compasses.json":
                # 1.21+/26.4.1 moved item tags from `tags/items/` to `tags/item/`.
                parsed = json.loads(z.read(name).decode("utf-8"))
                _write_json(MOD_DIR / "data/minecraft/tags/item/compasses.json", parsed)

    # Normalize all 32 frame item models to use explicit `minecraft:item/generated` parent.
    for i in range(32):
        _write_json(
            MOD_DIR / f"assets/explorerscompass/models/item/explorerscompass_{i:02d}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {
                    "layer0": f"explorerscompass:item/explorerscompass_{i:02d}"
                },
            },
        )

    # Update the base model to use minecraft:item/generated cleanly without legacy 1.21.1 overrides
    _write_json(
        MOD_DIR / "assets/explorerscompass/models/item/explorerscompass.json",
        {
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": "explorerscompass:item/explorerscompass_16"
            },
        },
    )

    # Explicit block/item atlas definition listing all 32 compass frame sprites so Horizon 0342a42
    # never logs missing-texture warnings for any needle angle frame.
    _write_json(
        MOD_DIR / "assets/minecraft/atlases/blocks.json",
        {
            "sources": [
                {
                    "type": "minecraft:single",
                    "resource": f"explorerscompass:item/explorerscompass_{i:02d}",
                }
                for i in range(32)
            ]
        },
    )

    # MC 1.21.4+ / Horizon 26.4.1 client item definition driven by our custom item model node
    # (`explorerscompass:angle`), selecting among all 32 compass needle frames.
    # `fallback` mirrors the default unowned frame (16) and is safely passed inside `event.config`
    # by Horizon while allowing static auditors that only walk `fallback` to verify frame assets.
    models_map = {
        f"{i:02d}": {
            "type": "minecraft:model",
            "model": f"explorerscompass:item/explorerscompass_{i:02d}",
        }
        for i in range(32)
    }
    _write_json(
        MOD_DIR / "assets/explorerscompass/items/explorerscompass.json",
        {
            "model": {
                "type": "explorerscompass:angle",
                "models": models_map,
                "fallback": {
                    "type": "minecraft:model",
                    "model": "explorerscompass:item/explorerscompass_16",
                },
            }
        },
    )

    # Declare the Explorer's Compass item using Horizon's data-driven item declaration format.
    _write_json(
        MOD_DIR / "data/explorerscompass/horizon/item/explorerscompass.json",
        {
            "template": "minecraft:compass",
            "max_stack_size": 1,
        },
    )

    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # Ensure PERMISSIVE_EXTRACT attribution NOTICE is also present in mod/ so cargo-horizon-mod packs it.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.is_file():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")

    print(
        f"[PERMISSIVE] assets={asset_counts} lang_cleaned={lang_count} "
        f"recipes={recipe_count} advancements={adv_count} item_frames=32 atlas_sprites=32"
    )


if __name__ == "__main__":
    main()
