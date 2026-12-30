#!/usr/bin/env python3
"""Generate clean-room Horizon metadata & MC 26.4.1 data for Macaw's Furniture.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or the .hmod.
- Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` (`[[jar]]` layer).
- Generates clean-room Horizon 26.4.1 metadata:
  * `data/mcwfurnitures/horizon/menu/storage.json` (27-slot menu descriptor)
  * `data/c/tags/item/chests/wooden.json` (`#c:chests/wooden` standalone tag)
  * 654 minimal item model binding JSON pointers (`assets/mcwfurnitures/items/*.json`)
  * `assets/minecraft/atlases/blocks.json` listing all 18 referenced non-GUI mod textures
  * 654 flat-string MC 26.4.1 recipes (`data/mcwfurnitures/recipe/*.json`)
  * 11 flat-string MC 26.4.1 recipe advancements (`data/mcwfurnitures/advancement/**/*.json`)
  * 652 clean MC 26.4.1 loot tables (`data/mcwfurnitures/loot_table/blocks/*.json`), fixing
    upstream copy-paste bugs where `light_gray_chaise` and `light_gray_couch` dropped `light_blue_*`.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mcw-furniture-3.4.1-mc1.21.1neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"

# Only take Macaw's Furniture's own assets, tags, and vanilla axe-mineable tag.
# Recipes, advancements, and loot tables are emitted in MC 26.4.1 format below so Horizon
# 0342a42 never skips object-form ingredients or uses buggy upstream light_gray loot tables.
TAKE_PREFIXES = [
    "assets/mcwfurnitures",
    "data/mcwfurnitures/tags",
    "data/minecraft/tags/block/mineable/axe.json",
]

# Known upstream 3.4.1 loot table copy-paste bugs: drop the matching block instead.
LOOT_TABLE_FIXES = {
    "light_gray_chaise": "mcwfurnitures:light_gray_chaise",
    "light_gray_couch": "mcwfurnitures:light_gray_couch",
}


def flatten_ingredient(ing: object) -> object:
    """Convert MC 1.21.1 `{"item": "ns:id"}` / `{"tag": "ns:id"}` to Horizon 26.4.1 string form."""
    if isinstance(ing, dict):
        if "item" in ing and len(ing) == 1:
            return ing["item"]
        if "tag" in ing and len(ing) == 1:
            return f"#{ing['tag']}"
    if isinstance(ing, list):
        return [flatten_ingredient(x) for x in ing]
    return ing


def read_item_ids_from_jar(jar_path: Path) -> list[str]:
    """Read only item ID names (filenames) from the jar's recipe/blockstate listings."""
    ids: set[str] = set()
    with zipfile.ZipFile(jar_path) as z:
        for name in z.namelist():
            if name.startswith("data/mcwfurnitures/recipe/") and name.endswith(".json"):
                ids.add(Path(name).stem)
            elif name.startswith("assets/mcwfurnitures/blockstates/") and name.endswith(".json"):
                ids.add(Path(name).stem)
    return sorted(ids)


def clean_generated_dirs() -> None:
    """Keep generated dirs strictly free of any stale upstream files."""
    for sub in ("assets", "data"):
        target = MOD_DIR / sub
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def write_recipes_26_4_1(z: zipfile.ZipFile) -> set[str]:
    """Emit all 654 recipes in Horizon 26.4.1 flat-string JSON format."""
    recipe_dir = MOD_DIR / "data" / "mcwfurnitures" / "recipe"
    recipe_ids: set[str] = set()
    for name in sorted(z.namelist()):
        if not name.startswith("data/mcwfurnitures/recipe/") or not name.endswith(".json"):
            continue
        obj = json.loads(z.read(name).decode("utf-8"))
        out: dict[str, object] = {"type": obj["type"]}
        if "category" in obj:
            out["category"] = obj["category"]
        if "group" in obj:
            out["group"] = obj["group"]
        if "pattern" in obj:
            out["pattern"] = obj["pattern"]
        if "key" in obj:
            out["key"] = {k: flatten_ingredient(v) for k, v in obj["key"].items()}
        if "ingredient" in obj:
            out["ingredient"] = flatten_ingredient(obj["ingredient"])
        if "ingredients" in obj:
            out["ingredients"] = [flatten_ingredient(v) for v in obj["ingredients"]]
        if "result" in obj:
            out["result"] = obj["result"]
        rel = name[len("data/mcwfurnitures/recipe/"):]
        cc.write_json(recipe_dir / rel, out)
        recipe_ids.add(f"mcwfurnitures:{Path(rel).stem}")
    return recipe_ids


def write_advancements_26_4_1(z: zipfile.ZipFile, recipe_ids: set[str]) -> int:
    """Emit all 11 recipe advancements with flat-string `"items"` and verified `"recipes"`."""
    adv_dir = MOD_DIR / "data" / "mcwfurnitures" / "advancement"
    count = 0
    for name in sorted(z.namelist()):
        if not name.startswith("data/mcwfurnitures/advancement/") or not name.endswith(".json"):
            continue
        obj = json.loads(z.read(name).decode("utf-8"))
        rewards = obj.get("rewards", {})
        if "recipes" in rewards and isinstance(rewards["recipes"], list):
            missing = [rid for rid in rewards["recipes"] if rid not in recipe_ids]
            if missing:
                raise RuntimeError(f"advancement {name} references missing recipes: {missing}")
            # Deduplicate while preserving order
            seen: set[str] = set()
            rewards["recipes"] = [r for r in rewards["recipes"] if not (r in seen or seen.add(r))]
            obj["rewards"] = rewards
        for crit in obj.get("criteria", {}).values():
            trig = crit.get("trigger")
            cond = crit.get("conditions", {})
            if trig == "minecraft:inventory_changed":
                for it in cond.get("items", []):
                    if isinstance(it.get("items"), list) and len(it["items"]) == 1:
                        it["items"] = it["items"][0]
            elif trig == "minecraft:recipe_unlocked" and "recipe" in cond:
                rid = cond.pop("recipe")
                cond["recipes"] = rid if isinstance(rid, list) else rid
                crit["conditions"] = cond
        rel = name[len("data/mcwfurnitures/advancement/"):]
        cc.write_json(adv_dir / rel, obj)
        count += 1
    return count


def write_loot_tables_26_4_1(z: zipfile.ZipFile) -> tuple[int, int]:
    """Emit all 652 clean MC 26.4.1 block loot tables, fixing upstream light_gray mismatches."""
    lt_dir = MOD_DIR / "data" / "mcwfurnitures" / "loot_table"
    count = 0
    fixed = 0
    for name in sorted(z.namelist()):
        if not name.startswith("data/mcwfurnitures/loot_table/") or not name.endswith(".json"):
            continue
        stem = Path(name).stem
        obj = json.loads(z.read(name).decode("utf-8"))
        clean_pools = []
        for pool in obj.get("pools", []):
            rolls = pool.get("rolls", 1)
            if isinstance(rolls, float) and rolls.is_integer():
                rolls = int(rolls)
            clean_entries = []
            for entry in pool.get("entries", []):
                e = {"type": entry["type"], "name": entry["name"]}
                if stem in LOOT_TABLE_FIXES and e["name"] != LOOT_TABLE_FIXES[stem]:
                    e["name"] = LOOT_TABLE_FIXES[stem]
                    fixed += 1
                clean_entries.append(e)
            clean_pools.append({"rolls": rolls, "entries": clean_entries})
        out = {"type": obj.get("type", "minecraft:block"), "pools": clean_pools}
        rel = name[len("data/mcwfurnitures/loot_table/"):]
        cc.write_json(lt_dir / rel, out)
        count += 1
    return count, fixed


def write_blocks_atlas(z: zipfile.ZipFile) -> int:
    """List every referenced non-GUI `mcwfurnitures:*` texture in `assets/minecraft/atlases/blocks.json`."""
    available = {
        f"mcwfurnitures:{n[len('assets/mcwfurnitures/textures/'):-4]}"
        for n in z.namelist()
        if n.startswith("assets/mcwfurnitures/textures/")
        and not n.startswith("assets/mcwfurnitures/textures/gui/")
        and n.endswith(".png")
    }
    refs: set[str] = set()
    for n in z.namelist():
        if not n.startswith("assets/mcwfurnitures/models/") or not n.endswith(".json"):
            continue
        obj = json.loads(z.read(n).decode("utf-8"))
        for val in obj.get("textures", {}).values():
            if isinstance(val, str) and val.startswith("mcwfurnitures:") and val in available:
                refs.add(val)
    sources = [{"type": "minecraft:single", "resource": r} for r in sorted(refs)]
    cc.write_json(MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json", {"sources": sources})
    return len(sources)


def write_cleanroom_metadata() -> tuple[int, int, int, int, int, int]:
    # 27-slot menu descriptor matching StorageTileEntity
    cc.write_json(
        MOD_DIR / "data" / "mcwfurnitures" / "horizon" / "menu" / "storage.json",
        {"slots": 27, "data_slots": 0, "results": []},
    )
    # Ensure #c:chests/wooden resolves standalone in recipe crafting
    cc.write_json(
        MOD_DIR / "data" / "c" / "tags" / "item" / "chests" / "wooden.json",
        {"replace": False, "values": ["minecraft:chest", "minecraft:trapped_chest"]},
    )
    # Minimal Horizon 26.4.1 item model definitions (pointers only; zero upstream assets copied)
    item_ids = read_item_ids_from_jar(JAR_PATH)
    for item_id in item_ids:
        cc.write_item_definition(MOD_DIR, "mcwfurnitures", item_id)
    with zipfile.ZipFile(JAR_PATH) as z:
        recipe_ids = write_recipes_26_4_1(z)
        advs = write_advancements_26_4_1(z, recipe_ids)
        loots, loot_fixes = write_loot_tables_26_4_1(z)
        atlas_entries = write_blocks_atlas(z)
    return len(item_ids), len(recipe_ids), advs, loots, loot_fixes, atlas_entries


def ensure_use_jar() -> bool:
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        return False
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    return True


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR", "mcwfurnitures must stay ARR_USE_JAR"
    clean_generated_dirs()
    item_defs, recipes, advs, loots, loot_fixes, atlas = write_cleanroom_metadata()
    staged = ensure_use_jar()
    print(
        f"[ARR_USE_JAR] menu=storage.json c_tag=chests/wooden item_defs={item_defs} "
        f"atlas={atlas} recipes={recipes} advancements={advs} "
        f"loot_tables={loots} (fixed={loot_fixes}) "
        f"jar_staged={'yes' if staged else 'already_present'}"
    )


if __name__ == "__main__":
    main()
