#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Ender Storage: Energy (`enderrf`) from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (upstream license: MIT, declared in META-INF/neoforge.mods.toml).
Normalizes upstream assets/data for Horizon 26.4.1:
- Keeps upstream MIT textures and lang (`assets/enderrf/textures/*.png`, `lang/en_us.json`).
- Replaces NeoForge/CodeChickenLib `enderstorage:block/dummy` blockstates and
  `codechickenlib:class` item models with valid Horizon 26.4.1 tank block/item models.
- Converts `data/enderrf/recipe/ender_battery.json` from `enderstorage:create_recipe` to
  `minecraft:crafting_shaped` using vanilla wool/obsidian/ender_pearl/blaze_rod/redstone_block.
- Strips `neoforge:conditions` from `data/enderrf/recipe/ender_flask.json` and skips it because
  `c:ingots/osmium` (Mekanism) is absent in base Horizon 26.4.1.
- Preserves `data/minecraft/tags/block/mineable/pickaxe.json`.
"""
import io
import json
import shutil
import sys
import zipfile
from pathlib import Path

from PIL import Image

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/enderrf-1.21.1-1.1.3.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["enderrf"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"

# Exact upstream wool list for `#c:wools` so the shaped recipe works without external tag mods.
VANILLA_WOOLS = [
    "minecraft:white_wool",
    "minecraft:orange_wool",
    "minecraft:magenta_wool",
    "minecraft:light_blue_wool",
    "minecraft:yellow_wool",
    "minecraft:lime_wool",
    "minecraft:pink_wool",
    "minecraft:gray_wool",
    "minecraft:light_gray_wool",
    "minecraft:cyan_wool",
    "minecraft:purple_wool",
    "minecraft:blue_wool",
    "minecraft:brown_wool",
    "minecraft:green_wool",
    "minecraft:red_wool",
    "minecraft:black_wool",
]


def make_block_textures(jar_path: Path, out_dir: Path) -> int:
    """Create crisp 16x16 block atlas tiles derived from the upstream MIT PNGs."""
    out_dir.mkdir(parents=True, exist_ok=True)
    count = 0
    with zipfile.ZipFile(jar_path) as z:
        for name, core_rgb, accent_rgb in (
            ("ender_battery", (200, 32, 32), (255, 110, 64)),
            ("ender_flask", (36, 152, 168), (96, 224, 212)),
        ):
            src_png = z.read(f"assets/enderrf/textures/{name}.png")
            # Derive the dark frame base color from the upstream sheet (non-transparent average).
            im_src = Image.open(io.BytesIO(src_png)).convert("RGBA")
            pixels = (
                im_src.get_flattened_data()
                if hasattr(im_src, "get_flattened_data")
                else im_src.getdata()
            )
            dark_pixels = [
                (r, g, b)
                for (r, g, b, a) in pixels
                if a > 200 and (r + g + b) < 220
            ]
            if dark_pixels:
                frame = tuple(sum(p[i] for p in dark_pixels) // len(dark_pixels) for i in range(3))
            else:
                frame = (24, 20, 32)
            frame_hi = tuple(min(255, c + 24) for c in frame)
            frame_lo = tuple(max(0, c - 10) for c in frame)

            # Side texture: obsidian-like frame with glowing energy/chemical window.
            side = Image.new("RGBA", (16, 16), (*frame, 255))
            for x in range(16):
                for y in range(16):
                    if x in (0, 15) or y in (0, 15):
                        side.putpixel((x, y), (*frame_lo, 255))
                    elif x in (1, 14) or y in (1, 14):
                        side.putpixel((x, y), (*frame_hi, 255))
                    elif 3 <= x <= 12 and 3 <= y <= 12:
                        if x in (3, 12) or y in (3, 12):
                            side.putpixel((x, y), (*frame_lo, 255))
                        elif (x + y) % 5 == 0 or (x in (7, 8) and y in (7, 8)):
                            side.putpixel((x, y), (*accent_rgb, 255))
                        else:
                            side.putpixel((x, y), (*core_rgb, 255))
            side.save(out_dir / f"{name}.png")
            count += 1

            # Top texture: frame with 3 wool-frequency slot pads across the center.
            top = Image.new("RGBA", (16, 16), (*frame, 255))
            for x in range(16):
                for y in range(16):
                    if x in (0, 15) or y in (0, 15):
                        top.putpixel((x, y), (*frame_lo, 255))
                    elif x in (1, 14) or y in (1, 14):
                        top.putpixel((x, y), (*frame_hi, 255))
                    elif 5 <= y <= 10 and (2 <= x <= 4 or 6 <= x <= 9 or 11 <= x <= 13):
                        top.putpixel((x, y), (235, 235, 235, 255))
                    elif 12 <= y <= 13 and 6 <= x <= 9:
                        top.putpixel((x, y), (*accent_rgb, 255))
            top.save(out_dir / f"{name}_top.png")
            count += 1
    return count


def write_tank_assets(mod_dir: Path) -> None:
    """Write Horizon 26.4.1 blockstates, block models, item models, and item definitions."""
    # Dimensions match upstream BlockEnderBattery/BlockEnderFlask TANK shape (0.15..0.85, 0..0.916).
    for name in ("ender_battery", "ender_flask"):
        cc.write_json(
            mod_dir / "assets" / "enderrf" / "blockstates" / f"{name}.json",
            {"variants": {"": {"model": f"enderrf:block/{name}"}}},
        )
        cc.write_json(
            mod_dir / "assets" / "enderrf" / "models" / "block" / f"{name}.json",
            {
                "parent": "minecraft:block/block",
                "textures": {
                    "side": f"enderrf:block/{name}",
                    "top": f"enderrf:block/{name}_top",
                    "particle": f"enderrf:block/{name}",
                },
                "elements": [
                    {
                        "from": [2.4, 0, 2.4],
                        "to": [13.6, 14.66, 13.6],
                        "faces": {
                            "down": {"uv": [0, 0, 16, 16], "texture": "#top", "cullface": "down"},
                            "up": {"uv": [0, 0, 16, 16], "texture": "#top"},
                            "north": {"uv": [0, 0, 16, 16], "texture": "#side"},
                            "south": {"uv": [0, 0, 16, 16], "texture": "#side"},
                            "west": {"uv": [0, 0, 16, 16], "texture": "#side"},
                            "east": {"uv": [0, 0, 16, 16], "texture": "#side"},
                        },
                    }
                ],
            },
        )
        cc.write_json(
            mod_dir / "assets" / "enderrf" / "models" / "item" / f"{name}.json",
            {"parent": f"enderrf:block/{name}"},
        )
        cc.write_item_definition(mod_dir, "enderrf", name, model_id=f"enderrf:block/{name}")


def write_recipes(mod_dir: Path) -> dict[str, int]:
    """Convert upstream `enderstorage:create_recipe` recipes to Horizon 26.4.1 shaped crafting."""
    recipe_dir = mod_dir / "data" / "enderrf" / "recipe"
    if recipe_dir.exists():
        shutil.rmtree(recipe_dir)
    recipe_dir.mkdir(parents=True, exist_ok=True)

    # Exact upstream pattern and ingredients for Ender Battery, normalized to minecraft:crafting_shaped.
    cc.write_json(
        recipe_dir / "ender_battery.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "redstone",
            "pattern": ["BWB", "OCO", "BPB"],
            "key": {
                "B": "minecraft:blaze_rod",
                "W": VANILLA_WOOLS,
                "O": ["minecraft:obsidian", "minecraft:crying_obsidian"],
                "C": "minecraft:redstone_block",
                "P": "minecraft:ender_pearl",
            },
            "result": {"id": "enderrf:ender_battery", "count": 1},
        },
    )
    # Upstream ender_flask.json requires `c:ingots/osmium` (Mekanism), gated by neoforge:conditions.
    # Skipped intentionally until Mekanism / osmium exists in Horizon.
    return {"written": 1, "skipped_osmium": 1}


def write_tags(jar_path: Path, mod_dir: Path) -> None:
    """Copy vanilla pickaxe mineable tag preserving upstream entries."""
    with zipfile.ZipFile(jar_path) as z:
        raw = z.read("data/minecraft/tags/block/mineable/pickaxe.json")
        obj = json.loads(raw.decode("utf-8"))
        cc.write_json(
            mod_dir / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
            obj,
        )


def main() -> None:
    assert ASSET_POLICY == "PERMISSIVE_EXTRACT"
    # Clean generated subdirs so stale files never linger.
    for sub in (MOD_DIR / "assets", MOD_DIR / "data"):
        if sub.exists():
            shutil.rmtree(sub)

    # Copy upstream MIT assets (textures + en_us lang + original endertank.obj reference).
    raw_assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    # Copy any upstream LICENSE/NOTICE files if present, and bundle port NOTICE in mod/ for MIT compliance.
    lic = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    port_notice = PORT_DIR / "NOTICE"
    if port_notice.exists():
        shutil.copy2(port_notice, MOD_DIR / "NOTICE")
    # Build Horizon 26.4.1 block textures, blockstates, models, and item definitions.
    tile_count = make_block_textures(JAR_PATH, MOD_DIR / "assets" / "enderrf" / "textures" / "block")
    write_tank_assets(MOD_DIR)
    recipes = write_recipes(MOD_DIR)
    write_tags(JAR_PATH, MOD_DIR)
    print(
        f"[PERMISSIVE] raw_assets={raw_assets} block_tiles={tile_count} "
        f"recipes={recipes} licenses={lic}"
    )


if __name__ == "__main__":
    main()
