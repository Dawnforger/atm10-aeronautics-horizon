#!/usr/bin/env python3
"""Generate Horizon 26.4.1 data, item defs, and static recipe table for Rechiseled.

Asset policy: ARR_USE_JAR
- Upstream textures, models, sounds, blockstates, lang, and atlases are NEVER copied into
  mod/assets/ or the .hmod. Instead, the player's local jar is wired via `[[jar]]` using
  `use-jar --take assets/rechiseled --take assets/minecraft/atlases` (client-only layer).
- Generates:
  - `mod/data/rechiseled/horizon/block/*.json` (3,627 blocks across 44 material families)
  - `mod/data/rechiseled/horizon/item/chisel.json`
  - `mod/data/rechiseled/horizon/creative_tab/rechiseled.json`
  - `mod/data/rechiseled/recipe/chisel.json` (Horizon 26.4.1 string ingredients)
  - `mod/data/rechiseled/loot_table/blocks/*.json` (Horizon 26.4.1 match_block + modifier)
  - `mod/data/rechiseled/tags/block/*.json` and `mod/data/minecraft/tags/block/*.json`
  - `mod/data/rechiseled/chiseling_recipes/*.json`
  - `mod/assets/rechiseled/items/*.json` (clean-room 26.4.1 item model pointer JSONs)
  - `mod/src/recipes_data.rs` (compact static table of all 44 families / 708 entries)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/rechiseled-1.2.6-neoforge-mc1.21.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
SRC_DIR = MOD_DIR / "src"
DATA_DIR = MOD_DIR / "data"
ASSETS_DIR = MOD_DIR / "assets"
TAKE_PREFIXES = ["assets/rechiseled", "assets/minecraft/atlases"]

# (full_template, slab_template, stairs_template, pillar_template, properties)
FAMILY_SPECS: dict[str, tuple[str, str, str, str, dict]] = {}


def _planks(wood: str, *, ignited: bool = True) -> None:
    FAMILY_SPECS[f"{wood}_planks"] = (
        f"minecraft:{wood}_planks",
        f"minecraft:{wood}_slab",
        f"minecraft:{wood}_stairs",
        "minecraft:oak_log",
        {
            "hardness": 2.0,
            "explosion_resistance": 3.0,
            "sounds": f"minecraft:{wood}_planks",
            "requires_tool": False,
            "ignited_by_lava": ignited,
        },
    )


for _w in ("acacia", "bamboo", "birch", "cherry", "dark_oak", "jungle", "mangrove", "oak", "spruce"):
    _planks(_w, ignited=True)
for _w in ("crimson", "warped"):
    _planks(_w, ignited=False)

FAMILY_SPECS.update(
    {
        "amethyst_block": (
            "minecraft:amethyst_block",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 1.5, "explosion_resistance": 1.5, "sounds": "minecraft:amethyst_block", "requires_tool": True},
        ),
        "andesite": (
            "minecraft:andesite",
            "minecraft:andesite_slab",
            "minecraft:andesite_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "basalt": (
            "minecraft:smooth_basalt",
            "minecraft:blackstone_slab",
            "minecraft:blackstone_stairs",
            "minecraft:basalt",
            {"hardness": 1.25, "explosion_resistance": 4.2, "sounds": "minecraft:basalt", "requires_tool": True},
        ),
        "blackstone": (
            "minecraft:blackstone",
            "minecraft:blackstone_slab",
            "minecraft:blackstone_stairs",
            "minecraft:basalt",
            {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "blue_ice": (
            "minecraft:blue_ice",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 2.8, "explosion_resistance": 2.8, "sounds": "minecraft:glass", "friction": 0.989, "requires_tool": False},
        ),
        "bone_block": (
            "minecraft:bone_block",
            "minecraft:quartz_slab",
            "minecraft:quartz_stairs",
            "minecraft:bone_block",
            {"hardness": 2.0, "explosion_resistance": 2.0, "sounds": "minecraft:bone_block", "requires_tool": True},
        ),
        "coal_block": (
            "minecraft:coal_block",
            "minecraft:blackstone_slab",
            "minecraft:blackstone_stairs",
            "minecraft:basalt",
            {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "cobbled_deepslate": (
            "minecraft:cobbled_deepslate",
            "minecraft:cobbled_deepslate_slab",
            "minecraft:cobbled_deepslate_stairs",
            "minecraft:basalt",
            {"hardness": 3.5, "explosion_resistance": 6.0, "sounds": "minecraft:deepslate", "requires_tool": True},
        ),
        "cobblestone": (
            "minecraft:cobblestone",
            "minecraft:cobblestone_slab",
            "minecraft:cobblestone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "copper_block": (
            "minecraft:copper_block",
            "minecraft:cut_copper_slab",
            "minecraft:cut_copper_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:copper_block", "requires_tool": True},
        ),
        "dark_prismarine": (
            "minecraft:dark_prismarine",
            "minecraft:dark_prismarine_slab",
            "minecraft:dark_prismarine_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "diamond_block": (
            "minecraft:diamond_block",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
        ),
        "diorite": (
            "minecraft:diorite",
            "minecraft:diorite_slab",
            "minecraft:diorite_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "dirt": (
            "minecraft:dirt",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 0.5, "explosion_resistance": 0.5, "sounds": "minecraft:dirt", "requires_tool": False},
        ),
        "emerald_block": (
            "minecraft:emerald_block",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
        ),
        "end_stone": (
            "minecraft:end_stone",
            "minecraft:end_stone_brick_slab",
            "minecraft:end_stone_brick_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 3.0, "explosion_resistance": 9.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "glowstone": (
            "minecraft:glowstone",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 0.3, "explosion_resistance": 0.3, "sounds": "minecraft:glass", "light": 15, "requires_tool": False},
        ),
        "gold_block": (
            "minecraft:gold_block",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 3.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
        ),
        "granite": (
            "minecraft:granite",
            "minecraft:granite_slab",
            "minecraft:granite_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "iron_block": (
            "minecraft:iron_block",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
        ),
        "lapis_block": (
            "minecraft:lapis_block",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 3.0, "explosion_resistance": 3.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "nether_bricks": (
            "minecraft:nether_bricks",
            "minecraft:nether_brick_slab",
            "minecraft:nether_brick_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:nether_bricks", "requires_tool": True},
        ),
        "netherite_block": (
            "minecraft:netherite_block",
            "minecraft:blackstone_slab",
            "minecraft:blackstone_stairs",
            "minecraft:basalt",
            {"hardness": 50.0, "explosion_resistance": 1200.0, "sounds": "minecraft:netherite_block", "requires_tool": True},
        ),
        "netherrack": (
            "minecraft:netherrack",
            "minecraft:nether_brick_slab",
            "minecraft:nether_brick_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 0.4, "explosion_resistance": 0.4, "sounds": "minecraft:netherrack", "requires_tool": True},
        ),
        "obsidian": (
            "minecraft:obsidian",
            "minecraft:blackstone_slab",
            "minecraft:blackstone_stairs",
            "minecraft:basalt",
            {"hardness": 50.0, "explosion_resistance": 1200.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "prismarine_bricks": (
            "minecraft:prismarine_bricks",
            "minecraft:prismarine_brick_slab",
            "minecraft:prismarine_brick_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "purpur_block": (
            "minecraft:purpur_block",
            "minecraft:purpur_slab",
            "minecraft:purpur_stairs",
            "minecraft:purpur_pillar",
            {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "quartz_block": (
            "minecraft:quartz_block",
            "minecraft:quartz_slab",
            "minecraft:quartz_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 0.8, "explosion_resistance": 0.8, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "red_nether_bricks": (
            "minecraft:red_nether_bricks",
            "minecraft:red_nether_brick_slab",
            "minecraft:red_nether_brick_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 2.0, "explosion_resistance": 6.0, "sounds": "minecraft:nether_bricks", "requires_tool": True},
        ),
        "red_sandstone": (
            "minecraft:red_sandstone",
            "minecraft:red_sandstone_slab",
            "minecraft:red_sandstone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 0.8, "explosion_resistance": 0.8, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "redstone_block": (
            "minecraft:redstone_block",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 5.0, "explosion_resistance": 6.0, "sounds": "minecraft:iron_block", "requires_tool": True},
        ),
        "sandstone": (
            "minecraft:sandstone",
            "minecraft:sandstone_slab",
            "minecraft:sandstone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 0.8, "explosion_resistance": 0.8, "sounds": "minecraft:stone", "requires_tool": True},
        ),
        "stone": (
            "minecraft:stone",
            "minecraft:stone_slab",
            "minecraft:stone_stairs",
            "minecraft:quartz_pillar",
            {"hardness": 1.5, "explosion_resistance": 6.0, "sounds": "minecraft:stone", "requires_tool": True},
        ),
    }
)


def loot_condition_26(condition: dict) -> dict:
    kind = condition.get("condition")
    if kind == "minecraft:block_state_property":
        return {
            "type": "minecraft:match_block",
            "blocks": condition["block"],
            "state": condition.get("properties", {}),
        }
    out: dict = {"type": kind}
    for key, value in condition.items():
        if key == "term":
            out[key] = loot_condition_26(value)
        elif key == "terms":
            out[key] = [loot_condition_26(c) for c in value]
        elif key != "condition":
            out[key] = loot_26(value)
    return out


def _coerce_int(v):
    if isinstance(v, float) and v.is_integer():
        return int(v)
    return v


def loot_26(node):
    """Convert a 1.21.1 loot table node into Horizon 26.4.1 format.

    - Pool-level singular `condition` (`{"type": ...}`).
    - Integer `rolls` / `count` when whole numbers, omit zero `bonus_rolls`.
    - Move pool-level `functions` onto each entry as `modifier: [...]`.
    """
    if isinstance(node, list):
        return [loot_26(n) for n in node]
    if not isinstance(node, dict):
        return node
    out: dict = {}
    pool_mods: list[dict] = []
    has_entries = "entries" in node and isinstance(node["entries"], list)
    for key, value in node.items():
        if key == "conditions":
            conds = [loot_condition_26(c) for c in value]
            out["condition"] = conds[0] if len(conds) == 1 else {"type": "minecraft:all_of", "terms": conds}
        elif key == "functions":
            mods = [
                loot_26({("type" if k == "function" else k): v for k, v in f.items()})
                for f in value
            ]
            if has_entries:
                pool_mods.extend(mods)
            else:
                out["modifier"] = mods
        elif key == "bonus_rolls" and not value:
            continue
        elif key == "add" and value is False:
            continue
        elif key in ("rolls", "count"):
            out[key] = _coerce_int(loot_26(value))
        else:
            out[key] = loot_26(value)
    if pool_mods and "entries" in out:
        new_entries = []
        for entry in out["entries"]:
            if isinstance(entry, dict):
                e = dict(entry)
                existing = list(e.get("modifier", []))
                e["modifier"] = existing + pool_mods
                new_entries.append(e)
            else:
                new_entries.append(entry)
        out["entries"] = new_entries
    return out


def write_json_compact(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, separators=(",", ":"), ensure_ascii=False) + "\n", encoding="utf-8")


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if '[[jar]]' in manifest and 'id = "rechiseled"' in manifest:
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)


def rs_opt_str(s: str | None) -> str:
    if s is None:
        return "None"
    return f'Some("{s}")'


def rs_opt_item(item: str | None, worth_milli: int | None) -> str:
    if item is None:
        return "None"
    w = 1000 if worth_milli is None else worth_milli
    return f'Some(("{item}", {w}))'


def worth_to_milli(val: object) -> int:
    if val is None:
        return 1000
    return max(1, round(float(val) * 1000.0))


def human_title(slug: str) -> str:
    if slug.endswith("_connecting"):
        base = slug.removesuffix("_connecting")
        return " ".join(w.capitalize() for w in base.split("_") if w) + " (Connecting)"
    return " ".join(w.capitalize() for w in slug.split("_") if w)


def main() -> None:
    ensure_use_jar()

    # Clean generated output dirs so stale files never linger.
    if DATA_DIR.exists():
        shutil.rmtree(DATA_DIR)
    if ASSETS_DIR.exists():
        shutil.rmtree(ASSETS_DIR)
    DATA_DIR.mkdir(parents=True, exist_ok=True)
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)

    with zipfile.ZipFile(JAR_PATH) as z:
        names = set(z.namelist())

        # 1. Read all 44 chiseling recipes & map every rechiseled block to its family.
        recipe_files = sorted(
            n for n in names if n.startswith("data/rechiseled/chiseling_recipes/") and n.endswith(".json")
        )
        block_to_family: dict[str, str] = {}
        families_data: list[tuple[str, list[dict]]] = []

        for rf in recipe_files:
            fam = Path(rf).stem
            if fam not in FAMILY_SPECS:
                raise RuntimeError(f"Missing FAMILY_SPECS entry for recipe family '{fam}'")
            raw_obj = json.loads(z.read(rf).decode("utf-8"))
            write_json_compact(MOD_DIR / rf, raw_obj)

            parsed_entries: list[dict] = []
            for e in raw_obj.get("entries", []):
                if isinstance(e, str):
                    parsed_entries.append(
                        {
                            "block": (e, 1000),
                            "connecting_block": None,
                            "slab": None,
                            "connecting_slab": None,
                            "stairs": None,
                            "connecting_stairs": None,
                        }
                    )
                    if e.startswith("rechiseled:"):
                        block_to_family[e.split(":", 1)[1]] = fam
                elif isinstance(e, dict):
                    def pick(key: str, worth_key: str | None = None):
                        v = e.get(key)
                        if not isinstance(v, str):
                            return None
                        if v.startswith("rechiseled:"):
                            block_to_family[v.split(":", 1)[1]] = fam
                        w = worth_to_milli(e.get(worth_key)) if worth_key else 1000
                        return (v, w)

                    parsed_entries.append(
                        {
                            "block": pick("block"),
                            "connecting_block": pick("connecting_block"),
                            "slab": pick("slab", "slab_worth"),
                            "connecting_slab": pick("connecting_slab", "connecting_slab_worth"),
                            "stairs": pick("stairs"),
                            "connecting_stairs": pick("connecting_stairs"),
                        }
                    )
            families_data.append((fam, parsed_entries))

        # 2. Detect block shape from jar blockstates & emit Horizon block declarations.
        bs_files = sorted(
            n for n in names if n.startswith("assets/rechiseled/blockstates/") and n.endswith(".json")
        )
        shape_counts = {"full": 0, "pillar": 0, "slab": 0, "stairs": 0}
        all_items: list[str] = ["rechiseled:chisel"]
        lang_entries: dict[str, str] = {
            "item.rechiseled.chisel": "Chisel",
            "itemGroup.rechiseled.rechiseled": "Rechiseled",
            "rechiseled.item_group": "Rechiseled",
            "rechiseled.advancement.recipes/misc/chisel.title": "Rechiseled Chisel",
            "rechiseled.advancement.recipes/misc/chisel.description": "Craft a chisel to swap between decorative block variants.",
        }

        for bsf in bs_files:
            name = Path(bsf).stem
            fam = block_to_family.get(name)
            if fam is None:
                raise RuntimeError(f"Block rechiseled:{name} did not match any chiseling recipe family")
            full_t, slab_t, stairs_t, pillar_t, props = FAMILY_SPECS[fam]
            bs = json.loads(z.read(bsf).decode("utf-8"))
            variants = bs.get("variants", {})
            keys = tuple(sorted({p.split("=")[0] for v in variants if v for p in v.split(",")}))
            if keys == ():
                template = full_t
                shape_counts["full"] += 1
            elif keys == ("axis",):
                template = pillar_t
                shape_counts["pillar"] += 1
            elif keys == ("type",):
                template = slab_t
                shape_counts["slab"] += 1
            elif keys == ("facing", "half", "shape"):
                template = stairs_t
                shape_counts["stairs"] += 1
            else:
                raise RuntimeError(f"Unexpected blockstate properties {keys} for rechiseled:{name}")

            decl = {"template": template, "item": True, "properties": props}
            write_json_compact(DATA_DIR / "rechiseled" / "horizon" / "block" / f"{name}.json", decl)

            # Clean-room 26.4.1 item model pointer JSON (zero upstream assets copied).
            write_json_compact(
                ASSETS_DIR / "rechiseled" / "items" / f"{name}.json",
                {"model": {"type": "minecraft:model", "model": f"rechiseled:item/{name}"}},
            )
            # Clean-room English lang entry derived purely from the block ID (zero upstream strings copied).
            lang_entries[f"block.rechiseled.{name}"] = human_title(name)
            all_items.append(f"rechiseled:{name}")

        # 3. Declare chisel item & clean-room item model pointer.
        write_json_compact(
            DATA_DIR / "rechiseled" / "horizon" / "item" / "chisel.json",
            {"template": "minecraft:stick", "max_stack_size": 1},
        )
        write_json_compact(
            ASSETS_DIR / "rechiseled" / "items" / "chisel.json",
            {"model": {"type": "minecraft:model", "model": "rechiseled:item/chisel"}},
        )

        # 3b. Emit clean-room en_us.json covering all 3,627 block.rechiseled.* + item.rechiseled.chisel.
        write_json_compact(ASSETS_DIR / "rechiseled" / "lang" / "en_us.json", lang_entries)

        # 3c. Emit clean-room blocks.json atlas listing ALL referenced rechiseled:block/* and item/* sprites
        #     (upstream's blocks.json omits 13 textures referenced by fusion:model connecting blocks).
        referenced_sprites: set[str] = {"rechiseled:item/chisel"}
        for n in names:
            if n.startswith("assets/rechiseled/models/") and n.endswith(".json"):
                m = json.loads(z.read(n).decode("utf-8"))
                for v in m.get("textures", {}).values():
                    if isinstance(v, str) and v.startswith("rechiseled:") and not v.startswith("#"):
                        referenced_sprites.add(v)
        atlas_sources = [{"type": "minecraft:single", "resource": r} for r in sorted(referenced_sprites)]
        write_json_compact(
            ASSETS_DIR / "minecraft" / "atlases" / "blocks.json",
            {"sources": atlas_sources},
        )

        # 4. Declare creative tab with chisel + all 3,627 blocks.
        write_json_compact(
            DATA_DIR / "rechiseled" / "horizon" / "creative_tab" / "rechiseled.json",
            {
                "title": "Rechiseled",
                "icon": "rechiseled:chisel",
                "items": all_items,
            },
        )

        # 5. Convert chisel crafting recipe to Horizon 26.4.1 format (flat vanilla item IDs, no unresolved #c: tags).
        write_json_compact(
            DATA_DIR / "rechiseled" / "recipe" / "chisel.json",
            {
                "type": "minecraft:crafting_shaped",
                "category": "equipment",
                "pattern": [" A", "B "],
                "key": {"A": "minecraft:iron_ingot", "B": "minecraft:stick"},
                "result": {"id": "rechiseled:chisel"},
            },
        )

        # 5b. Clean-room recipe-unlock advancement in Horizon 26.4.1 format (plural "recipes", no #c: tags).
        write_json_compact(
            DATA_DIR / "rechiseled" / "advancement" / "recipes" / "misc" / "chisel.json",
            {
                "parent": "minecraft:recipes/root",
                "display": {
                    "icon": {"id": "rechiseled:chisel"},
                    "title": {"translate": "rechiseled.advancement.recipes/misc/chisel.title"},
                    "description": {"translate": "rechiseled.advancement.recipes/misc/chisel.description"},
                    "frame": "task",
                    "show_toast": False,
                    "announce_to_chat": False,
                    "hidden": False,
                },
                "criteria": {
                    "has_the_recipe": {
                        "trigger": "minecraft:recipe_unlocked",
                        "conditions": {"recipes": "rechiseled:chisel"},
                    },
                    "has_iron_ingot": {
                        "trigger": "minecraft:inventory_changed",
                        "conditions": {"items": [{"items": "minecraft:iron_ingot"}]},
                    },
                },
                "requirements": [["has_the_recipe", "has_iron_ingot"]],
                "rewards": {"recipes": ["rechiseled:chisel"]},
            },
        )

        # 6. Convert all 3,627 loot tables to Horizon 26.4.1 format.
        lt_files = sorted(
            n for n in names if n.startswith("data/rechiseled/loot_table/blocks/") and n.endswith(".json")
        )
        for ltf in lt_files:
            name = Path(ltf).stem
            raw_lt = json.loads(z.read(ltf).decode("utf-8"))
            conv = loot_26(raw_lt)
            conv.setdefault("type", "minecraft:block")
            conv.setdefault("random_sequence", f"rechiseled:blocks/{name}")
            write_json_compact(MOD_DIR / ltf, conv)

        # 7. Copy minecraft & rechiseled block tags (functional IDs only, no upstream assets).
        tag_count = 0
        for tf in sorted(names):
            if not tf.endswith(".json"):
                continue
            if (
                tf.startswith("data/minecraft/tags/block/")
                or tf.startswith("data/rechiseled/tags/block/")
                or tf.startswith("data/rechiseled/tags/item/")
            ):
                obj = json.loads(z.read(tf).decode("utf-8"))
                obj.pop("neoforge:conditions", None)
                write_json_compact(MOD_DIR / tf, obj)
                tag_count += 1

    # 8. Generate static Rust catalog `mod/src/recipes_data.rs`.
    lines: list[str] = [
        "// @generated by tools/build_content.py from Rechiseled chiseling_recipes/*.json.",
        "// Do not edit by hand.",
        "",
        "/// Raw chiseling entry: `(item_id, worth_milli)` per shape and connecting variant.",
        "#[derive(Debug, Clone, Copy)]",
        "pub struct RawEntry {",
        "    pub block: Option<(&'static str, u32)>,",
        "    pub connecting_block: Option<(&'static str, u32)>,",
        "    pub slab: Option<(&'static str, u32)>,",
        "    pub connecting_slab: Option<(&'static str, u32)>,",
        "    pub stairs: Option<(&'static str, u32)>,",
        "    pub connecting_stairs: Option<(&'static str, u32)>,",
        "}",
        "",
        "/// Raw chiseling recipe family.",
        "#[derive(Debug, Clone, Copy)]",
        "pub struct RawFamily {",
        "    pub id: &'static str,",
        "    pub title: &'static str,",
        "    pub entries: &'static [RawEntry],",
        "}",
        "",
    ]

    total_entries = 0
    for fam, entries in families_data:
        const_name = fam.upper()
        lines.append(f"const FAMILY_{const_name}: &[RawEntry] = &[")
        for e in entries:
            total_entries += 1
            b = rs_opt_item(*e["block"]) if e["block"] else "None"
            cb = rs_opt_item(*e["connecting_block"]) if e["connecting_block"] else "None"
            s = rs_opt_item(*e["slab"]) if e["slab"] else "None"
            cs = rs_opt_item(*e["connecting_slab"]) if e["connecting_slab"] else "None"
            st = rs_opt_item(*e["stairs"]) if e["stairs"] else "None"
            cst = rs_opt_item(*e["connecting_stairs"]) if e["connecting_stairs"] else "None"
            lines.append(
                f"    RawEntry {{ block: {b}, connecting_block: {cb}, slab: {s}, connecting_slab: {cs}, stairs: {st}, connecting_stairs: {cst} }},"
            )
        lines.append("];")

    lines.append("")
    lines.append("/// All 44 Rechiseled chiseling families from ATM10 Aeronautics.")
    lines.append("pub const FAMILIES: &[RawFamily] = &[")
    for fam, _ in families_data:
        const_name = fam.upper()
        lines.append(
            f'    RawFamily {{ id: "rechiseled:{fam}", title: "{human_title(fam)}", entries: FAMILY_{const_name} }},'
        )
    lines.append("];")
    lines.append("")
    (SRC_DIR / "recipes_data.rs").write_text("\n".join(lines), encoding="utf-8")

    # 9. Validate generated data invariants (no unresolved #c:/neoforge:/forge:, integer rolls, entry-level modifiers).
    for p in DATA_DIR.rglob("*.json"):
        txt = p.read_text(encoding="utf-8")
        if "#c:" in txt or "neoforge:" in txt or "forge:" in txt:
            raise RuntimeError(f"Unresolved foreign ref in {p}")
    for p in (DATA_DIR / "rechiseled" / "loot_table" / "blocks").glob("*.json"):
        lt = json.loads(p.read_text(encoding="utf-8"))
        for pool in lt.get("pools", []):
            if not isinstance(pool.get("rolls"), int):
                raise RuntimeError(f"Non-integer rolls in {p}: {pool.get('rolls')!r}")
            if "modifier" in pool:
                raise RuntimeError(f"Pool-level modifier left in {p}")
            if "bonus_rolls" in pool:
                raise RuntimeError(f"bonus_rolls left in {p}")

    print(
        f"[ARR_USE_JAR] families={len(families_data)} entries={total_entries} "
        f"blocks={len(bs_files)} shapes={shape_counts} loot_tables={len(lt_files)} "
        f"tags={tag_count} item_defs={len(all_items)} lang_keys={len(lang_entries)} "
        f"atlas_sprites={len(atlas_sources)}"
    )


if __name__ == "__main__":
    main()
