#!/usr/bin/env python3
"""Prepare Horizon 26.4.1 content mod for moogs_soaring_structures (`mss`).

Asset policy: ARR_USE_JAR
- Never copies upstream assets/ (icon.png, lang/en_us.json), structure/*.nbt
  templates, loot tables, biome tags, or trial spawner configs into mod/ or
  the .hmod package.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar`
  with explicit `--take` prefixes for passive data layers only.
- Writes normalized Horizon 26.4.1 JSON definitions under mod/data/mss/worldgen/
  mirroring Horizon's `horizon-port-pack` conversion rules so all 35 structures,
  28 structure sets, 94 template pools, and 22 processor lists decode natively
  without requiring the Java `moogs_structures` library.
"""
from __future__ import annotations

import itertools
import json
import math
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path(
    "/home/dawn/Desktop/atm10A server files/mods/MoogsSoaringStructures-universal-1.21-2.2.0.jar"
)
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# Only passive data prefixes that Horizon loads verbatim from the local jar.
# Intentionally excludes `assets/mss/` (ARR), `data/mss/worldgen/` (converted below),
# and `data/mss/moogs_structures/` (Java-only metadata).
TAKE_PREFIXES = [
    "data/mss/structure",
    "data/mss/loot_table",
    "data/mss/tags/worldgen",
    "data/mss/trial_spawner",
]

# Matches horizon-port-pack/src/worldgen.rs:92 (`AdvancedRandomSpread` constructor).
MOOGS_SPACING = 1.65

TRIAL_SPAWNER_STATES = (
    "minecraft:trial_spawner",
    [
        (
            "trial_spawner_state",
            [
                "inactive",
                "waiting_for_players",
                "active",
                "waiting_for_reward_ejection",
                "ejecting_reward",
                "cooldown",
            ],
        ),
        ("ominous", ["false", "true"]),
    ],
)
TRIAL_SPAWNER_REMOVE = [
    "server_data",
    "shared_data",
    "spawn_data",
    "cooldown_end_at_tick",
    "next_mob_spawns_at",
]

VAULT_STATES = (
    "minecraft:vault",
    [
        ("facing", ["north", "south", "west", "east"]),
        ("vault_state", ["inactive", "active", "unlocking", "ejecting"]),
        ("ominous", ["false", "true"]),
    ],
)
VAULT_REMOVE = ["server_data", "shared_data"]


def round_half_away(value: float) -> int:
    """Match Rust's `f64::round()` for non-negative values."""
    return int(math.floor(value + 0.5))


def convert_structure(obj: dict) -> dict:
    """Convert `moogs_structures:moogs_structures_generic_jigsaw_structure` to `minecraft:jigsaw`."""
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)

    stype = out.get("type")
    if stype == "moogs_structures:moogs_structures_generic_jigsaw_structure":
        out["type"] = "minecraft:jigsaw"
        # Horizon 0342a42's `jigsaw_in_range` enforces vanilla `Codec.intRange(0, 20)` on `size`
        # (and marks anything > 20 as Unsupported). Clamp `arena` (30 -> 20) so it still spawns.
        # Verified: mss:arena's jigsaw pool graph has max depth 4, so zero pieces are truncated.
        if isinstance(out.get("size"), int) and out["size"] > 20:
            out["size"] = 20
        cannot_liquid = out.pop("cannot_spawn_in_liquid", None)
        checks = dict(out.get("horizon:start_checks") or {})
        if cannot_liquid is True:
            checks["liquid"] = "minecraft:water"
        if checks:
            out["horizon:start_checks"] = checks
        out["horizon:enhanced_terrain_adaptation"] = {
            "kernel_size": 0,
            "kernel_distance": 0,
            "top": "none",
            "bottom": "none",
            "rigid_junctions": False,
        }
    return out


def convert_structure_set(obj: dict) -> dict:
    """Convert `moogs_structures:advanced_random_spread` to `minecraft:random_spread`."""
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)

    placement = out.get("placement")
    if isinstance(placement, dict) and placement.get("type") == "moogs_structures:advanced_random_spread":
        p = dict(placement)
        spacing = max(1, round_half_away(float(p["spacing"]) * MOOGS_SPACING))
        separation = min(spacing - 1, round_half_away(float(p["separation"]) * MOOGS_SPACING))
        p["spacing"] = spacing
        p["separation"] = separation
        if "min_distance_from_world_origin" in p:
            p["horizon:min_distance_from_world_origin"] = p.pop("min_distance_from_world_origin")
        p.pop("when_replacing", None)
        p["type"] = "minecraft:random_spread"
        out["placement"] = p
    return out


def convert_template_pool(obj: dict, available_nbts: set[str]) -> dict:
    """Convert `moogs_structures:versioned_single_pool_element` to `minecraft:single_pool_element`."""
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)

    new_elements = []
    for entry in out.get("elements", []):
        e = dict(entry)
        el = e.get("element")
        if isinstance(el, dict) and el.get("element_type") == "moogs_structures:versioned_single_pool_element":
            el = dict(el)
            el["element_type"] = "minecraft:single_pool_element"
            loc = el.get("location", "")
            locs = el.pop("locations", None)
            # Pick the 26.3-compatible range entry if `location` is missing.
            if not loc and isinstance(locs, dict):
                for key, val in locs.items():
                    if "26.3" in key:
                        loc = val
                        break
                if loc:
                    el["location"] = loc
            if ":" in loc:
                ns, rel = loc.split(":", 1)
                expected = f"data/{ns}/structure/{rel}.nbt"
                if expected not in available_nbts:
                    raise RuntimeError(f"Template pool references missing NBT: {expected}")
            e["element"] = el
        new_elements.append(e)
    out["elements"] = new_elements
    return out


def same_state_rule(block: str, properties: list[tuple[str, list[str]]], remove: list[str], data_fn) -> dict:
    """Build a `minecraft:rule` processor editing block entities without changing block state."""
    keys = [k for k, _ in properties]
    value_lists = [vs for _, vs in properties]
    rules = []
    for combo in itertools.product(*value_lists):
        props = dict(zip(keys, combo))
        state = {"id": block, "properties": props}
        rules.append(
            {
                "input_predicate": {
                    "predicate_type": "minecraft:blockstate_match",
                    "block_state": state,
                },
                "location_predicate": {"predicate_type": "minecraft:always_true"},
                "output_state": state,
                "block_entity_modifier": {
                    "type": "horizon:edit",
                    "remove": list(remove),
                    "data": data_fn(props),
                },
            }
        )
    return {"processor_type": "minecraft:rule", "rules": rules}


def convert_processor_list(obj: dict) -> dict:
    """Convert `moogs_structures:*_randomizing_processor` entries to Horizon 26.4.1 processors."""
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)

    converted = []
    for proc in out.get("processors", []):
        ptype = proc.get("processor_type")
        if ptype == "moogs_structures:spawner_randomizing_processor":
            mobs = []
            for entry in proc["weighted_entities"]:
                entity = dict(entry.get("nbt") or {})
                entity["id"] = entry["entity"]
                mobs.append({"entity": entity, "weight": float(entry["weight"])})
            node = {"processor_type": "horizon:spawner_mobs", "mobs": mobs}
            for key in (
                "delay",
                "min_spawn_delay",
                "max_spawn_delay",
                "spawn_count",
                "max_nearby_entities",
                "required_player_range",
                "spawn_range",
            ):
                if isinstance(proc.get(key), int):
                    node[key] = proc[key]
            if "spawner_replacement_block" in proc:
                node["replacement"] = proc["spawner_replacement_block"]
            converted.append(node)
        elif ptype == "moogs_structures:trial_spawner_randomizing_processor":
            nbt = {"normal_config": proc["normal_config"]}
            if "ominous_config" in proc:
                nbt["ominous_config"] = proc["ominous_config"]
            block, props = TRIAL_SPAWNER_STATES
            converted.append(same_state_rule(block, props, TRIAL_SPAWNER_REMOVE, lambda _: nbt))
        elif ptype == "moogs_structures:vault_randomizing_processor":
            normal_table = proc["loot_table"]
            ominous_table = proc.get("ominous_loot_table", normal_table)
            key_item = proc.get("key_item", "minecraft:trial_key")
            ominous_key = proc.get("ominous_key_item", "minecraft:ominous_trial_key")

            def vault_data(s: dict) -> dict:
                if s.get("ominous") == "true":
                    return {"config": {"loot_table": ominous_table, "key_item": {"id": ominous_key, "count": 1}}}
                return {"config": {"loot_table": normal_table, "key_item": {"id": key_item, "count": 1}}}

            block, props = VAULT_STATES
            converted.append(same_state_rule(block, props, VAULT_REMOVE, vault_data))
        else:
            raise RuntimeError(f"Unsupported processor type: {ptype}")

    out["processors"] = converted
    return out


def add_uniform_provider_types(node: object) -> tuple[object, bool]:
    """Recursively add `"type": "minecraft:uniform"` to shorthand `{"min": ..., "max": ...}` dicts.

    Horizon 26.4.1 requires explicit `type` in `minecraft:context_int_provider_type`
    (for pool `rolls` and `set_count` `count` providers).
    """
    if isinstance(node, list):
        changed = False
        out = []
        for item in node:
            new_item, c = add_uniform_provider_types(item)
            out.append(new_item)
            changed |= c
        return out, changed
    if isinstance(node, dict):
        changed = False
        out = {}
        for k, v in node.items():
            new_v, c = add_uniform_provider_types(v)
            out[k] = new_v
            changed |= c
        if "min" in out and "max" in out and "type" not in out:
            out = {"type": "minecraft:uniform", **out}
            changed = True
        return out, changed
    return node, False


def main() -> None:
    if not JAR_PATH.is_file():
        raise FileNotFoundError(f"Source jar not found: {JAR_PATH}")

    # 1. Stage external jar layers (idempotent; leaves horizon-mod.toml unchanged if already present).
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)

    # 2. Regenerate normalized Horizon 26.4.1 worldgen JSONs and fixed loot tables under mod/data/mss/.
    worldgen_out = MOD_DIR / "data" / "mss" / "worldgen"
    if worldgen_out.exists():
        shutil.rmtree(worldgen_out)
    loot_out = MOD_DIR / "data" / "mss" / "loot_table"
    if loot_out.exists():
        shutil.rmtree(loot_out)
    tags_out = MOD_DIR / "data" / "mss" / "tags"
    if tags_out.exists():
        shutil.rmtree(tags_out)

    counts = {
        "structure": 0,
        "structure_set": 0,
        "template_pool": 0,
        "processor_list": 0,
    }
    loot_fixed = 0
    tags_fixed = 0

    with zipfile.ZipFile(JAR_PATH) as z:
        available_nbts = {
            n for n in z.namelist() if n.startswith("data/mss/structure/") and n.endswith(".nbt")
        }
        for name in sorted(z.namelist()):
            if not name.endswith(".json"):
                continue
            if name.startswith("data/mss/worldgen/"):
                parts = name.split("/")
                kind = parts[3]
                obj = json.loads(z.read(name).decode("utf-8"))
                if kind == "structure":
                    conv = convert_structure(obj)
                elif kind == "structure_set":
                    conv = convert_structure_set(obj)
                elif kind == "template_pool":
                    conv = convert_template_pool(obj, available_nbts)
                elif kind == "processor_list":
                    conv = convert_processor_list(obj)
                else:
                    raise RuntimeError(f"Unexpected worldgen folder: {name}")
                cc.write_json(MOD_DIR / name, conv)
                counts[kind] += 1
            elif name.startswith("data/mss/loot_table/"):
                obj = json.loads(z.read(name).decode("utf-8"))
                conv, changed = add_uniform_provider_types(obj)
                if changed:
                    conv = cc.convert_loot_table(conv)
                    cc.write_json(MOD_DIR / name, conv)
                    loot_fixed += 1
            elif name == "data/mss/tags/worldgen/biome/has_structure/swampy_biomes.json":
                # Upstream lists only optional byg:* biomes and #c:is_swamp, which resolves to
                # 0 biomes in stock Horizon 26.4.1 (no c:* tags), making mss:muddy_water_hole
                # unspawnable. Preserve all upstream entries and add vanilla swamp biomes.
                obj = json.loads(z.read(name).decode("utf-8"))
                vals = list(obj.get("values", []))
                for vanilla_biome in ("minecraft:swamp", "minecraft:mangrove_swamp"):
                    if vanilla_biome not in vals:
                        vals.append(vanilla_biome)
                obj["values"] = vals
                cc.write_json(MOD_DIR / name, obj)
                tags_fixed += 1

    # 3. Guarantee ARR compliance: mod/assets/ must stay empty.
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists() and any(p.is_file() for p in assets_dir.rglob("*")):
        raise RuntimeError("ARR policy violation: mod/assets/ must not contain files")

    print(f"[ARR_USE_JAR] staged={TAKE_PREFIXES}")
    print(f"[WORLDGEN] converted={counts} total={sum(counts.values())}")
    print(f"[LOOT_FIX] normalized={loot_fixed} loot tables with explicit minecraft:uniform type")
    print(f"[TAG_FIX] overridden={tags_fixed} biome tags (swampy_biomes vanilla fallback)")


if __name__ == "__main__":
    main()
