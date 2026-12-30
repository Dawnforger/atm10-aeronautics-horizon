#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data/item-defs/lang and Rust catalog for Rechiseled: Create.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, PNGs, sounds, mcmeta, or lang files into mod/assets/ or the .hmod.
- Client textures and atlas entries are supplied passively from the player's local jar via [[jar]]
  in mod/horizon-mod.toml (`take = ["assets/rechiseledcreate", "assets/minecraft/atlases"]`).
- Emits clean-room vanilla-compatible block models (explicit `elements` with tile-(0,0) UV cropping
  for Fusion 64x64/128x128 connected-texture sheets, zero `fusion:model` loaders, zero foreign
  `create:`/`rechiseled:` parent dependencies), normalized blockstates, MC 26.4.1 `items/*.json`,
  loot tables, tags, recipes, lang, and `mod/src/catalog.rs`.
"""
from __future__ import annotations

import json
import shutil
import struct
import zipfile
from pathlib import Path

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/rechiseledcreate-1.1.1-neoforge-mc1.21.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MOD_ID = "rechiseledcreate"

# Exact vanilla templates for stone material families (valid Horizon 26.4.1 block IDs).
STONE_TEMPLATES = {
    "andesite": ("minecraft:andesite", "minecraft:andesite_slab", "minecraft:andesite_stairs", "minecraft:andesite"),
    "diorite": ("minecraft:diorite", "minecraft:diorite_slab", "minecraft:diorite_stairs", "minecraft:diorite"),
    "granite": ("minecraft:granite", "minecraft:granite_slab", "minecraft:granite_stairs", "minecraft:granite"),
    "deepslate": ("minecraft:deepslate", "minecraft:cobbled_deepslate_slab", "minecraft:cobbled_deepslate_stairs", "minecraft:deepslate"),
    "calcite": ("minecraft:calcite", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:calcite"),
    "tuff": ("minecraft:tuff", "minecraft:tuff_slab", "minecraft:tuff_stairs", "minecraft:tuff"),
    "dripstone": ("minecraft:dripstone_block", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:dripstone_block"),
    "asurine": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "crimsite": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "limestone": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "ochrum": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "scorchia": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "scoria": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "veridium": ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone"),
    "rose_quartz": ("minecraft:amethyst_block", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:amethyst_block"),
}


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def clean_generated_dirs() -> None:
    for rel in (
        "data/rechiseledcreate",
        "data/rechiseled",
        "data/minecraft",
        "assets/rechiseledcreate",
        "assets/minecraft",
    ):
        target = MOD_DIR / rel
        if target.exists():
            shutil.rmtree(target)


def pretty_name(block_id: str) -> str:
    """Clean-room display name derived purely from the block ID string."""
    if block_id == "mechanical_chisel":
        return "Mechanical Chisel"
    connecting = block_id.endswith("_connecting")
    base = block_id[:-11] if connecting else block_id
    words = [w.capitalize() for w in base.split("_") if w]
    label = " ".join(words)
    return f"{label} (Connecting)" if connecting else label


def stone_family_for(block_id: str) -> tuple[str, str, str, str]:
    for prefix, tpl in STONE_TEMPLATES.items():
        if block_id.startswith(prefix + "_"):
            return tpl
    return ("minecraft:stone", "minecraft:stone_slab", "minecraft:stone_stairs", "minecraft:stone")


def block_decl_for(block_id: str, props: tuple[str, ...]) -> dict:
    if block_id == "mechanical_chisel":
        return {
            "template": "minecraft:stone",
            "item": True,
            "state_properties": {
                "axis_along_first": {"type": "boolean"},
                "facing": {
                    "type": "enum",
                    "values": ["down", "up", "north", "south", "east", "west"],
                },
                "flipped": {"type": "boolean"},
            },
            "default_state": {
                "axis_along_first": "false",
                "facing": "up",
                "flipped": "false",
            },
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 6.0,
                "sounds": "minecraft:stone",
                "requires_tool": False,
            },
        }
    if props == ("axis",):
        # Create-style wooden framed windows: inherit translucency/occlusion from minecraft:glass
        # and declare axis=x/y/z to match upstream blockstates.
        return {
            "template": "minecraft:glass",
            "item": True,
            "state_properties": {
                "axis": {"type": "enum", "values": ["x", "y", "z"]},
            },
            "default_state": {"axis": "y"},
            "properties": {
                "hardness": 0.3,
                "explosion_resistance": 0.3,
                "sounds": "minecraft:glass",
                "requires_tool": False,
            },
        }
    full_tpl, slab_tpl, stair_tpl, sound_block = stone_family_for(block_id)
    if props == ("type",):
        return {
            "template": slab_tpl,
            "item": True,
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 6.0,
                "sounds": sound_block,
                "requires_tool": True,
            },
        }
    if props == ("facing", "half", "shape"):
        return {
            "template": stair_tpl,
            "item": True,
            "properties": {
                "hardness": 1.5,
                "explosion_resistance": 6.0,
                "sounds": sound_block,
                "requires_tool": True,
            },
        }
    return {
        "template": full_tpl,
        "item": True,
        "properties": {
            "hardness": 1.5,
            "explosion_resistance": 6.0,
            "sounds": sound_block,
            "requires_tool": True,
        },
    }


def loot_table_for(block_id: str, is_slab: bool) -> dict:
    full_id = f"{MOD_ID}:{block_id}"
    if is_slab:
        return {
            "type": "minecraft:block",
            "random_sequence": f"{MOD_ID}:blocks/{block_id}",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [
                        {
                            "type": "minecraft:item",
                            "name": full_id,
                            "modifier": [
                                {
                                    "type": "minecraft:set_count",
                                    "count": 2,
                                    "condition": {
                                        "type": "minecraft:match_block",
                                        "blocks": full_id,
                                        "state": {"type": "double"},
                                    },
                                },
                                {"type": "minecraft:explosion_decay"},
                            ],
                        }
                    ],
                }
            ],
        }
    return {
        "type": "minecraft:block",
        "random_sequence": f"{MOD_ID}:blocks/{block_id}",
        "pools": [
            {
                "rolls": 1,
                "condition": {"type": "minecraft:survives_explosion"},
                "entries": [
                    {
                        "type": "minecraft:item",
                        "name": full_id,
                    }
                ],
            }
        ],
    }


def png_dimensions_from_bytes(data: bytes) -> tuple[int, int]:
    """Read width/height from a PNG IHDR header in memory (never copies media bytes)."""
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "invalid PNG header"
    return struct.unpack(">II", data[16:24])


def uv_scale_for(tex_id: str, tex_sizes: dict[str, tuple[int, int]]) -> float:
    """Return UV scale mapping a full 16x16 logical tile onto tile (0,0) of a Fusion sheet."""
    w, h = tex_sizes.get(tex_id, (16, 16))
    if w != h or w not in (16, 64, 128):
        return 1.0
    return 16.0 / float(w)


def scaled_uv(coords: tuple[float, float, float, float], scale: float) -> list[int | float]:
    out: list[int | float] = []
    for v in coords:
        sv = v * scale
        out.append(int(sv) if abs(sv - round(sv)) < 1e-6 else round(sv, 4))
    return out


def standard_display_block() -> dict:
    """Clean-room display transforms matching vanilla block items."""
    return {
        "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
        "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
        "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
        "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
        "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
        "firstperson_lefthand": {"rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
    }


def make_cube_model(face_textures: dict[str, str], tex_sizes: dict[str, tuple[int, int]]) -> dict:
    """Clean-room full-cube model referencing [[jar]] textures with Fusion tile-(0,0) UV cropping."""
    textures: dict[str, str] = {}
    faces: dict[str, dict] = {}
    for face in ("down", "up", "north", "south", "west", "east"):
        tex = face_textures[face]
        textures[face] = tex
        s = uv_scale_for(tex, tex_sizes)
        faces[face] = {
            "uv": scaled_uv((0, 0, 16, 16), s),
            "texture": f"#{face}",
            "cullface": face,
        }
    textures["particle"] = face_textures.get("particle", face_textures["north"])
    return {
        "display": standard_display_block(),
        "textures": textures,
        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces}],
    }


def make_box(
    frm: list[int],
    to: list[int],
    face_specs: dict[str, tuple[str, tuple[float, float, float, float], str | None]],
    tex_scale: float,
) -> dict:
    faces: dict[str, dict] = {}
    for face, (tex_key, uv, cull) in face_specs.items():
        entry: dict = {"uv": scaled_uv(uv, tex_scale), "texture": tex_key}
        if cull is not None:
            entry["cullface"] = cull
        faces[face] = entry
    return {"from": frm, "to": to, "faces": faces}


def make_slab_model(
    tex_id: str,
    variant: str,
    tex_sizes: dict[str, tuple[int, int]],
) -> dict:
    """Clean-room slab model (`bottom`, `top`, `double`) with UV scaling."""
    s = uv_scale_for(tex_id, tex_sizes)
    textures = {"bottom": tex_id, "top": tex_id, "side": tex_id, "particle": tex_id}
    if variant == "double":
        return make_cube_model(
            {
                "down": tex_id,
                "up": tex_id,
                "north": tex_id,
                "south": tex_id,
                "west": tex_id,
                "east": tex_id,
                "particle": tex_id,
            },
            tex_sizes,
        )
    if variant == "bottom":
        el = make_box(
            [0, 0, 0],
            [16, 8, 16],
            {
                "down": ("#bottom", (0, 0, 16, 16), "down"),
                "up": ("#top", (0, 0, 16, 16), None),
                "north": ("#side", (0, 8, 16, 16), "north"),
                "south": ("#side", (0, 8, 16, 16), "south"),
                "west": ("#side", (0, 8, 16, 16), "west"),
                "east": ("#side", (0, 8, 16, 16), "east"),
            },
            s,
        )
    else:  # top
        el = make_box(
            [0, 8, 0],
            [16, 16, 16],
            {
                "down": ("#bottom", (0, 0, 16, 16), None),
                "up": ("#top", (0, 0, 16, 16), "up"),
                "north": ("#side", (0, 0, 16, 8), "north"),
                "south": ("#side", (0, 0, 16, 8), "south"),
                "west": ("#side", (0, 0, 16, 8), "west"),
                "east": ("#side", (0, 0, 16, 8), "east"),
            },
            s,
        )
    return {
        "display": standard_display_block(),
        "textures": textures,
        "elements": [el],
    }


def make_stair_model(
    tex_id: str,
    variant: str,
    tex_sizes: dict[str, tuple[int, int]],
) -> dict:
    """Clean-room stair model (`bottom`, `top`, `inner_bottom`, `inner_top`, `outer_bottom`, `outer_top`)."""
    s = uv_scale_for(tex_id, tex_sizes)
    textures = {"bottom": tex_id, "top": tex_id, "side": tex_id, "particle": tex_id}
    is_top = variant.endswith("_top") or variant == "top"

    if not is_top:
        els = [
            make_box(
                [0, 0, 0],
                [16, 8, 16],
                {
                    "down": ("#bottom", (0, 0, 16, 16), "down"),
                    "up": ("#top", (0, 0, 16, 16), None),
                    "north": ("#side", (0, 8, 16, 16), "north"),
                    "south": ("#side", (0, 8, 16, 16), "south"),
                    "west": ("#side", (0, 8, 16, 16), "west"),
                    "east": ("#side", (0, 8, 16, 16), "east"),
                },
                s,
            )
        ]
        if variant == "bottom":
            els.append(
                make_box(
                    [8, 8, 0],
                    [16, 16, 16],
                    {
                        "up": ("#top", (8, 0, 16, 16), "up"),
                        "north": ("#side", (0, 0, 8, 8), "north"),
                        "south": ("#side", (8, 0, 16, 8), "south"),
                        "west": ("#side", (0, 0, 16, 8), None),
                        "east": ("#side", (0, 0, 16, 8), "east"),
                    },
                    s,
                )
            )
        elif variant == "inner_bottom":
            els.append(
                make_box(
                    [8, 8, 0],
                    [16, 16, 16],
                    {
                        "up": ("#top", (8, 0, 16, 16), "up"),
                        "north": ("#side", (0, 0, 8, 8), "north"),
                        "south": ("#side", (8, 0, 16, 8), "south"),
                        "west": ("#side", (0, 0, 16, 8), None),
                        "east": ("#side", (0, 0, 16, 8), "east"),
                    },
                    s,
                )
            )
            els.append(
                make_box(
                    [0, 8, 8],
                    [8, 16, 16],
                    {
                        "up": ("#top", (0, 8, 8, 16), "up"),
                        "north": ("#side", (8, 0, 16, 8), None),
                        "south": ("#side", (0, 0, 8, 8), "south"),
                        "west": ("#side", (8, 0, 16, 8), "west"),
                    },
                    s,
                )
            )
        else:  # outer_bottom
            els.append(
                make_box(
                    [8, 8, 8],
                    [16, 16, 16],
                    {
                        "up": ("#top", (8, 8, 16, 16), "up"),
                        "north": ("#side", (0, 0, 8, 8), None),
                        "south": ("#side", (8, 0, 16, 8), "south"),
                        "west": ("#side", (8, 0, 16, 8), None),
                        "east": ("#side", (0, 0, 8, 8), "east"),
                    },
                    s,
                )
            )
    else:
        els = [
            make_box(
                [0, 8, 0],
                [16, 16, 16],
                {
                    "down": ("#bottom", (0, 0, 16, 16), None),
                    "up": ("#top", (0, 0, 16, 16), "up"),
                    "north": ("#side", (0, 0, 16, 8), "north"),
                    "south": ("#side", (0, 0, 16, 8), "south"),
                    "west": ("#side", (0, 0, 16, 8), "west"),
                    "east": ("#side", (0, 0, 16, 8), "east"),
                },
                s,
            )
        ]
        if variant == "top":
            els.append(
                make_box(
                    [8, 0, 0],
                    [16, 8, 16],
                    {
                        "down": ("#bottom", (8, 0, 16, 16), "down"),
                        "north": ("#side", (0, 8, 8, 16), "north"),
                        "south": ("#side", (8, 8, 16, 16), "south"),
                        "west": ("#side", (0, 8, 16, 16), None),
                        "east": ("#side", (0, 8, 16, 16), "east"),
                    },
                    s,
                )
            )
        elif variant == "inner_top":
            els.append(
                make_box(
                    [8, 0, 0],
                    [16, 8, 16],
                    {
                        "down": ("#bottom", (8, 0, 16, 16), "down"),
                        "north": ("#side", (0, 8, 8, 16), "north"),
                        "south": ("#side", (8, 8, 16, 16), "south"),
                        "west": ("#side", (0, 8, 16, 16), None),
                        "east": ("#side", (0, 8, 16, 16), "east"),
                    },
                    s,
                )
            )
            els.append(
                make_box(
                    [0, 0, 8],
                    [8, 8, 16],
                    {
                        "down": ("#bottom", (0, 8, 8, 16), "down"),
                        "north": ("#side", (8, 8, 16, 16), None),
                        "south": ("#side", (0, 8, 8, 16), "south"),
                        "west": ("#side", (8, 8, 16, 16), "west"),
                    },
                    s,
                )
            )
        else:  # outer_top
            els.append(
                make_box(
                    [8, 0, 8],
                    [16, 8, 16],
                    {
                        "down": ("#bottom", (8, 8, 16, 16), "down"),
                        "north": ("#side", (0, 8, 8, 16), None),
                        "south": ("#side", (8, 8, 16, 16), "south"),
                        "west": ("#side", (8, 8, 16, 16), None),
                        "east": ("#side", (0, 8, 8, 16), "east"),
                    },
                    s,
                )
            )

    return {
        "display": standard_display_block(),
        "textures": textures,
        "elements": els,
    }


def make_stair_blockstate(bid: str) -> dict:
    """Clean-room stair blockstate with explicit top/bottom models and no uvlock so tile-(0,0) UVs stay intact."""
    variants: dict[str, dict] = {}
    base = f"{MOD_ID}:block/{bid}"
    # Matches vanilla stairs rotation conventions for our +X step base models.
    rot_table = {
        ("east", "straight"): ("", None),
        ("east", "inner_left"): ("_inner", 270),
        ("east", "inner_right"): ("_inner", None),
        ("east", "outer_left"): ("_outer", 270),
        ("east", "outer_right"): ("_outer", None),
        ("north", "straight"): ("", 270),
        ("north", "inner_left"): ("_inner", 180),
        ("north", "inner_right"): ("_inner", 270),
        ("north", "outer_left"): ("_outer", 180),
        ("north", "outer_right"): ("_outer", 270),
        ("south", "straight"): ("", 90),
        ("south", "inner_left"): ("_inner", None),
        ("south", "inner_right"): ("_inner", 90),
        ("south", "outer_left"): ("_outer", None),
        ("south", "outer_right"): ("_outer", 90),
        ("west", "straight"): ("", 180),
        ("west", "inner_left"): ("_inner", 90),
        ("west", "inner_right"): ("_inner", 180),
        ("west", "outer_left"): ("_outer", 90),
        ("west", "outer_right"): ("_outer", 180),
    }
    for (facing, shape), (prefix, y_rot) in rot_table.items():
        for half in ("bottom", "top"):
            entry: dict = {"model": f"{base}{prefix}_{half}"}
            if y_rot is not None:
                entry["y"] = y_rot
            variants[f"facing={facing},half={half},shape={shape}"] = entry
    return {"variants": variants}


def make_mechanical_chisel_models() -> tuple[dict, dict, dict]:
    """Clean-room Mechanical Chisel vertical/horizontal models & normalized blockstate using vanilla textures."""
    textures = {
        "base": "minecraft:block/polished_andesite",
        "frame": "minecraft:block/stonecutter_side",
        "top": "minecraft:block/stonecutter_top",
        "bottom": "minecraft:block/stonecutter_bottom",
        "plate": "minecraft:block/iron_block",
        "particle": "minecraft:block/stonecutter_top",
    }
    vertical = {
        "display": standard_display_block(),
        "textures": textures,
        "elements": [
            make_box(
                [0, 0, 0],
                [16, 4, 16],
                {
                    "down": ("#bottom", (0, 0, 16, 16), "down"),
                    "up": ("#base", (0, 0, 16, 16), None),
                    "north": ("#frame", (0, 12, 16, 16), "north"),
                    "south": ("#frame", (0, 12, 16, 16), "south"),
                    "west": ("#frame", (0, 12, 16, 16), "west"),
                    "east": ("#frame", (0, 12, 16, 16), "east"),
                },
                1.0,
            ),
            make_box(
                [0, 4, 0],
                [3, 12, 16],
                {
                    "up": ("#base", (0, 0, 3, 16), None),
                    "north": ("#base", (13, 4, 16, 12), "north"),
                    "south": ("#base", (0, 4, 3, 12), "south"),
                    "west": ("#frame", (0, 4, 16, 12), "west"),
                    "east": ("#base", (0, 4, 16, 12), None),
                },
                1.0,
            ),
            make_box(
                [13, 4, 0],
                [16, 12, 16],
                {
                    "up": ("#base", (13, 0, 16, 16), None),
                    "north": ("#base", (0, 4, 3, 12), "north"),
                    "south": ("#base", (13, 4, 16, 12), "south"),
                    "west": ("#base", (0, 4, 16, 12), None),
                    "east": ("#frame", (0, 4, 16, 12), "east"),
                },
                1.0,
            ),
            make_box(
                [3, 4, 2],
                [13, 12, 14],
                {
                    "up": ("#top", (3, 2, 13, 14), None),
                    "north": ("#plate", (3, 4, 13, 12), None),
                    "south": ("#plate", (3, 4, 13, 12), None),
                },
                1.0,
            ),
            make_box(
                [0, 12, 2],
                [16, 14, 14],
                {
                    "up": ("#top", (0, 2, 16, 14), None),
                    "down": ("#plate", (0, 2, 16, 14), None),
                    "north": ("#plate", (0, 12, 16, 14), None),
                    "south": ("#plate", (0, 12, 16, 14), None),
                    "west": ("#plate", (2, 12, 14, 14), "west"),
                    "east": ("#plate", (2, 12, 14, 14), "east"),
                },
                1.0,
            ),
        ],
    }
    horizontal = {
        "display": standard_display_block(),
        "textures": textures,
        "elements": [
            make_box(
                [0, 0, 0],
                [16, 16, 4],
                {
                    "down": ("#frame", (0, 0, 16, 4), "down"),
                    "up": ("#frame", (0, 0, 16, 4), "up"),
                    "north": ("#bottom", (0, 0, 16, 16), "north"),
                    "south": ("#base", (0, 0, 16, 16), None),
                    "west": ("#frame", (0, 0, 4, 16), "west"),
                    "east": ("#frame", (12, 0, 16, 16), "east"),
                },
                1.0,
            ),
            make_box(
                [0, 0, 4],
                [3, 16, 12],
                {
                    "down": ("#base", (0, 4, 3, 12), "down"),
                    "up": ("#base", (0, 4, 3, 12), "up"),
                    "west": ("#frame", (4, 0, 12, 16), "west"),
                    "east": ("#base", (4, 0, 12, 16), None),
                    "south": ("#base", (0, 0, 3, 16), None),
                },
                1.0,
            ),
            make_box(
                [13, 0, 4],
                [16, 16, 12],
                {
                    "down": ("#base", (13, 4, 16, 12), "down"),
                    "up": ("#base", (13, 4, 16, 12), "up"),
                    "west": ("#base", (4, 0, 12, 16), None),
                    "east": ("#frame", (4, 0, 12, 16), "east"),
                    "south": ("#base", (13, 0, 16, 16), None),
                },
                1.0,
            ),
            make_box(
                [3, 2, 4],
                [13, 14, 12],
                {
                    "down": ("#plate", (3, 4, 13, 12), None),
                    "up": ("#plate", (3, 4, 13, 12), None),
                    "south": ("#top", (3, 2, 13, 14), None),
                },
                1.0,
            ),
            make_box(
                [0, 2, 12],
                [16, 14, 14],
                {
                    "down": ("#plate", (0, 12, 16, 14), None),
                    "up": ("#plate", (0, 12, 16, 14), None),
                    "south": ("#top", (0, 2, 16, 14), None),
                    "north": ("#plate", (0, 2, 16, 14), None),
                    "west": ("#plate", (12, 2, 14, 14), "west"),
                    "east": ("#plate", (12, 2, 14, 14), "east"),
                },
                1.0,
            ),
        ],
    }
    vert = f"{MOD_ID}:block/mechanical_chisel"
    horiz = f"{MOD_ID}:block/mechanical_chisel_horizontal"
    # Normalized rotations (upstream had y=450 -> y=90).
    blockstate = {
        "variants": {
            "axis_along_first=false,facing=down,flipped=false": {"model": vert, "x": 180},
            "axis_along_first=false,facing=down,flipped=true": {"model": vert, "x": 180, "y": 180},
            "axis_along_first=false,facing=east,flipped=false": {"model": horiz, "y": 270},
            "axis_along_first=false,facing=east,flipped=true": {"model": horiz, "y": 270},
            "axis_along_first=false,facing=north,flipped=false": {"model": horiz, "y": 180},
            "axis_along_first=false,facing=north,flipped=true": {"model": horiz, "y": 180},
            "axis_along_first=false,facing=south,flipped=false": {"model": horiz},
            "axis_along_first=false,facing=south,flipped=true": {"model": horiz},
            "axis_along_first=false,facing=up,flipped=false": {"model": vert},
            "axis_along_first=false,facing=up,flipped=true": {"model": vert, "y": 180},
            "axis_along_first=false,facing=west,flipped=false": {"model": horiz, "y": 90},
            "axis_along_first=false,facing=west,flipped=true": {"model": horiz, "y": 90},
            "axis_along_first=true,facing=down,flipped=false": {"model": vert, "x": 180, "y": 270},
            "axis_along_first=true,facing=down,flipped=true": {"model": vert, "x": 180, "y": 90},
            "axis_along_first=true,facing=east,flipped=false": {"model": horiz, "y": 270},
            "axis_along_first=true,facing=east,flipped=true": {"model": horiz, "y": 270},
            "axis_along_first=true,facing=north,flipped=false": {"model": horiz, "y": 180},
            "axis_along_first=true,facing=north,flipped=true": {"model": horiz, "y": 180},
            "axis_along_first=true,facing=south,flipped=false": {"model": horiz},
            "axis_along_first=true,facing=south,flipped=true": {"model": horiz},
            "axis_along_first=true,facing=up,flipped=false": {"model": vert, "y": 270},
            "axis_along_first=true,facing=up,flipped=true": {"model": vert, "y": 90},
            "axis_along_first=true,facing=west,flipped=false": {"model": horiz, "y": 90},
            "axis_along_first=true,facing=west,flipped=true": {"model": horiz, "y": 90},
        }
    }
    return vertical, horizontal, blockstate


def rust_opt_str(val: str | None) -> str:
    return f'Some("{val}")' if val else "None"


def worth_to_halves(val: object, default: int) -> int:
    if isinstance(val, (int, float)):
        return max(1, int(round(val * 2)))
    return default


def parse_chiseling_entry(entry: object) -> dict:
    if isinstance(entry, str):
        return {
            "block": entry,
            "connecting_block": None,
            "slab": None,
            "slab_halves": 1,
            "connecting_slab": None,
            "connecting_slab_halves": 1,
            "stairs": None,
            "connecting_stairs": None,
        }
    assert isinstance(entry, dict)
    return {
        "block": entry.get("block"),
        "connecting_block": entry.get("connecting_block"),
        "slab": entry.get("slab"),
        "slab_halves": worth_to_halves(entry.get("slab_worth"), 1),
        "connecting_slab": entry.get("connecting_slab"),
        "connecting_slab_halves": worth_to_halves(entry.get("connecting_slab_worth"), 1),
        "stairs": entry.get("stairs"),
        "connecting_stairs": entry.get("connecting_stairs"),
    }


def write_catalog_rs(
    all_blocks: list[str],
    window_blocks: list[str],
    full_blocks: list[str],
    slab_blocks: list[str],
    stair_blocks: list[str],
    families: list[tuple[str, list[dict]]],
) -> None:
    lines: list[str] = [
        "// @generated by tools/build_content.py from jar metadata — do not edit manually.",
        "//! Clean-room block and chiseling recipe catalog for Rechiseled: Create (zero Horizon types).",
        "",
        "/// One entry inside a chiseling family.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
        "pub struct ChiselingEntryDef {",
        "    pub block: Option<&'static str>,",
        "    pub connecting_block: Option<&'static str>,",
        "    pub slab: Option<&'static str>,",
        "    pub slab_halves: u32,",
        "    pub connecting_slab: Option<&'static str>,",
        "    pub connecting_slab_halves: u32,",
        "    pub stairs: Option<&'static str>,",
        "    pub connecting_stairs: Option<&'static str>,",
        "}",
        "",
        "/// One named chiseling recipe family.",
        "#[derive(Debug, Clone, Copy, PartialEq, Eq)]",
        "pub struct ChiselingFamilyDef {",
        "    pub id: &'static str,",
        "    pub entries: &'static [ChiselingEntryDef],",
        "}",
        "",
    ]

    def emit_slice(name: str, items: list[str]) -> None:
        lines.append(f"pub const {name}: &[&str] = &[")
        for item in items:
            lines.append(f'    "{MOD_ID}:{item}",')
        lines.append("];")
        lines.append("")

    emit_slice("ALL_BLOCKS", all_blocks)
    emit_slice("WINDOW_BLOCKS", window_blocks)
    emit_slice("FULL_BLOCKS", full_blocks)
    emit_slice("SLAB_BLOCKS", slab_blocks)
    emit_slice("STAIR_BLOCKS", stair_blocks)

    lines.append("pub const CHISELING_FAMILIES: &[ChiselingFamilyDef] = &[")
    for fam_id, entries in families:
        lines.append("    ChiselingFamilyDef {")
        lines.append(f'        id: "{fam_id}",')
        lines.append("        entries: &[")
        for e in entries:
            lines.append(
                "            ChiselingEntryDef { "
                f"block: {rust_opt_str(e['block'])}, "
                f"connecting_block: {rust_opt_str(e['connecting_block'])}, "
                f"slab: {rust_opt_str(e['slab'])}, "
                f"slab_halves: {e['slab_halves']}, "
                f"connecting_slab: {rust_opt_str(e['connecting_slab'])}, "
                f"connecting_slab_halves: {e['connecting_slab_halves']}, "
                f"stairs: {rust_opt_str(e['stairs'])}, "
                f"connecting_stairs: {rust_opt_str(e['connecting_stairs'])} "
                "},"
            )
        lines.append("        ],")
        lines.append("    },")
    lines.append("];")
    lines.append("")

    out_path = MOD_DIR / "src" / "catalog.rs"
    out_path.write_text("\n".join(lines), encoding="utf-8")


def main() -> None:
    clean_generated_dirs()

    with zipfile.ZipFile(JAR_PATH) as z:
        names = sorted(z.namelist())
        name_set = set(names)
        tex_sizes: dict[str, tuple[int, int]] = {}
        for n in names:
            if n.startswith("assets/rechiseledcreate/textures/") and n.endswith(".png"):
                rel = n[len("assets/rechiseledcreate/textures/"):-4]
                tex_sizes[f"{MOD_ID}:{rel}"] = png_dimensions_from_bytes(z.read(n))

        block_props: dict[str, tuple[str, ...]] = {}
        block_tex_refs: dict[str, dict[str, str]] = {}
        for n in names:
            if n.startswith("assets/rechiseledcreate/blockstates/") and n.endswith(".json"):
                bid = n.split("/")[-1][:-5]
                data = json.loads(z.read(n).decode("utf-8"))
                keys = sorted(data.get("variants", {}).keys())
                props = tuple(sorted(p.split("=")[0] for p in keys[0].split(",") if "=" in p)) if keys else ()
                block_props[bid] = props
                if bid == "mechanical_chisel":
                    continue
                if props == ("type",):
                    mpath = f"assets/rechiseledcreate/models/block/{bid}_bottom.json"
                elif props == ("facing", "half", "shape"):
                    mpath = f"assets/rechiseledcreate/models/block/{bid}_bottom.json"
                else:
                    mpath = f"assets/rechiseledcreate/models/block/{bid}.json"
                if mpath in name_set:
                    mjson = json.loads(z.read(mpath).decode("utf-8"))
                    block_tex_refs[bid] = {
                        k: v for k, v in (mjson.get("textures") or {}).items() if isinstance(v, str)
                    }

        axe_tag = json.loads(z.read("data/minecraft/tags/block/mineable/axe.json").decode("utf-8"))
        pickaxe_tag = json.loads(z.read("data/minecraft/tags/block/mineable/pickaxe.json").decode("utf-8"))

        families: list[tuple[str, list[dict]]] = []
        for n in names:
            if "/chiseling_recipes/" not in n or not n.endswith(".json"):
                continue
            parts = n.split("/")
            ns, fname = parts[1], parts[-1][:-5]
            fam_id = f"{MOD_ID}:{fname}" if ns == MOD_ID else f"{MOD_ID}:{fname}_create"
            raw = json.loads(z.read(n).decode("utf-8"))
            entries = [parse_chiseling_entry(e) for e in raw.get("entries", [])]
            families.append((fam_id, entries))
            # Store all chiseling recipe metadata cleanly under our own namespace only.
            out_name = fname if ns == MOD_ID else f"{fname}_create"
            write_json(
                MOD_DIR / "data" / MOD_ID / "chiseling_recipe" / f"{out_name}.json",
                {
                    "type": f"{MOD_ID}:chiseling",
                    "source_family": f"{ns}:{fname}",
                    "overwrite": bool(raw.get("overwrite", False)),
                    "entries": entries,
                },
            )

    all_blocks = sorted(block_props.keys())
    window_blocks = [b for b in all_blocks if block_props[b] == ("axis",)]
    full_blocks = [b for b in all_blocks if block_props[b] == ()]
    slab_blocks = [b for b in all_blocks if block_props[b] == ("type",)]
    stair_blocks = [b for b in all_blocks if block_props[b] == ("facing", "half", "shape")]

    lang: dict[str, str] = {
        f"itemGroup.{MOD_ID}.main": "Rechiseled: Create",
    }

    models_written = 0
    blockstates_written = 0
    atlas_textures: set[str] = set()
    mc_vert, mc_horiz, mc_bs = make_mechanical_chisel_models()
    write_json(MOD_DIR / "assets" / MOD_ID / "models" / "block" / "mechanical_chisel.json", mc_vert)
    write_json(MOD_DIR / "assets" / MOD_ID / "models" / "block" / "mechanical_chisel_horizontal.json", mc_horiz)
    write_json(
        MOD_DIR / "assets" / MOD_ID / "models" / "item" / "mechanical_chisel.json",
        {"parent": f"{MOD_ID}:block/mechanical_chisel"},
    )
    write_json(MOD_DIR / "assets" / MOD_ID / "blockstates" / "mechanical_chisel.json", mc_bs)
    models_written += 2
    blockstates_written += 1

    for bid in all_blocks:
        props = block_props[bid]
        write_json(
            MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{bid}.json",
            block_decl_for(bid, props),
        )
        write_json(
            MOD_DIR / "data" / MOD_ID / "loot_table" / "blocks" / f"{bid}.json",
            loot_table_for(bid, is_slab=(props == ("type",))),
        )

        # Clean-room block models overriding Fusion loaders & cropping 64x64/128x128 sheets to tile (0,0).
        if bid != "mechanical_chisel":
            trefs = block_tex_refs[bid]
            for tv in trefs.values():
                if tv.startswith(f"{MOD_ID}:"):
                    atlas_textures.add(tv)
            if props == ("axis",):
                faces = {
                    f: trefs.get(f, trefs["north"])
                    for f in ("down", "up", "north", "south", "west", "east")
                }
                faces["particle"] = trefs.get("particle", faces["north"])
                cube = make_cube_model(faces, tex_sizes)
                write_json(MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{bid}.json", cube)
                models_written += 1
                if bid.endswith("_connecting"):
                    write_json(
                        MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{bid}_horizontal.json",
                        cube,
                    )
                    models_written += 1
                    horiz_model = f"{MOD_ID}:block/{bid}_horizontal"
                else:
                    horiz_model = f"{MOD_ID}:block/{bid}"
                write_json(
                    MOD_DIR / "assets" / MOD_ID / "blockstates" / f"{bid}.json",
                    {
                        "variants": {
                            "axis=x": {"model": horiz_model, "x": 90, "y": 90},
                            "axis=y": {"model": f"{MOD_ID}:block/{bid}"},
                            "axis=z": {"model": horiz_model, "x": 90},
                        }
                    },
                )
                blockstates_written += 1
            elif props == ():
                tex_id = trefs.get("north") or trefs.get("all") or next(iter(trefs.values()))
                cube = make_cube_model(
                    {f: tex_id for f in ("down", "up", "north", "south", "west", "east", "particle")},
                    tex_sizes,
                )
                write_json(MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{bid}.json", cube)
                models_written += 1
                write_json(
                    MOD_DIR / "assets" / MOD_ID / "blockstates" / f"{bid}.json",
                    {"variants": {"": {"model": f"{MOD_ID}:block/{bid}"}}},
                )
                blockstates_written += 1
            elif props == ("type",):
                tex_id = trefs.get("side") or trefs.get("top") or next(iter(trefs.values()))
                for variant in ("bottom", "top", "double"):
                    write_json(
                        MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{bid}_{variant}.json",
                        make_slab_model(tex_id, variant, tex_sizes),
                    )
                    models_written += 1
                write_json(
                    MOD_DIR / "assets" / MOD_ID / "blockstates" / f"{bid}.json",
                    {
                        "variants": {
                            "type=bottom": {"model": f"{MOD_ID}:block/{bid}_bottom"},
                            "type=double": {"model": f"{MOD_ID}:block/{bid}_double"},
                            "type=top": {"model": f"{MOD_ID}:block/{bid}_top"},
                        }
                    },
                )
                blockstates_written += 1
            elif props == ("facing", "half", "shape"):
                tex_id = trefs.get("side") or trefs.get("top") or next(iter(trefs.values()))
                for variant in ("bottom", "top", "inner_bottom", "inner_top", "outer_bottom", "outer_top"):
                    write_json(
                        MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{bid}_{variant}.json",
                        make_stair_model(tex_id, variant, tex_sizes),
                    )
                    models_written += 1
                write_json(
                    MOD_DIR / "assets" / MOD_ID / "blockstates" / f"{bid}.json",
                    make_stair_blockstate(bid),
                )
                blockstates_written += 1

        # Clean-room Horizon 26.4.1 item model definition matching actual block model variant.
        item_model = (
            f"{MOD_ID}:block/{bid}_bottom"
            if props in (("type",), ("facing", "half", "shape"))
            else f"{MOD_ID}:block/{bid}"
        )
        write_json(
            MOD_DIR / "assets" / MOD_ID / "items" / f"{bid}.json",
            {"model": {"type": "minecraft:model", "model": item_model}},
        )
        lang[f"block.{MOD_ID}.{bid}"] = pretty_name(bid)

    # Clean-room blocks atlas registering ALL 180 textures used by our models (upstream jar only
    # listed 151 and omitted 28 *_cut_* stone textures + rose_quartz_tiles).
    write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {"type": "minecraft:single", "resource": tex_id}
                for tex_id in sorted(atlas_textures)
            ]
        },
    )

    write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / "main.json",
        {
            "title": f"itemGroup.{MOD_ID}.main",
            "icon": f"{MOD_ID}:rose_quartz_polished_block",
            "items": [f"{MOD_ID}:{b}" for b in all_blocks],
        },
    )

    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "axe.json",
        {"replace": False, "values": sorted(axe_tag.get("values", []))},
    )
    write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": sorted(pickaxe_tag.get("values", []))},
    )

    # Clean-room standalone 26.4.1 crafting recipe for the Mechanical Chisel (Create/Rechiseled
    # are not present standalone; upstream recipe is create:andesite_casing + rechiseled:chisel).
    write_json(
        MOD_DIR / "data" / MOD_ID / "recipe" / "mechanical_chisel.json",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "pattern": [" I ", "ASA", " A "],
            "key": {
                "I": "minecraft:iron_ingot",
                "S": "minecraft:stonecutter",
                "A": "minecraft:andesite",
            },
            "result": {"id": f"{MOD_ID}:mechanical_chisel"},
        },
    )

    write_json(MOD_DIR / "assets" / MOD_ID / "lang" / "en_us.json", lang)
    write_catalog_rs(all_blocks, window_blocks, full_blocks, slab_blocks, stair_blocks, families)

    print(
        f"[ARR_USE_JAR clean-room] blocks={len(all_blocks)} "
        f"(windows={len(window_blocks)}, full={len(full_blocks)}, "
        f"slabs={len(slab_blocks)}, stairs={len(stair_blocks)}, "
        f"machines={len(all_blocks) - len(window_blocks) - len(full_blocks) - len(slab_blocks) - len(stair_blocks)}) "
        f"families={len(families)} item_defs={len(all_blocks)} "
        f"models={models_written} blockstates={blockstates_written}"
    )


if __name__ == "__main__":
    main()
