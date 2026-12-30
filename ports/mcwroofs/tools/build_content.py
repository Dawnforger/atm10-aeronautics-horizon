#!/usr/bin/env python3
"""Generate clean-room Rust catalog and MC 26.4.1 item model pointers for Macaw's Roofs.

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Upstream assets/data are wired via [[jar]] in horizon-mod.toml (`cargo horizon-mod use-jar`).
- Reads BlockInit/ItemInit bytecode strictly for structural registry metadata (block IDs,
  roof archetypes, numeric hardness/resistance/map_color, fuel flag, sound block mapping).
"""
from __future__ import annotations

import json
import re
import shutil
import subprocess
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mcw-roofs-2.3.2-mc1.21.1neoforge.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
CATALOG_RS = MOD_DIR / "src" / "catalog.rs"
ITEMS_DIR = MOD_DIR / "assets" / "mcwroofs" / "items"
BLOCKSTATES_DIR = MOD_DIR / "assets" / "mcwroofs" / "blockstates"
ATLAS_FILE = MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json"
RECIPE_DIR = MOD_DIR / "data" / "mcwroofs" / "recipe"
ADVANCEMENT_DIR = MOD_DIR / "data" / "mcwroofs" / "advancement"
TAKE_PREFIXES = [
    "assets/mcwroofs",
    "data/mcwroofs/loot_table",
    "data/minecraft/tags/block/mineable",
]

# Standard Minecraft MapColor numeric IDs (0..61).
MAP_COLORS = {
    "NONE": 0,
    "GRASS": 1,
    "SAND": 2,
    "WOOL": 3,
    "FIRE": 4,
    "ICE": 5,
    "METAL": 6,
    "PLANT": 7,
    "SNOW": 8,
    "CLAY": 9,
    "DIRT": 10,
    "STONE": 11,
    "WATER": 12,
    "WOOD": 13,
    "QUARTZ": 14,
    "COLOR_ORANGE": 15,
    "COLOR_MAGENTA": 16,
    "COLOR_LIGHT_BLUE": 17,
    "COLOR_YELLOW": 18,
    "COLOR_LIGHT_GREEN": 19,
    "COLOR_PINK": 20,
    "COLOR_GRAY": 21,
    "COLOR_LIGHT_GRAY": 22,
    "COLOR_CYAN": 23,
    "COLOR_PURPLE": 24,
    "COLOR_BLUE": 25,
    "COLOR_BROWN": 26,
    "COLOR_GREEN": 27,
    "COLOR_RED": 28,
    "COLOR_BLACK": 29,
    "GOLD": 30,
    "DIAMOND": 31,
    "LAPIS": 32,
    "EMERALD": 33,
    "PODZOL": 34,
    "NETHER": 35,
    "TERRACOTTA_WHITE": 36,
    "TERRACOTTA_ORANGE": 37,
    "TERRACOTTA_MAGENTA": 38,
    "TERRACOTTA_LIGHT_BLUE": 39,
    "TERRACOTTA_YELLOW": 40,
    "TERRACOTTA_LIGHT_GREEN": 41,
    "TERRACOTTA_PINK": 42,
    "TERRACOTTA_GRAY": 43,
    "TERRACOTTA_LIGHT_GRAY": 44,
    "TERRACOTTA_CYAN": 45,
    "TERRACOTTA_PURPLE": 46,
    "TERRACOTTA_BLUE": 47,
    "TERRACOTTA_BROWN": 48,
    "TERRACOTTA_GREEN": 49,
    "TERRACOTTA_RED": 50,
    "TERRACOTTA_BLACK": 51,
    "CRIMSON_NYLIUM": 52,
    "CRIMSON_STEM": 53,
    "CRIMSON_HYPHAE": 54,
    "WARPED_NYLIUM": 55,
    "WARPED_STEM": 56,
    "WARPED_HYPHAE": 57,
    "WARPED_WART_BLOCK": 58,
    "DEEPSLATE": 59,
    "RAW_IRON": 60,
    "GLOW_LICHEN": 61,
}

# Real vanilla block IDs (never sound-group names) for Horizon `properties.sounds`.
SOUND_BLOCKS = {
    "WOOD": "minecraft:oak_planks",
    "CHERRY_WOOD": "minecraft:cherry_planks",
    "BAMBOO_WOOD": "minecraft:bamboo_planks",
    "STONE": "minecraft:stone",
    "GRASS": "minecraft:grass_block",
    "WOOL": "minecraft:white_wool",
    "METAL": "minecraft:iron_block",
}

KIND_MAP = {
    "BaseRoof": "BaseRoof",
    "Lower": "Lower",
    "Steep": "Steep",
    "SteepRoof": "SteepRoof",
    "RoofGlass": "RoofGlass",
    "RoofTopNew": "RoofTopNew",
    "AwningBlock": "Awning",
    "RainGutter": "RainGutter",
    "GutterTall": "GutterTall",
    "Block": "FullBlock",
    "SlabBlock": "Slab",
}


def parse_bootstrap_lambdas(javap_out: str) -> dict[int, str]:
    bm_map: dict[int, str] = {}
    cur = None
    for line in javap_out.split("BootstrapMethods:")[1].splitlines():
        m = re.match(r"\s*(\d+):\s+#\d+", line)
        if m:
            cur = int(m.group(1))
        elif cur is not None and "lambda$static$" in line:
            lm = re.search(r"(lambda\$static\$\d+)", line)
            if lm:
                bm_map[cur] = lm.group(1)
    return bm_map


def parse_registrations(javap_out: str, bm_map: dict[int, str]) -> list[tuple[str, str]]:
    clinit = javap_out.split("static {};")[1].split("BootstrapMethods:")[0]
    lines = clinit.splitlines()
    regs: list[tuple[str, str]] = []
    for i, line in enumerate(lines):
        m = re.search(r"String ([a-z0-9_]+)\s*$", line)
        if m and i + 1 < len(lines):
            bm = re.search(r"InvokeDynamic #(\d+):get:", lines[i + 1])
            if bm:
                regs.append((m.group(1), bm_map[int(bm.group(1))]))
    return regs


def parse_fuel_items() -> set[str]:
    out = subprocess.check_output(
        ["javap", "-cp", str(JAR_PATH), "-c", "-p", "-v", "com.mcwroofs.kikoz.init.ItemInit"],
        text=True,
    )
    bm_map = parse_bootstrap_lambdas(out)
    regs = parse_registrations(out, bm_map)
    fuel_lambdas: set[str] = set()
    for m in re.finditer(
        r"private static net\.minecraft\.world\.item\.Item (lambda\$static\$\d+)\(\);(.*?)(?=\n  (?:private|public|static)|\n\})",
        out,
        re.S,
    ):
        if "FuelItemBlock" in m.group(2):
            fuel_lambdas.add(m.group(1))
    return {name for name, lid in regs if lid in fuel_lambdas}


def parse_blocks(fuel_items: set[str]) -> list[dict]:
    out = subprocess.check_output(
        ["javap", "-cp", str(JAR_PATH), "-c", "-p", "-v", "com.mcwroofs.kikoz.init.BlockInit"],
        text=True,
    )
    bm_map = parse_bootstrap_lambdas(out)
    regs = parse_registrations(out, bm_map)

    lambdas: dict[str, dict] = {}
    for m in re.finditer(
        r"private static net\.minecraft\.world\.level\.block\.Block (lambda\$static\$\d+)\(\);(.*?)(?=\n  (?:private|public|static)|\n\})",
        out,
        re.S,
    ):
        lname, body = m.group(1), m.group(2)
        cls_m = re.search(r"new\s+#\d+\s+// class ([^\s]+)", body)
        cls = cls_m.group(1).split("/")[-1] if cls_m else "Block"
        mc_m = re.search(r"MapColor\.([A-Z0-9_]+)", body)
        mc_name = mc_m.group(1) if mc_m else None
        snd_m = re.search(r"SoundType\.([A-Z0-9_]+)", body)
        snd_name = snd_m.group(1) if snd_m else None
        req_tool = "requiresCorrectToolForDrops" in body
        floats: list[float] = []
        for ln in body.splitlines():
            fm = re.search(r"// float ([0-9.eE+-]+)f", ln)
            if fm:
                floats.append(float(fm.group(1)))
            elif "fconst_0" in ln:
                floats.append(0.0)
            elif "fconst_1" in ln:
                floats.append(1.0)
            elif "fconst_2" in ln:
                floats.append(2.0)
            elif "strength:(FF)" in ln or "strength:(F)" in ln:
                break
        hardness = floats[0] if len(floats) >= 1 else 1.5
        resistance = floats[1] if len(floats) >= 2 else hardness
        lambdas[lname] = {
            "cls": cls,
            "map_color": mc_name,
            "sound": snd_name,
            "hardness": hardness,
            "resistance": resistance,
            "requires_tool": req_tool,
        }

    blocks: list[dict] = []
    for name, lid in regs:
        meta = lambdas[lid]
        snd_name = meta["sound"]
        if snd_name is None:
            # Infer real block sound for attic roofs missing explicit SoundType in BlockInit.
            if "cherry" in name:
                snd_block = "minecraft:cherry_planks"
            elif "bamboo" in name:
                snd_block = "minecraft:bamboo_planks"
            elif "grass" in name:
                snd_block = "minecraft:grass_block"
            elif name in fuel_items:
                snd_block = "minecraft:oak_planks"
            else:
                snd_block = "minecraft:stone"
        else:
            snd_block = SOUND_BLOCKS[snd_name]

        mc_name = meta["map_color"]
        map_color = MAP_COLORS[mc_name] if mc_name else None
        blocks.append(
            {
                "id": name,
                "kind": KIND_MAP[meta["cls"]],
                "sound": snd_block,
                "hardness": meta["hardness"],
                "resistance": meta["resistance"],
                "requires_tool": meta["requires_tool"],
                "map_color": map_color,
                "is_fuel": name in fuel_items,
            }
        )
    return blocks


def rust_opt_u8(val: int | None) -> str:
    return f"Some({val})" if val is not None else "None"


def write_catalog_rs(blocks: list[dict]) -> None:
    lines = [
        "// @generated by tools/build_content.py from BlockInit/ItemInit metadata.",
        "// Contains ONLY clean-room structural metadata (IDs, roof kinds, numeric properties).",
        "// Zero upstream assets, textures, models, sounds, or lang strings.",
        "",
        "use crate::rules::{BlockSpec, RoofKind};",
        "",
        "/// Standalone (non-block) items registered by Macaw's Roofs.",
        'pub const STANDALONE_ITEMS: &[&str] = &["roofing_hammer", "rain_gutter"];',
        "",
        f"/// All {len(blocks)} blocks declared by Macaw's Roofs in upstream registration order.",
        "pub const BLOCKS: &[BlockSpec] = &[",
    ]
    for b in blocks:
        lines.append(
            "    BlockSpec { "
            f'id: "{b["id"]}", '
            f'kind: RoofKind::{b["kind"]}, '
            f'sound_block: "{b["sound"]}", '
            f'hardness: {b["hardness"]:.1f}, '
            f'resistance: {b["resistance"]:.1f}, '
            f'requires_tool: {"true" if b["requires_tool"] else "false"}, '
            f'map_color: {rust_opt_u8(b["map_color"])}, '
            f'is_fuel: {"true" if b["is_fuel"] else "false"} '
            "},"
        )
    lines.extend(["];", ""])
    CATALOG_RS.write_text("\n".join(lines), encoding="utf-8")


def write_clean_item_definitions(blocks: list[dict]) -> int:
    # Remove stale files under items/ only; never touch any other asset folder.
    if ITEMS_DIR.exists():
        for p in ITEMS_DIR.glob("*.json"):
            p.unlink()
    item_ids = ["roofing_hammer", "rain_gutter"] + [b["id"] for b in blocks]
    for item_id in item_ids:
        cc.write_item_definition(MOD_DIR, "mcwroofs", item_id)
    return len(item_ids)


def ensure_use_jar() -> None:
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    if "[[jar]]" not in manifest:
        cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)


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


def write_recipes_26_4_1() -> int:
    """Emit all 607 MC 26.4.1 flat-string recipes into `mod/data/mcwroofs/recipe/`."""
    if RECIPE_DIR.exists():
        shutil.rmtree(RECIPE_DIR)
    RECIPE_DIR.mkdir(parents=True, exist_ok=True)
    count = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/mcwroofs/recipe/") or not name.endswith(".json"):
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
            rel = name[len("data/mcwroofs/recipe/"):]
            cc.write_json(RECIPE_DIR / rel, out)
            count += 1
    return count


def write_advancements_26_4_1(recipe_ids: set[str]) -> int:
    """Emit all 42 MC 26.4.1 recipe advancements, fixing upstream `gutters.json` typos."""
    if ADVANCEMENT_DIR.exists():
        shutil.rmtree(ADVANCEMENT_DIR)
    ADVANCEMENT_DIR.mkdir(parents=True, exist_ok=True)
    count = 0
    with zipfile.ZipFile(JAR_PATH) as z:
        for name in sorted(z.namelist()):
            if not name.startswith("data/mcwroofs/advancement/") or not name.endswith(".json"):
                continue
            obj = json.loads(z.read(name).decode("utf-8"))
            # Fix upstream typo in gutters.json: `mcwroofs:rain_gutter` -> `mcwroofs:gutter`
            # and second duplicate `mcwroofs:gutter_base` -> `mcwroofs:gutter_middle`.
            rewards = obj.get("rewards", {})
            if "recipes" in rewards and isinstance(rewards["recipes"], list):
                fixed: list[str] = []
                seen_base = False
                for rid in rewards["recipes"]:
                    if rid == "mcwroofs:rain_gutter":
                        rid = "mcwroofs:gutter"
                    elif rid == "mcwroofs:gutter_base":
                        if seen_base:
                            rid = "mcwroofs:gutter_middle"
                        seen_base = True
                    if rid in recipe_ids and rid not in fixed:
                        fixed.append(rid)
                rewards["recipes"] = fixed
                obj["rewards"] = rewards
            # Normalize MC 1.21.1 `"items": ["id"]` singleton list to MC 26.4.1 `"items": "id"`.
            for crit in obj.get("criteria", {}).values():
                if crit.get("trigger") == "minecraft:inventory_changed":
                    cond = crit.get("conditions", {})
                    for it in cond.get("items", []):
                        if isinstance(it.get("items"), list) and len(it["items"]) == 1:
                            it["items"] = it["items"][0]
            rel = name[len("data/mcwroofs/advancement/"):]
            cc.write_json(ADVANCEMENT_DIR / rel, obj)
            count += 1
    return count


def write_expanded_gutter_middle_blockstates(blocks: list[dict]) -> int:
    """Emit clean-room full-key blockstates for all 17 `GutterTall` blocks.

    Upstream `gutter_middle*.json` omits `water` or `above` on some variant keys;
    explicitly expanding all 32 `(above, below, facing, water)` tuples prevents
    partial-key matching failures in Horizon.
    """
    if BLOCKSTATES_DIR.exists():
        shutil.rmtree(BLOCKSTATES_DIR)
    BLOCKSTATES_DIR.mkdir(parents=True, exist_ok=True)
    y_rot = {"east": None, "south": 90, "west": 180, "north": 270}
    count = 0
    for b in blocks:
        if b["kind"] != "GutterTall":
            continue
        bid = b["id"]
        # `gutter_middle` -> suffix `base`; `gutter_middle_<color>` -> suffix `<color>`.
        suffix = "base" if bid == "gutter_middle" else bid.removeprefix("gutter_middle_")
        mid_model = (
            "mcwroofs:block/gutter/gutter_middle"
            if suffix == "base"
            else f"mcwroofs:block/gutter/gutter_middle_{suffix}"
        )
        variants: dict[str, dict[str, object]] = {}
        for above in (False, True):
            for below in (False, True):
                for facing in ("east", "north", "south", "west"):
                    for water in (False, True):
                        if above and below:
                            model = mid_model
                        elif not below:
                            model = (
                                f"mcwroofs:block/gutter/gutter_bot_{suffix}0"
                                if water
                                else f"mcwroofs:block/gutter/gutter_bot_{suffix}"
                            )
                        else:
                            model = (
                                f"mcwroofs:block/gutter/gutter_top_{suffix}"
                                if water
                                else f"mcwroofs:block/gutter/gutter_top_{suffix}0"
                            )
                        entry: dict[str, object] = {"model": model}
                        rot = y_rot[facing]
                        if rot is not None:
                            entry["y"] = rot
                        key = (
                            f"above={'true' if above else 'false'},"
                            f"below={'true' if below else 'false'},"
                            f"facing={facing},"
                            f"water={'true' if water else 'false'}"
                        )
                        variants[key] = entry
        cc.write_json(BLOCKSTATES_DIR / f"{bid}.json", {"variants": variants})
        count += 1
    return count


def write_blocks_atlas() -> int:
    """List every referenced non-GUI `mcwroofs:*` texture in `assets/minecraft/atlases/blocks.json`."""
    refs: set[str] = set()
    with zipfile.ZipFile(JAR_PATH) as z:
        available = {
            f"mcwroofs:{n[len('assets/mcwroofs/textures/'):-4]}"
            for n in z.namelist()
            if n.startswith("assets/mcwroofs/textures/") and n.endswith(".png")
        }
        for n in z.namelist():
            if not n.startswith("assets/mcwroofs/models/") or not n.endswith(".json"):
                continue
            obj = json.loads(z.read(n).decode("utf-8"))
            for val in obj.get("textures", {}).values():
                if isinstance(val, str) and val.startswith("mcwroofs:") and val in available:
                    refs.add(val)
    sources = [{"type": "minecraft:single", "resource": r} for r in sorted(refs)]
    cc.write_json(ATLAS_FILE, {"sources": sources})
    return len(sources)


def main() -> None:
    ensure_use_jar()
    fuel_items = parse_fuel_items()
    blocks = parse_blocks(fuel_items)
    write_catalog_rs(blocks)
    item_defs = write_clean_item_definitions(blocks)
    recipes = write_recipes_26_4_1()
    recipe_ids = {f"mcwroofs:{p.stem}" for p in RECIPE_DIR.glob("*.json")}
    advs = write_advancements_26_4_1(recipe_ids)
    gutter_bs = write_expanded_gutter_middle_blockstates(blocks)
    atlas_entries = write_blocks_atlas()
    print(
        f"[ARR_USE_JAR] generated catalog.rs ({len(blocks)} blocks, {len(fuel_items)} fuel items), "
        f"{item_defs} item defs, {recipes} flat recipes, {advs} advancements, "
        f"{gutter_bs} expanded gutter_middle blockstates, and {atlas_entries} atlas sources "
        f"(0 upstream textures/models/sounds/lang copied)."
    )


if __name__ == "__main__":
    main()
