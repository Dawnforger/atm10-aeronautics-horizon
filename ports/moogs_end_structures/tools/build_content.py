#!/usr/bin/env python3
"""Generate Horizon 26.4.1 worldgen descriptors and stage external jar layer for moogs_end_structures.

Asset policy: ARR_USE_JAR
- Never copies upstream assets/, textures, models, sounds, lang files, or binary .nbt structure templates
  into mod/ or the resulting .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` taking only:
    data/mes/structure
    data/mes/loot_table
    data/mes/tags
    assets/mes
- Emits Horizon 26.4.1 converted `data/mes/worldgen/` descriptors matching Horizon's
  `crates/horizon-port-pack/src/worldgen.rs` contract so all 25 structures, 25 structure sets,
  and 60 template pools load and generate cleanly without `moogs_structures` Java code.
"""
from __future__ import annotations

import json
import math
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/MoogsEndStructures-universal-1.21-2.1.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
OUT_WORLDGEN = MOD_DIR / "data" / "mes" / "worldgen"

# Passive data prefixes layered straight from the player's local jar (zero bytes copied into .hmod).
JAR_TAKE_PREFIXES = [
    "data/mes/structure",
    "data/mes/loot_table",
    "data/mes/tags",
    "assets/mes",
]

# Matches horizon-port-pack/src/worldgen.rs MOOGS_SPACING (AdvancedRandomSpread constructor default).
MOOGS_SPACING = 1.65

MOOGS_STRUCTURE_TYPE = "moogs_structures:moogs_structures_generic_jigsaw_structure"
MOOGS_SPREAD_TYPE = "moogs_structures:advanced_random_spread"
MOOGS_SINGLE_ELEMENT = "moogs_structures:versioned_single_pool_element"

START_RULES = (
    ("valid_biome_radius_check", "biome_radius"),
    ("terrain_height_radius_check", "terrain_radius"),
    ("allowed_terrain_height_range", "terrain_range"),
)


def round_half_away(value: float) -> int:
    """Match Rust f64::round() (half away from zero)."""
    return int(math.copysign(math.floor(abs(value) + 0.5), value))


def convert_structure(raw: dict) -> dict:
    """Convert moogs_structures_generic_jigsaw_structure to Horizon minecraft:jigsaw."""
    obj = cc.strip_neoforge_conditions(raw)
    if obj.get("type") != MOOGS_STRUCTURE_TYPE:
        return obj

    limited: dict = {"library": "moogs"}
    y_allow = obj.get("y_allowance")
    checks: dict = {}

    if isinstance(y_allow, dict):
        if "min_y_allowed" in y_allow:
            limited["min_y"] = y_allow["min_y_allowed"]
            checks["min_y"] = y_allow["min_y_allowed"]
        if "max_y_allowed" in y_allow:
            limited["max_y"] = y_allow["max_y_allowed"]
            checks["max_y"] = y_allow["max_y_allowed"]

    if isinstance(obj.get("burying_type"), str):
        limited["burying"] = obj["burying_type"].lower()

    if obj.get("cannot_spawn_in_liquid") is True:
        limited["no_liquid"] = True
        checks["liquid"] = "top"

    if isinstance(obj.get("pools_that_ignore_boundaries"), list):
        limited["ignore_bounds_pools"] = obj["pools_that_ignore_boundaries"]

    if obj.get("use_bounding_box_hack") is True:
        obj["use_expansion_hack"] = True

    for src_key, dst_key in START_RULES:
        if src_key in obj:
            checks[dst_key] = obj.pop(src_key)

    # Remove Moog's-only fields already translated to horizon:* keys.
    for dead in (
        "cannot_spawn_in_liquid",
        "y_allowance",
        "burying_type",
        "use_bounding_box_hack",
        "pools_that_ignore_boundaries",
        "vertical_distance_from_start_piece",
    ):
        obj.pop(dead, None)

    # GenericJigsawStructure default enhanced_terrain_adaptation (matches horizon-port-pack).
    own_eta = obj.pop("enhanced_terrain_adaptation", None)
    if (
        isinstance(own_eta, dict)
        and isinstance(own_eta.get("kernel_size"), int)
        and isinstance(own_eta.get("kernel_distance"), int)
        and isinstance(own_eta.get("top"), str)
        and isinstance(own_eta.get("bottom"), str)
    ):
        eta = dict(own_eta)
    else:
        eta = {"kernel_size": 0, "kernel_distance": 0, "top": "none", "bottom": "none"}
    eta["rigid_junctions"] = False

    if checks:
        obj["horizon:start_checks"] = checks
    obj["horizon:piece_limited"] = limited
    obj["horizon:enhanced_terrain_adaptation"] = eta
    obj["type"] = "minecraft:jigsaw"
    return obj


def convert_structure_set(raw: dict) -> dict:
    """Convert moogs_structures:advanced_random_spread to Horizon minecraft:random_spread."""
    obj = cc.strip_neoforge_conditions(raw)
    placement = obj.get("placement")
    if not isinstance(placement, dict) or placement.get("type") != MOOGS_SPREAD_TYPE:
        return obj

    p = dict(placement)
    spacing = max(1, round_half_away(float(p.get("spacing", 0)) * MOOGS_SPACING))
    separation = min(spacing - 1, round_half_away(float(p.get("separation", 0)) * MOOGS_SPACING))
    p["spacing"] = spacing
    p["separation"] = max(0, separation)
    p.pop("when_replacing", None)

    if "min_distance_from_world_origin" in p:
        p["horizon:min_distance_from_world_origin"] = p.pop("min_distance_from_world_origin")

    p["type"] = "minecraft:random_spread"
    obj["placement"] = p
    return obj


def select_26_4_location(element: dict) -> str | None:
    """Pick the MC 26.x-compatible structure location from a versioned_single_pool_element."""
    locs = element.get("locations")
    if isinstance(locs, dict):
        for ver_range, loc in locs.items():
            if "26." in ver_range and isinstance(loc, str):
                return loc
    loc = element.get("location")
    return loc if isinstance(loc, str) else None


def convert_template_pool(raw: dict, valid_nbts: set[str]) -> dict:
    """Convert moogs_structures:versioned_single_pool_element to minecraft:single_pool_element."""
    obj = cc.strip_neoforge_conditions(raw)
    for entry in obj.get("elements", []):
        if not isinstance(entry, dict):
            continue
        element = entry.get("element")
        if not isinstance(element, dict):
            continue
        if element.get("element_type") == MOOGS_SINGLE_ELEMENT:
            loc = select_26_4_location(element)
            if loc and loc.startswith("mes:"):
                expected = f"data/mes/structure/{loc[4:]}.nbt"
                if expected not in valid_nbts:
                    raise RuntimeError(f"Missing NBT in jar for template pool element: {expected}")
                element["location"] = loc
            element.pop("locations", None)
            element.pop("enhanced_terrain_adaptation", None)
            element["element_type"] = "minecraft:single_pool_element"
    return obj


def verify_no_arr_leak() -> None:
    """Guardrail: ensure mod/ contains zero upstream assets or copied NBT structures."""
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        files = [p for p in assets_dir.rglob("*") if p.is_file()]
        if files:
            raise RuntimeError(f"ARR violation: unexpected files in mod/assets: {files}")
    nbt_files = list((MOD_DIR / "data").rglob("*.nbt")) if (MOD_DIR / "data").exists() else []
    if nbt_files:
        raise RuntimeError(f"ARR violation: unexpected copied .nbt files in mod/data: {nbt_files}")


def main() -> None:
    # 1. Stage external jar layer (no jar bytes copied into mod/ or .hmod).
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=JAR_TAKE_PREFIXES)

    # 2. Regenerate clean Horizon 26.4.1 worldgen descriptors from jar schemas.
    if OUT_WORLDGEN.exists():
        shutil.rmtree(OUT_WORLDGEN)

    counts = {"structure": 0, "structure_set": 0, "template_pool": 0}
    with zipfile.ZipFile(JAR_PATH) as z:
        valid_nbts = {n for n in z.namelist() if n.startswith("data/mes/structure/") and n.endswith(".nbt")}
        for name in sorted(z.namelist()):
            if not name.startswith("data/mes/worldgen/") or not name.endswith(".json"):
                continue
            parts = name.split("/")
            if len(parts) < 5:
                continue
            kind = parts[3]
            raw = json.loads(z.read(name).decode("utf-8"))
            if kind == "structure":
                converted = convert_structure(raw)
            elif kind == "structure_set":
                converted = convert_structure_set(raw)
            elif kind == "template_pool":
                converted = convert_template_pool(raw, valid_nbts)
            else:
                continue
            dest = MOD_DIR / name
            cc.write_json(dest, converted)
            counts[kind] += 1

    # 3. Verify ARR_USE_JAR boundaries.
    verify_no_arr_leak()
    print(f"[ARR_USE_JAR] staged={JAR_PATH.name} take={JAR_TAKE_PREFIXES} worldgen={counts}")


if __name__ == "__main__":
    main()
