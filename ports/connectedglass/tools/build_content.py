#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content and 100% original pixel-art assets for Connected Glass.

Asset policy: CLEAN_ROOM_ORIGINAL
  - Synthesizes 68 unique 16x16 RGBA glass textures (4 distinct styles x 17 colors)
    using scaffold/cleanroom_art.py palette helpers and crisp glass shaders.
  - All 51 pane variants reuse their matching full-block PNG via vanilla
    `template_glass_pane_*` models to conserve atlas headroom.
  - Emits all 119 blockstates, block/item models, MC 26.4.1 items/*.json,
    lang/en_us.json, and assets/minecraft/atlases/blocks.json (zero [[jar]] refs).
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

from PIL import Image

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import cleanroom_art as ca
import content_converter as cc

MOD_ID = "connectedglass"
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


def make_cleanroom_glass_png(base_id: str, color: str | None) -> Image.Image:
    """Synthesize a crisp 16x16 RGBA clean-room glass texture for (base_id, color)."""
    if color is None:
        rgb = (188, 222, 232) if base_id != "tinted_borderless_glass" else (58, 42, 72)
    else:
        raw = ca.COLOR_PALETTE[color]
        if base_id == "tinted_borderless_glass":
            rgb = (max(0, int(raw[0] * 0.42 + 18)), max(0, int(raw[1] * 0.36 + 10)), max(0, int(raw[2] * 0.46 + 24)))
        else:
            rgb = raw

    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    seed = ca._hash_bytes(f"cg:{base_id}:{color or 'clear'}")
    hi = (min(255, rgb[0] + 68), min(255, rgb[1] + 68), min(255, rgb[2] + 68))
    lo = (max(0, int(rgb[0] * 0.72)), max(0, int(rgb[1] * 0.72)), max(0, int(rgb[2] * 0.72)))

    if base_id == "borderless_glass":
        body_a = 64 if color is None else 118
        for y in range(16):
            for x in range(16):
                n = int((ca._noise(seed, x, y) - 0.5) * 14)
                px[x, y] = (ca._clamp(rgb[0] + n), ca._clamp(rgb[1] + n), ca._clamp(rgb[2] + n), body_a)
        for x, y in ((2, 2), (3, 2), (2, 3), (12, 13), (13, 12)):
            px[x, y] = (*hi, min(230, body_a + 120))
    elif base_id == "clear_glass":
        body_a = 32 if color is None else 92
        frame_a = 225
        for y in range(16):
            for x in range(16):
                if x in (0, 15) or y in (0, 15):
                    c = hi if (x == 0 or y == 0) else lo
                    px[x, y] = (*c, frame_a)
                else:
                    px[x, y] = (rgb[0], rgb[1], rgb[2], body_a)
        for x, y in ((2, 3), (3, 2), (3, 3), (4, 2), (2, 4), (11, 13), (12, 12), (13, 11)):
            px[x, y] = (*hi, 210)
    elif base_id == "scratched_glass":
        body_a = 58 if color is None else 116
        frame_a = 220
        for y in range(16):
            for x in range(16):
                if x in (0, 15) or y in (0, 15):
                    c = hi if (x == 0 or y == 0) else lo
                    px[x, y] = (*c, frame_a)
                else:
                    px[x, y] = (rgb[0], rgb[1], rgb[2], body_a)
        # Subtle crisp diagonal scratch marks
        scratches = [
            (2, 4), (3, 3), (4, 2),
            (5, 8), (6, 7), (7, 6), (8, 5),
            (9, 12), (10, 11), (11, 10), (12, 9),
            (3, 11), (4, 10),
        ]
        for x, y in scratches:
            px[x, y] = (*hi, 185)
    else:  # tinted_borderless_glass
        body_a = 178 if color is None else 198
        for y in range(16):
            for x in range(16):
                diag = 1 if (x + y) in (6, 7, 22) else 0
                n = int((ca._noise(seed, x, y) - 0.5) * 16)
                c = hi if diag else (ca._clamp(rgb[0] + n), ca._clamp(rgb[1] + n), ca._clamp(rgb[2] + n))
                px[x, y] = (*c, min(230, body_a + (18 if diag else 0)))
        for x, y in ((2, 2), (3, 2), (2, 3)):
            px[x, y] = (*hi, 225)
    return img


def write_pane_assets(base_name: str, pane_name: str) -> None:
    tex = f"{MOD_ID}:block/{base_name}"
    textures = {"edge": tex, "pane": tex}
    for suffix, parent in (
        ("post", "minecraft:block/template_glass_pane_post"),
        ("side", "minecraft:block/template_glass_pane_side"),
        ("side_alt", "minecraft:block/template_glass_pane_side_alt"),
        ("noside", "minecraft:block/template_glass_pane_noside"),
        ("noside_alt", "minecraft:block/template_glass_pane_noside_alt"),
    ):
        cc.write_json(
            MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{pane_name}_{suffix}.json",
            {"parent": parent, "textures": textures},
        )
    cc.write_json(
        MOD_DIR / "assets" / MOD_ID / "blockstates" / f"{pane_name}.json",
        {
            "multipart": [
                {"apply": {"model": f"{MOD_ID}:block/{pane_name}_post"}},
                {"when": {"north": "true"}, "apply": {"model": f"{MOD_ID}:block/{pane_name}_side"}},
                {"when": {"east": "true"}, "apply": {"model": f"{MOD_ID}:block/{pane_name}_side", "y": 90}},
                {"when": {"south": "true"}, "apply": {"model": f"{MOD_ID}:block/{pane_name}_side_alt"}},
                {"when": {"west": "true"}, "apply": {"model": f"{MOD_ID}:block/{pane_name}_side_alt", "y": 90}},
                {"when": {"north": "false"}, "apply": {"model": f"{MOD_ID}:block/{pane_name}_noside"}},
                {"when": {"east": "false"}, "apply": {"model": f"{MOD_ID}:block/{pane_name}_noside_alt"}},
                {"when": {"south": "false"}, "apply": {"model": f"{MOD_ID}:block/{pane_name}_noside_alt", "y": 90}},
                {"when": {"west": "false"}, "apply": {"model": f"{MOD_ID}:block/{pane_name}_noside", "y": 270}},
            ]
        },
    )
    cc.write_json(
        MOD_DIR / "assets" / MOD_ID / "models" / "item" / f"{pane_name}.json",
        {"parent": "minecraft:item/generated", "textures": {"layer0": tex}},
    )
    cc.write_item_definition(MOD_DIR, MOD_ID, pane_name, f"{MOD_ID}:item/{pane_name}")


def build_blocks_and_items() -> tuple[list[str], dict[str, list[str]], int]:
    all_items: list[str] = []
    atlas_sprites: list[str] = []
    lang: dict[str, str] = {
        "connectedglass.item_group": "Connected Glass",
        "itemGroup.connectedglass": "Connected Glass",
        "itemGroup.connectedglass.connectedglass": "Connected Glass",
    }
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
            base_name = variant_path(base_id, color, False)
            # Synthesize one shared clean-room PNG per (type, color); panes reuse it.
            img = make_cleanroom_glass_png(base_id, color)
            ca.save_png(img, MOD_DIR / "assets" / MOD_ID / "textures" / "block" / f"{base_name}.png")
            atlas_sprites.append(f"{MOD_ID}:block/{base_name}")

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

                # Clean-room blockstate, model, and MC 26.4.1 item model definition
                if is_pane:
                    write_pane_assets(base_name, name)
                else:
                    cc.write_json(
                        MOD_DIR / "assets" / MOD_ID / "blockstates" / f"{name}.json",
                        {"variants": {"": {"model": f"{MOD_ID}:block/{name}"}}},
                    )
                    cc.write_json(
                        MOD_DIR / "assets" / MOD_ID / "models" / "block" / f"{name}.json",
                        {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD_ID}:block/{base_name}"}},
                    )
                    cc.write_json(
                        MOD_DIR / "assets" / MOD_ID / "models" / "item" / f"{name}.json",
                        {"parent": f"{MOD_ID}:block/{name}"},
                    )
                    cc.write_item_definition(MOD_DIR, MOD_ID, name, f"{MOD_ID}:block/{name}")

                lang[f"block.{MOD_ID}.{name}"] = ca.title_case_id(name)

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

    cc.write_json(MOD_DIR / "assets" / MOD_ID / "lang" / "en_us.json", lang)
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {"sources": [{"type": "minecraft:single", "resource": r} for r in sorted(atlas_sprites)]},
    )

    # Creative tab mirroring ConnectedGlass.GROUP
    cc.write_json(
        MOD_DIR / "data" / MOD_ID / "horizon" / "creative_tab" / f"{MOD_ID}.json",
        {
            "title": "connectedglass.item_group",
            "icon": f"{MOD_ID}:borderless_glass",
            "items": all_items,
        },
    )

    return all_items, tags, len(atlas_sprites)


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


def main() -> None:
    clean_generated_dirs()
    items, tags, png_count = build_blocks_and_items()
    tag_count = build_tags(tags)
    recipe_count, adv_count = build_recipes()
    print(
        f"[connectedglass CLEAN_ROOM_ORIGINAL] blocks/items={len(items)} pngs={png_count} loot_tables={len(items)} "
        f"item_defs={len(items)} recipes={recipe_count} advancements={adv_count} tags={tag_count} creative_tab=1"
    )
    assert len(items) == 119, f"expected 119 blocks/items, got {len(items)}"
    assert png_count == 68, f"expected 68 shared glass PNGs, got {png_count}"
    assert recipe_count == 301, f"expected 301 recipes, got {recipe_count}"
    assert adv_count == 301, f"expected 301 advancements, got {adv_count}"
    assert tag_count == 13, f"expected 13 tags, got {tag_count}"


if __name__ == "__main__":
    main()
