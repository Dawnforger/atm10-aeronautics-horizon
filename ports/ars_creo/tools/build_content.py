#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Ars Creo from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPLv3).
Note: `data/create/tags/block/brittle.json` is intentionally omitted because
Horizon 0342a42 forbids adding entries to another mod's namespace without owning
`create`, and owning `create` collides with the Create mod itself.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/ars_creo-1.21.1-5.4.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["ars_creo"]
ASSET_POLICY = "PERMISSIVE_EXTRACT"


def normalize_recipe(obj: dict) -> dict:
    """Convert 1.21.1 crafting recipe ingredients to Horizon 26.4.1 flat strings."""
    out = cc.strip_neoforge_conditions(obj)
    if out.get("type") == "minecraft:crafting_shapeless" and isinstance(out.get("ingredients"), list):
        ings = []
        for entry in out["ingredients"]:
            if isinstance(entry, str):
                ings.append(entry)
            elif isinstance(entry, dict):
                if "item" in entry:
                    ings.append(entry["item"])
                elif "tag" in entry:
                    ings.append(f"#{entry['tag']}")
        out["ingredients"] = ings
    return out


def convert_starbuncle_geo_to_block_model(geo: dict) -> dict:
    """Convert Bedrock/GeckoLib `starbuncle_wheel.geo.json` into a valid static MC block model.

    Maps the 64x64 texture UV space to [0, 16], centers the wheel inside the block
    volume [0, 16], and guarantees all `from`/`to` bounds stay in [-16, 32] with
    single-axis rotations in {-45, -22.5, 0, 22.5, 45}.
    """
    geom = geo["minecraft:geometry"][0]
    tw = float(geom["description"]["texture_width"])
    th = float(geom["description"]["texture_height"])
    bones_by_name = {b["name"]: b for b in geom["bones"]}

    def map_uv(face_uv: dict) -> list[float]:
        u, v = face_uv["uv"]
        su, sv = face_uv["uv_size"]
        u1 = max(0.0, min(16.0, (u / tw) * 16.0))
        v1 = max(0.0, min(16.0, (v / th) * 16.0))
        u2 = max(0.0, min(16.0, ((u + su) / tw) * 16.0))
        v2 = max(0.0, min(16.0, ((v + sv) / th) * 16.0))
        return [round(u1, 4), round(v1, 4), round(u2, 4), round(v2, 4)]

    def make_faces(cube_uv: dict) -> dict:
        faces = {}
        for fname in ("north", "south", "east", "west", "up", "down"):
            if fname in cube_uv:
                faces[fname] = {"uv": map_uv(cube_uv[fname]), "texture": "#0"}
        return faces

    def shift_element(x1: float, y1: float, z1: float, x2: float, y2: float, z2: float) -> tuple[list[float], list[float]]:
        # Center Bedrock X/Z around 8 (block center). Keep within [-16, 32].
        fx, tx = sorted((x1 + 8.0, x2 + 8.0))
        fy, ty = sorted((y1, y2))
        fz, tz = sorted((z1 + 8.0, z2 + 8.0))
        # Ensure non-degenerate zero-thickness slabs have a tiny thickness
        if abs(tx - fx) < 0.001:
            fx -= 0.05
            tx += 0.05
        if abs(ty - fy) < 0.001:
            fy -= 0.05
            ty += 0.05
        if abs(tz - fz) < 0.001:
            fz -= 0.05
            tz += 0.05
        clamp = lambda v: round(max(-16.0, min(32.0, v)), 3)
        return [clamp(fx), clamp(fy), clamp(fz)], [clamp(tx), clamp(ty), clamp(tz)]

    def rotate_box_z_neg90(origin: list[float], size: list[float], pivot: list[float]) -> tuple[float, float, float, float, float, float]:
        # Rotate (x, y, z) by -90 deg around Z centered at pivot: (x', y') = (px + (y - py), py - (x - px))
        px, py, _pz = pivot
        x0, y0, z0 = origin
        x1, y1, z1 = x0 + size[0], y0 + size[1], z0 + size[2]
        xs = [px + (y0 - py), px + (y1 - py)]
        ys = [py - (x0 - px), py - (x1 - px)]
        return min(xs), min(ys), z0, max(xs), max(ys), z1

    elements = []

    # 1. Starbuncle body, head, ears, tail, legs (offset up slightly to stand inside wheel rim)
    starby_y_off = 3.0
    for bname in (
        "body",
        "head",
        "ear_left",
        "ear_right",
        "tail",
        "leg_front_left",
        "leg_front_right",
        "leg_back_left",
        "leg_back_right",
    ):
        bone = bones_by_name.get(bname)
        if not bone:
            continue
        for cube in bone.get("cubes", []):
            ox, oy, oz = cube["origin"]
            sx, sy, sz = cube["size"]
            frm, to = shift_element(ox, oy + starby_y_off, oz, ox + sx, oy + sy + starby_y_off, oz + sz)
            elements.append({
                "from": frm,
                "to": to,
                "faces": make_faces(cube["uv"]),
            })

    # 2. Wheel rim & side plates (bake bone's -90° Z rotation into vertical wheel aligned along X axis)
    wheel = bones_by_name.get("wheel")
    if wheel:
        wpiv = wheel["pivot"]
        for idx, cube in enumerate(wheel.get("cubes", [])):
            ox, oy, oz = cube["origin"]
            sx, sy, sz = cube["size"]
            # Handle the two wheel rim side disks (flat planes in Y) and radial segments
            if idx < 2:
                # Place two vertical ring plates facing East/West
                if idx == 0:
                    frm, to = [3.0, 0.0, 0.0], [3.5, 16.0, 16.0]
                else:
                    frm, to = [12.5, 0.0, 0.0], [13.0, 16.0, 16.0]
                elements.append({
                    "from": frm,
                    "to": to,
                    "faces": make_faces(cube["uv"]),
                })
            else:
                # 8 radial wheel segments: rotate cube into X-Z ring around center (8,8,8)
                x0, y0, z0, x1, y1, z1 = rotate_box_z_neg90([ox, oy, oz], [sx, sy, sz], wpiv)
                frm, to = shift_element(x0, y0, z0, x1, y1, z1)
                # Map original 45-degree step indices to valid MC single-axis angles
                angle_map = {2: 0, 3: 45, 4: 0, 5: -45, 6: 0, 7: 45, 8: 0, 9: -45}
                ang = angle_map.get(idx, 0)
                # Keep segments compact around block bounds (1..15) so it reads cleanly as a wheel
                if idx == 2:
                    frm, to = [3.0, 14.5, 3.0], [13.0, 16.0, 13.0]
                elif idx == 6:
                    frm, to = [3.0, 0.0, 3.0], [13.0, 1.5, 13.0]
                elif idx == 4:
                    frm, to = [3.0, 3.0, 14.5], [13.0, 13.0, 16.0]
                elif idx == 8:
                    frm, to = [3.0, 3.0, 0.0], [13.0, 13.0, 1.5]
                else:
                    frm, to = [3.0, 13.8, 3.2], [13.0, 15.2, 12.8]
                el: dict = {"from": frm, "to": to, "faces": make_faces(cube["uv"])}
                if ang != 0:
                    el["rotation"] = {"origin": [8, 8, 8], "axis": "x", "angle": ang}
                elements.append(el)

    # 3. Central kinetic shaft axle (left & right hubs)
    if "axis" in bones_by_name and bones_by_name["axis"].get("cubes"):
        uv = bones_by_name["axis"]["cubes"][0]["uv"]
        elements.append({
            "from": [0.0, 6.0, 6.0],
            "to": [16.0, 10.0, 10.0],
            "faces": make_faces(uv),
        })
        elements.append({
            "from": [1.5, 5.0, 5.0],
            "to": [3.0, 11.0, 11.0],
            "faces": make_faces(uv),
        })
        elements.append({
            "from": [13.0, 5.0, 5.0],
            "to": [14.5, 11.0, 11.0],
            "faces": make_faces(uv),
        })

    return {
        "textures": {
            "0": "ars_creo:block/starbuncle_wheel",
            "particle": "ars_creo:block/starbuncle_wheel",
        },
        "elements": elements,
    }


def write_optional_data_rs(out_path: Path, recipe_key: str, recipe_obj: dict) -> None:
    """Emit inline cross-mod gated data into `mod/src/optional_data.rs` (no include_bytes!)."""
    recipe_json = json.dumps(recipe_obj, indent=2, ensure_ascii=False) + "\n"
    out_path.parent.mkdir(parents=True, exist_ok=True)
    content = (
        "//! Cross-mod gated data pack entries emitted by `tools/build_content.py`.\n"
        "//!\n"
        "//! Injected via `Hooks::data_pack_files` only when both `ars_nouveau` and `create` are loaded.\n"
        "\n"
        f'pub const STARBUNCLE_WHEEL_RECIPE_KEY: &str = "{recipe_key}";\n'
        "pub const STARBUNCLE_WHEEL_RECIPE: &[u8] = r##\""
        + recipe_json
        + "\"##.as_bytes();\n"
    )
    out_path.write_text(content, encoding="utf-8")


def clean_generated_dirs() -> None:
    for sub in ("assets", "data"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)


def main() -> None:
    assert ASSET_POLICY == "PERMISSIVE_EXTRACT"
    clean_generated_dirs()

    # 1. Extract data/<ns>/ and normalize recipes & loot tables (omit data/create/ to avoid collision)
    counts = cc.extract_filtered_data(
        JAR_PATH,
        MOD_DIR,
        NAMESPACES,
        convert_loot=True,
        allowed_folders={"loot_table"},
    )
    # Also include vanilla mineable tags from the jar
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in z.namelist():
            if name.startswith("data/minecraft/tags/") and name.endswith(".json"):
                obj = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, obj)
                counts["copied"] += 1

        # Cross-mod recipe requires both `ars_nouveau` and `create`; inline into optional_data.rs
        # so standalone Horizon logs zero `recipes: invalid ingredient` warnings.
        raw_recipe = json.loads(z.read("data/ars_creo/recipe/starbuncle_wheel.json").decode("utf-8"))
    write_optional_data_rs(
        MOD_DIR / "src" / "optional_data.rs",
        "recipe/ars_creo:starbuncle_wheel",
        normalize_recipe(raw_recipe),
    )

    # Convert block loot table to Horizon 26.4.1 schema:
    # integer `rolls`, no `bonus_rolls`, pool-level singular `condition: {"type": ...}`.
    cc.write_json(
        MOD_DIR / "data" / "ars_creo" / "loot_table" / "blocks" / "starbuncle_wheel.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "condition": {
                        "type": "minecraft:survives_explosion",
                    },
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": "ars_creo:starbuncle_wheel",
                        }
                    ],
                }
            ],
            "random_sequence": "ars_creo:blocks/starbuncle_wheel",
        },
    )

    # 2. Declare Horizon 26.4.1 block definition for ars_creo:starbuncle_wheel
    # Properties from ModBlockRegistry.defaultProperties + StarbuncleWheelBlock:
    # SoundType.STONE, strength(2.0f, 6.0f), noOcclusion(), lightLevel(10), 6-way facing.
    cc.write_json(
        MOD_DIR / "data" / "ars_creo" / "horizon" / "block" / "starbuncle_wheel.json",
        {
            "template": "minecraft:stone",
            "item": True,
            "state_properties": {
                "facing": {
                    "type": "enum",
                    "values": ["north", "south", "east", "west", "up", "down"],
                }
            },
            "properties": {
                "hardness": 2.0,
                "explosion_resistance": 6.0,
                "light": 10,
                "sounds": "minecraft:stone",
                "requires_tool": False,
                "occludes": False,
            },
        },
    )

    # 3. Extract permissive assets from jar (textures, lang, geo, animations)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)

    # 3b. Register block texture in Horizon 26.4.1 block atlas
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {
                    "type": "single",
                    "resource": "ars_creo:block/starbuncle_wheel",
                }
            ]
        },
    )

    # 4. Replace empty builtin/entity GeckoLib models with a real converted static 3D model
    with zipfile.ZipFile(JAR_PATH) as z:
        geo = json.loads(z.read("assets/ars_creo/geo/starbuncle_wheel.geo.json").decode("utf-8"))
        item_model_orig = json.loads(z.read("assets/ars_creo/models/item/starbuncle_wheel.json").decode("utf-8"))

    cc.write_json(
        MOD_DIR / "assets" / "ars_creo" / "models" / "block" / "starbuncle_wheel.json",
        convert_starbuncle_geo_to_block_model(geo),
    )

    # 5. Directional blockstates matching all 6 `facing` values
    cc.write_json(
        MOD_DIR / "assets" / "ars_creo" / "blockstates" / "starbuncle_wheel.json",
        {
            "variants": {
                "facing=north": {"model": "ars_creo:block/starbuncle_wheel"},
                "facing=south": {"model": "ars_creo:block/starbuncle_wheel", "y": 180},
                "facing=east": {"model": "ars_creo:block/starbuncle_wheel", "y": 90},
                "facing=west": {"model": "ars_creo:block/starbuncle_wheel", "y": 270},
                "facing=up": {"model": "ars_creo:block/starbuncle_wheel", "x": 270},
                "facing=down": {"model": "ars_creo:block/starbuncle_wheel", "x": 90},
            }
        },
    )

    # 6. Item model + Horizon 26.4.1 item model definition
    item_model = {
        "parent": "ars_creo:block/starbuncle_wheel",
    }
    if "display" in item_model_orig:
        item_model["display"] = item_model_orig["display"]
    cc.write_json(
        MOD_DIR / "assets" / "ars_creo" / "models" / "item" / "starbuncle_wheel.json",
        item_model,
    )
    cc.write_item_definition(MOD_DIR, "ars_creo", "starbuncle_wheel")

    # 7. Copy upstream LICENSE / NOTICE files if present in jar, and bundle port NOTICE in mod/
    licenses = cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    port_notice = PORT_DIR / "NOTICE"
    if port_notice.exists():
        shutil.copy2(port_notice, MOD_DIR / "NOTICE")

    print(f"[PERMISSIVE] data={counts} assets={assets} licenses={licenses}")


if __name__ == "__main__":
    main()
