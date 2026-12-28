#!/usr/bin/env python3
"""Shared Horizon 26.4.1 content conversion helpers (distilled from occultism-port/tools/build_content.py)."""
from __future__ import annotations

import io
import json
import os
import shutil
import subprocess
import zipfile
from pathlib import Path
from typing import Iterable

CARGO_HORIZON_MOD = Path(
    "/home/dawn/Documents/Claude/occultism-port/.work/horizon-tool-target/release/cargo-horizon-mod"
)
PORTABLE_RUST_BIN = Path(
    "/home/dawn/.local/share/horizon-launcher/rust/1.99.1-x86_64-unknown-linux-gnu/bin"
)
SHARED_CARGO_HOME = Path("/home/dawn/Documents/Claude/occultism-port/.work/cargo-home")

# Horizon 26.4.1 renamed loot conditions and predicate types from 1.21.1
LOOT_CONDITION_RENAMES = {
    "minecraft:block_state_property": "minecraft:match_block",
    "block_state_property": "minecraft:match_block",
}


def convert_loot_condition(cond: object) -> object:
    """Convert a 1.21.1 loot condition dict to Horizon 26.4.1 shape.

    In 26.4.1, conditions use `{"condition": {"type": "..."}}` (wait — check occultism's exact
    `loot_26` helper before assuming; this converts flat `{"condition": "ns:id", ...}` to the
    nested form when not already nested, and renames `block_state_property` -> `match_block`).
    """
    if isinstance(cond, list):
        return [convert_loot_condition(c) for c in cond]
    if not isinstance(cond, dict):
        return cond
    out = dict(cond)
    # Remove neoforge:conditions inside loot entries/pools
    out.pop("neoforge:conditions", None)
    if "condition" in out and isinstance(out["condition"], str):
        cname = LOOT_CONDITION_RENAMES.get(out["condition"], out["condition"])
        if cname == "minecraft:alternative" and "terms" in out:
            out["terms"] = [convert_loot_condition(t) for t in out["terms"]]
        elif cname == "minecraft:inverted" and "term" in out:
            out["term"] = convert_loot_condition(out["term"])
        elif cname == "minecraft:all_of" and "terms" in out:
            out["terms"] = [convert_loot_condition(t) for t in out["terms"]]
        elif cname == "minecraft:any_of" and "terms" in out:
            out["terms"] = [convert_loot_condition(t) for t in out["terms"]]
        out["condition"] = cname
    elif "condition" in out and isinstance(out["condition"], dict):
        sub = dict(out["condition"])
        if "type" in sub and isinstance(sub["type"], str):
            sub["type"] = LOOT_CONDITION_RENAMES.get(sub["type"], sub["type"])
        out["condition"] = sub
    for k in ("conditions", "terms"):
        if k in out and isinstance(out[k], list):
            out[k] = [convert_loot_condition(x) for x in out[k]]
    if "term" in out and isinstance(out["term"], dict):
        out["term"] = convert_loot_condition(out["term"])
    return out


def convert_loot_table(table: dict) -> dict:
    """Convert a 1.21.1 loot table JSON dict for Horizon 26.4.1."""
    out = dict(table)
    out.pop("neoforge:conditions", None)
    if "pools" in out and isinstance(out["pools"], list):
        new_pools = []
        for pool in out["pools"]:
            if not isinstance(pool, dict):
                continue
            p = dict(pool)
            p.pop("neoforge:conditions", None)
            if "conditions" in p:
                p["conditions"] = convert_loot_condition(p["conditions"])
            if "entries" in p and isinstance(p["entries"], list):
                new_entries = []
                for entry in p["entries"]:
                    if isinstance(entry, dict):
                        e = dict(entry)
                        e.pop("neoforge:conditions", None)
                        if "conditions" in e:
                            e["conditions"] = convert_loot_condition(e["conditions"])
                        if "children" in e:
                            e["children"] = [convert_loot_condition(c) for c in e["children"]]
                        new_entries.append(e)
                p["entries"] = new_entries
            new_pools.append(p)
        out["pools"] = new_pools
    return out


def should_keep_neoforge_conditions(obj: dict, available_namespaces: set[str] | None = None) -> bool:
    """Evaluate simple neoforge:conditions (`mod_loaded`, `not`, `and`, `or`).

    Drops recipes/data that explicitly require absent mods so Horizon never loads broken refs.
    """
    avail = available_namespaces or {"minecraft"}
    conds = obj.get("neoforge:conditions")
    if not conds:
        return True

    def eval_one(c: dict) -> bool:
        t = c.get("type", "")
        if t in ("neoforge:mod_loaded", "forge:mod_loaded"):
            return c.get("modid", "") in avail
        if t in ("neoforge:not", "forge:not"):
            return not eval_one(c.get("value", {}))
        if t in ("neoforge:and", "forge:and"):
            return all(eval_one(v) for v in c.get("values", []))
        if t in ("neoforge:or", "forge:or"):
            return any(eval_one(v) for v in c.get("values", []))
        if t in ("neoforge:tag_empty", "forge:tag_empty"):
            return True
        if t in ("neoforge:false", "forge:false"):
            return False
        if t in ("neoforge:true", "forge:true"):
            return True
        return True

    return all(eval_one(c) for c in conds if isinstance(c, dict))


def strip_neoforge_conditions(obj: dict) -> dict:
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)
    return out


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def write_item_definition(mod_dir: Path, ns: str, item_id: str, model_id: str | None = None) -> None:
    """Write a Horizon 26.4.1 `assets/<ns>/items/<item_id>.json` item model definition."""
    write_json(
        mod_dir / "assets" / ns / "items" / f"{item_id}.json",
        {"model": {"type": "minecraft:model", "model": model_id or f"{ns}:item/{item_id}"}},
    )


def extract_filtered_data(
    jar_path: Path,
    mod_dir: Path,
    namespaces: Iterable[str],
    *,
    available_namespaces: set[str] | None = None,
    convert_loot: bool = True,
    allowed_folders: set[str] | None = None,
    skip_recipe_types: set[str] | None = None,
) -> dict[str, int]:
    """Extract and Horizon-normalize `data/<ns>/` files from a permissive mod jar."""
    ns_set = set(namespaces)
    avail = set(available_namespaces or {"minecraft"}) | ns_set | {"c"}
    skip_types = skip_recipe_types or set()
    counts = {"copied": 0, "skipped_cond": 0, "skipped_recipe_type": 0, "invalid_json": 0}

    with zipfile.ZipFile(jar_path) as z:
        for name in z.namelist():
            if not name.startswith("data/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 4:
                continue
            ns, folder = parts[1], parts[2]
            if ns not in ns_set and ns != "c":
                continue
            if allowed_folders is not None and folder not in allowed_folders:
                continue
            # Normalize legacy 1.20 plural folder names if present
            out_rel = name
            if folder == "recipes":
                out_rel = name.replace(f"data/{ns}/recipes/", f"data/{ns}/recipe/", 1)
                folder = "recipe"
            elif folder == "loot_tables":
                out_rel = name.replace(f"data/{ns}/loot_tables/", f"data/{ns}/loot_table/", 1)
                folder = "loot_table"

            raw = z.read(name)
            dest = mod_dir / out_rel
            if name.endswith(".json"):
                try:
                    obj = json.loads(raw.decode("utf-8"))
                except Exception:
                    counts["invalid_json"] += 1
                    continue
                if isinstance(obj, dict):
                    if not should_keep_neoforge_conditions(obj, avail):
                        counts["skipped_cond"] += 1
                        continue
                    obj = strip_neoforge_conditions(obj)
                    if folder == "recipe" and obj.get("type") in skip_types:
                        counts["skipped_recipe_type"] += 1
                        continue
                    if folder == "loot_table" and convert_loot:
                        obj = convert_loot_table(obj)
                write_json(dest, obj)
                counts["copied"] += 1
            else:
                dest.parent.mkdir(parents=True, exist_ok=True)
                dest.write_bytes(raw)
                counts["copied"] += 1
    return counts


def extract_assets(jar_path: Path, mod_dir: Path, namespaces: Iterable[str]) -> int:
    """Extract `assets/<ns>/` files from a PERMISSIVE mod jar only."""
    ns_set = set(namespaces)
    copied = 0
    with zipfile.ZipFile(jar_path) as z:
        for name in z.namelist():
            if not name.startswith("assets/") or name.endswith("/"):
                continue
            parts = name.split("/")
            if len(parts) < 3 or parts[1] not in ns_set:
                continue
            dest = mod_dir / name
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(z.read(name))
            copied += 1
    return copied


def stage_use_jar(mod_dir: Path, jar_path: Path, take_prefixes: list[str] | None = None) -> None:
    """Invoke `cargo-horizon-mod horizon-mod use-jar` for ARR / external-layer mods."""
    env = os.environ.copy()
    env["PATH"] = f"{PORTABLE_RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(SHARED_CARGO_HOME)
    cmd = [str(CARGO_HORIZON_MOD), "horizon-mod", "use-jar", str(jar_path)]
    for pref in (take_prefixes or []):
        cmd.extend(["--take", pref])
    res = subprocess.run(cmd, cwd=str(mod_dir), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        raise RuntimeError(f"use-jar failed for {jar_path.name}: {res.stderr or res.stdout}")


def copy_license_files_from_jar(jar_path: Path, port_dir: Path) -> list[str]:
    """Copy LICENSE / NOTICE files from a jar root or META-INF/ into the port dir."""
    copied = []
    with zipfile.ZipFile(jar_path) as z:
        for name in z.namelist():
            low = Path(name).name.lower()
            if name.endswith("/"):
                continue
            if "/" not in name or name.startswith("META-INF/"):
                if any(low.startswith(k) for k in ("license", "notice", "copying", "credits")):
                    dest = port_dir / f"UPSTREAM-{Path(name).name}"
                    dest.write_bytes(z.read(name))
                    copied.append(dest.name)
    return copied
