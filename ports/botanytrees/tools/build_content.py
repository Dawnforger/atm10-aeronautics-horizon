#!/usr/bin/env python3
"""Generate Horizon 26.4.1 data, icon, license, and Rust catalog for BotanyTrees.

Source jar: botanytrees-neoforge-1.21.1-21.1.7.jar
Asset policy: PERMISSIVE_EXTRACT (LGPL v2.1)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/botanytrees-neoforge-1.21.1-21.1.7.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_OUT = MOD_DIR / "data" / "botanytrees"
TREE_DATA_RS = MOD_DIR / "src" / "tree_data.rs"
ICON_OUT = MOD_DIR / "icon.png"

# Only emit static loot_table JSON files for vanilla + mods currently installed in dist/.
# All 368 upstream recipes still populate src/tree_data.rs for /botanytrees & dynamic lookup.
INSTALLED_NAMESPACES = frozenset({
    "aether",
    "allthemodium",
    "ars_elemental",
    "forbidden_arcanus",
    "herbsandharvest",
    "merrymaking",
    "minecraft",
})

# `botanypots:block_derived_crop` is not registered by any active Horizon mod
# (botanypots_wasm is refused on 0342a42), so omit static recipe JSON files to
# prevent 99+ skipped-recipe warnings during boot.
EMIT_RECIPES = False


def extract_tool_predicate(cond: dict) -> str | None:
    """Detect shears / silk_touch predicates, including upstream find-replace typos."""
    if cond.get("condition") != "minecraft:match_tool":
        return None
    # Upstream biomesoplenty/orange_maple.json has `porangeicate` and
    # biomesoplenty/yellow_maple.json has `pyellowicate` (sed s/red/orange|yellow/ typo).
    predicate = cond.get("predicate") or cond.get("porangeicate") or cond.get("pyellowicate") or {}
    if predicate.get("items") in ("minecraft:shears", ["minecraft:shears"]):
        return "minecraft:tool/can_shear"
    if "minecraft:silk_touch" in json.dumps(predicate):
        return "minecraft:tool/can_silk_touch"
    raise ValueError(f"Unsupported match_tool predicate: {cond!r}")


def loot_condition_26(cond: dict) -> object:
    """Convert a 1.21.1 loot condition to Horizon 26.4.1 format."""
    kind = cond.get("condition")
    if kind == "minecraft:match_tool":
        named = extract_tool_predicate(cond)
        if named is not None:
            return named
    if kind == "minecraft:block_state_property":
        return {
            "type": "minecraft:match_block",
            "blocks": cond["block"],
            "state": cond.get("properties", {}),
        }
    out: dict[str, object] = {"type": kind}
    for key, value in cond.items():
        if key == "condition":
            continue
        if key == "term" and isinstance(value, dict):
            out[key] = loot_condition_26(value)
        elif key == "terms" and isinstance(value, list):
            out[key] = [loot_condition_26(c) for c in value]
        else:
            out[key] = loot_26(value)
    return out


def loot_26(node: object) -> object:
    """Convert a 1.21.1 loot table JSON tree into Horizon 26.4.1 shape.

    Follows occultism-port's verified 26.x schema:
      - strips `bookshelf:load_conditions`, `neoforge:conditions`, `forge:conditions`
      - `conditions` -> `condition` (single entry or `minecraft:all_of`)
      - `condition` field -> `type`
      - `functions` -> `modifier` (`function` -> `type`, drops default `"add": false`)
      - `minecraft:match_tool` shears/silk_touch -> named vanilla predicates
      - drops zero `bonus_rolls`
    """
    if isinstance(node, list):
        return [loot_26(n) for n in node]
    if not isinstance(node, dict):
        return node
    out: dict[str, object] = {}
    for key, value in node.items():
        if key in ("bookshelf:load_conditions", "neoforge:conditions", "forge:conditions"):
            continue
        if key == "conditions" and isinstance(value, list):
            converted = [loot_condition_26(c) for c in value]
            out["condition"] = (
                converted[0]
                if len(converted) == 1
                else {"type": "minecraft:all_of", "terms": converted}
            )
        elif key == "functions" and isinstance(value, list):
            mods = []
            for f in value:
                mf = {("type" if k == "function" else k): v for k, v in f.items()}
                if mf.get("type") == "minecraft:set_count" and mf.get("add") is False:
                    mf.pop("add", None)
                mods.append(loot_26(mf))
            out["modifier"] = mods
        elif key == "bonus_rolls" and not value:
            continue
        else:
            out[key] = loot_26(value)
    return out


def strip_load_conditions(obj: dict) -> dict:
    out = dict(obj)
    out.pop("bookshelf:load_conditions", None)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)
    return out


def parse_drop_leaf(entry: dict) -> dict:
    """Parse one `minecraft:item` loot entry into a compact Rust descriptor."""
    if entry.get("type") != "minecraft:item":
        raise ValueError(f"Expected minecraft:item entry, got {entry!r}")
    item = entry["name"]
    min_count = 1
    max_count = 1
    for fn in entry.get("functions", []):
        if fn.get("function") != "minecraft:set_count":
            raise ValueError(f"Unsupported loot function: {fn!r}")
        cnt = fn["count"]
        if isinstance(cnt, (int, float)):
            min_count = max_count = int(cnt)
        elif isinstance(cnt, dict) and cnt.get("type") == "minecraft:uniform":
            min_count = int(cnt["min"])
            max_count = int(cnt["max"])
        else:
            raise ValueError(f"Unsupported count provider: {cnt!r}")
    chance = 1.0
    tool = "None"
    for cond in entry.get("conditions", []):
        ctype = cond.get("condition")
        if ctype == "minecraft:random_chance":
            chance = float(cond["chance"])
        elif ctype == "minecraft:match_tool":
            named = extract_tool_predicate(cond)
            if named == "minecraft:tool/can_shear":
                tool = "Shears"
            elif named == "minecraft:tool/can_silk_touch":
                tool = "SilkTouch"
            else:
                raise ValueError(f"Unsupported tool predicate: {cond!r}")
        else:
            raise ValueError(f"Unsupported loot condition: {cond!r}")
    weight = int(entry.get("weight", 1))
    return {
        "item": item,
        "min_count": min_count,
        "max_count": max_count,
        "chance": chance,
        "tool": tool,
        "weight": weight,
    }


def parse_pools(loot_table: dict) -> list[dict]:
    """Parse all pools from a raw upstream loot table JSON."""
    pools = []
    for pool in loot_table.get("pools", []):
        entries = pool.get("entries", [])
        if len(entries) == 1 and entries[0].get("type") == "minecraft:alternatives":
            children = [parse_drop_leaf(c) for c in entries[0]["children"]]
            pools.append({"kind": "Alternatives", "items": children})
        elif len(entries) == 1 and entries[0].get("type") == "minecraft:item":
            pools.append({"kind": "Single", "items": [parse_drop_leaf(entries[0])]})
        elif len(entries) > 1:
            children = [parse_drop_leaf(c) for c in entries]
            pools.append({"kind": "Weighted", "items": children})
        else:
            raise ValueError(f"Unsupported pool shape: {pool!r}")
    return pools


def rust_str(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def rust_opt_str(s: str | None) -> str:
    return f"Some({rust_str(s)})" if s is not None else "None"


def fmt_f64(v: float) -> str:
    if v == int(v):
        return f"{int(v)}.0"
    return repr(v)


def fmt_f32(v: float) -> str:
    if v == int(v):
        return f"{int(v)}.0"
    return repr(float(v))


def generate_tree_data_rs(records: list[dict]) -> str:
    lines = [
        "// @generated by tools/build_content.py from botanytrees-neoforge-1.21.1-21.1.7.jar.",
        "// Do not edit by hand; re-run `python3 tools/build_content.py`.",
        "",
        "use crate::rules::{DropEntry, DropPool, RenderOptions, ToolRequirement, TreeRecipe};",
        "",
        f"/// Total number of upstream BotanyTrees crop recipes.",
        f"pub const TREE_COUNT: usize = {len(records)};",
        "",
        "/// All 368 upstream `botanypots:block_derived_crop` recipes and parsed drop pools,",
        "/// ordered deterministically by recipe id.",
        "pub const TREE_RECIPES: &[TreeRecipe] = &[",
    ]
    for rec in records:
        lines.append("    TreeRecipe {")
        lines.append(f"        id: {rust_str(rec['id'])},")
        lines.append(f"        namespace: {rust_str(rec['namespace'])},")
        lines.append(f"        block: {rust_str(rec['block'])},")
        lines.append(f"        grow_time: {rec['grow_time']},")
        lines.append(f"        soil_tag: {rust_opt_str(rec['soil_tag'])},")
        rot = rust_opt_str(rec["render_rotation"])
        if rec["render_offset"] is not None:
            ox, oy, oz = rec["render_offset"]
            off = f"Some([{fmt_f32(ox)}, {fmt_f32(oy)}, {fmt_f32(oz)}])"
        else:
            off = "None"
        lines.append(f"        render: RenderOptions {{ rotation: {rot}, offset: {off} }},")
        lines.append(f"        loot_table: {rust_str(rec['loot_table'])},")
        lines.append("        pools: &[")
        for pool in rec["pools"]:
            lines.append(f"            DropPool::{pool['kind']}(&[")
            for item in pool["items"]:
                lines.append(
                    "                DropEntry { "
                    f"item: {rust_str(item['item'])}, "
                    f"min_count: {item['min_count']}, "
                    f"max_count: {item['max_count']}, "
                    f"chance: {fmt_f64(item['chance'])}, "
                    f"tool: ToolRequirement::{item['tool']}, "
                    f"weight: {item['weight']} "
                    "},"
                )
            lines.append("            ]),")
        lines.append("        ],")
        lines.append("    },")
    lines.append("];")
    lines.append("")
    return "\n".join(lines)


def main() -> None:
    if DATA_OUT.exists():
        shutil.rmtree(DATA_OUT)
    DATA_OUT.mkdir(parents=True, exist_ok=True)

    recipes_written = 0
    loots_written = 0
    fixed_typos = 0
    records: list[dict] = []

    with zipfile.ZipFile(JAR_PATH) as z:
        recipe_names = sorted(
            n for n in z.namelist()
            if n.startswith("data/botanytrees/recipe/") and n.endswith(".json")
        )
        loot_names = sorted(
            n for n in z.namelist()
            if n.startswith("data/botanytrees/loot_table/") and n.endswith(".json")
        )

        raw_loots: dict[str, dict] = {}
        for lname in loot_names:
            raw_text = z.read(lname).decode("utf-8")
            if "porangeicate" in raw_text or "pyellowicate" in raw_text:
                fixed_typos += 1
            raw_obj = json.loads(raw_text)
            rel_loot = lname.removeprefix("data/botanytrees/loot_table/tree_drops/").removesuffix(".json")
            expected_seq = f"botanytrees:{rel_loot}"
            if raw_obj.get("random_sequence") != expected_seq:
                # Upstream woolytrees/jeb.json carries copy-pasted random_sequence "botanytrees:woolytrees/wooly".
                raw_obj["random_sequence"] = expected_seq
                fixed_typos += 1
            raw_loots[lname] = raw_obj
            loot_ns = rel_loot.split("/", 1)[0]
            if loot_ns in INSTALLED_NAMESPACES:
                converted = loot_26(raw_obj)
                out_path = MOD_DIR / lname
                cc.write_json(out_path, converted)
                loots_written += 1

        for rname in recipe_names:
            raw_obj = json.loads(z.read(rname).decode("utf-8"))
            cleaned = strip_load_conditions(raw_obj)
            rel_id = rname.removeprefix("data/botanytrees/recipe/").removesuffix(".json")
            block = cleaned["block"]
            ns = block.split(":", 1)[0]
            if EMIT_RECIPES and ns in INSTALLED_NAMESPACES:
                out_path = MOD_DIR / rname
                cc.write_json(out_path, cleaned)
                recipes_written += 1
            grow_time = int(cleaned["grow_time"])
            soil_tag = cleaned.get("soil", {}).get("tag") if isinstance(cleaned.get("soil"), dict) else None
            ro = cleaned.get("render_options") or {}
            render_rotation = ro.get("rotation")
            render_offset = ro.get("offset")
            loot_id = cleaned["drops"][0]["table_id"]
            lns, lpath = loot_id.split(":", 1)
            loot_key = f"data/{lns}/loot_table/{lpath}.json"
            pools = parse_pools(raw_loots[loot_key])

            records.append(
                {
                    "id": rel_id,
                    "namespace": ns,
                    "block": block,
                    "grow_time": grow_time,
                    "soil_tag": soil_tag,
                    "render_rotation": render_rotation,
                    "render_offset": render_offset,
                    "loot_table": loot_id,
                    "pools": pools,
                }
            )

        # Upstream LGPL v2.1 logo (16x16 PNG)
        if "logo_botanytrees.png" in z.namelist():
            ICON_OUT.write_bytes(z.read("logo_botanytrees.png"))

    records.sort(key=lambda r: r["id"])
    TREE_DATA_RS.write_text(generate_tree_data_rs(records), encoding="utf-8")
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Preserve upstream LGPL-2.1 license and attribution inside the packaged .hmod data half.
    lic_dir = DATA_OUT / "license"
    lic_dir.mkdir(parents=True, exist_ok=True)
    upstream_lic = PORT_DIR / "UPSTREAM-license_botanytrees.txt"
    notice_file = PORT_DIR / "NOTICE"
    if upstream_lic.exists():
        shutil.copy2(upstream_lic, lic_dir / "license.txt")
        shutil.copy2(upstream_lic, MOD_DIR / "LICENSE")
    if notice_file.exists():
        shutil.copy2(notice_file, lic_dir / "notice.txt")
        shutil.copy2(notice_file, MOD_DIR / "NOTICE")

    namespaces = sorted({r["namespace"] for r in records})
    custom_soils = sum(1 for r in records if r["soil_tag"] is not None)
    render_opts = sum(
        1 for r in records if r["render_rotation"] is not None or r["render_offset"] is not None
    )
    print(
        f"[PERMISSIVE_EXTRACT] recipes={recipes_written} loot_tables={loots_written} "
        f"namespaces={len(namespaces)} custom_soils={custom_soils} render_opts={render_opts} "
        f"upstream_typos_fixed={fixed_typos} licenses={licenses}"
    )


if __name__ == "__main__":
    main()
