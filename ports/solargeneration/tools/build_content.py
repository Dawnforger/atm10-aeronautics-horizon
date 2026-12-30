#!/usr/bin/env python3
"""Generate Horizon 26.4.1 mod/assets and mod/data for SolarGeneration from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (GNU AGPLv3 - original attribution preserved).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/SolarGeneration-1.21.1-7.0.3.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MOD_ID = "solargeneration"

TIERS = [
    "leadstone",
    "hardened",
    "redstone",
    "signalum",
    "resonant",
    "advanced",
    "ultimate",
]

ALL_ITEMS = (
    ["lapis_shard", "photovoltaic_cell"]
    + [f"solar_core_{t}" for t in TIERS]
    + [f"solar_panel_{t}" for t in TIERS]
    + [f"solar_helmet_{t}" for t in TIERS]
)


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, sort_keys=True) + "\n", encoding="utf-8")


def convert_ingredient_26(ing: object) -> object:
    """Convert 1.21.1 recipe ingredient objects to 26.4.1 string form."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [convert_ingredient_26(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return ing["item"]
        if "tag" in ing and len(ing) == 1:
            return "#" + ing["tag"].lstrip("#")
        if "item" in ing:
            return ing["item"]
        if "tag" in ing:
            return "#" + ing["tag"].lstrip("#")
    return ing


def convert_recipe_26(recipe: dict) -> dict:
    """Convert a 1.21.1 crafting recipe JSON dict to Horizon 26.4.1 format."""
    out = dict(recipe)
    out.pop("neoforge:conditions", None)
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: convert_ingredient_26(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [convert_ingredient_26(v) for v in out["ingredients"]]
    if "ingredient" in out:
        out["ingredient"] = convert_ingredient_26(out["ingredient"])
    return out


def loot_26(node: object) -> object:
    """Convert 1.21.1 loot table JSON to Horizon 26.4.1 format (matching occultism-port).

    Fixes MC 1.21.1 -> 26.4.1 schema differences:
    - Integer `rolls` (`1.0` -> `1`) matching vanilla 26.4.1 loot tables.
    - Replaces removed `minecraft:copy_name` modifier by including `minecraft:custom_name`
      in `minecraft:copy_components`.
    - Rewrites `solargeneration:energy` -> `minecraft:custom_data`, matching our Horizon
      `block_entity_collect_components` hook.
    - Emits single-element `modifier` lists as an object matching vanilla 26.4.1.
    """
    if isinstance(node, list):
        return [loot_26(n) for n in node]
    if not isinstance(node, dict):
        return node
    out: dict = {}
    for key, value in node.items():
        if key == "neoforge:conditions":
            continue
        if key == "conditions":
            conditions = [loot_condition_26(c) for c in value]
            out["condition"] = (
                conditions[0]
                if len(conditions) == 1
                else {"type": "minecraft:all_of", "terms": conditions}
            )
        elif key == "rolls" and isinstance(value, float) and value.is_integer():
            out[key] = int(value)
        elif key == "functions":
            funcs = []
            copy_components_idx: int | None = None
            wants_custom_name = False
            for f in value:
                converted = loot_26({("type" if k == "function" else k): v for k, v in f.items()})
                if isinstance(converted, dict) and converted.get("type") == "minecraft:copy_name":
                    wants_custom_name = True
                    continue
                if (
                    isinstance(converted, dict)
                    and converted.get("type") == "minecraft:copy_components"
                    and isinstance(converted.get("include"), list)
                ):
                    converted["include"] = [
                        "minecraft:custom_data" if c == "solargeneration:energy" else c
                        for c in converted["include"]
                    ]
                    copy_components_idx = len(funcs)
                funcs.append(converted)
            if wants_custom_name:
                if copy_components_idx is not None:
                    inc = funcs[copy_components_idx]["include"]
                    if "minecraft:custom_name" not in inc:
                        inc.insert(0, "minecraft:custom_name")
                else:
                    funcs.insert(
                        0,
                        {
                            "type": "minecraft:copy_components",
                            "source": "block_entity",
                            "include": ["minecraft:custom_name"],
                        },
                    )
            if len(funcs) == 1:
                out["modifier"] = funcs[0]
            elif funcs:
                out["modifier"] = funcs
        elif key == "bonus_rolls" and not value:
            continue
        else:
            out[key] = loot_26(value)
    return out


def loot_condition_26(condition: dict) -> object:
    kind = condition.get("condition")
    if kind == "minecraft:block_state_property":
        return {
            "type": "minecraft:match_block",
            "blocks": condition["block"],
            "state": condition.get("properties", {}),
        }
    out: dict = {"type": kind}
    for key, value in condition.items():
        if key == "term":
            out[key] = loot_condition_26(value)
        elif key == "terms":
            out[key] = [loot_condition_26(c) for c in value]
        elif key != "condition":
            out[key] = loot_26(value)
    return out


def convert_advancement_26(adv: dict) -> dict:
    """Convert 1.21.1 advancement JSON to Horizon 26.4.1 schema."""
    out = dict(adv)
    out.pop("neoforge:conditions", None)
    if isinstance(out.get("display"), dict):
        display = dict(out["display"])
        bg = display.get("background")
        if isinstance(bg, str) and bg.startswith(f"{MOD_ID}:textures/") and bg.endswith(".png"):
            display["background"] = f"{MOD_ID}:" + bg[len(f"{MOD_ID}:textures/") : -len(".png")]
        out["display"] = display
    if isinstance(out.get("criteria"), dict):
        criteria = {}
        for cname, cdata in out["criteria"].items():
            if isinstance(cdata, dict) and cdata.get("trigger") == "minecraft:recipe_unlocked":
                cdata = dict(cdata)
                cond = cdata.get("conditions")
                if isinstance(cond, dict) and "recipe" in cond and "recipes" not in cond:
                    cond = dict(cond)
                    cond["recipes"] = cond.pop("recipe")
                    cdata["conditions"] = cond
            criteria[cname] = cdata
        out["criteria"] = criteria
    return out


def main() -> None:
    assets_out = MOD_DIR / "assets"
    data_out = MOD_DIR / "data"
    if assets_out.exists():
        shutil.rmtree(assets_out)
    if data_out.exists():
        shutil.rmtree(data_out)
    assets_out.mkdir(parents=True, exist_ok=True)
    data_out.mkdir(parents=True, exist_ok=True)

    counts = {
        "assets": 0,
        "item_defs": 0,
        "equipment": 0,
        "recipes": 0,
        "loot_tables": 0,
        "tags": 0,
        "advancements": 0,
    }

    with zipfile.ZipFile(JAR_PATH, "r") as z:
        for info in z.infolist():
            name = info.filename
            if name.endswith("/"):
                continue

            # 1. Extract assets/solargeneration/
            if name.startswith(f"assets/{MOD_ID}/"):
                rel = name[len("assets/"):]
                dst = assets_out / rel
                dst.parent.mkdir(parents=True, exist_ok=True)
                dst.write_bytes(z.read(name))
                counts["assets"] += 1

                # Mirror 1.21.1 armor layer textures to 26.4.1 entity/equipment/humanoid path
                if rel.startswith(f"{MOD_ID}/textures/model/armor/solar_helmet_") and rel.endswith(".png"):
                    fname = Path(rel).name
                    eq_tex = assets_out / MOD_ID / "textures" / "entity" / "equipment" / "humanoid" / fname
                    eq_tex.parent.mkdir(parents=True, exist_ok=True)
                    eq_tex.write_bytes(z.read(name))

            # 2. Extract and convert recipes
            elif name.startswith(f"data/{MOD_ID}/recipe/") and name.endswith(".json"):
                raw = json.loads(z.read(name).decode("utf-8"))
                if not cc.should_keep_neoforge_conditions(raw, {"minecraft", MOD_ID}):
                    continue
                dst = data_out / name[len("data/"):]
                write_json(dst, convert_recipe_26(raw))
                counts["recipes"] += 1

            # 3. Extract and convert loot tables
            elif name.startswith(f"data/{MOD_ID}/loot_table/") and name.endswith(".json"):
                raw = json.loads(z.read(name).decode("utf-8"))
                dst = data_out / name[len("data/"):]
                write_json(dst, loot_26(raw))
                counts["loot_tables"] += 1

            # 4. Extract tags (solargeneration, plus minecraft/c additive tags)
            elif (
                (
                    name.startswith(f"data/{MOD_ID}/tags/")
                    or name.startswith("data/minecraft/tags/")
                    or name.startswith("data/c/tags/")
                )
                and name.endswith(".json")
            ):
                raw = json.loads(z.read(name).decode("utf-8"))
                dst = data_out / name[len("data/"):]
                write_json(dst, raw)
                counts["tags"] += 1

            # 5. Extract and convert all advancements (root + 7 panels + 7 helmets + 31 recipe unlocks)
            elif name.startswith(f"data/{MOD_ID}/advancement/") and name.endswith(".json"):
                raw = json.loads(z.read(name).decode("utf-8"))
                dst = data_out / name[len("data/"):]
                write_json(dst, convert_advancement_26(raw))
                counts["advancements"] += 1

    # 6. Generate 26.4.1 client item definitions: assets/solargeneration/items/<id>.json
    for item_id in ALL_ITEMS:
        write_json(
            assets_out / MOD_ID / "items" / f"{item_id}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"{MOD_ID}:item/{item_id}",
                }
            },
        )
        counts["item_defs"] += 1

    # 7. Generate 26.4.1 equipment asset definitions for all 7 solar helmets
    for tier in TIERS:
        write_json(
            assets_out / MOD_ID / "equipment" / f"solar_helmet_{tier}.json",
            {
                "layers": {
                    "humanoid": [
                        {
                            "texture": f"{MOD_ID}:solar_helmet_{tier}",
                        }
                    ]
                }
            },
        )
        counts["equipment"] += 1

    # 8. Copy upstream LICENSE/NOTICE files if present (and bundle NOTICE inside mod/ for .hmod)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    port_notice = PORT_DIR / "NOTICE"
    if port_notice.exists():
        shutil.copy2(port_notice, MOD_DIR / "NOTICE")

    print(f"[PERMISSIVE_EXTRACT] SolarGeneration content built: {counts}")


if __name__ == "__main__":
    main()
