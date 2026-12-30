#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Ender Storage: Energy (`enderrf`) from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (upstream license: MIT, declared in META-INF/neoforge.mods.toml).
Normalizes upstream assets/data for Horizon 26.4.1:
- Keeps upstream MIT textures and lang (`assets/enderrf/textures/*.png`, `lang/en_us.json`).
- Derives crisp 16x16 block atlas tiles by cropping the REAL upstream MIT textures
  (`ender_battery.png`, `ender_flask.png`, `pearl_chemical.png`) according to the exact
  `endertank.obj` UV regions (obsidian base/cap, iron collar, blaze/chemical corner rods,
  valve dial housing, energy/chemical pearl core, and top frequency wool button pads).
- Replaces NeoForge/CodeChickenLib `enderstorage:block/dummy` blockstates and
  `codechickenlib:class` item models with valid Horizon 26.4.1 multi-element tank models
  matching the upstream `endertank.obj` silhouette.
- Converts `data/enderrf/recipe/ender_battery.json` from `enderstorage:create_recipe` to
  `minecraft:crafting_shaped` using `#minecraft:wool`, obsidian, ender pearl, blaze rod,
  and redstone block.
- Skips `data/enderrf/recipe/ender_flask.json` (depends on Mekanism `c:ingots/osmium`).
- Writes MC 26.4.1 self-drop loot tables for both `enderrf:ender_battery` and
  `enderrf:ender_flask` so breaking them drops themselves instead of inheriting stone's
  cobblestone drop.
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


def crop_square(img: Image.Image, box: tuple[int, int, int, int], size: int = 16) -> Image.Image:
    """Crop a region from an upstream texture sheet and resize with NEAREST for crisp pixels."""
    cropped = img.crop(box).convert("RGBA")
    return cropped.resize((size, size), Image.Resampling.NEAREST)


def tint_from_luminance(src: Image.Image, dark: tuple[int, int, int], bright: tuple[int, int, int]) -> Image.Image:
    """Remap an RGBA image's luminance onto a two-stop RGB gradient while keeping alpha opaque."""
    w, h = src.size
    out = Image.new("RGBA", (w, h))
    src_px = src.convert("RGBA")
    for y in range(h):
        for x in range(w):
            r, g, b, a = src_px.getpixel((x, y))
            lum = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0
            if a < 16:
                lum = 0.25
            nr = int(dark[0] + (bright[0] - dark[0]) * lum)
            ng = int(dark[1] + (bright[1] - dark[1]) * lum)
            nb = int(dark[2] + (bright[2] - dark[2]) * lum)
            out.putpixel((x, y), (max(0, min(255, nr)), max(0, min(255, ng)), max(0, min(255, nb)), 255))
    return out


def make_block_textures(jar_path: Path, out_dir: Path) -> int:
    """Extract real cropped block textures from the upstream MIT PNG sheets."""
    out_dir.mkdir(parents=True, exist_ok=True)
    count = 0
    with zipfile.ZipFile(jar_path) as z:
        pearl_sheet = Image.open(io.BytesIO(z.read("assets/enderrf/textures/pearl_chemical.png"))).convert("RGBA")
        # Upper 16x16 frame of pearl_chemical.png
        pearl_frame = pearl_sheet.crop((0, 0, 16, 16))

        for name in ("ender_battery", "ender_flask"):
            sheet = Image.open(io.BytesIO(z.read(f"assets/enderrf/textures/{name}.png"))).convert("RGBA")

            # Obsidian Base/Top UV region from endertank.obj: px_x[1,28], px_y[31,64]
            obsidian = crop_square(sheet, (1, 32, 27, 62), 16)
            obsidian.save(out_dir / f"{name}_obsidian.png")
            count += 1

            # Iron/stone raised collar Top2 UV region from endertank.obj: px_x[30,52], px_y[39,64]
            collar = crop_square(sheet, (30, 40, 52, 62), 16)
            collar.save(out_dir / f"{name}_collar.png")
            count += 1

            # Corner rod strip Blazerod1-4 UV region sits at exact pixel columns x=60..63
            # (x=58 is solid white padding in the upstream sheet, x=59/63 are transparent).
            rod_strip = sheet.crop((60, 2, 63, 24)).convert("RGBA")
            rod_tile = rod_strip.resize((16, 16), Image.Resampling.NEAREST)
            rod_bg = Image.new("RGBA", (16, 16), (180, 64, 16, 255) if name == "ender_battery" else (32, 180, 48, 255))
            rod_bg.alpha_composite(rod_tile)
            rod_bg.save(out_dir / f"{name}_rod.png")
            count += 1

            # Valve housing + yellow/gold rimmed dial (real Valvebase/Valve region on dark backing).
            valve_tile = obsidian.copy()
            valve_base = sheet.crop((3, 2, 14, 12)).convert("RGBA").resize((12, 12), Image.Resampling.NEAREST)
            valve_dial = sheet.crop((21, 2, 30, 11)).convert("RGBA").resize((10, 10), Image.Resampling.NEAREST)
            valve_tile.alpha_composite(valve_dial, (3, 3))
            valve_tile.alpha_composite(valve_base.resize((6, 6), Image.Resampling.NEAREST), (5, 5))
            valve_tile.save(out_dir / f"{name}_valve.png")
            count += 1

            # Glowing core chamber: Flask uses the real pearl_chemical.png frame directly;
            # Battery remaps the pearl structure onto the upstream fiery red/orange rod palette.
            if name == "ender_flask":
                core = pearl_frame.copy()
                # Composite onto dark obsidian backing so the translucent pearl reads solidly.
                core_bg = obsidian.copy()
                core_bg.alpha_composite(core)
                core_out = core_bg
            else:
                core_out = tint_from_luminance(pearl_frame, (96, 8, 8), (255, 136, 36))
            core_out.save(out_dir / f"{name}_core.png")
            count += 1

            # Top cap texture: real obsidian collar with 3 crisp wool frequency pads + accent latch.
            top = collar.copy()
            accent = (255, 110, 48, 255) if name == "ender_battery" else (64, 224, 180, 255)
            for x in range(16):
                for y in range(16):
                    if 5 <= y <= 10 and (2 <= x <= 4 or 6 <= x <= 9 or 11 <= x <= 13):
                        if x in (2, 4, 6, 9, 11, 13) or y in (5, 10):
                            top.putpixel((x, y), (200, 200, 200, 255))
                        else:
                            top.putpixel((x, y), (242, 242, 242, 255))
                    elif 12 <= y <= 13 and 6 <= x <= 9:
                        top.putpixel((x, y), accent)
            top.save(out_dir / f"{name}_top.png")
            count += 1

            # Particle / pad texture (clean neutral white wool pad for the 3 top frequency buttons).
            pad = Image.new("RGBA", (16, 16), (235, 235, 235, 255))
            for i in range(16):
                for j in range(16):
                    if i in (0, 15) or j in (0, 15):
                        pad.putpixel((i, j), (185, 185, 185, 255))
            pad.save(out_dir / f"{name}_pad.png")
            count += 1

    return count


def all_faces(texture: str, cull_down: bool = False) -> dict[str, dict[str, object]]:
    faces: dict[str, dict[str, object]] = {}
    for face in ("down", "up", "north", "south", "west", "east"):
        spec: dict[str, object] = {"uv": [0, 0, 16, 16], "texture": texture}
        if face == "down" and cull_down:
            spec["cullface"] = "down"
        faces[face] = spec
    return faces


def write_tank_assets(mod_dir: Path) -> None:
    """Write Horizon 26.4.1 blockstates, multi-element tank block models, item models, and item definitions."""
    for name in ("ender_battery", "ender_flask"):
        cc.write_json(
            mod_dir / "assets" / "enderrf" / "blockstates" / f"{name}.json",
            {"variants": {"": {"model": f"enderrf:block/{name}"}}},
        )

        # Multi-element silhouette matching upstream endertank.obj (0.15..0.85, 0..0.916):
        # base, top cap, raised collar, 4 corner blaze/chemical rods, glowing core chamber,
        # front valve dial housing, and 3 top frequency wool button pads.
        elements = [
            # Obsidian base plate
            {
                "from": [2.4, 0, 2.4],
                "to": [13.6, 1.9, 13.6],
                "faces": all_faces("#obsidian", cull_down=True),
            },
            # Obsidian top cap
            {
                "from": [2.4, 12.0, 2.4],
                "to": [13.6, 13.8, 13.6],
                "faces": {
                    **all_faces("#obsidian"),
                    "up": {"uv": [0, 0, 16, 16], "texture": "#top"},
                },
            },
            # Raised collar (Top2)
            {
                "from": [3.4, 13.8, 3.4],
                "to": [12.6, 14.66, 12.6],
                "faces": {
                    **all_faces("#collar"),
                    "up": {"uv": [0, 0, 16, 16], "texture": "#top"},
                },
            },
            # 3 wool frequency button pads on top collar
            {
                "from": [4.2, 14.66, 6.5],
                "to": [6.2, 15.3, 9.5],
                "faces": all_faces("#pad"),
            },
            {
                "from": [7.0, 14.66, 6.5],
                "to": [9.0, 15.3, 9.5],
                "faces": all_faces("#pad"),
            },
            {
                "from": [9.8, 14.66, 6.5],
                "to": [11.8, 15.3, 9.5],
                "faces": all_faces("#pad"),
            },
            # 4 corner blaze/chemical rods
            {
                "from": [2.8, 1.9, 2.8],
                "to": [4.0, 12.0, 4.0],
                "faces": all_faces("#rod"),
            },
            {
                "from": [12.0, 1.9, 2.8],
                "to": [13.2, 12.0, 4.0],
                "faces": all_faces("#rod"),
            },
            {
                "from": [2.8, 1.9, 12.0],
                "to": [4.0, 12.0, 13.2],
                "faces": all_faces("#rod"),
            },
            {
                "from": [12.0, 1.9, 12.0],
                "to": [13.2, 12.0, 13.2],
                "faces": all_faces("#rod"),
            },
            # Central energy / chemical chamber core
            {
                "from": [4.2, 1.9, 4.2],
                "to": [11.8, 12.0, 11.8],
                "faces": all_faces("#core"),
            },
            # Front valve dial housing
            {
                "from": [5.8, 4.6, 1.6],
                "to": [10.2, 9.0, 4.2],
                "faces": {
                    **all_faces("#collar"),
                    "north": {"uv": [0, 0, 16, 16], "texture": "#valve"},
                },
            },
        ]

        cc.write_json(
            mod_dir / "assets" / "enderrf" / "models" / "block" / f"{name}.json",
            {
                "parent": "minecraft:block/block",
                "textures": {
                    "obsidian": f"enderrf:block/{name}_obsidian",
                    "collar": f"enderrf:block/{name}_collar",
                    "rod": f"enderrf:block/{name}_rod",
                    "core": f"enderrf:block/{name}_core",
                    "valve": f"enderrf:block/{name}_valve",
                    "top": f"enderrf:block/{name}_top",
                    "pad": f"enderrf:block/{name}_pad",
                    "particle": f"enderrf:block/{name}_obsidian",
                },
                "elements": elements,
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
    # Uses vanilla `#minecraft:wool` tag (present in MC 26.4.1) instead of `c:wools`.
    cc.write_json(
        recipe_dir / "ender_battery.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "redstone",
            "pattern": ["BWB", "OCO", "BPB"],
            "key": {
                "B": "minecraft:blaze_rod",
                "W": "#minecraft:wool",
                "O": "minecraft:obsidian",
                "C": "minecraft:redstone_block",
                "P": "minecraft:ender_pearl",
            },
            "result": {"id": "enderrf:ender_battery", "count": 1},
        },
    )
    # Upstream ender_flask.json requires `c:ingots/osmium` (Mekanism), gated by neoforge:conditions.
    # Skipped intentionally until Mekanism / osmium exists in Horizon.
    return {"written": 1, "skipped_osmium": 1}


def write_loot_tables(mod_dir: Path) -> int:
    """Write MC 26.4.1 self-drop block loot tables for Ender Battery and Ender Flask."""
    lt_dir = mod_dir / "data" / "enderrf" / "loot_table" / "blocks"
    lt_dir.mkdir(parents=True, exist_ok=True)
    for name in ("ender_battery", "ender_flask"):
        cc.write_json(
            lt_dir / f"{name}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [
                            {
                                "type": "minecraft:item",
                                "name": f"enderrf:{name}",
                            }
                        ],
                    }
                ],
                "random_sequence": f"enderrf:blocks/{name}",
            },
        )
    return 2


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
    # Build Horizon 26.4.1 block textures, multi-element tank models, recipes, loot tables, and tags.
    tile_count = make_block_textures(JAR_PATH, MOD_DIR / "assets" / "enderrf" / "textures" / "block")
    write_tank_assets(MOD_DIR)
    recipes = write_recipes(MOD_DIR)
    loot_tables = write_loot_tables(MOD_DIR)
    write_tags(JAR_PATH, MOD_DIR)
    print(
        f"[PERMISSIVE] raw_assets={raw_assets} block_tiles={tile_count} "
        f"recipes={recipes} loot_tables={loot_tables} licenses={lic}"
    )


if __name__ == "__main__":
    main()
