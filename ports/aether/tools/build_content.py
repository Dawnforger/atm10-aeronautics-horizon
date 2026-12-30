#!/usr/bin/env python3
"""Build Horizon 26.4.1 data and clean-room JSON overrides for The Aether (`aether`).

Asset policy: ARR_USE_JAR
- Upstream Assets (textures, models, sounds, lang, blockstates, fonts, particles, shaders)
  are All Rights Reserved and are NEVER copied into `mod/assets/` or `.hmod`.
  They are wired strictly via the client-only `[[jar]]` layer in `mod/horizon-mod.toml`.
- `mod/assets/aether/items/*.json` are MC 26.4.1 item model definitions (introduced in 1.21.4,
  absent from the 1.21.1 jar).
- A small set of clean-room blockstate/model JSON overrides fix nested `nitrogen_internals:`
  missing parent models (`aerogel_stairs`, `aerogel_wall`) and template property mismatches
  (`pillar_top`, `unstable_obsidian`, `berry_bush_stem`, `treasure_chest`, `chest_mimic`,
  `boss_doorway_*`). ZERO media files and ZERO byte-identical upstream JSONs are placed in
  `mod/assets/`.
- Upstream Code/Data are clean-room ported in Rust (`mod/src/`) with Horizon 26.4.1
  recipe/tag/loot-table JSON normalized below.
"""
from __future__ import annotations

import hashlib
import json
import os
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/aether-1.21.1-1.5.10-neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
HORIZON_HOME = PORT_DIR / ".work" / "horizon-home"

VANILLA_RECIPE_TYPES = {
    "minecraft:crafting_shaped",
    "minecraft:crafting_shapeless",
    "minecraft:smelting",
    "minecraft:blasting",
    "minecraft:stonecutting",
    "minecraft:smithing_transform",
}

# Map common NeoForge #c: item tags to vanilla items/tags so we don't emit a shared `c` namespace.
COMMON_TAG_MAP = {
    "#c:chests/wooden": "minecraft:chest",
    "#c:dusts/glowstone": "minecraft:glowstone_dust",
    "#c:dusts/redstone": "minecraft:redstone",
    "#c:feathers": "minecraft:feather",
    "#c:gems/diamond": "minecraft:diamond",
    "#c:ingots/gold": "minecraft:gold_ingot",
    "#c:ingots/iron": "minecraft:iron_ingot",
    "#c:leathers": "minecraft:leather",
    "#c:rods/wooden": "minecraft:stick",
    "#c:strings": "minecraft:string",
    "#c:tools/shear": "minecraft:shears",
}

FORBIDDEN_MEDIA_EXTS = {
    ".png", ".jpg", ".jpeg", ".webp", ".ogg", ".wav", ".mp3", ".ttf", ".otf", ".fsh", ".vsh",
}

LOOT_COND_RENAMES = {
    "minecraft:block_state_property": "minecraft:match_block",
    "block_state_property": "minecraft:match_block",
}


def to_int_if_whole(v: object) -> object:
    if isinstance(v, float) and v.is_integer():
        return int(v)
    return v


def convert_ingredient_26(obj: object) -> object:
    """Convert 1.21.1 recipe ingredient dicts to Horizon 26.4.1 flat strings."""
    if isinstance(obj, list):
        return [convert_ingredient_26(x) for x in obj]
    if isinstance(obj, dict):
        if "item" in obj and isinstance(obj["item"], str):
            return obj["item"]
        if "tag" in obj and isinstance(obj["tag"], str):
            tag = "#" + obj["tag"].lstrip("#")
            return COMMON_TAG_MAP.get(tag, tag)
    if isinstance(obj, str):
        return COMMON_TAG_MAP.get(obj, obj)
    return obj


def convert_recipe_26(data: dict, rel_name: str) -> dict:
    """Normalize a standard vanilla recipe dict to Horizon 26.4.1 shape."""
    out = cc.strip_neoforge_conditions(data)
    if "key" in out and isinstance(out["key"], dict):
        out["key"] = {k: convert_ingredient_26(v) for k, v in out["key"].items()}
    if "ingredients" in out and isinstance(out["ingredients"], list):
        out["ingredients"] = [convert_ingredient_26(v) for v in out["ingredients"]]
    if "ingredient" in out:
        out["ingredient"] = convert_ingredient_26(out["ingredient"])
    for k in ("template", "base", "addition"):
        if k in out:
            out[k] = convert_ingredient_26(out[k])
    # Fix 1.21.1 -> 26.4.1 item components on recipe results (e.g. swet_banner.json).
    result = out.get("result")
    if isinstance(result, dict) and isinstance(result.get("components"), dict):
        comps = dict(result["components"])
        comps.pop("minecraft:hide_additional_tooltip", None)
        if isinstance(comps.get("minecraft:item_name"), str) and comps["minecraft:item_name"].startswith("{"):
            try:
                comps["minecraft:item_name"] = json.loads(comps["minecraft:item_name"])
            except Exception:
                pass
        result = dict(result)
        if comps:
            result["components"] = comps
        else:
            result.pop("components", None)
        out["result"] = result
    return out


def is_silk_touch_cond(cond: dict) -> bool:
    if cond.get("condition") != "minecraft:match_tool":
        return False
    pred = cond.get("predicate") or {}
    enchs = ((pred.get("predicates") or {}).get("minecraft:enchantments")) or []
    return any(isinstance(e, dict) and e.get("enchantments") == "minecraft:silk_touch" for e in enchs)


def is_shear_cond(cond: dict) -> bool:
    if cond.get("condition") != "minecraft:match_tool":
        return False
    pred = cond.get("predicate") or {}
    items = pred.get("items")
    return items in ("#c:tools/shear", "minecraft:shears")


def convert_condition_26(cond: object) -> object:
    """Convert a single 1.21.1 loot condition to Horizon 26.4.1 shape."""
    if isinstance(cond, str):
        return cond
    if not isinstance(cond, dict):
        return cond
    if is_silk_touch_cond(cond):
        return "minecraft:tool/can_silk_touch"
    if is_shear_cond(cond):
        return "minecraft:tool/can_shear"

    raw_c = cond.get("condition")
    if isinstance(raw_c, str):
        ctype = LOOT_COND_RENAMES.get(raw_c, raw_c)
        out: dict = {"type": ctype}
        if ctype == "minecraft:match_block":
            if "block" in cond:
                out["blocks"] = cond["block"]
            elif "blocks" in cond:
                out["blocks"] = cond["blocks"]
            if "properties" in cond:
                out["state"] = {str(k): str(v) for k, v in cond["properties"].items()}
            elif "state" in cond:
                out["state"] = {str(k): str(v) for k, v in cond["state"].items()}
            return out
        for k, v in cond.items():
            if k in ("condition", "neoforge:conditions"):
                continue
            if k == "terms" and isinstance(v, list):
                out["terms"] = [convert_condition_26(t) for t in v]
            elif k == "term" and isinstance(v, dict):
                out["term"] = convert_condition_26(v)
            else:
                out[k] = COMMON_TAG_MAP.get(v, v) if isinstance(v, str) else v
        return out
    return cond


def collapse_conditions_26(conds: list) -> object | None:
    converted = [convert_condition_26(c) for c in conds if isinstance(c, (dict, str))]
    if not converted:
        return None
    if len(converted) == 1:
        return converted[0]
    return {"type": "minecraft:all_of", "terms": converted}


def convert_modifier_26(fn: dict) -> dict | None:
    """Convert a single 1.21.1 loot function dict to Horizon 26.4.1 modifier dict."""
    fname = fn.get("function")
    if not isinstance(fname, str):
        return None
    if fname.startswith("aether:"):
        return None
    if fname == "minecraft:copy_name":
        out: dict = {
            "type": "minecraft:copy_components",
            "include": ["minecraft:custom_name"],
            "source": fn.get("source", "block_entity"),
        }
    else:
        out = {"type": fname}
        for k, v in fn.items():
            if k in ("function", "conditions", "neoforge:conditions"):
                continue
            if fname == "minecraft:set_count" and k == "add" and v is False:
                continue
            if k == "count":
                if isinstance(v, dict):
                    c = {}
                    for ck, cv in v.items():
                        c[ck] = to_int_if_whole(cv)
                    out[k] = c
                else:
                    out[k] = to_int_if_whole(v)
            else:
                out[k] = COMMON_TAG_MAP.get(v, v) if isinstance(v, str) else v
    if isinstance(fn.get("conditions"), list):
        c = collapse_conditions_26(fn["conditions"])
        if c is not None:
            out["condition"] = c
    elif "condition" in fn:
        out["condition"] = convert_condition_26(fn["condition"])
    return out


def convert_modifiers_list_26(fns: list) -> object | None:
    kept = []
    for fn in fns:
        if isinstance(fn, dict):
            m = convert_modifier_26(fn)
            if m is not None:
                kept.append(m)
    if not kept:
        return None
    return kept[0] if len(kept) == 1 else kept


def convert_entry_26(entry: dict) -> dict:
    # Convert air entries whose only purpose was aether:spawn_tnt / aether:spawn_xp.
    if entry.get("type") == "minecraft:item" and entry.get("name") == "minecraft:air":
        out: dict = {"type": "minecraft:empty"}
        if "weight" in entry:
            out["weight"] = to_int_if_whole(entry["weight"])
        return out
    out = {}
    for k, v in entry.items():
        if k in ("neoforge:conditions", "conditions", "functions"):
            continue
        if k == "children" and isinstance(v, list):
            out["children"] = [convert_entry_26(c) for c in v if isinstance(c, dict)]
        elif k == "weight":
            out["weight"] = to_int_if_whole(v)
        else:
            out[k] = COMMON_TAG_MAP.get(v, v) if isinstance(v, str) else v
    if isinstance(entry.get("conditions"), list):
        c = collapse_conditions_26(entry["conditions"])
        if c is not None:
            out["condition"] = c
    elif "condition" in entry:
        out["condition"] = convert_condition_26(entry["condition"])
    if isinstance(entry.get("functions"), list):
        m = convert_modifiers_list_26(entry["functions"])
        if m is not None:
            out["modifier"] = m
    return out


def convert_loot_table_26(table: dict) -> dict:
    """Convert a 1.21.1 block loot table JSON dict to exact Horizon 26.4.1 schema."""
    out: dict = {}
    if "type" in table:
        out["type"] = table["type"]
    if isinstance(table.get("functions"), list):
        m = convert_modifiers_list_26(table["functions"])
        if m is not None:
            out["modifier"] = m
    if isinstance(table.get("pools"), list):
        pools = []
        for pool in table["pools"]:
            if not isinstance(pool, dict):
                continue
            p: dict = {}
            if isinstance(pool.get("conditions"), list):
                c = collapse_conditions_26(pool["conditions"])
                if c is not None:
                    p["condition"] = c
            elif "condition" in pool:
                p["condition"] = convert_condition_26(pool["condition"])
            if isinstance(pool.get("entries"), list):
                p["entries"] = [convert_entry_26(e) for e in pool["entries"] if isinstance(e, dict)]
            if isinstance(pool.get("functions"), list):
                m = convert_modifiers_list_26(pool["functions"])
                if m is not None:
                    p["modifier"] = m
            rolls = pool.get("rolls", 1)
            if isinstance(rolls, dict):
                p["rolls"] = {rk: to_int_if_whole(rv) for rk, rv in rolls.items()}
            else:
                p["rolls"] = to_int_if_whole(rolls)
            pools.append(p)
        out["pools"] = pools
    if "random_sequence" in table:
        out["random_sequence"] = table["random_sequence"]
    return out


def ensure_no_arr_leaks() -> None:
    """Safety guard: forbid media files and byte-identical upstream JSONs in mod/assets/."""
    assets_dir = MOD_DIR / "assets"
    if not assets_dir.exists():
        return
    with zipfile.ZipFile(JAR_PATH) as z:
        jar_names = set(z.namelist())
        for p in sorted(assets_dir.rglob("*")):
            if not p.is_file():
                continue
            if p.suffix.lower() in FORBIDDEN_MEDIA_EXTS:
                raise RuntimeError(f"ARR_USE_JAR violation: media file in mod/assets: {p}")
            rel = p.relative_to(MOD_DIR).as_posix()
            if rel in jar_names:
                mh = hashlib.sha256(p.read_bytes()).hexdigest()
                jh = hashlib.sha256(z.read(rel)).hexdigest()
                if mh == jh:
                    raise RuntimeError(f"ARR_USE_JAR violation: byte-identical upstream file: {rel}")


def ensure_jar_layer() -> None:
    """Ensure horizon-mod.toml carries the client-only [[jar]] entry."""
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest:
        env = os.environ.copy()
        env["HORIZON_HOME"] = str(HORIZON_HOME)
        HORIZON_HOME.mkdir(parents=True, exist_ok=True)
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=["assets/aether", "assets/minecraft/atlases"])


def write_cleanroom_overrides() -> int:
    """Write clean-room MC 26.4.1 JSON overrides fixing missing nitrogen_internals parents
    and template blockstate property mismatches (zero upstream media, zero ARR leaks)."""
    count = 0
    aerogel_tex = "aether:block/construction/aerogel"

    # 1. Aerogel stairs (upstream referenced missing nested nitrogen_internals:block/*_translucent)
    for stem, parent in (
        ("aerogel_stairs", "minecraft:block/stairs"),
        ("aerogel_stairs_inner", "minecraft:block/inner_stairs"),
        ("aerogel_stairs_outer", "minecraft:block/outer_stairs"),
    ):
        cc.write_json(
            MOD_DIR / f"assets/aether/models/block/{stem}.json",
            {
                "parent": parent,
                "render_type": "minecraft:translucent",
                "textures": {"bottom": aerogel_tex, "top": aerogel_tex, "side": aerogel_tex},
            },
        )
        count += 1

    # 2. Aerogel wall (standard vanilla wall multipart & models instead of nitrogen_internals).
    # Override ALL 14 jar aerogel_wall_* models so zero `nitrogen_internals:` parents remain.
    cc.write_json(
        MOD_DIR / "assets/aether/blockstates/aerogel_wall.json",
        {
            "multipart": [
                {"when": {"up": "true"}, "apply": {"model": "aether:block/aerogel_wall_post"}},
                {"when": {"north": "low"}, "apply": {"model": "aether:block/aerogel_wall_side", "uvlock": True}},
                {"when": {"east": "low"}, "apply": {"model": "aether:block/aerogel_wall_side", "y": 90, "uvlock": True}},
                {"when": {"south": "low"}, "apply": {"model": "aether:block/aerogel_wall_side", "y": 180, "uvlock": True}},
                {"when": {"west": "low"}, "apply": {"model": "aether:block/aerogel_wall_side", "y": 270, "uvlock": True}},
                {"when": {"north": "tall"}, "apply": {"model": "aether:block/aerogel_wall_side_tall", "uvlock": True}},
                {"when": {"east": "tall"}, "apply": {"model": "aether:block/aerogel_wall_side_tall", "y": 90, "uvlock": True}},
                {"when": {"south": "tall"}, "apply": {"model": "aether:block/aerogel_wall_side_tall", "y": 180, "uvlock": True}},
                {"when": {"west": "tall"}, "apply": {"model": "aether:block/aerogel_wall_side_tall", "y": 270, "uvlock": True}},
            ]
        },
    )
    count += 1
    for stem, parent in (
        ("aerogel_wall_post", "minecraft:block/template_wall_post"),
        ("aerogel_wall_post_nosides", "minecraft:block/template_wall_post"),
        ("aerogel_wall_post_side", "minecraft:block/template_wall_post"),
        ("aerogel_wall_side", "minecraft:block/template_wall_side"),
        ("aerogel_wall_side_with_post", "minecraft:block/template_wall_side"),
        ("aerogel_wall_corner", "minecraft:block/template_wall_side"),
        ("aerogel_wall_plus", "minecraft:block/template_wall_side"),
        ("aerogel_wall_t", "minecraft:block/template_wall_side"),
        ("aerogel_wall_side_tall", "minecraft:block/template_wall_side_tall"),
        ("aerogel_wall_side_tall_with_post", "minecraft:block/template_wall_side_tall"),
        ("aerogel_wall_corner_tall", "minecraft:block/template_wall_side_tall"),
        ("aerogel_wall_plus_tall", "minecraft:block/template_wall_side_tall"),
        ("aerogel_wall_t_tall", "minecraft:block/template_wall_side_tall"),
    ):
        cc.write_json(
            MOD_DIR / f"assets/aether/models/block/{stem}.json",
            {"parent": parent, "render_type": "minecraft:translucent", "textures": {"wall": aerogel_tex}},
        )
        count += 1
    cc.write_json(
        MOD_DIR / "assets/aether/models/item/aerogel_wall.json",
        {"parent": "minecraft:block/wall_inventory", "textures": {"wall": aerogel_tex}},
    )
    count += 1

    # 2b. Aether farmland (upstream references 1.21.1 `minecraft:block/template_farmland`, renamed
    # to `minecraft:block/template_cube_bottom_top_indented` in MC 26.4.1).
    for stem, top_tex in (
        ("aether_farmland", "aether:block/construction/aether_farmland"),
        ("aether_farmland_moist", "aether:block/construction/aether_farmland_moist"),
    ):
        cc.write_json(
            MOD_DIR / f"assets/aether/models/block/{stem}.json",
            {
                "parent": "minecraft:block/template_cube_bottom_top_indented",
                "textures": {
                    "bottom": "aether:block/natural/aether_dirt",
                    "side": "aether:block/natural/aether_dirt",
                    "top": top_tex,
                },
            },
        )
        count += 1

    # 3. pillar_top blockstate: upstream uses `facing`, template minecraft:quartz_pillar uses `axis`.
    cc.write_json(
        MOD_DIR / "assets/aether/blockstates/pillar_top.json",
        {
            "variants": {
                "axis=x": {"model": "aether:block/pillar_top_horizontal", "x": 90, "y": 90},
                "axis=y": {"model": "aether:block/pillar_top"},
                "axis=z": {"model": "aether:block/pillar_top_horizontal", "x": 90},
            }
        },
    )
    count += 1

    # 4. Single-variant clean-room blockstates where template lacks upstream property.
    single_variant_overrides = {
        "unstable_obsidian": "aether:block/unstable_obsidian_0",
        "berry_bush_stem": "aether:block/berry_bush_stem",
        "treasure_chest": "aether:block/treasure_chest",
        "chest_mimic": "aether:block/chest_mimic",
        "boss_doorway_carved_stone": "aether:block/carved_stone",
        "boss_doorway_sentry_stone": "aether:block/sentry_stone",
        "boss_doorway_angelic_stone": "aether:block/angelic_stone",
        "boss_doorway_light_angelic_stone": "aether:block/light_angelic_stone",
        "boss_doorway_hellfire_stone": "aether:block/hellfire_stone",
        "boss_doorway_light_hellfire_stone": "aether:block/light_hellfire_stone",
    }
    for bid, model in single_variant_overrides.items():
        cc.write_json(
            MOD_DIR / f"assets/aether/blockstates/{bid}.json",
            {"variants": {"": {"model": model}}},
        )
        count += 1

    return count


def collect_tag_refs(obj: object, out: set[str]) -> None:
    if isinstance(obj, str):
        if obj.startswith("#aether:"):
            out.add(obj[len("#aether:"):])
    elif isinstance(obj, dict):
        if "tag" in obj and isinstance(obj["tag"], str):
            t = obj["tag"].lstrip("#")
            if t.startswith("aether:"):
                out.add(t.split(":", 1)[1])
        for v in obj.values():
            collect_tag_refs(v, out)
    elif isinstance(obj, list):
        for x in obj:
            collect_tag_refs(x, out)


def build_data() -> dict[str, int]:
    """Generate Horizon 26.4.1 recipes, recursively required aether item tags, and block loot tables."""
    data_root = MOD_DIR / "data"
    if data_root.exists():
        shutil.rmtree(data_root)
    counts = {"recipes": 0, "skipped_recipes": 0, "tags": 0, "loot_tables": 0}
    needed_tags: set[str] = set()

    with zipfile.ZipFile(JAR_PATH) as z:
        jar_names = set(z.namelist())
        for name in sorted(jar_names):
            if name.endswith("/") or not name.endswith(".json"):
                continue

            # Standard crafting/smelting/blasting/stonecutting/smithing recipes.
            if name.startswith("data/aether/recipe/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                if not isinstance(raw, dict):
                    continue
                if raw.get("type") not in VANILLA_RECIPE_TYPES:
                    counts["skipped_recipes"] += 1
                    continue
                if not cc.should_keep_neoforge_conditions(raw, {"minecraft", "aether"}):
                    counts["skipped_recipes"] += 1
                    continue
                conv = convert_recipe_26(raw, name)
                collect_tag_refs(conv, needed_tags)
                cc.write_json(MOD_DIR / name, conv)
                counts["recipes"] += 1

            # Block loot tables converted to exact MC 26.4.1 schema.
            elif name.startswith("data/aether/loot_table/blocks/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                if isinstance(raw, dict):
                    cc.write_json(MOD_DIR / name, convert_loot_table_26(raw))
                    counts["loot_tables"] += 1

        # Recursively emit every #aether:* item tag referenced by converted recipes.
        seen_tags: set[str] = set()
        queue = sorted(needed_tags)
        while queue:
            rel = queue.pop(0)
            if rel in seen_tags:
                continue
            seen_tags.add(rel)
            tpath = f"data/aether/tags/item/{rel}.json"
            if tpath not in jar_names:
                raise RuntimeError(f"Missing referenced aether item tag in jar: {tpath}")
            raw = json.loads(z.read(tpath).decode("utf-8"))
            if isinstance(raw, dict) and "values" in raw:
                vals = []
                for v in raw["values"]:
                    if isinstance(v, str):
                        mapped = COMMON_TAG_MAP.get(v, v)
                        if mapped.startswith("#aether:"):
                            queue.append(mapped[len("#aether:"):])
                        vals.append(mapped)
                    elif isinstance(v, dict) and "id" in v:
                        vid = COMMON_TAG_MAP.get(v["id"], v["id"])
                        if vid.startswith("#aether:"):
                            queue.append(vid[len("#aether:"):])
                        vals.append({**v, "id": vid})
                raw = {"values": vals}
            cc.write_json(MOD_DIR / tpath, raw)
            counts["tags"] += 1

    return counts


def main() -> None:
    ensure_jar_layer()
    overrides = write_cleanroom_overrides()
    ensure_no_arr_leaks()
    counts = build_data()
    print(f"[ARR_USE_JAR] data built: {counts}, cleanroom_overrides={overrides} (0 ARR leaks)")


if __name__ == "__main__":
    main()
