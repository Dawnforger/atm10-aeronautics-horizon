#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Create: Dragons Plus from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL-3.0-or-later)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/CreateDragonsPlus-1.11.9.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# Note: create_dragons_plus ships 2 tiny tag files in data/create/tags and 2 in data/sable/tags.
# Because Horizon forbids two active mods from owning the same namespace, we do NOT claim
# `create` or `sable` in horizon-mod.toml `namespaces = []`, and only ship data/create_dragons_plus,
# data/c/tags, and data/minecraft/tags (plus assets/create_dragons_plus and assets/minecraft/atlases).
DATA_NAMESPACES = ["create_dragons_plus"]
ASSET_NAMESPACES = ["create_dragons_plus"]

VANILLA_DYES = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
]

VANILLA_DYES_HEX = {
    "white": 0xF9FFFE,
    "orange": 0xF9801D,
    "magenta": 0xC74EBD,
    "light_blue": 0x3AB3DA,
    "yellow": 0xFED83D,
    "lime": 0x80C71F,
    "pink": 0xF38BAA,
    "gray": 0x474F52,
    "light_gray": 0x9D9D97,
    "cyan": 0x169C9C,
    "purple": 0x8932B8,
    "blue": 0x3C44AA,
    "brown": 0x835432,
    "green": 0x5E7C16,
    "red": 0xB02E26,
    "black": 0x1D1D21,
}

# Lang entries omitted by upstream Registrate noop() (normally inherited from Create's PackageItem).
EXTRA_LANG_KEYS = {
    "item.create_dragons_plus.rare_blaze_package": "Rare Blaze Package",
    "item.create_dragons_plus.rare_marble_gate_package": "Rare Marble Gate Package",
}

# External mod prefixes whose optional recipes/tags we filter out when standalone.
OPTIONAL_MOD_PREFIXES = (
    "arts_and_crafts",
    "dye_depot",
    "dyenamics",
    "garnished",
    "aether",
    "dndesires",
)

# Standalone recipes/advancements requiring `create` or `aeronautics` go into inline
# `mod/src/optional_data.rs` and are emitted via `Hooks::data_pack_files` only when loaded.
AERONAUTICS_FILES = {
    "recipe/crafting/levitite_fragile_fluid_tank.json",
    "advancement/recipes/levitite_fragile_fluid_tank.json",
}
CREATE_CRAFTING_FILES = {
    "recipe/crafting/fluid_hatch.json",
    "recipe/crafting/fragile_fluid_tank.json",
    "advancement/recipes/fluid_hatch.json",
    "advancement/recipes/fragile_fluid_tank.json",
}

# Texture/parent fallbacks so standalone .hmod has zero missing references even without Create loaded.
TEXTURE_FALLBACKS = {
    "create:block/item_drain_side": "minecraft:block/copper_block",
    "create:block/fluid_tank_window_single": "minecraft:block/tinted_glass",
    "create:block/fluid_tank_inner": "minecraft:block/iron_block",
}

PACKAGE_FALLBACK_TEXTURES = {
    "assets/create_dragons_plus/models/item/rare_blaze_package.json": "create_dragons_plus:item/package/rare_blaze",
    "assets/create_dragons_plus/models/item/rare_marble_gate_package.json": "create_dragons_plus:item/package/rare_marble_gate",
}

# Items & block-items declared in mod/src/lib.rs needing Horizon 26.4.1 assets/<ns>/items/<id>.json
ITEM_DEFINITIONS = [
    # Blocks with block items (dragon_breath_cauldron has item=false, pick_item=minecraft:cauldron)
    ("fluid_hatch", "create_dragons_plus:item/fluid_hatch"),
    ("fragile_fluid_tank", "create_dragons_plus:item/fragile_fluid_tank"),
    ("levitite_fragile_fluid_tank", "create_dragons_plus:item/levitite_fragile_fluid_tank"),
    # Standalone items
    ("blaze_upgrade_smithing_template", "create_dragons_plus:item/blaze_upgrade_smithing_template"),
    ("rare_blaze_package", "create_dragons_plus:item/rare_blaze_package"),
    ("rare_marble_gate_package", "create_dragons_plus:item/rare_marble_gate_package"),
    # World fluid buckets
    ("dragon_breath_bucket", "create_dragons_plus:item/dragon_breath_bucket"),
    *[(f"{c}_dye_bucket", f"create_dragons_plus:item/{c}_dye_bucket") for c in VANILLA_DYES],
]


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def should_skip_compat_recipe(rel_name: str, obj: dict) -> bool:
    """Drop recipes that reference absent optional compat dye/addon mods."""
    fname = Path(rel_name).name
    if any(fname.startswith(p) for p in OPTIONAL_MOD_PREFIXES):
        return True
    # Drop create:mixing recipes in standalone check if they use neoforge:single fluid ingredients
    # Wait: keep vanilla dye mixing & dragon breath recipes after normalizing neoforge:conditions!
    conds = obj.get("neoforge:conditions") or []
    for c in conds:
        if isinstance(c, dict) and c.get("type") == "neoforge:mod_loaded":
            modid = c.get("modid", "")
            # Keep simulated/aeronautics fragile fluid tank recipes because we port both tanks natively.
            if modid in OPTIONAL_MOD_PREFIXES:
                return True
    return False


def convert_loot_table_26(obj: dict) -> dict:
    """Convert a 1.21.1 block loot table JSON dict to exact MC 26.4.1 schema.

    In 26.4.1:
      - pool `conditions: [{"condition": "minecraft:survives_explosion"}]` ->
        pool `condition: {"type": "minecraft:survives_explosion"}`
      - `rolls: 1.0` -> integer `rolls: 1`
      - omit default `bonus_rolls: 0.0`
    """
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    if "pools" in out and isinstance(out["pools"], list):
        new_pools = []
        for pool in out["pools"]:
            if not isinstance(pool, dict):
                continue
            p = dict(pool)
            p.pop("neoforge:conditions", None)
            if p.get("bonus_rolls") in (0, 0.0):
                p.pop("bonus_rolls", None)
            if isinstance(p.get("rolls"), float) and p["rolls"].is_integer():
                p["rolls"] = int(p["rolls"])
            conds = p.pop("conditions", None)
            if isinstance(conds, list) and len(conds) == 1 and isinstance(conds[0], dict):
                c0 = conds[0]
                if isinstance(c0.get("condition"), str):
                    p["condition"] = {"type": cc.LOOT_CONDITION_RENAMES.get(c0["condition"], c0["condition"])}
                else:
                    p["condition"] = cc.convert_loot_condition(c0)
            elif isinstance(conds, list) and conds:
                p["conditions"] = cc.convert_loot_condition(conds)
            new_pools.append(p)
        out["pools"] = new_pools
    return out


def flatten_ingredient_26(ing: object) -> object:
    """Convert MC 1.21.1 object ingredient (`{"item": "x"}` / `{"tag": "t"}`) to 26.4.1 flat string."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            return f"#{ing['tag']}"
    if isinstance(ing, list):
        return [flatten_ingredient_26(x) for x in ing]
    return ing


def convert_recipe_26(obj: dict) -> dict:
    """Normalize a crafting recipe JSON dict to MC 26.4.1 flat ingredient schema."""
    out = cc.strip_neoforge_conditions(obj)
    rtype = out.get("type", "")
    if rtype == "minecraft:crafting_shaped":
        out.pop("category", None)
        if isinstance(out.get("key"), dict):
            out["key"] = {k: flatten_ingredient_26(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless":
        out.pop("category", None)
        if isinstance(out.get("ingredients"), list):
            out["ingredients"] = [flatten_ingredient_26(v) for v in out["ingredients"]]
    return out


def convert_advancement_26(obj: dict) -> dict:
    """Normalize a recipe advancement JSON dict to MC 26.4.1 schema (`recipes` plural)."""
    out = cc.strip_neoforge_conditions(obj)
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        new_criteria = {}
        for cname, cobj in criteria.items():
            if isinstance(cobj, dict) and cobj.get("trigger") == "minecraft:recipe_unlocked":
                co = dict(cobj)
                cond = dict(co.get("conditions") or {})
                if "recipe" in cond and "recipes" not in cond:
                    cond["recipes"] = cond.pop("recipe")
                co["conditions"] = cond
                new_criteria[cname] = co
            else:
                new_criteria[cname] = cobj
        out["criteria"] = new_criteria
    return out


def write_optional_data_rs(
    create_entries: list[tuple[str, str]],
    aeronautics_entries: list[tuple[str, str]],
) -> None:
    """Emit inline `mod/src/optional_data.rs` (no `include_bytes!("../...")`)."""
    def fmt_slice(name: str, entries: list[tuple[str, str]], doc: str) -> str:
        lines = [f"/// {doc}", f"pub const {name}: &[(&str, &str)] = &["]
        for key, json_text in entries:
            lines.append(f'    ({json.dumps(key)}, r##"{json_text}"##),')
        lines.append("];")
        return "\n".join(lines)

    body = "\n\n".join([
        "//! Gated cross-mod recipes & advancements injected via `Hooks::data_pack_files`",
        "//! only when `create` or `aeronautics` is loaded. Generated by `tools/build_content.py`.",
        fmt_slice(
            "CREATE_DATA_FILES",
            create_entries,
            "Recipes and advancements requiring the `create` mod (`create:mixing`/`filling`/`emptying` and Create crafting ingredients).",
        ),
        fmt_slice(
            "AERONAUTICS_DATA_FILES",
            aeronautics_entries,
            "Recipes and advancements requiring the `aeronautics` mod (`aeronautics:levitite_blend_bucket`).",
        ),
        "",
    ])
    out_path = MOD_DIR / "src" / "optional_data.rs"
    out_path.write_text(body, encoding="utf-8")


def extract_data() -> dict[str, int]:
    counts = {
        "copied": 0,
        "gated_create": 0,
        "gated_aeronautics": 0,
        "skipped_compat": 0,
        "skipped_other_ns": 0,
        "invalid_json": 0,
    }
    data_out = MOD_DIR / "data"
    clean_dir(data_out)
    create_entries: list[tuple[str, str]] = []
    aeronautics_entries: list[tuple[str, str]] = []

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns == "create" or ns == "sable":
                counts["skipped_other_ns"] += 1
                continue
            if ns == "minecraft" and folder != "tags":
                counts["skipped_other_ns"] += 1
                continue
            if ns not in DATA_NAMESPACES and ns not in ("c", "minecraft"):
                counts["skipped_other_ns"] += 1
                continue

            raw = z.read(name)
            dest = MOD_DIR / name
            if name.endswith(".json"):
                try:
                    obj = json.loads(raw.decode("utf-8"))
                except Exception:
                    counts["invalid_json"] += 1
                    continue
                if isinstance(obj, dict):
                    rel_in_ns = "/".join(parts[2:])
                    if folder == "recipe":
                        if should_skip_compat_recipe(name, obj):
                            counts["skipped_compat"] += 1
                            continue
                        obj = convert_recipe_26(obj)
                        rtype = obj.get("type", "")
                        if ns == "create_dragons_plus":
                            pack_key = f"recipe/{ns}:{'/'.join(parts[3:])[:-5]}"
                            if rel_in_ns in AERONAUTICS_FILES:
                                aeronautics_entries.append((pack_key, json.dumps(obj, separators=(",", ":"))))
                                counts["gated_aeronautics"] += 1
                                continue
                            if rel_in_ns in CREATE_CRAFTING_FILES or rtype.startswith("create:"):
                                create_entries.append((pack_key, json.dumps(obj, separators=(",", ":"))))
                                counts["gated_create"] += 1
                                continue
                    elif folder == "loot_table":
                        obj = convert_loot_table_26(obj)
                    elif folder == "advancement":
                        obj = convert_advancement_26(obj)
                        if ns == "create_dragons_plus":
                            pack_key = f"advancement/{ns}:{'/'.join(parts[3:])[:-5]}"
                            if rel_in_ns in AERONAUTICS_FILES:
                                aeronautics_entries.append((pack_key, json.dumps(obj, separators=(",", ":"))))
                                counts["gated_aeronautics"] += 1
                                continue
                            if rel_in_ns in CREATE_CRAFTING_FILES:
                                create_entries.append((pack_key, json.dumps(obj, separators=(",", ":"))))
                                counts["gated_create"] += 1
                                continue
                    else:
                        obj = cc.strip_neoforge_conditions(obj)
                cc.write_json(dest, obj)
                counts["copied"] += 1
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                counts["copied"] += 1

    write_optional_data_rs(create_entries, aeronautics_entries)
    return counts


def patch_model_json(name: str, obj: dict) -> dict:
    """Replace external create: texture/parent refs with vanilla-safe stand-ins."""
    if name in PACKAGE_FALLBACK_TEXTURES:
        return {
            "parent": "minecraft:item/generated",
            "textures": {
                "layer0": PACKAGE_FALLBACK_TEXTURES[name],
            },
        }
    out = dict(obj)
    if "textures" in out and isinstance(out["textures"], dict):
        tex = dict(out["textures"])
        for k, v in tex.items():
            if isinstance(v, str) and v in TEXTURE_FALLBACKS:
                tex[k] = TEXTURE_FALLBACKS[v]
        out["textures"] = tex
    return out


def extract_assets() -> dict[str, int]:
    counts = {"copied": 0, "patched_models": 0, "item_defs": 0, "atlas": 0, "skipped_compat": 0}
    assets_out = MOD_DIR / "assets"
    clean_dir(assets_out)

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("assets/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 3:
                continue
            ns = parts[1]
            # Keep vanilla atlas additions for fluid sprites
            if ns == "minecraft" and parts[2] == "atlases":
                dest = MOD_DIR / name
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(z.read(name))
                counts["atlas"] += 1
                continue
            if ns not in ASSET_NAMESPACES:
                continue
            # Skip optional compat dye blockstates/models/items so assets stay focused on registered content
            fname = Path(name).name
            if any(parts[2] in ("blockstates", "models", "items") and fname.startswith(p) for p in OPTIONAL_MOD_PREFIXES):
                counts["skipped_compat"] += 1
                continue

            raw = z.read(name)
            dest = MOD_DIR / name
            if name.startswith("assets/create_dragons_plus/models/") and name.endswith(".json"):
                obj = json.loads(raw.decode("utf-8"))
                patched = patch_model_json(name, obj)
                if patched != obj:
                    counts["patched_models"] += 1
                cc.write_json(dest, patched)
                counts["copied"] += 1
            elif name == "assets/create_dragons_plus/lang/en_us.json":
                obj = json.loads(raw.decode("utf-8"))
                for k, v in EXTRA_LANG_KEYS.items():
                    obj.setdefault(k, v)
                cc.write_json(dest, obj)
                counts["copied"] += 1
            elif name == "assets/create_dragons_plus/blockstates/dragon_breath_cauldron.json":
                # Keep exact upstream blockstate (level=1..4)
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                counts["copied"] += 1
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                counts["copied"] += 1

    # Ensure assets/create_dragons_plus/items/<id>.json exist for Horizon 26.4.1 (with constant tints for dye buckets)
    for item_id, model_id in ITEM_DEFINITIONS:
        if item_id.endswith("_dye_bucket"):
            color = item_id[: -len("_dye_bucket")]
            if color in VANILLA_DYES_HEX:
                argb = (0xFF000000 | VANILLA_DYES_HEX[color]) - 0x100000000
                cc.write_json(
                    MOD_DIR / "assets" / "create_dragons_plus" / "items" / f"{item_id}.json",
                    {
                        "model": {
                            "type": "minecraft:model",
                            "model": model_id,
                            "tints": [{"type": "minecraft:constant", "value": argb}],
                        }
                    },
                )
                counts["item_defs"] += 1
                continue
        cc.write_item_definition(MOD_DIR, "create_dragons_plus", item_id, model_id)
        counts["item_defs"] += 1

    return counts


def main() -> None:
    data_counts = extract_data()
    asset_counts = extract_assets()
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Also place upstream license text and NOTICE inside mod/ so cargo-horizon-mod packs them into the .hmod.
    for src_name, dst_name in (
        ("UPSTREAM-LICENSE.txt", "LICENSE"),
        ("UPSTREAM-LICENSE.txt", "UPSTREAM-LICENSE.txt"),
        ("UPSTREAM-LICENSE-CREATE.txt", "UPSTREAM-LICENSE-CREATE.txt"),
        ("UPSTREAM-LICENSE-PONDER.txt", "UPSTREAM-LICENSE-PONDER.txt"),
        ("NOTICE", "NOTICE"),
    ):
        src = PORT_DIR / src_name
        if src.is_file():
            shutil.copy2(src, MOD_DIR / dst_name)
    print(f"[PERMISSIVE_EXTRACT] data={data_counts} assets={asset_counts} licenses={licenses}")


if __name__ == "__main__":
    main()
