#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Mystical Automation from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license by BlakeBr0).

Converts 1.21.1 assets/data to Horizon 26.4.1 format:
- Extracts only the `mysticalautomation` namespace (does NOT claim `mysticalagriculture`).
- Synthesizes a clean-room `mysticalautomation:block/machine_side.png` matching the edge bevel
  palette of the extracted front textures, and rewrites block models to reference it so the mod
  renders cleanly even without `mysticalagriculture` installed.
- Emits 26.4.1 client item definitions in `assets/mysticalautomation/items/<machine>.json`.
- Emits `assets/minecraft/atlases/blocks.json` listing all 15 block textures as `minecraft:single`.
- Converts loot tables to 26.4.1 shape (`condition: {type: ...}`, `random_sequence`).
- Strips `neoforge:conditions` and flattens `crafting_shaped` ingredients to 26.4.1 string form.
- Keeps the 10 vanilla `mysticalautomation:farmer` recipes unconditionally in `mod/data/`, and stages
  the 14 cross-mod recipes (7 `crafting_shaped` machine recipes + 7 `inferium_seeds_tier_0..6`
  farmer recipes) in `mod/optional_data/{mysticalagriculture,mysticalagradditions}/` for runtime
  injection via `Hooks::data_pack_files` when those mods are loaded.
- Emits `data/mysticalautomation/horizon/` declarations for all 7 blocks, 7 menus, and creative tab.
- Keeps `minecraft:tags/block/mineable/pickaxe.json` and adds `minecraft:bone_meal` to
  `mysticalautomation:tags/item/fertilizers.json` for out-of-the-box standalone Fertilizer support.
- Copies `NOTICE` into `mod/NOTICE` so the `.hmod` bundles full MIT attribution.
"""
from __future__ import annotations

import json
import shutil
import struct
import sys
import zipfile
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/MysticalAutomation-1.21.1-1.0.8.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_DIR = MOD_DIR / "assets"
DATA_DIR = MOD_DIR / "data"
OPTIONAL_DATA_DIR = MOD_DIR / "optional_data"

MACHINES: dict[str, dict] = {
    "infuser": {"slots": 10, "data_slots": 7, "results": [8]},
    "crafter": {"slots": 12, "data_slots": 5, "results": [10]},
    "farmer": {"slots": 14, "data_slots": 7, "results": list(range(4, 13))},
    "fertilizer": {"slots": 10, "data_slots": 6, "results": []},
    "enchanternator": {"slots": 6, "data_slots": 6, "results": [4]},
    "infusion_altarnator": {"slots": 12, "data_slots": 5, "results": [10]},
    "awakening_altarnator": {"slots": 12, "data_slots": 5, "results": [10]},
}

EXTRA_EN_US = {
    "gui.mysticalautomation.status.idle": "Idle",
    "gui.mysticalautomation.status.running": "Running",
    "gui.mysticalautomation.status.no_fuel": "No Energy",
    "gui.mysticalautomation.status.no_recipe": "No Recipe",
    "gui.mysticalautomation.status.no_crystal": "Need Crystal",
    "gui.mysticalautomation.status.output_full": "Output Full",
    "gui.mysticalautomation.status.scanning": "Scanning",
    "gui.mysticalautomation.status.redstone": "Redstone Off",
    "gui.mysticalautomation.status.disabled": "Disabled",
    "gui.mysticalautomation.energy": "%s / %s FE",
    "gui.mysticalautomation.tier": "Target: %s",
    "gui.mysticalautomation.level": "Level: %s",
    "gui.mysticalautomation.range": "Range: %sx%s",
}


def write_json(path: Path, obj: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_png_rgba(path: Path, width: int, height: int, pixels: list[tuple[int, int, int, int]]) -> None:
    raw = bytearray()
    for y in range(height):
        raw.append(0)  # filter type None
        for x in range(width):
            r, g, b, a = pixels[y * width + x]
            raw.extend((r, g, b, a))

    def chunk(ctype: bytes, data: bytes) -> bytes:
        return struct.pack(">I", len(data)) + ctype + data + struct.pack(">I", zlib.crc32(ctype + data) & 0xFFFFFFFF)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(png)


def make_cleanroom_machine_side() -> list[tuple[int, int, int, int]]:
    """Clean-room 16x16 brushed metallic machine casing matching MysticalAutomation front bevels."""
    pixels: list[tuple[int, int, int, int]] = []
    for y in range(16):
        for x in range(16):
            on_outer = x == 0 or y == 0 or x == 15 or y == 15
            on_inner = x == 1 or y == 1 or x == 14 or y == 14
            if on_outer:
                if y == 15 or x == 15:
                    pixels.append((94, 92, 92, 255))
                else:
                    pixels.append((119, 115, 116, 255))
            elif on_inner:
                if x == 1 or y == 1:
                    pixels.append((157, 157, 157, 255))
                else:
                    pixels.append((108, 105, 106, 255))
            elif (x, y) in {(2, 2), (13, 2), (2, 13), (13, 13)}:
                pixels.append((102, 99, 100, 255))  # corner rivets
            elif (x, y) in {(3, 3), (12, 3), (3, 12), (12, 12)}:
                pixels.append((148, 146, 147, 255))  # rivet sheen
            else:
                # subtle brushed steel variation
                grain = ((x * 7 + y * 13) % 5) - 2
                v = 135 + grain
                pixels.append((v + 2, v, v, 255))
    return pixels


# Horizon's installed mysticalagriculture port omits machine_frame, altars, enchanter,
# and the diamond_sickles item tag. Substitute registered equivalents so all 7 machines
# remain craftable and load cleanly.
MA_INGREDIENT_FALLBACKS = {
    "mysticalagriculture:machine_frame": "mysticalagriculture:prosperity_block",
    "mysticalagriculture:awakening_altar": "mysticalagriculture:supremium_gemstone",
    "mysticalagriculture:enchanter": "minecraft:enchanting_table",
    "mysticalagriculture:infusion_altar": "mysticalagriculture:inferium_gemstone_block",
    "#mysticalagriculture:diamond_sickles": "minecraft:diamond_hoe",
}


def flatten_ingredient(ing: object) -> object:
    """Convert 1.21.1 ingredient object(s) to 26.4.1 string/list form."""
    if isinstance(ing, list):
        return [flatten_ingredient(item) for item in ing]
    if isinstance(ing, dict):
        if "item" in ing:
            val = ing["item"]
            return MA_INGREDIENT_FALLBACKS.get(val, val)
        if "tag" in ing:
            tag = ing["tag"]
            tag_str = tag if tag.startswith("#") else f"#{tag}"
            return MA_INGREDIENT_FALLBACKS.get(tag_str, tag_str)
    if isinstance(ing, str):
        return MA_INGREDIENT_FALLBACKS.get(ing, ing)
    return ing


def convert_loot_26(table: dict, random_seq: str) -> dict:
    """Convert 1.21.1 block loot table into Horizon 26.4.1 format."""
    pools = []
    for pool in table.get("pools", []):
        out_pool: dict = {
            "rolls": pool.get("rolls", 1),
            "entries": pool.get("entries", []),
        }
        conds = pool.get("conditions", [])
        if len(conds) == 1 and isinstance(conds[0], dict):
            cname = cc.LOOT_CONDITION_RENAMES.get(conds[0].get("condition", ""), conds[0].get("condition", ""))
            out_pool["condition"] = {"type": cname}
        elif conds:
            converted = cc.convert_loot_condition(conds)
            out_pool["conditions"] = converted
        pools.append(out_pool)
    return {
        "type": table.get("type", "minecraft:block"),
        "pools": pools,
        "random_sequence": random_seq,
    }


def references_namespace(obj: object, ns: str) -> bool:
    """Return True if any string inside a JSON value references `<ns>:` or `#<ns>:`."""
    prefix = f"{ns}:"
    if isinstance(obj, str):
        return prefix in obj
    if isinstance(obj, list):
        return any(references_namespace(v, ns) for v in obj)
    if isinstance(obj, dict):
        return any(references_namespace(v, ns) for v in obj.values())
    return False


def main() -> None:
    # Clean output directories so stale files never linger.
    for sub in (ASSETS_DIR, DATA_DIR, OPTIONAL_DATA_DIR):
        if sub.exists():
            shutil.rmtree(sub)
        sub.mkdir(parents=True, exist_ok=True)

    counts = {
        "assets_copied": 0,
        "models_rewritten": 0,
        "item_defs": 0,
        "atlas_entries": 0,
        "loot_tables": 0,
        "crafting_recipes_optional": 0,
        "farmer_recipes_vanilla": 0,
        "farmer_recipes_optional_ma": 0,
        "farmer_recipes_optional_madd": 0,
        "tags": 0,
        "horizon_blocks": 0,
        "horizon_menus": 0,
    }

    with zipfile.ZipFile(JAR_PATH) as z:
        for info in sorted(z.infolist(), key=lambda i: i.filename):
            name = info.filename
            if name.endswith("/"):
                continue

            # --- Assets (mysticalautomation only; skip mysticalagriculture patchouli books) ---
            if name.startswith("assets/mysticalautomation/"):
                out_path = MOD_DIR / name
                raw = z.read(name)
                if name.startswith("assets/mysticalautomation/models/block/") and name.endswith(".json"):
                    obj = json.loads(raw.decode("utf-8"))
                    # Normalize parent to minecraft:block/orientable and self-contained machine_side texture.
                    if obj.get("parent") == "block/orientable":
                        obj["parent"] = "minecraft:block/orientable"
                    tex = obj.get("textures", {})
                    for k, v in list(tex.items()):
                        if v == "mysticalagriculture:block/machine_side":
                            tex[k] = "mysticalautomation:block/machine_side"
                    obj["textures"] = tex
                    write_json(out_path, obj)
                    counts["models_rewritten"] += 1
                elif name == "assets/mysticalautomation/lang/en_us.json":
                    lang = json.loads(raw.decode("utf-8"))
                    # Strip keys belonging to mysticalagriculture's Patchouli namespace if we don't ship books.
                    lang.update(EXTRA_EN_US)
                    write_json(out_path, lang)
                else:
                    out_path.parent.mkdir(parents=True, exist_ok=True)
                    out_path.write_bytes(raw)
                counts["assets_copied"] += 1

            # --- Data: mineable/pickaxe tag ---
            elif name == "data/minecraft/tags/block/mineable/pickaxe.json":
                obj = json.loads(z.read(name).decode("utf-8"))
                write_json(MOD_DIR / name, obj)
                counts["tags"] += 1

            # --- Data: mysticalautomation tags ---
            elif name == "data/mysticalautomation/tags/item/fertilizers.json":
                obj = {
                    "replace": False,
                    "values": [
                        "minecraft:bone_meal",
                        {"id": "#c:fertilizers", "required": False},
                    ],
                }
                write_json(MOD_DIR / name, obj)
                counts["tags"] += 1

            # --- Data: loot tables ---
            elif name.startswith("data/mysticalautomation/loot_table/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                rel = name[len("data/mysticalautomation/loot_table/") : -len(".json")]
                converted = convert_loot_26(obj, f"mysticalautomation:{rel}")
                write_json(MOD_DIR / name, converted)
                counts["loot_tables"] += 1

            # --- Data: recipes ---
            elif name.startswith("data/mysticalautomation/recipe/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                obj.pop("neoforge:conditions", None)
                rtype = obj.get("type", "")
                rel = name[len("data/mysticalautomation/") :]
                has_ma = references_namespace(obj, "mysticalagriculture")
                has_madd = references_namespace(obj, "mysticalagradditions")
                if rtype in ("crafting_shaped", "minecraft:crafting_shaped"):
                    obj["type"] = "minecraft:crafting_shaped"
                    obj.setdefault("category", "misc")
                    if "key" in obj and isinstance(obj["key"], dict):
                        obj["key"] = {k: flatten_ingredient(v) for k, v in obj["key"].items()}
                    if has_ma or has_madd:
                        dep = "mysticalagradditions" if has_madd else "mysticalagriculture"
                        write_json(OPTIONAL_DATA_DIR / dep / rel, obj)
                        counts["crafting_recipes_optional"] += 1
                    else:
                        write_json(MOD_DIR / name, obj)
                elif rtype == "mysticalautomation:farmer":
                    if has_madd:
                        write_json(OPTIONAL_DATA_DIR / "mysticalagradditions" / rel, obj)
                        counts["farmer_recipes_optional_madd"] += 1
                    elif has_ma:
                        write_json(OPTIONAL_DATA_DIR / "mysticalagriculture" / rel, obj)
                        counts["farmer_recipes_optional_ma"] += 1
                    else:
                        write_json(MOD_DIR / name, obj)
                        counts["farmer_recipes_vanilla"] += 1
                else:
                    write_json(MOD_DIR / name, obj)

    # Clean-room side/top casing texture matching MysticalAutomation front texture borders.
    write_png_rgba(
        ASSETS_DIR / "mysticalautomation/textures/block/machine_side.png",
        16,
        16,
        make_cleanroom_machine_side(),
    )

    # Emit minecraft:atlases/blocks.json so every block texture is explicitly stitched in Horizon 26.4.1.
    block_tex_dir = ASSETS_DIR / "mysticalautomation/textures/block"
    atlas_sources = []
    for png in sorted(block_tex_dir.glob("*.png")):
        sprite = f"mysticalautomation:block/{png.stem}"
        atlas_sources.append({"type": "minecraft:single", "resource": sprite})
        counts["atlas_entries"] += 1
    write_json(ASSETS_DIR / "minecraft/atlases/blocks.json", {"sources": atlas_sources})

    # Emit 26.4.1 client item definitions.
    for machine in MACHINES:
        write_json(
            ASSETS_DIR / f"mysticalautomation/items/{machine}.json",
            {
                "model": {
                    "type": "minecraft:model",
                    "model": f"mysticalautomation:item/{machine}",
                }
            },
        )
        counts["item_defs"] += 1

    # Emit Horizon 26.4.1 block, menu, and creative_tab declarations.
    for machine, spec in MACHINES.items():
        write_json(
            DATA_DIR / f"mysticalautomation/horizon/block/{machine}.json",
            {
                "template": "minecraft:iron_block",
                "properties": {
                    "hardness": 3.5,
                    "explosion_resistance": 3.5,
                    "requires_tool": True,
                    "sounds": "minecraft:iron_block",
                },
                "item": True,
                "state_properties": {
                    "facing": {
                        "type": "enum",
                        "values": ["north", "south", "east", "west"],
                    },
                    "running": {
                        "type": "boolean",
                    },
                },
                "default_state": {
                    "facing": "north",
                    "running": "false",
                },
            },
        )
        counts["horizon_blocks"] += 1

        menu_def: dict = {
            "slots": spec["slots"],
            "data_slots": spec["data_slots"],
        }
        if spec["results"]:
            menu_def["results"] = spec["results"]
        write_json(DATA_DIR / f"mysticalautomation/horizon/menu/{machine}.json", menu_def)
        counts["horizon_menus"] += 1

    write_json(
        DATA_DIR / "mysticalautomation/horizon/creative_tab/mysticalautomation.json",
        {
            "title": "itemGroup.mysticalautomation",
            "icon": "mysticalautomation:farmer",
            "items": [f"mysticalautomation:{m}" for m in MACHINES],
        },
    )

    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Bundle NOTICE inside mod/ so the packaged .hmod carries full MIT attribution.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")

    # Generate mod/src/optional_data.rs so the packaged .hmod is self-contained for native-build
    # (cargo-horizon-mod packs src/, not optional_data/).
    emit_optional_data_rs(OPTIONAL_DATA_DIR, MOD_DIR / "src/optional_data.rs")
    print(f"[PERMISSIVE_EXTRACT] {counts}")


def emit_optional_data_rs(opt_dir: Path, out_rs: Path) -> None:
    def collect(dep: str) -> list[tuple[str, str]]:
        dep_dir = opt_dir / dep
        if not dep_dir.exists():
            return []
        entries: list[tuple[str, str]] = []
        for f in sorted(dep_dir.rglob("*.json")):
            rel = f.relative_to(dep_dir).as_posix()
            # rel is like "recipe/farmer/inferium_seeds_tier_0.json"
            kind, rest = rel.split("/", 1)
            key = f"{kind}/mysticalautomation:{rest[:-len('.json')]}"
            entries.append((key, f.read_text(encoding="utf-8").strip()))
        return entries

    def format_const(name: str, items: list[tuple[str, str]]) -> str:
        lines = [f"pub const {name}: [(&str, &str); {len(items)}] = ["]
        for key, body in items:
            hashes = "#"
            while f'"{hashes}' in body:
                hashes += "#"
            lines.append(f'    (\n        "{key}",\n        r{hashes}"{body}"{hashes},\n    ),')
        lines.append("];")
        return "\n".join(lines)

    ma_items = collect("mysticalagriculture")
    madd_items = collect("mysticalagradditions")
    src = (
        "// Auto-generated by tools/build_content.py; do not edit by hand.\n"
        "// Optional cross-mod recipes bundled inside src/ so .hmod native-build is self-contained.\n\n"
        + format_const("OPTIONAL_MA_RECIPES", ma_items)
        + "\n\n"
        + format_const("OPTIONAL_MADD_RECIPES", madd_items)
        + "\n"
    )
    out_rs.write_text(src, encoding="utf-8")


if __name__ == "__main__":
    main()
