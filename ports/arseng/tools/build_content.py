#!/usr/bin/env python3
"""Generate mod/assets, mod/data, and mod/src/optional_data.rs for Ars Énergistique.

Asset policy: PERMISSIVE_EXTRACT (LGPLv3.0)
Source jar:   /home/dawn/Desktop/atm10A server files/mods/arseng-2.1.1-beta.jar
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/arseng-2.1.1-beta.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# Only extract our owned namespace ("arseng") plus allowed vanilla tags ("minecraft").
# Do NOT emit data/ars_nouveau/ because Horizon forbids two mods from owning `ars_nouveau`.
OWN_NAMESPACE = "arseng"

STANDALONE_ITEMS = [
    ("cable_source_acceptor", "minecraft:iron_ingot", 64),
    ("source_cell_housing", "minecraft:amethyst_shard", 64),
    ("source_storage_cell_1k", "minecraft:amethyst_shard", 1),
    ("source_storage_cell_4k", "minecraft:amethyst_shard", 1),
    ("source_storage_cell_16k", "minecraft:amethyst_shard", 1),
    ("source_storage_cell_64k", "minecraft:amethyst_shard", 1),
    ("source_storage_cell_256k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_1k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_4k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_16k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_64k", "minecraft:amethyst_shard", 1),
    ("portable_source_cell_256k", "minecraft:amethyst_shard", 1),
    ("source_p2p_tunnel", "minecraft:iron_ingot", 64),
    ("spell_p2p_tunnel", "minecraft:iron_ingot", 64),
]

ALL_ITEMS = ["me_source_jar", "source_acceptor"] + [item_id for item_id, _, _ in STANDALONE_ITEMS]

# Recipes whose types require external mods (`ae2`, `ars_nouveau`) are kept under
# data/arseng/compat_recipes/ so Horizon does not reject unregistered recipe types while
# preserving verbatim metadata for future cross-mod compatibility.
COMPAT_RECIPE_TYPES = {
    "ae2:storage_cell_disassembly",
    "ars_nouveau:enchanting_apparatus",
}

# Pure-arseng recipes that load cleanly even without `ae2` or `ars_nouveau`.
STANDALONE_RECIPES = {
    "cable_source_acceptor",
    "source_acceptor_from_part",
}

TIER_COLORS = {
    "1k": (90, 210, 175, 255),
    "4k": (245, 200, 75, 255),
    "16k": (80, 185, 245, 255),
    "64k": (185, 110, 245, 255),
    "256k": (245, 125, 210, 255),
}


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def convert_loot_table_26_4_1(table: dict) -> dict:
    """Convert a 1.21.1 block loot table JSON into Horizon 26.4.1 schema.

    Horizon 26.4.1 uses singular `"condition": {"type": "..."}` and integer `"rolls"`.
    """
    out = cc.convert_loot_table(table)
    pools = []
    for pool in out.get("pools", []):
        if not isinstance(pool, dict):
            continue
        p = dict(pool)
        # Drop default zero bonus_rolls
        if p.get("bonus_rolls") in (0, 0.0):
            p.pop("bonus_rolls", None)
        # Integer rolls
        if isinstance(p.get("rolls"), float) and p["rolls"].is_integer():
            p["rolls"] = int(p["rolls"])
        # Convert 1.21.1 `conditions: [{"condition": "ns:id", ...}]` -> `condition: {"type": "ns:id", ...}`
        conds = p.pop("conditions", None)
        if isinstance(conds, list) and len(conds) == 1 and isinstance(conds[0], dict):
            c = dict(conds[0])
            cid = c.pop("condition", None)
            if isinstance(cid, str):
                p["condition"] = {"type": cid, **c}
            else:
                p["condition"] = c
        elif isinstance(conds, list) and len(conds) > 1:
            p["conditions"] = conds
        pools.append(p)
    out["pools"] = pools
    return out


def convert_shapeless_recipe_26_4_1(recipe: dict) -> dict:
    """Normalize MC 1.21.1 shapeless ingredient dicts (`{"item": "id"}`) to 26.4.1 flat strings."""
    out = dict(recipe)
    if out.get("type") == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        flat = []
        for ing in out["ingredients"]:
            if isinstance(ing, dict) and "item" in ing and len(ing) == 1:
                flat.append(ing["item"])
            elif isinstance(ing, dict) and "tag" in ing and len(ing) == 1:
                flat.append(f"#{ing['tag']}")
            else:
                flat.append(ing)
        out["ingredients"] = flat
    return out


def convert_advancement_26_4_1(adv: dict) -> dict:
    """Convert MC 1.21.1 `recipe_unlocked` criterion key `recipe` -> `recipes` for 26.4.1."""
    out = dict(adv)
    criteria = out.get("criteria")
    if isinstance(criteria, dict):
        new_criteria = {}
        for k, v in criteria.items():
            if isinstance(v, dict) and v.get("trigger") == "minecraft:recipe_unlocked":
                entry = dict(v)
                conds = dict(entry.get("conditions", {}))
                if "recipe" in conds and "recipes" not in conds:
                    conds["recipes"] = conds.pop("recipe")
                entry["conditions"] = conds
                new_criteria[k] = entry
            else:
                new_criteria[k] = v
        out["criteria"] = new_criteria
    return out


def write_horizon_registries() -> dict[str, int]:
    hroot = MOD_DIR / "data" / OWN_NAMESPACE / "horizon"

    # 1. Blocks (strength verified against MESourceJarBlock & SourceConverterBlock bytecode)
    write_json(
        hroot / "block" / "me_source_jar.json",
        {
            "template": "minecraft:glass",
            "item": True,
            "properties": {
                "hardness": 2.2,
                "explosion_resistance": 11.0,
                "sounds": "minecraft:glass",
                "requires_tool": False,
                "occludes": False,
            },
            "state_properties": {
                "facing": {
                    "type": "enum",
                    "values": ["north", "south", "east", "west"],
                },
                "waterlogged": {
                    "type": "boolean",
                },
            },
        },
    )
    write_json(
        hroot / "block" / "source_acceptor.json",
        {
            "template": "minecraft:iron_block",
            "item": True,
            "properties": {
                "hardness": 2.2,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:iron_block",
                "requires_tool": False,
            },
        },
    )

    # 2. Standalone items
    for item_id, template, max_stack in STANDALONE_ITEMS:
        decl: dict[str, object] = {"template": template}
        if max_stack != 64:
            decl["max_stack_size"] = max_stack
        write_json(hroot / "item" / f"{item_id}.json", decl)

    # 3. Creative tab
    write_json(
        hroot / "creative_tab" / "arseng.json",
        {
            "title": "itemGroup.arseng",
            "icon": "arseng:me_source_jar",
            "items": [f"arseng:{i}" for i in ALL_ITEMS],
        },
    )

    return {"blocks": 2, "items": len(STANDALONE_ITEMS), "creative_tabs": 1}


def write_client_item_defs() -> int:
    count = 0
    for item_id in ALL_ITEMS:
        write_json(
            MOD_DIR / "assets" / OWN_NAMESPACE / "items" / f"{item_id}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"arseng:item/{item_id}",
                }
            },
        )
        count += 1
    return count


def generate_standalone_jar_glass_texture() -> None:
    """Create an original 64x64 RGBA texture for `me_source_jar` `#jar` elements.

    Avoids copying from `ars_nouveau` while matching the exact UV regions used in
    `assets/arseng/models/block/me_source_jar.json` (elements 0..=7).
    """
    model_path = MOD_DIR / "assets" / OWN_NAMESPACE / "models" / "block" / "me_source_jar.json"
    model = json.loads(model_path.read_text(encoding="utf-8"))

    img = Image.new("RGBA", (64, 64), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)

    # Element 1 is the glass jar chamber; elements 0, 2, 3, 4..=7 are burnished brass caps/bands.
    brass_base = (196, 152, 58, 255)
    brass_hi = (232, 198, 102, 255)
    brass_lo = (128, 88, 28, 255)
    glass_fill = (182, 130, 232, 118)
    glass_rim = (218, 188, 248, 200)
    glass_glint = (242, 226, 255, 195)

    for idx, el in enumerate(model["elements"][:8]):
        is_glass = idx == 1
        for face_data in el["faces"].values():
            if face_data.get("texture") != "#jar":
                continue
            u0, v0, u1, v1 = face_data["uv"]
            x0 = int(round(min(u0, u1) * 4))
            y0 = int(round(min(v0, v1) * 4))
            x1 = int(round(max(u0, u1) * 4)) - 1
            y1 = int(round(max(v0, v1) * 4)) - 1
            x0, y0 = max(0, x0), max(0, y0)
            x1, y1 = min(63, max(x0, x1)), min(63, max(y0, y1))

            if is_glass:
                draw.rectangle([x0, y0, x1, y1], fill=glass_fill, outline=glass_rim)
                if x1 - x0 >= 4 and y1 - y0 >= 4:
                    draw.line([(x0 + 2, y0 + 2), (x0 + 2, y1 - 2)], fill=glass_glint)
                    draw.line([(x0 + 3, y0 + 2), (x0 + 3, y0 + 4)], fill=glass_glint)
            else:
                draw.rectangle([x0, y0, x1, y1], fill=brass_base, outline=brass_lo)
                if x1 > x0 and y1 > y0:
                    draw.line([(x0, y0), (x1, y0)], fill=brass_hi)
                    draw.line([(x0, y0), (x0, y1)], fill=brass_hi)

    out_tex = MOD_DIR / "assets" / OWN_NAMESPACE / "textures" / "block" / "me_source_jar_glass.png"
    out_tex.parent.mkdir(parents=True, exist_ok=True)
    img.save(out_tex)

    model["textures"]["jar"] = "arseng:block/me_source_jar_glass"
    write_json(model_path, model)


def generate_standalone_item_assets() -> None:
    """Replace foreign `ae2:*` item parents/overlays with clean `arseng:*` standalone assets."""
    assets = MOD_DIR / "assets" / OWN_NAMESPACE

    # 1. Storage cells: use authentic extracted `arseng:item/source_storage_cell_<tier>` without missing AE2 LED overlay.
    for tier in TIER_COLORS:
        write_json(
            assets / "models" / "item" / f"source_storage_cell_{tier}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {
                    "layer0": f"arseng:item/source_storage_cell_{tier}",
                },
            },
        )

    # 2. Portable source cells: composite glowing violet screen + tier badge onto arseng's own housing texture.
    housing_path = assets / "textures" / "item" / "portable_source_cell_housing.png"
    housing = Image.open(housing_path).convert("RGBA")
    # Precompute interior transparent pixels inside the diamond screen pocket (seed at (7, 5)).
    interior: set[tuple[int, int]] = set()
    stack = [(7, 5)]
    while stack:
        cx, cy = stack.pop()
        if (cx, cy) in interior or not (0 <= cx < 16 and 0 <= cy < 16):
            continue
        if housing.getpixel((cx, cy))[3] > 64:
            continue
        interior.add((cx, cy))
        stack.extend([(cx + 1, cy), (cx - 1, cy), (cx, cy + 1), (cx, cy - 1)])

    for tier, tier_col in TIER_COLORS.items():
        img = housing.copy()
        for px, py in interior:
            # Subtle diagonal crystal sheen in PORTABLE_CELL_TINT (0xB06FDD) family.
            dist = abs(px - 6) + abs(py - 5)
            if dist <= 1:
                col = (224, 180, 255, 255)
            elif dist <= 3:
                col = (176, 111, 221, 255)
            else:
                col = (122, 62, 168, 255)
            img.putpixel((px, py), col)
        # Small tier indicator badge inside lower-right edge of the screen pocket + LED dot.
        img.putpixel((9, 11), tier_col)
        img.putpixel((8, 6), tier_col)
        img.putpixel((9, 6), tier_col)
        out_tex = assets / "textures" / "item" / f"portable_source_cell_{tier}.png"
        img.save(out_tex)

        write_json(
            assets / "models" / "item" / f"portable_source_cell_{tier}.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {
                    "layer0": f"arseng:item/portable_source_cell_{tier}",
                },
            },
        )

    # 3. Cable-mounted ME Source Converter: self-contained 3D plate model using `arseng:block/source_acceptor`.
    write_json(
        assets / "models" / "item" / "cable_source_acceptor.json",
        {
            "textures": {
                "front": "arseng:block/source_acceptor",
                "particle": "arseng:block/source_acceptor",
            },
            "elements": [
                {
                    "from": [2, 2, 12],
                    "to": [14, 14, 16],
                    "faces": {
                        "north": {"uv": [0, 0, 16, 16], "texture": "#front"},
                        "south": {"uv": [0, 0, 16, 16], "texture": "#front"},
                        "east": {"uv": [12, 0, 16, 16], "texture": "#front"},
                        "west": {"uv": [0, 0, 4, 16], "texture": "#front"},
                        "up": {"uv": [0, 0, 16, 4], "texture": "#front"},
                        "down": {"uv": [0, 12, 16, 16], "texture": "#front"},
                    },
                }
            ],
            "display": {
                "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.75, 0.75, 0.75]},
                "ground": {"translation": [0, 3, 0], "scale": [0.35, 0.35, 0.35]},
                "fixed": {"scale": [0.6, 0.6, 0.6]},
                "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.45, 0.45, 0.45]},
                "firstperson_righthand": {"rotation": [0, 45, 0], "scale": [0.45, 0.45, 0.45]},
                "firstperson_lefthand": {"rotation": [0, 225, 0], "scale": [0.45, 0.45, 0.45]},
            },
        },
    )

    # 4. P2P Tunnel base model + Source/Spell variants (uses vanilla `minecraft:block/iron_block` + authentic `#type`).
    write_json(
        assets / "models" / "item" / "p2p_tunnel_base.json",
        {
            "textures": {
                "frame": "minecraft:block/iron_block",
                "particle": "minecraft:block/iron_block",
            },
            "elements": [
                {
                    "from": [2, 2, 11],
                    "to": [14, 14, 13],
                    "faces": {
                        "north": {"uv": [2, 2, 14, 14], "texture": "#frame"},
                        "south": {"uv": [2, 2, 14, 14], "texture": "#frame"},
                        "east": {"uv": [2, 2, 4, 14], "texture": "#frame"},
                        "west": {"uv": [2, 2, 4, 14], "texture": "#frame"},
                        "up": {"uv": [2, 2, 14, 4], "texture": "#frame"},
                        "down": {"uv": [2, 2, 14, 4], "texture": "#frame"},
                    },
                },
                {
                    "from": [4, 4, 13],
                    "to": [12, 12, 15],
                    "faces": {
                        "south": {"uv": [0, 0, 16, 16], "texture": "#type"},
                        "east": {"uv": [4, 4, 6, 12], "texture": "#frame"},
                        "west": {"uv": [4, 4, 6, 12], "texture": "#frame"},
                        "up": {"uv": [4, 4, 12, 6], "texture": "#frame"},
                        "down": {"uv": [4, 4, 12, 6], "texture": "#frame"},
                    },
                },
                {
                    "from": [6, 6, 9],
                    "to": [10, 10, 11],
                    "faces": {
                        "north": {"uv": [0, 0, 16, 16], "texture": "#type"},
                        "east": {"uv": [6, 6, 8, 10], "texture": "#frame"},
                        "west": {"uv": [6, 6, 8, 10], "texture": "#frame"},
                        "up": {"uv": [6, 6, 10, 8], "texture": "#frame"},
                        "down": {"uv": [6, 6, 10, 8], "texture": "#frame"},
                    },
                },
            ],
            "display": {
                "gui": {"rotation": [30, 135, 0], "translation": [2, -1, 0], "scale": [0.75, 0.75, 0.75]},
                "ground": {"translation": [0, 3, 0], "scale": [0.35, 0.35, 0.35]},
                "fixed": {"rotation": [0, 180, 0], "scale": [0.6, 0.6, 0.6]},
                "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.45, 0.45, 0.45]},
                "firstperson_righthand": {"rotation": [0, 45, 0], "scale": [0.45, 0.45, 0.45]},
                "firstperson_lefthand": {"rotation": [0, 225, 0], "scale": [0.45, 0.45, 0.45]},
            },
        },
    )
    write_json(
        assets / "models" / "item" / "source_p2p_tunnel.json",
        {
            "parent": "arseng:item/p2p_tunnel_base",
            "textures": {
                "type": "arseng:part/p2p_tunnel_source",
                "particle": "arseng:part/p2p_tunnel_source",
            },
        },
    )
    write_json(
        assets / "models" / "item" / "spell_p2p_tunnel.json",
        {
            "parent": "arseng:item/p2p_tunnel_base",
            "textures": {
                "type": "arseng:part/p2p_tunnel_spell",
                "particle": "arseng:part/p2p_tunnel_spell",
            },
        },
    )


def write_optional_data_rs(
    ae2_recipes: list[tuple[str, dict]],
    ae2_advancements: list[tuple[str, dict]],
) -> None:
    """Emit Rust constants for AE2-dependent data pack files served via `Hooks::data_pack_files`."""
    lines = [
        "//! Generated by `tools/build_content.py` — do not edit by hand.",
        "//!",
        "//! Holds AE2-dependent crafting recipes and recipe advancements normalized for Horizon",
        "//! 26.4.1. They are only pushed via `Hooks::data_pack_files` when `ae2` is loaded so",
        "//! standalone Horizon logs zero `invalid data file` errors.",
        "",
        "/// `(pack_key, json_body)` entries for AE2-dependent `minecraft:crafting_shapeless` recipes.",
        "pub const AE2_RECIPES: &[(&str, &str)] = &[",
    ]
    for key, obj in sorted(ae2_recipes):
        body = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
        lines.append(f'    ("{key}", r#"{body}"#),')
    lines.extend(
        [
            "];",
            "",
            "/// `(pack_key, json_body)` entries for AE2-dependent recipe advancements.",
            "pub const AE2_ADVANCEMENTS: &[(&str, &str)] = &[",
        ]
    )
    for key, obj in sorted(ae2_advancements):
        body = json.dumps(obj, separators=(",", ":"), ensure_ascii=False)
        lines.append(f'    ("{key}", r#"{body}"#),')
    lines.append("];")
    lines.append("")

    out_path = MOD_DIR / "src" / "optional_data.rs"
    out_path.write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    clean_dir(MOD_DIR / "data")
    clean_dir(MOD_DIR / "assets")

    counts = {
        "recipe_standalone": 0,
        "recipe_ae2_gated": 0,
        "recipe_compat": 0,
        "loot_table": 0,
        "tags": 0,
        "advancement_standalone": 0,
        "advancement_ae2_gated": 0,
        "assets": 0,
        "skipped_ars_nouveau_tags": 0,
    }
    ae2_recipes: list[tuple[str, dict]] = []
    ae2_advancements: list[tuple[str, dict]] = []

    with zipfile.ZipFile(JAR_PATH, "r") as z:
        for info in z.infolist():
            name = info.filename
            if info.is_dir():
                continue

            # Extract owned assets verbatim (PERMISSIVE_EXTRACT, LGPLv3.0).
            if name.startswith(f"assets/{OWN_NAMESPACE}/"):
                out = MOD_DIR / name
                out.parent.mkdir(parents=True, exist_ok=True)
                out.write_bytes(z.read(name))
                counts["assets"] += 1
                continue

            # Skip foreign namespace tags (`ars_nouveau`) to avoid Horizon namespace collisions.
            if name.startswith("data/ars_nouveau/"):
                counts["skipped_ars_nouveau_tags"] += 1
                continue

            # Allow vanilla tag additions (`data/minecraft/tags/`).
            if name.startswith("data/minecraft/tags/") and name.endswith(".json"):
                out = MOD_DIR / name
                out.parent.mkdir(parents=True, exist_ok=True)
                out.write_bytes(z.read(name))
                counts["tags"] += 1
                continue

            # Extract owned data (`data/arseng/`).
            if name.startswith(f"data/{OWN_NAMESPACE}/") and name.endswith(".json"):
                raw = z.read(name).decode("utf-8")
                obj = json.loads(raw)
                if not cc.should_keep_neoforge_conditions(obj, {OWN_NAMESPACE, "minecraft"}):
                    continue
                obj.pop("neoforge:conditions", None)

                rel = name[len(f"data/{OWN_NAMESPACE}/") :]
                if rel.startswith("loot_table/"):
                    obj = convert_loot_table_26_4_1(obj)
                    write_json(MOD_DIR / name, obj)
                    counts["loot_table"] += 1
                elif rel.startswith("recipe/"):
                    rtype = obj.get("type", "")
                    stem = rel[len("recipe/") : -len(".json")]
                    if rtype in COMPAT_RECIPE_TYPES:
                        # Preserve verbatim under compat_recipes/ for future AE2/Ars Nouveau link.
                        compat_name = f"data/{OWN_NAMESPACE}/compat_recipes/{rel[len('recipe/'):]}"
                        write_json(MOD_DIR / compat_name, obj)
                        counts["recipe_compat"] += 1
                    else:
                        obj = convert_shapeless_recipe_26_4_1(obj)
                        if stem in STANDALONE_RECIPES:
                            write_json(MOD_DIR / name, obj)
                            counts["recipe_standalone"] += 1
                        else:
                            ae2_recipes.append((f"recipe/{OWN_NAMESPACE}:{stem}", obj))
                            counts["recipe_ae2_gated"] += 1
                elif rel.startswith("tags/"):
                    write_json(MOD_DIR / name, obj)
                    counts["tags"] += 1
                elif rel.startswith("advancement/"):
                    obj = convert_advancement_26_4_1(obj)
                    stem = Path(rel).stem
                    if stem in STANDALONE_RECIPES:
                        write_json(MOD_DIR / name, obj)
                        counts["advancement_standalone"] += 1
                    else:
                        adv_path = rel[len("advancement/") : -len(".json")]
                        ae2_advancements.append((f"advancement/{OWN_NAMESPACE}:{adv_path}", obj))
                        counts["advancement_ae2_gated"] += 1
                else:
                    write_json(MOD_DIR / name, obj)

    reg_counts = write_horizon_registries()
    client_items = write_client_item_defs()
    generate_standalone_jar_glass_texture()
    generate_standalone_item_assets()
    write_optional_data_rs(ae2_recipes, ae2_advancements)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    for lic_name in ("NOTICE", "LICENSE"):
        src = PORT_DIR / lic_name
        if src.is_file():
            shutil.copy2(src, MOD_DIR / lic_name)

    print(
        f"[PERMISSIVE_EXTRACT] registries={reg_counts} client_items={client_items} "
        f"data={counts}"
    )


if __name__ == "__main__":
    main()
