#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content for Connected Glass and wire its client-only [[jar]] layer.

Asset policy: ARR_USE_JAR
  - NEVER copies upstream textures, models, blockstates, sounds, or lang files into mod/assets/ or .hmod.
  - Wires the player's local jar via `cargo-horizon-mod horizon-mod use-jar` with client-only prefixes:
      assets/connectedglass
      assets/minecraft/atlases
    (No `data/` prefixes in `[[jar]]`, so dedicated servers and --headless runs do not require the jar.)
  - Emits 100% clean-room Horizon 26.4.1 JSON declarations:
      * 119 data/connectedglass/horizon/block/<name>.json
      *   1 data/connectedglass/horizon/creative_tab/connectedglass.json
      * 119 assets/connectedglass/items/<name>.json (26.4.1 item model pointer definitions)
      * 119 data/connectedglass/loot_table/blocks/<name>.json (26.4.1 format)
      * 301 data/connectedglass/recipe/*.json (26.4.1 flat string ingredient format; uses vanilla minecraft:<color>_dye)
      * 301 data/connectedglass/advancement/recipes/misc/*.json (26.4.1 recipe-unlock schema, plural `recipes`)
      *  12 data/c/tags/{block,item}/glass_*.json
      *   1 data/minecraft/tags/block/impermeable.json
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

MOD_ID = "connectedglass"
JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/connectedglass-1.1.14-neoforge-mc1.21.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

DYE_COLORS = [
    "white",
    "orange",
    "magenta",
    "light_blue",
    "yellow",
    "lime",
    "pink",
    "gray",
    "light_gray",
    "cyan",
    "purple",
    "blue",
    "brown",
    "green",
    "red",
    "black",
]

# (base_id, is_tinted, has_panes)
GLASS_TYPES = [
    ("borderless_glass", False, True),
    ("clear_glass", False, True),
    ("scratched_glass", False, True),
    ("tinted_borderless_glass", True, False),
]


def template_for(is_tinted: bool, color: str | None, is_pane: bool) -> str:
    if is_tinted:
        return "minecraft:tinted_glass"
    if color is None:
        return "minecraft:glass_pane" if is_pane else "minecraft:glass"
    return f"minecraft:{color}_stained_glass_pane" if is_pane else f"minecraft:{color}_stained_glass"


def variant_path(base_id: str, color: str | None, is_pane: bool) -> str:
    name = base_id
    if color is not None:
        name = f"{name}_{color}"
    if is_pane:
        name = f"{name}_pane"
    return name


def shaped_recipe(pattern: list[str], key: dict[str, str], result_id: str, count: int) -> dict:
    return {
        "type": "minecraft:crafting_shaped",
        "pattern": pattern,
        "key": key,
        "result": {
            "id": result_id,
            "count": count,
        },
    }


def clean_generated_dirs() -> None:
    """Remove previously generated clean-room directories so output stays deterministic."""
    for rel in ("data", "assets"):
        target = MOD_DIR / rel
        if target.exists():
            shutil.rmtree(target)
        target.mkdir(parents=True, exist_ok=True)


def build_blocks_and_items() -> tuple[list[str], dict[str, list[str]]]:
    all_items: list[str] = []
    tags: dict[str, list[str]] = {
        "glass_blocks": [],
        "glass_blocks/cheap": [],
        "glass_blocks/colorless": [],
        "glass_blocks/tinted": [],
        "glass_panes": [],
        "glass_panes/colorless": [],
        "impermeable": [],
    }

    for base_id, is_tinted, has_panes in GLASS_TYPES:
        colors: list[str | None] = [None, *DYE_COLORS]
        pane_flags = [False, True] if has_panes else [False]
        for color in colors:
            for is_pane in pane_flags:
                name = variant_path(base_id, color, is_pane)
                full_id = f"{MOD_ID}:{name}"
                tmpl = template_for(is_tinted, color, is_pane)

                # Horizon 26.4.1 block declaration
                cc.write_json(
                    MOD_DIR / "data" / MOD_ID / "horizon" / "block" / f"{name}.json",
                    {
                        "template": tmpl,
                        "item": True,
                        "properties": {
                            "hardness": 0.3,
                            "explosion_resistance": 0.3,
                            "sounds": "minecraft:glass",
                            "occludes": False,
                            "requires_tool": False,
                        },
                    },
                )

                # Horizon 26.4.1 item model definition pointer (did not exist in 1.21.1 jar)
                cc.write_item_definition(MOD_DIR, MOD_ID, name, f"{MOD_ID}:item/{name}")

                # Horizon 26.4.1 block loot table
                if is_tinted:
                    pool = {
                        "rolls": 1,
                        "condition": {"type": "minecraft:survives_explosion"},
                        "entries": [{"type": "minecraft:item", "name": full_id}],
                    }
                else:
                    pool = {
                        "rolls": 1,
                        "condition": "minecraft:tool/can_silk_touch",
                        "entries": [{"type": "minecraft:item", "name": full_id}],
                    }
                cc.write_json(
                    MOD_DIR / "data" / MOD_ID / "loot_table" / "blocks" / f"{name}.json",
                    {
                        "type": "minecraft:block",
                        "pools": [pool],
                        "random_sequence": f"{MOD_ID}:blocks/{name}",
                    },
                )

                all_items.append(full_id)
                if is_pane:
                    tags["glass_panes"].append(full_id)
                    if color is None:
                        tags["glass_panes/colorless"].append(full_id)
                else:
                    tags["glass_blocks"].append(full_id)
                    tags["impermeable"].append(full_id)
                    if is_tinted:
                        tags["glass_blocks/tinted"].append(full_id)
                    else:
                        tags["glass_blocks/cheap"].append(full_id)
                        if color is None:
                            tags["glass_blocks/colorless"].append(full_id)

    # Creative tab mirroring ConnectedGlass.GROUP
    cc.write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / f"{MOD_ID}.json",
        {
            "title": "connectedglass.item_group",
            "icon": f"{MOD_ID}:borderless_glass",
            "items": all_items,
        },
    )

    return all_items, tags


def build_tags(tags: dict[str, list[str]]) -> int:
    count = 0
    for key in (
        "glass_blocks",
        "glass_blocks/cheap",
        "glass_blocks/colorless",
        "glass_blocks/tinted",
        "glass_panes",
        "glass_panes/colorless",
    ):
        payload = {"replace": False, "values": tags[key]}
        cc.write_json(MOD_DIR / "data" / "c" / "tags" / "block" / f"{key}.json", payload)
        cc.write_json(MOD_DIR / "data" / "c" / "tags" / "item" / f"{key}.json", payload)
        count += 2

    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "impermeable.json",
        {"replace": False, "values": tags["impermeable"]},
    )
    count += 1
    return count


def recipe_unlock_advancement(recipe_name: str, ingredient_items: list[str]) -> dict:
    """Build a Horizon 26.4.1 recipe-unlock advancement (matches vanilla schema, plural `recipes`)."""
    recipe_id = f"{MOD_ID}:{recipe_name}"
    criteria: dict[str, dict] = {
        "has_the_recipe": {
            "trigger": "minecraft:recipe_unlocked",
            "conditions": {"recipes": recipe_id},
        }
    }
    req = ["has_the_recipe"]
    seen: set[str] = set()
    for item_id in ingredient_items:
        if item_id in seen:
            continue
        seen.add(item_id)
        crit_name = f"has_{item_id.split(':', 1)[-1]}"
        criteria[crit_name] = {
            "trigger": "minecraft:inventory_changed",
            "conditions": {"items": [{"items": item_id}]},
        }
        req.append(crit_name)
    return {
        "parent": "minecraft:recipes/root",
        "criteria": criteria,
        "requirements": [req],
        "rewards": {"recipes": [recipe_id]},
    }


def build_recipes() -> tuple[int, int]:
    recipe_dir = MOD_DIR / "data" / MOD_ID / "recipe"
    adv_dir = MOD_DIR / "data" / MOD_ID / "advancement" / "recipes" / "misc"
    count = 0
    adv_count = 0

    def emit(filename: str, data: dict) -> None:
        nonlocal count, adv_count
        # Guard against unresolved #c: tags in active recipes.
        for val in data.get("key", {}).values():
            assert not (isinstance(val, str) and val.startswith("#c:")), f"unresolved #c: tag in {filename}: {val}"
        cc.write_json(recipe_dir / f"{filename}.json", data)
        count += 1
        ingredients = list(data["key"].values())
        cc.write_json(adv_dir / f"{filename}.json", recipe_unlock_advancement(filename, ingredients))
        adv_count += 1

    # Non-tinted families cycle: vanilla -> borderless -> clear -> scratched -> vanilla
    # (both full blocks and panes, colorless and 16 dyes).
    cycle_order = ["borderless_glass", "clear_glass", "scratched_glass"]
    colors: list[str | None] = [None, *DYE_COLORS]

    for color in colors:
        for is_pane in (False, True):
            vanilla_id = template_for(False, color, is_pane)
            vanilla_name = vanilla_id.split(":", 1)[1]

            prev_id = vanilla_id
            for base_id in cycle_order:
                out_name = variant_path(base_id, color, is_pane)
                out_id = f"{MOD_ID}:{out_name}"
                # 2x2 cycling recipe (4 -> 4)
                emit(
                    f"{out_name}1",
                    shaped_recipe(["AA", "AA"], {"A": prev_id}, out_id, 4),
                )
                prev_id = out_id

            # Cycle scratched back to vanilla (4 -> 4)
            emit(
                f"vanilla_{vanilla_name}",
                shaped_recipe(["AA", "AA"], {"A": prev_id}, vanilla_id, 4),
            )

    # Tinted borderless glass cycles with vanilla tinted glass (4 -> 4)
    emit(
        "tinted_borderless_glass1",
        shaped_recipe(["AA", "AA"], {"A": "minecraft:tinted_glass"}, f"{MOD_ID}:tinted_borderless_glass", 4),
    )
    emit(
        "vanilla_tinted_glass",
        shaped_recipe(["AA", "AA"], {"A": f"{MOD_ID}:tinted_borderless_glass"}, "minecraft:tinted_glass", 4),
    )

    # Dye recipes: 8 colorless + 1 vanilla minecraft:<color>_dye -> 8 colored (all 4 families, plus panes).
    # Uses vanilla dye items directly (matching vanilla red_stained_glass.json) because Horizon 26.4.1
    # does not ship #c:dyes/<color> item tags.
    for base_id, _is_tinted, has_panes in GLASS_TYPES:
        pane_flags = [False, True] if has_panes else [False]
        for is_pane in pane_flags:
            src_name = variant_path(base_id, None, is_pane)
            src_id = f"{MOD_ID}:{src_name}"
            for color in DYE_COLORS:
                out_name = variant_path(base_id, color, is_pane)
                out_id = f"{MOD_ID}:{out_name}"
                emit(
                    f"{out_name}2",
                    shaped_recipe(
                        ["AAA", "ABA", "AAA"],
                        {"A": src_id, "B": f"minecraft:{color}_dye"},
                        out_id,
                        8,
                    ),
                )

    # Glass block -> pane recipes (6 -> 16) for the 3 pane-having families
    for base_id, _is_tinted, has_panes in GLASS_TYPES:
        if not has_panes:
            continue
        for color in colors:
            block_name = variant_path(base_id, color, False)
            pane_name = variant_path(base_id, color, True)
            emit(
                f"{pane_name}3",
                shaped_recipe(["AAA", "AAA"], {"A": f"{MOD_ID}:{block_name}"}, f"{MOD_ID}:{pane_name}", 16),
            )

    return count, adv_count


def wire_arr_use_jar() -> None:
    """Wire client-only passive asset layer from the player's local jar (zero bytes copied into .hmod)."""
    if not JAR_PATH.exists():
        print(f"[ARR] Source jar not found at {JAR_PATH}; leaving existing [[jar]] declaration unchanged.")
        return
    cc.stage_use_jar(
        MOD_DIR,
        JAR_PATH,
        take_prefixes=[
            "assets/connectedglass",
            "assets/minecraft/atlases",
        ],
    )
    print(f"[ARR] Wired client-only [[jar]] layer for {JAR_PATH.name}")


def main() -> None:
    clean_generated_dirs()
    items, tags = build_blocks_and_items()
    tag_count = build_tags(tags)
    recipe_count, adv_count = build_recipes()
    wire_arr_use_jar()
    print(
        f"[connectedglass] generated blocks/items={len(items)} loot_tables={len(items)} "
        f"item_defs={len(items)} recipes={recipe_count} advancements={adv_count} tags={tag_count} creative_tab=1"
    )
    assert len(items) == 119, f"expected 119 blocks/items, got {len(items)}"
    assert recipe_count == 301, f"expected 301 recipes, got {recipe_count}"
    assert adv_count == 301, f"expected 301 advancements, got {adv_count}"
    assert tag_count == 13, f"expected 13 tags, got {tag_count}"


if __name__ == "__main__":
    main()
