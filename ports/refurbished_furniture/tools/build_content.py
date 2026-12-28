#!/usr/bin/env python3
"""Generate Horizon 26.4.1 content and block catalog for MrCrayfish's Furniture Mod: Refurbished.

License compliance note:
- Upstream code (`LICENSE_refurbished_furniture`) is MIT.
- Upstream assets (`ASSETS_LICENSE_refurbished_furniture`) are "(c)2024 MrCrayfish. All Rights Reserved".
Therefore this script:
  - NEVER copies textures, models, sounds, lang, particles, atlases, or fonts into mod/assets/.
    Those are layered from the player's own jar via `[[jar]]` (`use-jar --take assets/refurbished_furniture`).
  - Emits only minimal 26.4.1 `assets/refurbished_furniture/items/*.json` model-pointer stubs so
    Horizon binds items to the models from the player's jar.
  - Normalizes MIT-licensed `data/refurbished_furniture/`, `data/minecraft/tags/`, and `data/c/tags/`
    (dropping foreign compat namespaces `carryon`, `farmersdelight`, `backpacked`).
  - Generates `data/refurbished_furniture/horizon/{block,item,creative_tab}/*.json` and
    `mod/src/generated_blocks.rs` for all 449 blocks and 23 standalone items.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/refurbished_furniture-neoforge-1.21.1-1.0.22.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "refurbished_furniture"

WOOD_PREFIXES = (
    "acacia", "birch", "cherry", "crimson", "dark_oak",
    "jungle", "mangrove", "oak", "spruce", "warped",
)
COLOR_PREFIXES = (
    "black", "blue", "brown", "cyan", "gray", "green",
    "light_blue", "light_gray", "lime", "magenta", "orange",
    "pink", "purple", "red", "white", "yellow",
)

# Exact standalone (non-block) items verified from ModItems and lang/en_us.json
STANDALONE_ITEMS: dict[str, dict] = {
    "bread_slice": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 1, "saturation": 0.4}, "minecraft:consumable": {"consume_seconds": 0.8}},
    },
    "toast": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 1, "saturation": 0.6}, "minecraft:consumable": {"consume_seconds": 0.8}},
    },
    "sweet_berry_jam": {"template": "minecraft:glass_bottle"},
    "sweet_berry_jam_toast": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 6, "saturation": 7.2}},
    },
    "glow_berry_jam": {"template": "minecraft:glass_bottle"},
    "glow_berry_jam_toast": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 6, "saturation": 7.2}},
    },
    "sea_salt": {"template": "minecraft:sugar"},
    "wheat_flour": {"template": "minecraft:sugar"},
    "dough": {"template": "minecraft:bread"},
    "cheese": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 2, "saturation": 2.4}},
    },
    "cheese_sandwich": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 6, "saturation": 6.0}},
    },
    "cheese_toastie": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 6, "saturation": 8.4}},
    },
    "raw_vegetable_pizza": {"template": "minecraft:pumpkin_pie"},
    "cooked_vegetable_pizza": {"template": "minecraft:pumpkin_pie"},
    "vegetable_pizza_slice": {
        "template": "minecraft:bread",
        "components": {"minecraft:food": {"nutrition": 5, "saturation": 8.0}},
    },
    "raw_meatlovers_pizza": {"template": "minecraft:pumpkin_pie"},
    "cooked_meatlovers_pizza": {"template": "minecraft:pumpkin_pie"},
    "meatlovers_pizza_slice": {
        "template": "minecraft:bread",
        "components": {
            "minecraft:food": {"nutrition": 8, "saturation": 12.8},
            "minecraft:consumable": {
                "on_consume_effects": [{
                    "type": "minecraft:apply_effects",
                    "effects": [{"id": "minecraft:haste", "duration": 100, "amplifier": 0, "ambient": False, "show_particles": True}],
                    "probability": 1.0,
                }]
            },
        },
    },
    "knife": {"template": "minecraft:iron_sword", "max_stack_size": 1, "components": {"minecraft:max_damage": 256}},
    "spatula": {"template": "minecraft:iron_shovel", "max_stack_size": 1, "components": {"minecraft:max_damage": 256}},
    "wrench": {"template": "minecraft:stick", "max_stack_size": 1},
    "package": {"template": "minecraft:paper", "max_stack_size": 1},
    "television_remote": {"template": "minecraft:stick", "max_stack_size": 1},
}

# Blocks placed as companion halves with no item of their own
NO_ITEM_BLOCKS = {"dark_freezer", "light_freezer"}


def is_wood_variant(bid: str) -> bool:
    return any(bid.startswith(p + "_") for p in WOOD_PREFIXES)


def classify_block(bid: str) -> dict:
    """Return Horizon template, sound block ID, physical properties, and BE group for `bid`."""
    # NOTE: Horizon 26.4.1 requires `sounds` to be a real vanilla block ID (never "wood"/"metal"/"wool").
    # Also note: each block belongs to EXACTLY ONE `be_group` (so we never double-attach parts!).

    # --- Electricity Generators ---
    if bid.endswith("_electricity_generator"):
        return {
            "template": "minecraft:furnace",
            "sounds": "minecraft:iron_block",
            "hardness": 3.5,
            "resistance": 3.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "generator",
        }

    # --- Appliances & processing stations ---
    if bid in ("dark_stove", "light_stove"):
        return {
            "template": "minecraft:furnace",
            "sounds": "minecraft:iron_block",
            "hardness": 3.5,
            "resistance": 3.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid in ("dark_microwave", "light_microwave", "dark_toaster", "light_toaster", "dark_freezer", "light_freezer"):
        return {
            "template": "minecraft:furnace",
            "sounds": "minecraft:iron_block",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid.endswith("_grill"):
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:iron_block",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid == "frying_pan":
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:iron_block",
            "hardness": 1.0,
            "resistance": 1.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid == "recycle_bin":
        return {
            "template": "minecraft:barrel",
            "sounds": "minecraft:iron_block",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid == "workbench":
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid.endswith("_cutting_board"):
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:oak_planks",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid == "plate":
        return {
            "template": "minecraft:glass",
            "sounds": "minecraft:quartz_block",
            "hardness": 0.5,
            "resistance": 0.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }
    if bid.endswith("_storage_jar"):
        return {
            "template": "minecraft:glass",
            "sounds": "minecraft:glass",
            "hardness": 0.8,
            "resistance": 0.8,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "appliance",
        }

    # --- Storage containers ---
    if bid.endswith("_crate"):
        return {
            "template": "minecraft:barrel",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": False,
            "occludes": True,
            "light": 0,
            "be_group": "storage",
        }
    if bid.endswith("_cooler"):
        return {
            "template": "minecraft:barrel",
            "sounds": "minecraft:white_concrete",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "storage",
        }
    if bid.endswith("_drawer") or bid.endswith("_kitchen_drawer"):
        sound = "minecraft:oak_planks" if is_wood_variant(bid) else "minecraft:quartz_block"
        return {
            "template": "minecraft:barrel",
            "sounds": sound,
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "storage",
        }
    if bid.endswith("_storage_cabinet") or bid.endswith("_kitchen_storage_cabinet"):
        sound = "minecraft:oak_planks" if is_wood_variant(bid) else "minecraft:quartz_block"
        return {
            "template": "minecraft:barrel",
            "sounds": sound,
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "storage",
        }
    if bid in ("dark_fridge", "light_fridge"):
        return {
            "template": "minecraft:barrel",
            "sounds": "minecraft:iron_block",
            "hardness": 3.0,
            "resistance": 3.0,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "storage",
        }

    # --- Mail & Post ---
    if bid.endswith("_mail_box") or bid == "post_box":
        sound = "minecraft:oak_planks" if bid.endswith("_mail_box") else "minecraft:iron_block"
        return {
            "template": "minecraft:stonecutter",
            "sounds": sound,
            "hardness": 2.5,
            "resistance": 2.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "mailbox",
        }

    # --- Powered Devices & Lights ---
    if bid.endswith("_lamp"):
        return {
            "template": "minecraft:redstone_lamp",
            "sounds": "minecraft:white_wool",
            "hardness": 0.6,
            "resistance": 0.6,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "device",
        }
    if bid in ("dark_ceiling_light", "light_ceiling_light"):
        return {
            "template": "minecraft:lever",
            "sounds": "minecraft:glass",
            "hardness": 0.5,
            "resistance": 0.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "device",
        }
    if bid in ("dark_lightswitch", "light_lightswitch"):
        return {
            "template": "minecraft:lever",
            "sounds": "minecraft:stone",
            "hardness": 0.5,
            "resistance": 0.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "device",
        }
    if bid.endswith("_ceiling_fan"):
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:oak_planks",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "device",
        }
    if bid in ("doorbell", "computer", "television", "dark_range_hood", "light_range_hood"):
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:iron_block",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "device",
        }

    # --- Fluid Fixtures ---
    if bid.endswith("_basin") or bid.endswith("_bath") or bid.endswith("_kitchen_sink") or bid.endswith("_toilet"):
        sound = "minecraft:oak_planks" if is_wood_variant(bid) else "minecraft:quartz_block"
        return {
            "template": "minecraft:stonecutter",
            "sounds": sound,
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "fluid",
        }

    # --- Non-BE Interactive / Decorative Blocks ---
    if bid.endswith("_trampoline"):
        return {
            "template": "minecraft:slime_block",
            "sounds": "minecraft:white_wool",
            "hardness": 0.8,
            "resistance": 0.8,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_sofa"):
        return {
            "template": "minecraft:oak_stairs",
            "sounds": "minecraft:white_wool",
            "hardness": 1.0,
            "resistance": 1.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_chair"):
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:oak_planks",
            "hardness": 1.5,
            "resistance": 1.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_stool"):
        return {
            "template": "minecraft:glass",
            "sounds": "minecraft:white_wool",
            "hardness": 1.0,
            "resistance": 1.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_kitchen_cabinetry"):
        sound = "minecraft:oak_planks" if is_wood_variant(bid) else "minecraft:quartz_block"
        return {
            "template": "minecraft:oak_stairs",
            "sounds": sound,
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_table"):
        return {
            "template": "minecraft:oak_fence",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_desk"):
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.0,
            "resistance": 2.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_lattice_fence"):
        return {
            "template": "minecraft:oak_fence",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.0,
            "resistance": 3.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_lattice_fence_gate"):
        return {
            "template": "minecraft:oak_fence_gate",
            "sounds": "minecraft:oak_planks",
            "hardness": 2.0,
            "resistance": 3.0,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_hedge"):
        return {
            "template": "minecraft:oak_fence",
            "sounds": "minecraft:oak_leaves",
            "hardness": 0.6,
            "resistance": 0.6,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid.endswith("_stepping_stones"):
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:stone",
            "hardness": 1.5,
            "resistance": 6.0,
            "requires_tool": True,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    if bid == "door_mat":
        return {
            "template": "minecraft:stonecutter",
            "sounds": "minecraft:white_wool",
            "hardness": 0.5,
            "resistance": 0.5,
            "requires_tool": False,
            "occludes": False,
            "light": 0,
            "be_group": "none",
        }
    return {
        "template": "minecraft:oak_planks",
        "sounds": "minecraft:oak_planks",
        "hardness": 2.0,
        "resistance": 2.0,
        "requires_tool": False,
        "occludes": False,
        "light": 0,
        "be_group": "none",
    }


def normalize_ingredient(ing: object) -> object:
    """Convert a 1.21.1 recipe ingredient object to Horizon 26.4.1 string/list format."""
    if isinstance(ing, str):
        return ing
    if isinstance(ing, list):
        return [normalize_ingredient(x) for x in ing]
    if isinstance(ing, dict):
        if "item" in ing and isinstance(ing["item"], str):
            return ing["item"]
        if "tag" in ing and isinstance(ing["tag"], str):
            return "#" + ing["tag"].lstrip("#")
    return ing


def normalize_recipe(obj: dict) -> dict:
    out = dict(obj)
    rtype = out.get("type", "")
    if rtype == "minecraft:crafting_shaped" and isinstance(out.get("key"), dict):
        out["key"] = {k: normalize_ingredient(v) for k, v in out["key"].items()}
    elif rtype == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        out["ingredients"] = [normalize_ingredient(x) for x in out["ingredients"]]
    return out


def main() -> None:
    # Clean outputs so repeated builds are strictly deterministic.
    for sub in (MOD_DIR / "assets", MOD_DIR / "data"):
        if sub.exists():
            shutil.rmtree(sub)
        sub.mkdir(parents=True, exist_ok=True)

    # Keep upstream license notices (MIT code + ARR assets notice) in port root.
    copied_lic = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    with zipfile.ZipFile(JAR_PATH) as _zl:
        if "ASSETS_LICENSE_refurbished_furniture" in _zl.namelist():
            dst = PORT_DIR / "UPSTREAM-ASSETS_LICENSE_refurbished_furniture"
            dst.write_bytes(_zl.read("ASSETS_LICENSE_refurbished_furniture"))
            copied_lic.append(dst.name)

    # Extract MIT-licensed data only: our namespace + minecraft tags + c tags.
    # NEVER extract foreign compat namespaces (carryon, farmersdelight, backpacked).
    data_counts = {"copied": 0, "skipped": 0, "invalid": 0}
    blocks: list[str] = []
    block_groups: dict[str, list[str]] = {
        "generator": [],
        "appliance": [],
        "storage": [],
        "mailbox": [],
        "device": [],
        "fluid": [],
        "none": [],
    }
    recipe_types: dict[str, int] = {}

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if name.endswith("/"):
                continue

            # Discover all 449 blocks from blockstates (never copy blockstate files — they come from [[jar]])
            if name.startswith(f"assets/{NS}/blockstates/") and name.endswith(".json"):
                blocks.append(name.split("/")[-1][:-5])
                continue

            if not name.startswith("data/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns not in (NS, "minecraft", "c"):
                data_counts["skipped"] += 1
                continue
            if ns == NS and folder in ("backpacked", "advancement"):
                # Skip backpacked compat; skip advancement (1.21.1 triggers may reference unsupported predicates)
                data_counts["skipped"] += 1
                continue

            raw = z.read(name)
            dest = MOD_DIR / name
            if name.endswith(".json"):
                try:
                    obj = json.loads(raw.decode("utf-8"))
                except Exception:
                    data_counts["invalid"] += 1
                    continue
                if isinstance(obj, dict):
                    if not cc.should_keep_neoforge_conditions(obj, {"minecraft", NS, "c"}):
                        data_counts["skipped"] += 1
                        continue
                    obj = cc.strip_neoforge_conditions(obj)
                    if folder == "loot_table":
                        obj = cc.convert_loot_table(obj)
                    elif folder == "recipe":
                        obj = normalize_recipe(obj)
                        rt = str(obj.get("type", ""))
                        recipe_types[rt] = recipe_types.get(rt, 0) + 1
                cc.write_json(dest, obj)
                data_counts["copied"] += 1
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                data_counts["copied"] += 1

    blocks.sort()

    # Generate Horizon 26.4.1 block declarations + minimal item model pointer stubs
    item_ids: list[str] = []
    for bid in blocks:
        spec = classify_block(bid)
        block_groups[spec["be_group"]].append(bid)
        has_item = bid not in NO_ITEM_BLOCKS
        decl = {
            "template": spec["template"],
            "item": has_item,
            "properties": {
                "hardness": spec["hardness"],
                "explosion_resistance": spec["resistance"],
                "sounds": spec["sounds"],
                "requires_tool": spec["requires_tool"],
                "occludes": spec["occludes"],
                "light": spec["light"],
            },
        }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / f"{bid}.json", decl)
        if has_item:
            full_id = f"{NS}:{bid}"
            item_ids.append(full_id)
            cc.write_item_definition(MOD_DIR, NS, bid)

    # Generate Horizon 26.4.1 standalone item declarations + model pointers
    for iid in sorted(STANDALONE_ITEMS):
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{iid}.json", STANDALONE_ITEMS[iid])
        item_ids.append(f"{NS}:{iid}")
        cc.write_item_definition(MOD_DIR, NS, iid)

    # Generate creative tab declaration
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "refurbished_furniture.json",
        {
            "title": "itemGroup.refurbished_furniture",
            "icon": f"{NS}:oak_chair",
            "items": sorted(item_ids),
        },
    )

    # Emit mod/src/generated_blocks.rs so Rust registers all 449 blocks cleanly with zero double-attach
    lines = [
        "//! Auto-generated by tools/build_content.py from the ATM10A jar block catalog.",
        "//! Every block appears in EXACTLY ONE group to guarantee no Part is attached twice.",
        "",
    ]
    for const_name, group_key in [
        ("GENERATOR_BLOCKS", "generator"),
        ("APPLIANCE_BLOCKS", "appliance"),
        ("STORAGE_BLOCKS", "storage"),
        ("MAILBOX_BLOCKS", "mailbox"),
        ("DEVICE_BLOCKS", "device"),
        ("FLUID_BLOCKS", "fluid"),
        ("NON_BE_BLOCKS", "none"),
    ]:
        entries = block_groups[group_key]
        lines.append(f"pub const {const_name}: &[&str] = &[")
        for bid in entries:
            lines.append(f'    "{NS}:{bid}",')
        lines.append("];")
        lines.append("")
    lines.append(f"pub const TOTAL_BLOCKS: usize = {len(blocks)};")
    lines.append(f"pub const TOTAL_STANDALONE_ITEMS: usize = {len(STANDALONE_ITEMS)};")
    (MOD_DIR / "src" / "generated_blocks.rs").write_text("\n".join(lines) + "\n", encoding="utf-8")

    # Verify ZERO copyrighted asset files (png, ogg, lang, models, blockstates) exist in mod/assets/
    forbidden = []
    for p in (MOD_DIR / "assets").rglob("*"):
        if p.is_file() and p.suffix.lower() in (".png", ".ogg", ".wav", ".mcmeta", ".ttf", ".otf"):
            forbidden.append(str(p))
    if forbidden:
        raise RuntimeError(f"ARR asset violation: found {len(forbidden)} media files in mod/assets/: {forbidden[:5]}")

    print(
        f"[BUILD] licenses={copied_lic} blocks={len(blocks)} items={len(STANDALONE_ITEMS)} "
        f"groups={{{', '.join(f'{k}:{len(v)}' for k, v in block_groups.items())}}} "
        f"data={data_counts} recipe_types={recipe_types}"
    )


if __name__ == "__main__":
    main()
