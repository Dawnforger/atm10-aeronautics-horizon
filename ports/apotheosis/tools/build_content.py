#!/usr/bin/env python3
"""Generate Horizon 26.4.1 content declarations for Apotheosis.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, shaders, or lang files into mod/assets/.
- Wires the player's local jar via `[[jar]]` (`use-jar --take assets/apotheosis`) as a client-only
  passive layer (zero jar bytes inside the `.hmod`).
- Generates clean-room Horizon 26.4.1 `data/apotheosis/horizon/block/*.json`,
  `data/apotheosis/horizon/item/*.json`, block loot tables, and normalized crafting recipes.
"""
from __future__ import annotations

import json
import os
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/Apotheosis-1.21.1-8.9.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
DATA_DIR = MOD_DIR / "data" / "apotheosis"
ASSETS_DIR = MOD_DIR / "assets"
ASSET_POLICY = "ARR_USE_JAR"

# Exact Apoth$Blocks declarations (sounds MUST be real vanilla block IDs, never sound-group names).
BLOCKS = {
    "boss_spawner": {
        "template": "minecraft:iron_block",
        "item": True,
        "properties": {
            "hardness": 50.0,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": True,
            "occludes": False,
        },
    },
    "simple_reforging_table": {
        "template": "minecraft:smithing_table",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 12.0,
            "sounds": "minecraft:stone",
            "requires_tool": False,
        },
    },
    "reforging_table": {
        "template": "minecraft:smithing_table",
        "item": True,
        "properties": {
            "hardness": 4.0,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:nether_bricks",
            "requires_tool": False,
        },
    },
    "salvaging_table": {
        "template": "minecraft:smithing_table",
        "item": True,
        "properties": {
            "hardness": 3.0,
            "explosion_resistance": 12.0,
            "sounds": "minecraft:iron_block",
            "requires_tool": False,
        },
    },
    "gem_cutting_table": {
        "template": "minecraft:crafting_table",
        "item": True,
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
        },
    },
    "augmenting_table": {
        "template": "minecraft:enchanting_table",
        "item": True,
        "properties": {
            "hardness": 4.5,
            "explosion_resistance": 1200.0,
            "sounds": "minecraft:obsidian",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "gem_case": {
        "template": "minecraft:chest",
        "item": True,
        "properties": {
            "hardness": 2.5,
            "explosion_resistance": 6.0,
            "sounds": "minecraft:oak_planks",
            "requires_tool": False,
            "occludes": False,
        },
    },
    "ender_gem_case": {
        "template": "minecraft:ender_chest",
        "item": True,
        "properties": {
            "hardness": 22.5,
            "explosion_resistance": 600.0,
            "sounds": "minecraft:obsidian",
            "requires_tool": False,
            "occludes": False,
        },
    },
}

# Exact Apoth$Items (non-block items) mapped to clean vanilla templates.
ITEMS = {
    # Rarity materials
    "mysterious_scrap_metal": {"template": "minecraft:iron_nugget", "rarity": "common"},
    "timeworn_fabric": {"template": "minecraft:leather", "rarity": "uncommon"},
    "luminous_crystal_shard": {"template": "minecraft:amethyst_shard", "rarity": "rare"},
    "arcane_sands": {"template": "minecraft:glowstone_dust", "rarity": "epic"},
    "godforged_pearl": {"template": "minecraft:ender_pearl", "rarity": "epic"},
    "god_fused_pearl": {"template": "minecraft:ender_eye", "rarity": "epic"},
    "gem_dust": {"template": "minecraft:sugar"},
    "gem_fused_slate": {"template": "minecraft:deepslate"},
    # Sigils
    "sigil_of_socketing": {"template": "minecraft:paper", "rarity": "uncommon"},
    "sigil_of_withdrawal": {"template": "minecraft:paper", "rarity": "rare"},
    "sigil_of_rebirth": {"template": "minecraft:paper", "rarity": "uncommon"},
    "sigil_of_enhancement": {"template": "minecraft:paper", "rarity": "rare"},
    "sigil_of_unnaming": {"template": "minecraft:paper", "rarity": "common"},
    "sigil_of_malice": {"template": "minecraft:paper", "rarity": "epic"},
    "sigil_of_supremacy": {"template": "minecraft:paper", "rarity": "epic"},
    # Utility items
    "boss_summoner": {"template": "minecraft:ender_eye", "max_stack_size": 16, "rarity": "rare"},
    "gem": {"template": "minecraft:emerald_block", "max_stack_size": 1, "rarity": "rare"},
    "potion_charm": {"template": "minecraft:blaze_powder", "max_stack_size": 1, "rarity": "rare"},
    # Upgrade templates
    "iron_upgrade_smithing_template": {"template": "minecraft:paper"},
    "gold_upgrade_smithing_template": {"template": "minecraft:paper"},
    "diamond_upgrade_smithing_template": {"template": "minecraft:paper"},
    # Music discs
    "music_disc_flash": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "music_disc_glimmer": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    "music_disc_shimmer": {"template": "minecraft:paper", "max_stack_size": 1, "rarity": "rare"},
    # Spawner chain & runes
    "spawner_chain": {"template": "minecraft:iron_chain"},
    "spawner_rune": {"template": "minecraft:paper"},
    "infused_spawner_rune": {"template": "minecraft:paper", "rarity": "rare"},
    "frontier_spawner_upgrade_rune": {"template": "minecraft:paper", "rarity": "uncommon"},
    "ascent_spawner_upgrade_rune": {"template": "minecraft:paper", "rarity": "rare"},
    "summit_spawner_upgrade_rune": {"template": "minecraft:paper", "rarity": "epic"},
    "pinnacle_spawner_upgrade_rune": {"template": "minecraft:paper", "rarity": "epic"},
    "spawn_range_spawner_rune": {"template": "minecraft:paper"},
    "redstone_control_spawner_rune": {"template": "minecraft:paper"},
    "ignore_light_spawner_rune": {"template": "minecraft:paper"},
    "initial_health_spawner_rune": {"template": "minecraft:paper"},
    "silent_spawner_rune": {"template": "minecraft:paper"},
    "youthful_spawner_rune": {"template": "minecraft:paper"},
    "burning_spawner_rune": {"template": "minecraft:paper"},
    "no_ai_spawner_rune": {"template": "minecraft:paper"},
    "ignore_conditions_spawner_rune": {"template": "minecraft:paper"},
    "ignore_players_spawner_rune": {"template": "minecraft:paper"},
    "echoing_spawner_rune": {"template": "minecraft:paper"},
}

TAG_FALLBACKS = {
    "c:ingots/iron": "minecraft:iron_ingot",
    "c:ingots/gold": "minecraft:gold_ingot",
    "c:ingots/netherite": "minecraft:netherite_ingot",
    "c:gems/diamond": "minecraft:diamond_block",
    "c:gems/emerald": "minecraft:emerald_block",
    "c:gems/amethyst": "minecraft:amethyst_shard",
    "c:gems/quartz": "minecraft:quartz",
    "c:gems/lapis": "minecraft:lapis_lazuli",
    "c:dusts/redstone": "minecraft:redstone",
    "c:dusts/glowstone": "minecraft:glowstone_dust",
    "c:glass_blocks": "minecraft:glass",
    "c:chests": "minecraft:chest",
    "c:chests/wooden": "minecraft:chest",
    "c:stones": "minecraft:stone",
    "c:cobblestones": "minecraft:cobblestone",
    "c:obsidians": "minecraft:obsidian",
    "c:storage_blocks/iron": "minecraft:iron_block",
    "c:storage_blocks/gold": "minecraft:gold_block",
    "c:storage_blocks/diamond": "minecraft:diamond_block",
    "c:storage_blocks/netherite": "minecraft:netherite_block",
    "minecraft:planks": "minecraft:oak_planks",
    "minecraft:logs": "minecraft:oak_log",
}

DROPPABLE_BLOCKS = [b for b in BLOCKS if b != "boss_spawner"]


def normalize_ingredient(val: object) -> str | list[str] | None:
    if isinstance(val, str):
        if val.startswith("#"):
            tag = val[1:]
            return TAG_FALLBACKS.get(tag)
        return val
    if isinstance(val, dict):
        if "item" in val and isinstance(val["item"], str):
            return val["item"]
        if "tag" in val and isinstance(val["tag"], str):
            return TAG_FALLBACKS.get(val["tag"])
    if isinstance(val, list):
        out = []
        for entry in val:
            n = normalize_ingredient(entry)
            if isinstance(n, str):
                out.append(n)
        return out if out else None
    return None


def convert_crafting_recipes() -> tuple[int, int]:
    """Convert valid vanilla+apotheosis crafting recipes to Horizon 26.4.1 flat ingredient syntax."""
    copied = 0
    skipped = 0
    known_items = set(ITEMS) | set(BLOCKS)

    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/apotheosis/recipe/") or not name.endswith(".json"):
                continue
            if "fallback/" in name or "gateways/" in name:
                skipped += 1
                continue
            raw = z.read(name).decode("utf-8")
            try:
                d = json.loads(raw)
            except Exception:
                skipped += 1
                continue
            if not isinstance(d, dict):
                skipped += 1
                continue
            rtype = d.get("type")
            if rtype not in ("minecraft:crafting_shaped", "minecraft:crafting_shapeless"):
                skipped += 1
                continue
            # Skip conditional recipes needing absent sibling mods
            if d.get("neoforge:conditions"):
                skipped += 1
                continue

            refs = set(re.findall(r'"([a-z0-9_.-]+:[a-z0-9_./-]+)"', raw))
            if any(r.split(":")[0] not in ("minecraft", "apotheosis", "c") for r in refs):
                skipped += 1
                continue

            result = d.get("result", {})
            rid = result.get("id", "")
            if rid.startswith("apotheosis:") and rid.split(":", 1)[1] not in known_items:
                skipped += 1
                continue

            out: dict[str, object] = {
                "type": rtype,
                "category": d.get("category", "misc"),
            }
            if rtype == "minecraft:crafting_shaped":
                new_key = {}
                valid = True
                for k, v in d.get("key", {}).items():
                    nv = normalize_ingredient(v)
                    if nv is None:
                        valid = False
                        break
                    if isinstance(nv, str) and nv.startswith("apotheosis:") and nv.split(":", 1)[1] not in known_items:
                        valid = False
                        break
                    new_key[k] = nv
                if not valid:
                    skipped += 1
                    continue
                out["pattern"] = d["pattern"]
                out["key"] = new_key
            else:
                new_ings = []
                valid = True
                for v in d.get("ingredients", []):
                    nv = normalize_ingredient(v)
                    if nv is None:
                        valid = False
                        break
                    new_ings.append(nv)
                if not valid:
                    skipped += 1
                    continue
                out["ingredients"] = new_ings

            out["result"] = {"id": rid, "count": int(result.get("count", 1))}
            rel = name.replace("data/apotheosis/recipe/", "")
            cc.write_json(DATA_DIR / "recipe" / rel, out)
            copied += 1

    return copied, skipped


def ensure_use_jar() -> None:
    """Wire upstream jar assets passively via `[[jar]]` without copying any upstream bytes."""
    manifest = MOD_DIR / "horizon-mod.toml"
    text = manifest.read_text(encoding="utf-8")
    if "[[jar]]" in text:
        return
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar not found at {JAR_PATH}; skipping use-jar staging.")
        return
    env = os.environ.copy()
    env["PATH"] = f"{cc.PORTABLE_RUST_BIN}:{env.get('PATH', '')}"
    env["CARGO_HOME"] = str(cc.SHARED_CARGO_HOME)
    env.setdefault("HORIZON_HOME", str(PORT_DIR / ".work" / "horizon-home"))
    cmd = [
        str(cc.CARGO_HORIZON_MOD),
        "horizon-mod",
        "use-jar",
        str(JAR_PATH),
        "--take",
        "assets/apotheosis",
    ]
    res = subprocess.run(cmd, cwd=str(MOD_DIR), env=env, text=True, capture_output=True)
    if res.returncode != 0:
        print(f"[WARN] use-jar skipped: {res.stderr.strip() or res.stdout.strip()}")
    else:
        print("[ARR] Wired client-only [[jar]] take=[\"assets/apotheosis\"] via use-jar.")


def main() -> None:
    assert ASSET_POLICY == "ARR_USE_JAR"
    # Strictly forbid any copied upstream assets inside mod/assets/
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    # Clean generated data dir (preserve nothing stale from shared compat namespaces)
    data_root = MOD_DIR / "data"
    if data_root.exists():
        shutil.rmtree(data_root)

    # 1. Blocks
    for bid, spec in BLOCKS.items():
        cc.write_json(DATA_DIR / "horizon" / "block" / f"{bid}.json", spec)

    # 2. Items
    for iid, spec in ITEMS.items():
        cc.write_json(DATA_DIR / "horizon" / "item" / f"{iid}.json", spec)

    # 3. Block loot tables (Horizon 26.4.1 format)
    for bid in DROPPABLE_BLOCKS:
        table = {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1.0,
                    "bonus_rolls": 0.0,
                    "conditions": [{"condition": "minecraft:survives_explosion"}],
                    "entries": [{"type": "minecraft:item", "name": f"apotheosis:{bid}"}],
                }
            ],
            "random_sequence": f"apotheosis:blocks/{bid}",
        }
        cc.write_json(DATA_DIR / "loot_table" / "blocks" / f"{bid}.json", table)

    # 4. Normalized vanilla+apotheosis crafting recipes
    recipes_ok, recipes_skip = convert_crafting_recipes()

    # 5. External passive asset jar (ARR compliant)
    ensure_use_jar()

    print(
        f"[ARR_USE_JAR] blocks={len(BLOCKS)} items={len(ITEMS)} "
        f"loot_tables={len(DROPPABLE_BLOCKS)} recipes={recipes_ok} (skipped={recipes_skip}) "
        f"copied_assets=0"
    )


if __name__ == "__main__":
    main()
