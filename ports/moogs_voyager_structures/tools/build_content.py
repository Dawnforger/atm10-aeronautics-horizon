#!/usr/bin/env python3
"""Generate Horizon 26.4.1 data for moogs_voyager_structures.

Asset policy: ARR_USE_JAR
- Upstream `assets/` (icon.png, lang/en_us.json) are NEVER copied into mod/assets/.
- Upstream binary structure templates (`data/mvs/structure/*.nbt`, 355 files)
  and biome tags (`data/mvs/tags/**/*.json`, 4 files) are NEVER copied into
  mod/data/; they are wired from the player's local jar via `[[jar]]`
  (`cargo horizon-mod use-jar`).
- Only `data/mvs/worldgen/*.json` (429 schema descriptors) and
  `data/mvs/loot_table/*.json` (32 loot tables using only vanilla items) are
  transformed into Horizon 26.4.1 format (matching Horizon's
  `crates/horizon-port-pack/src/worldgen.rs`, `processors.rs`, and `carry.rs`),
  because Horizon's runtime does not decode raw 1.21.1 `moogs_structures:*` JSON
  types, `{"Name": ...}` block states, or untyped loot number providers from
  `[[jar]]`.
- Referenced `#c:*` convention biome tags are rewritten to `#mvs:c/*` and emitted
  using clean-room vanilla Minecraft 26.4.1 biome tags/IDs so we do not claim the
  shared `c` namespace.
"""
from __future__ import annotations

import json
import math
import shutil
import sys
import zipfile
from pathlib import Path
from typing import Any

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/MoogsVoyagerStructures-universal-1.21-5.1.3.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
TAKE_PREFIXES = [
    "data/mvs/structure",
    "data/mvs/tags",
    "assets/mvs",
]

# From Horizon's crates/horizon-port-pack/src/worldgen.rs:92
MOOGS_SPACING_FACTOR = 1.65

MOOGS_JIGSAW_TYPES = {
    "moogs_structures:moogs_structures_generic_jigsaw_structure",
    "moogs_structures:moogs_structures_generic_nether_jigsaw_structure",
}

SPAWNER_INT_FIELDS = (
    "delay",
    "min_spawn_delay",
    "max_spawn_delay",
    "spawn_count",
    "max_nearby_entities",
    "required_player_range",
    "spawn_range",
)

# Clean-room Minecraft 26.4.1 biome tags matching NeoForge c: biome conventions.
CONVENTION_BIOME_TAGS: dict[str, list[str]] = {
    "is_beach": ["#minecraft:is_beach"],
    "is_birch_forest": ["minecraft:birch_forest", "minecraft:old_growth_birch_forest"],
    "is_desert": ["minecraft:desert"],
    "is_floral": [
        "minecraft:flower_forest",
        "minecraft:sunflower_plains",
        "minecraft:cherry_grove",
        "minecraft:meadow",
    ],
    "is_forest": ["#minecraft:is_forest"],
    "is_jungle": ["#minecraft:is_jungle"],
    "is_mountain": ["#minecraft:is_mountain"],
    "is_mushroom": ["minecraft:mushroom_fields"],
    "is_nether": ["#minecraft:is_nether"],
    "is_ocean": ["#minecraft:is_ocean"],
    "is_overworld": ["#minecraft:is_overworld"],
    "is_plains": [
        "minecraft:plains",
        "minecraft:sunflower_plains",
        "minecraft:meadow",
    ],
    "is_savanna": ["#minecraft:is_savanna"],
    "is_snowy": [
        "minecraft:snowy_plains",
        "minecraft:ice_spikes",
        "minecraft:snowy_taiga",
        "minecraft:snowy_beach",
        "minecraft:frozen_river",
        "minecraft:frozen_ocean",
        "minecraft:deep_frozen_ocean",
        "minecraft:frozen_peaks",
        "minecraft:jagged_peaks",
        "minecraft:snowy_slopes",
        "minecraft:grove",
    ],
    "is_swamp": ["minecraft:swamp", "minecraft:mangrove_swamp"],
    "is_taiga": ["#minecraft:is_taiga"],
}


def round_half_away_from_zero(val: float) -> int:
    # Match Rust f64::round()
    return int(math.floor(val + 0.5)) if val >= 0 else int(math.ceil(val - 0.5))


def upgrade_block_states(obj: Any) -> Any:
    """Convert 1.21.1 {"Name": ..., "Properties": ...} to Horizon 26.4.1 {"id": ..., "properties": ...}."""
    if isinstance(obj, dict):
        keys = set(obj.keys())
        if "Name" in obj and isinstance(obj["Name"], str) and keys <= {"Name", "Properties"}:
            out: dict[str, Any] = {"id": obj["Name"]}
            if "Properties" in obj:
                out["properties"] = obj["Properties"]
            return out
        return {k: upgrade_block_states(v) for k, v in obj.items()}
    if isinstance(obj, list):
        return [upgrade_block_states(x) for x in obj]
    return obj


def rewrite_c_biome_ref(ref: Any, used_c_tags: set[str]) -> Any:
    if isinstance(ref, str) and ref.startswith("#c:"):
        tag = ref[3:]
        if tag not in CONVENTION_BIOME_TAGS:
            raise ValueError(f"Unmapped #c: biome tag: {ref}")
        used_c_tags.add(tag)
        return f"#mvs:c/{tag}"
    if isinstance(ref, list):
        return [rewrite_c_biome_ref(x, used_c_tags) for x in ref]
    return ref


def convert_structure(data: dict[str, Any], used_c_tags: set[str]) -> dict[str, Any]:
    out = dict(data)
    stype = out.get("type")
    if stype not in MOOGS_JIGSAW_TYPES:
        raise ValueError(f"Unexpected structure type: {stype}")

    if "biomes" in out:
        out["biomes"] = rewrite_c_biome_ref(out["biomes"], used_c_tags)

    checks: dict[str, Any] = {}
    for src, dst in (
        ("valid_biome_radius_check", "biome_radius"),
        ("terrain_height_radius_check", "terrain_radius"),
        ("allowed_terrain_height_range", "terrain_range"),
    ):
        if src in out:
            checks[dst] = out.pop(src)

    cannot_liquid = out.pop("cannot_spawn_in_liquid", False) is True
    if cannot_liquid:
        checks["liquid"] = "top"

    y_allow = out.pop("y_allowance", None)
    if isinstance(y_allow, dict):
        if "min_y_allowed" in y_allow:
            checks["min_y"] = y_allow["min_y_allowed"]
        if "max_y_allowed" in y_allow:
            checks["max_y"] = y_allow["max_y_allowed"]

    limited: dict[str, Any] = {"library": "moogs"}
    if isinstance(y_allow, dict):
        if "min_y_allowed" in y_allow:
            limited["min_y"] = y_allow["min_y_allowed"]
        if "max_y_allowed" in y_allow:
            limited["max_y"] = y_allow["max_y_allowed"]

    burying = out.pop("burying_type", None)
    if isinstance(burying, str):
        limited["burying"] = burying.lower()

    if cannot_liquid:
        limited["no_liquid"] = True

    pools_ignore = out.pop("pools_that_ignore_boundaries", None)
    if isinstance(pools_ignore, list):
        limited["ignore_bounds_pools"] = pools_ignore

    if out.pop("use_bounding_box_hack", False) is True:
        out["use_expansion_hack"] = True

    land_search = out.pop("land_search_direction", None)
    if isinstance(land_search, str):
        limited["land_search"] = land_search.lower()

    ledge_offset = out.pop("ledge_offset_y", None)
    if ledge_offset is not None:
        limited["ledge_offset_y"] = ledge_offset

    out.pop("vertical_distance_from_start_piece", None)

    if checks:
        out["horizon:start_checks"] = checks
    out["horizon:piece_limited"] = limited
    out["horizon:enhanced_terrain_adaptation"] = {
        "kernel_size": 0,
        "kernel_distance": 0,
        "top": "none",
        "bottom": "none",
        "rigid_junctions": False,
    }
    out["type"] = "minecraft:jigsaw"
    return out


def convert_structure_set(data: dict[str, Any]) -> dict[str, Any]:
    out = dict(data)
    placement = dict(out.get("placement", {}))
    ptype = placement.get("type")
    if ptype != "moogs_structures:advanced_random_spread":
        raise ValueError(f"Unexpected placement type: {ptype}")

    raw_spacing = float(placement.get("spacing", 1))
    raw_separation = float(placement.get("separation", 0))
    spacing = max(1, round_half_away_from_zero(raw_spacing * MOOGS_SPACING_FACTOR))
    separation = min(spacing - 1, max(0, round_half_away_from_zero(raw_separation * MOOGS_SPACING_FACTOR)))
    placement["spacing"] = spacing
    placement["separation"] = separation
    placement.pop("when_replacing", None)

    if "min_distance_from_world_origin" in placement:
        placement["horizon:min_distance_from_world_origin"] = placement.pop("min_distance_from_world_origin")

    placement["type"] = "minecraft:random_spread"
    out["placement"] = placement
    return out


def convert_template_pool(data: dict[str, Any]) -> dict[str, Any]:
    out = dict(data)
    elements = []
    for entry in out.get("elements", []):
        e_wrap = dict(entry)
        el = dict(e_wrap.get("element", {}))
        etype = el.get("element_type")
        if etype == "moogs_structures:versioned_single_pool_element":
            el["element_type"] = "minecraft:single_pool_element"
            el.pop("locations", None)
        e_wrap["element"] = upgrade_block_states(el)
        elements.append(e_wrap)
    out["elements"] = elements
    return out


def convert_spawner_processor(proc: dict[str, Any]) -> dict[str, Any]:
    mobs = []
    for entry in proc.get("weighted_entities", []):
        entity = dict(entry.get("nbt") or {}) if isinstance(entry.get("nbt"), dict) else {}
        entity["id"] = entry["entity"]
        mobs.append({"entity": entity, "weight": float(entry["weight"])})
    out: dict[str, Any] = {"processor_type": "horizon:spawner_mobs", "mobs": mobs}
    for key in SPAWNER_INT_FIELDS:
        if key in proc and isinstance(proc[key], int) and not isinstance(proc[key], bool):
            out[key] = proc[key]
    if "spawner_replacement_block" in proc:
        out["replacement"] = upgrade_block_states(proc["spawner_replacement_block"])
    return out


def convert_processor_list(data: Any) -> dict[str, Any]:
    if isinstance(data, list):
        raw_list = data
    elif isinstance(data, dict):
        raw_list = data.get("processors", [])
    else:
        raise ValueError(f"Unexpected processor_list JSON type: {type(data)}")

    out_procs = []
    for proc in raw_list:
        ptype = proc.get("processor_type")
        if ptype == "moogs_structures:spawner_randomizing_processor":
            out_procs.append(convert_spawner_processor(proc))
        elif ptype == "minecraft:rule":
            out_procs.append(upgrade_block_states(proc))
        else:
            raise ValueError(f"Unexpected processor type: {ptype}")
    return {"processors": out_procs}


def type_number_provider(val: Any) -> Any:
    """Convert 1.21.1 untyped {"min": ..., "max": ...} to 26.4.1 {"type": "minecraft:uniform", ...}."""
    if not isinstance(val, dict):
        return val
    out = dict(val)
    if "type" not in out and "min" in out and "max" in out:
        out["type"] = "minecraft:uniform"
    kind = str(out.get("type", "")).removeprefix("minecraft:")
    if kind == "uniform":
        for k in ("min", "max"):
            if k in out:
                out[k] = type_number_provider(out[k])
    elif kind == "binomial":
        for k in ("n", "p"):
            if k in out:
                out[k] = type_number_provider(out[k])
    return out


def convert_loot_function_26(func: dict[str, Any]) -> dict[str, Any]:
    out = dict(func)
    if "type" not in out and "function" in out:
        out["type"] = out.pop("function")
    kind = str(out.get("type", "")).removeprefix("minecraft:")
    if kind in ("set_count", "enchanted_count_increase") and "count" in out:
        out["count"] = type_number_provider(out["count"])
    elif kind == "enchant_with_levels" and "levels" in out:
        out["levels"] = type_number_provider(out["levels"])
    return out


def convert_loot_node_26(obj: Any) -> Any:
    """Convert 1.21.1 loot table JSON to Horizon 26.4.1 format (matching carry.rs:630-820)."""
    if isinstance(obj, list):
        return [convert_loot_node_26(x) for x in obj]
    if not isinstance(obj, dict):
        return obj
    out = dict(obj)
    if "pools" in out and isinstance(out["pools"], list):
        new_pools = []
        for pool in out["pools"]:
            p = dict(pool)
            for key in ("rolls", "bonus_rolls"):
                if key in p:
                    p[key] = type_number_provider(p[key])
            new_pools.append(convert_loot_node_26(p))
        out["pools"] = new_pools
    if "functions" in out and isinstance(out["functions"], list):
        funcs = out.pop("functions")
        out["modifier"] = [convert_loot_function_26(f) for f in funcs]
    for k, v in list(out.items()):
        if k not in ("modifier", "condition", "components", "tag", "item_filter"):
            out[k] = convert_loot_node_26(v)
    return out


def ensure_empty_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def main() -> None:
    if not JAR_PATH.is_file():
        raise FileNotFoundError(f"Missing source jar: {JAR_PATH}")

    # Enforce ARR_USE_JAR: keep mod/assets/ strictly empty (no upstream assets copied).
    ensure_empty_dir(MOD_DIR / "assets")
    ensure_empty_dir(MOD_DIR / "data")

    counts = {
        "structure": 0,
        "structure_set": 0,
        "template_pool": 0,
        "processor_list": 0,
        "loot_table": 0,
        "c_biome_tags": 0,
    }
    used_c_tags: set[str] = set()

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.endswith(".json"):
                continue
            if name.startswith("data/mvs/worldgen/"):
                parts = name.split("/")
                kind = parts[3]
                raw = json.loads(z.read(name).decode("utf-8"))
                if kind == "structure":
                    converted = convert_structure(raw, used_c_tags)
                elif kind == "structure_set":
                    converted = convert_structure_set(raw)
                elif kind == "template_pool":
                    converted = convert_template_pool(raw)
                elif kind == "processor_list":
                    converted = convert_processor_list(raw)
                else:
                    raise ValueError(f"Unhandled worldgen folder: {kind} ({name})")
                cc.write_json(MOD_DIR / name, converted)
                counts[kind] += 1
            elif name.startswith("data/mvs/loot_table/"):
                raw = json.loads(z.read(name).decode("utf-8"))
                cc.write_json(MOD_DIR / name, convert_loot_node_26(raw))
                counts["loot_table"] += 1

    # Emit clean-room vanilla biome tags for every referenced #c:* convention tag.
    for tag in sorted(used_c_tags):
        dest = MOD_DIR / "data" / "mvs" / "tags" / "worldgen" / "biome" / "c" / f"{tag}.json"
        cc.write_json(dest, {"replace": False, "values": CONVENTION_BIOME_TAGS[tag]})
        counts["c_biome_tags"] += 1

    # Ensure [[jar]] external layer is wired and staged in $HORIZON_HOME/jars.
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest:
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)

    print(f"[ARR_USE_JAR] converted worldgen={counts} jar_take={TAKE_PREFIXES}")


if __name__ == "__main__":
    main()
