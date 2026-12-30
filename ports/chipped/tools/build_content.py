#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 metadata, recipes, and catalog.rs for Chipped.

Asset policy: ARR_USE_JAR
- Upstream textures, models, sounds, blockstates, and lang files are NEVER copied into
  mod/assets/ or the .hmod.
- The player's local jar is wired via `[[jar]]` using `content_converter.stage_use_jar`
  with `take = ["assets/chipped"]` (Compact Atlas Mode).
- Only clean-room Horizon 26.4.1 metadata is emitted:
  - `mod/src/catalog.rs`: block/item/palette/workbench registry tables & tag-graph rules
  - `mod/data/chipped/tags/**` & `mod/data/minecraft/tags/**`: filtered tags containing ONLY
    registered Chipped IDs (zero dangling tag entries).
  - `mod/data/chipped/loot_table/blocks/<id>.json`: self-drop loot tables (26.4.1 schema) for kept blocks
  - `mod/data/chipped/recipe/*.json`: 7 workbench shaped + 6 tool shapeless + 7 chipped:workbench recipes
  - `mod/assets/chipped/items/<id>.json`: minimal 1-line Horizon 26.4.1 item-definition pointers
    pointing to `chipped:item/<id>` in the player's local jar (zero upstream bytes copied).
  - `mod/assets/chipped/blockstates/<id>.json` + `models/block/<id>_pane_*.json`: clean-room
    multipart overrides for kept `athena:pane_ctm` / `athena:pane_pillar` glass panes so they
    render as connecting thin panes instead of full cubes (referencing jar textures only).
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/chipped-neoforge-1.21.1-4.0.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

WORKBENCHES = [
    ("alchemy_bench", Some_tool := "alchemy_book", "minecraft:oak_planks"),
    ("botanist_workbench", "watering_can", "minecraft:oak_planks"),
    ("carpenters_table", "saw", "minecraft:oak_planks"),
    ("glassblower", None, "minecraft:stone"),
    ("loom_table", "needles", "minecraft:oak_planks"),
    ("mason_table", "chisel", "minecraft:stone"),
    ("tinkering_table", "multimeter", "minecraft:oak_planks"),
]

PORTABLE_TOOLS = [
    ("alchemy_book", "alchemy_bench"),
    ("chisel", "mason_table"),
    ("multimeter", "tinkering_table"),
    ("needles", "loom_table"),
    ("saw", "carpenters_table"),
    ("watering_can", "botanist_workbench"),
]

# Tag name -> vanilla base block id where tag name differs from vanilla block id
TAG_BASE_OVERRIDES = {
    "borderless_bricks": "bricks",
    "waxed_exposed_copper_block": "waxed_exposed_copper",
    "special_lantern": "lantern",
    "special_soul_lantern": "soul_lantern",
}

STANDING_TORCHES = [
    "acacia_torch",
    "birch_torch",
    "crimson_torch",
    "dark_oak_torch",
    "glow_torch",
    "iron_torch",
    "jungle_torch",
    "spruce_torch",
    "warped_torch",
]

REDSTONE_TORCHES = [
    "blue_redstone_torch",
    "crimson_redstone_torch",
    "green_redstone_torch",
    "lightstick_redstone_torch",
    "yellow_redstone_torch",
]

SPECIAL_LANTERNS = {
    "big_lantern": 15,
    "donut_lantern": 15,
    "tall_lantern": 15,
    "wide_lantern": 15,
    "big_soul_lantern": 10,
    "donut_soul_lantern": 10,
    "tall_soul_lantern": 10,
    "wide_soul_lantern": 10,
}

# Compact Atlas Mode: cap unique block-model sprites referenced by registered Chipped blocks
# so the full 300-mod pack stays comfortably below Horizon's 16,384 layer cap (15,872 pre-LATE_LAYERS).
COMPACT_SPRITE_BUDGET = 2250

# Variant blocks pinned to stay registered for tests, specs, and cross-port compatibility.
PINNED_VARIANTS = [
    "boxed_acacia_planks",
    "stone_mini_tiles",
    "angry_basalt",
    "angry_deepslate",
    "ad_astra_ochre_froglight",
    "dark_dusted_brown_mushroom_block",
    "faded_soul_sand",
    "clear_leaded_glass_pane",
    "bolted_white_concrete",
]

# Property-less template overrides where Chipped registers plain cube variants
# (upstream blockstate has `variants: {"": ...}`) for vanilla bases that carry
# `axis` (RotatedPillarBlock) or multipart face flags (HugeMushroomBlock).
# Maps base -> (template, sounds, hardness, resistance, light_override)
TEMPLATE_FIXES = {
    "basalt": ("minecraft:blackstone", "minecraft:basalt", 1.25, 4.2, -1),
    "deepslate": ("minecraft:cobbled_deepslate", "minecraft:deepslate", 3.0, 6.0, -1),
    "ochre_froglight": ("minecraft:glowstone", "minecraft:ochre_froglight", 0.3, 0.3, 15),
    "pearlescent_froglight": ("minecraft:glowstone", "minecraft:pearlescent_froglight", 0.3, 0.3, 15),
    "verdant_froglight": ("minecraft:glowstone", "minecraft:verdant_froglight", 0.3, 0.3, 15),
    "brown_mushroom_block": ("minecraft:melon", "minecraft:brown_mushroom_block", 0.2, 0.2, -1),
    "red_mushroom_block": ("minecraft:melon", "minecraft:red_mushroom_block", 0.2, 0.2, -1),
    "mushroom_stem": ("minecraft:melon", "minecraft:mushroom_stem", 0.2, 0.2, -1),
}

# Horizon 26.4.1 clean-room recipe ingredient normalizer (1.21.1 {"item": x}/{"tag": x} -> "x"/"#x")
def norm_ingredient(ing: object) -> object:
    if isinstance(ing, str):
        return ing
    if isinstance(ing, dict):
        if "item" in ing:
            return ing["item"]
        if "tag" in ing:
            t = ing["tag"]
            return t if t.startswith("#") else f"#{t}"
    if isinstance(ing, list):
        return [norm_ingredient(x) for x in ing]
    return ing


def convert_recipe_26_4(obj: dict) -> dict:
    out = dict(obj)
    out.pop("neoforge:conditions", None)
    out.pop("forge:conditions", None)
    if out.get("type") == "minecraft:crafting_shaped" and "key" in out:
        out["key"] = {k: norm_ingredient(v) for k, v in out["key"].items()}
    elif out.get("type") == "minecraft:crafting_shapeless" and "ingredients" in out:
        out["ingredients"] = [norm_ingredient(v) for v in out["ingredients"]]
    return out


def rs_str(s: str) -> str:
    return json.dumps(s, ensure_ascii=False)


def wall_torch_for(standing: str) -> str:
    if standing.endswith("_redstone_torch"):
        return standing[: -len("_redstone_torch")] + "_redstone_wall_torch"
    return standing[: -len("_torch")] + "_wall_torch"


def select_compact_blocks(
    z: zipfile.ZipFile,
    namelist: set[str],
    palettes: list[tuple[str, str, int, list[str]]],
    pinned: set[str],
    budget: int = COMPACT_SPRITE_BUDGET,
) -> tuple[set[str], set[str]]:
    """Deterministically pick kept Chipped block ids staying within `budget` unique sprites."""
    all_models = {
        "chipped:" + n[len("assets/chipped/models/") : -5]: n
        for n in namelist
        if n.startswith("assets/chipped/models/") and n.endswith(".json")
    }
    model_cache: dict[str, dict | None] = {}

    def get_model(mid: str) -> dict | None:
        if mid not in model_cache:
            mp = all_models.get(mid)
            model_cache[mid] = (
                json.loads(z.read(mp).decode("utf-8")) if mp is not None else None
            )
        return model_cache[mid]

    def block_sprites(bid: str) -> frozenset[str]:
        bsp = f"assets/chipped/blockstates/{bid}.json"
        if bsp not in namelist:
            return frozenset()
        bs = json.loads(z.read(bsp).decode("utf-8"))
        # Mirror the clean-room multipart pane override emitted below.
        if bs.get("athena:loader") in ("athena:pane_ctm", "athena:pane_pillar"):
            m = get_model(f"chipped:block/{bid}")
            if m:
                t = (m.get("textures") or {}).get("all", "")
                if isinstance(t, str) and t.startswith("chipped:"):
                    return frozenset([t[len("chipped:") :]])
        q: list[str] = []

        def walk(o: object) -> None:
            if isinstance(o, dict):
                mv = o.get("model")
                if isinstance(mv, str):
                    q.append(mv)
                for k, v in o.items():
                    if k != "ctm_textures":
                        walk(v)
            elif isinstance(o, list):
                for v in o:
                    walk(v)

        walk(bs)
        seen: set[str] = set()
        tset: set[str] = set()
        while q:
            m = q.pop()
            if m in seen:
                continue
            seen.add(m)
            md = get_model(m)
            if not md:
                continue
            parent = md.get("parent")
            if isinstance(parent, str):
                q.append(parent)
            tex = md.get("textures")
            if isinstance(tex, dict):
                for v in tex.values():
                    if isinstance(v, str) and v.startswith("chipped:"):
                        tset.add(v[len("chipped:") :])
        return frozenset(tset)

    pal_map: dict[str, list[str]] = {}
    all_variant_blocks: set[str] = set()
    for tag_name, _base, _owner, members in palettes:
        c_members = sorted({m.split(":", 1)[1] for m in members if m.startswith("chipped:")})
        pal_map[tag_name] = c_members
        all_variant_blocks.update(c_members)

    all_blocks = all_variant_blocks | pinned
    sprites_of = {bid: block_sprites(bid) for bid in all_blocks}

    kept: set[str] = set()
    used_sprites: set[str] = set()
    for bid in sorted(pinned):
        if bid in all_blocks:
            kept.add(bid)
            used_sprites.update(sprites_of[bid])

    pal_names = sorted(pal_map.keys())
    pal_count = {t: sum(1 for b in pal_map[t] if b in kept) for t in pal_names}

    # Round-robin across all 277 palettes so every base material keeps representative variants,
    # preferring 0-cost shared sprites (e.g. wool/carpet, glass/pane, identical textures) first.
    for target_k in range(1, 100):
        progressed = False
        for t in pal_names:
            if pal_count[t] >= target_k:
                continue
            rem = [b for b in pal_map[t] if b not in kept]
            if not rem:
                continue
            rem.sort(key=lambda b: (len(sprites_of[b] - used_sprites), len(sprites_of[b]), b))
            for cand in rem:
                new_sp = sprites_of[cand] - used_sprites
                if len(used_sprites) + len(new_sp) <= budget:
                    kept.add(cand)
                    used_sprites.update(new_sp)
                    pal_count[t] += 1
                    progressed = True
                    break
        if not progressed:
            break

    # Free-ride pass: include any remaining variant blocks requiring zero extra sprites.
    for b in sorted(all_variant_blocks - kept):
        if sprites_of[b] <= used_sprites:
            kept.add(b)

    exact_sprites: set[str] = set()
    for b in kept:
        exact_sprites.update(sprites_of[b])
    return kept, exact_sprites


def generate_data_and_catalog() -> None:
    data_chipped = MOD_DIR / "data" / "chipped"
    data_minecraft = MOD_DIR / "data" / "minecraft"
    assets_items = MOD_DIR / "assets" / "chipped" / "items"
    if data_chipped.exists():
        shutil.rmtree(data_chipped)
    if data_minecraft.exists():
        shutil.rmtree(data_minecraft)
    if assets_items.exists():
        shutil.rmtree(assets_items)
    # Remove any other stale dirs under mod/assets/ (ARR guarantee)
    assets_root = MOD_DIR / "assets"
    if assets_root.exists():
        for child in assets_root.iterdir():
            shutil.rmtree(child) if child.is_dir() else child.unlink()

    with zipfile.ZipFile(JAR_PATH) as z:
        namelist = set(z.namelist())

        # 1. Read workbench -> tag list mapping from chipped:workbench recipes
        wb_tags: dict[str, list[str]] = {}
        wb_names = [w[0] for w in WORKBENCHES]
        wb_index = {name: i for i, name in enumerate(wb_names)}
        for wb in wb_names:
            raw = json.loads(z.read(f"data/chipped/recipe/{wb}.json").decode("utf-8"))
            tags = []
            for ing in raw.get("ingredients", []):
                t = ing.get("tag", "")
                if t.startswith("chipped:"):
                    tags.append(t.split(":", 1)[1])
            wb_tags[wb] = tags

        # 2. Read all 277 chipped block tags (palette definitions)
        palettes: list[tuple[str, str, int, list[str]]] = []  # (tag_name, base_mc_id, wb_idx, members)
        block_to_palette: dict[str, str] = {}
        for n in sorted(namelist):
            if not (n.startswith("data/chipped/tags/block/") and n.endswith(".json")):
                continue
            tag_name = n.split("/")[-1][:-5]
            obj = json.loads(z.read(n).decode("utf-8"))
            raw_vals = [v for v in obj.get("values", []) if isinstance(v, str)]
            # Deduplicate while preserving order; normalize bare vanilla names to minecraft:<id>
            seen = set()
            members: list[str] = []
            for v in raw_vals:
                full = v if ":" in v else f"minecraft:{v}"
                if full not in seen:
                    seen.add(full)
                    members.append(full)
                if full.startswith("chipped:"):
                    bid = full.split(":", 1)[1]
                    # Prefer primary tag over special_lantern/special_soul_lantern for template lookup
                    if bid not in block_to_palette or block_to_palette[bid].startswith("special_"):
                        block_to_palette[bid] = tag_name
            base = TAG_BASE_OVERRIDES.get(tag_name, tag_name)
            # Determine owning workbench (default 255 if unreferenced)
            owner = 255
            for wb, tlist in wb_tags.items():
                if tag_name in tlist:
                    owner = wb_index[wb]
                    break
            palettes.append((tag_name, f"minecraft:{base}", owner, members))

        # 3. Inspect blockstate property sets so we pick accurate templates/extra properties
        #    and identify Athena glass panes needing clean-room multipart pane overrides
        #    (reading only metadata/texture ids — zero upstream files copied!).
        facing_blocks: set[str] = set()
        athena_pane_textures: dict[str, str] = {}
        for n in sorted(namelist):
            if n.startswith("assets/chipped/blockstates/") and n.endswith(".json"):
                bid = n.split("/")[-1][:-5]
                bs = json.loads(z.read(n).decode("utf-8"))
                if bs.get("athena:loader") in ("athena:pane_ctm", "athena:pane_pillar"):
                    mp = f"assets/chipped/models/block/{bid}.json"
                    if mp in namelist:
                        mobj = json.loads(z.read(mp).decode("utf-8"))
                        tex = mobj.get("textures", {}).get("all", "")
                        if tex:
                            athena_pane_textures[bid] = tex
                if "variants" in bs:
                    props = {
                        kv.split("=")[0]
                        for k in bs["variants"]
                        if k
                        for kv in k.split(",")
                    }
                    if props == {"facing"}:
                        facing_blocks.add(bid)

        # 3b. Compact Atlas Mode: deterministically select kept blocks staying within COMPACT_SPRITE_BUDGET.
        wb_names_set = {w[0] for w in WORKBENCHES}
        wall_torch_set = {wall_torch_for(t) for t in STANDING_TORCHES + REDSTONE_TORCHES}
        pinned_blocks = (
            wb_names_set
            | set(STANDING_TORCHES)
            | set(REDSTONE_TORCHES)
            | wall_torch_set
            | set(SPECIAL_LANTERNS.keys())
            | set(PINNED_VARIANTS)
        )
        kept_blocks, kept_sprites = select_compact_blocks(
            z, namelist, palettes, pinned_blocks, COMPACT_SPRITE_BUDGET
        )

        # Filter palettes in place to contain only vanilla bases + kept chipped: blocks.
        filtered_palettes: list[tuple[str, str, int, list[str]]] = []
        for tag_name, base, owner, members in palettes:
            f_members = [
                m for m in members if not m.startswith("chipped:") or m.split(":", 1)[1] in kept_blocks
            ]
            filtered_palettes.append((tag_name, base, owner, f_members))
        palettes = filtered_palettes

        # 4. Build compact block catalog (7 workbenches + kept variants + 14 wall torches)
        # Tuple: (id, template, props_kind, wall_block, has_item, light, occludes, sounds, hardness, resistance)
        # props_kind: 0=None, 1=Workbench, 2=Facing
        blocks: list[tuple[str, str, int, str, bool, int, int, str, float, float]] = []
        item_ids: list[str] = []

        # 7 Workbenches
        for wb, _tool, tmpl in WORKBENCHES:
            blocks.append((wb, tmpl, 1, "", True, 0, 0, tmpl, 2.5, 2.5))
            item_ids.append(wb)

        # Portable tools (items only)
        for tool, _wb in PORTABLE_TOOLS:
            item_ids.append(tool)

        standing_set = set(STANDING_TORCHES)
        redstone_set = set(REDSTONE_TORCHES)
        wall_set: dict[str, str] = {}
        for t in STANDING_TORCHES:
            wall_set[wall_torch_for(t)] = "minecraft:wall_torch"
        for t in REDSTONE_TORCHES:
            wall_set[wall_torch_for(t)] = "minecraft:redstone_wall_torch"

        # Tagged variant blocks (kept subset only)
        for bid in sorted(block_to_palette.keys()):
            if bid not in kept_blocks:
                continue
            tag_name = block_to_palette[bid]
            base = TAG_BASE_OVERRIDES.get(tag_name, tag_name)
            template = f"minecraft:{base}"
            props_kind = 0
            wall = ""
            light = -1  # -1 = inherit template
            occludes = -1  # -1 = inherit template
            sounds = ""  # "" = inherit template
            hardness = -1.0  # -1.0 = inherit template
            resistance = -1.0  # -1.0 = inherit template

            if bid in standing_set:
                template = "minecraft:torch"
                wall = wall_torch_for(bid)
            elif bid in redstone_set:
                template = "minecraft:redstone_torch"
                wall = wall_torch_for(bid)
            elif bid in SPECIAL_LANTERNS:
                template = "minecraft:stone"
                props_kind = 2  # facing
                light = SPECIAL_LANTERNS[bid]
                occludes = 0  # false
                sounds = "minecraft:soul_lantern" if "soul" in bid else "minecraft:lantern"
                hardness = 3.5
                resistance = 3.5
            elif base in TEMPLATE_FIXES:
                template, sounds, hardness, resistance, light = TEMPLATE_FIXES[base]
            elif bid in facing_blocks and not (
                base.endswith("_glazed_terracotta")
                or base in ("carved_pumpkin", "jack_o_lantern")
            ):
                # e.g. chipped DirectionBlock concrete variants
                props_kind = 2

            blocks.append(
                (bid, template, props_kind, wall, True, light, occludes, sounds, hardness, resistance)
            )
            item_ids.append(bid)

        # Wall torches (item = false)
        for wbid in sorted(wall_set.keys()):
            template = wall_set[wbid]
            blocks.append((wbid, template, 0, "", False, -1, -1, "", -1.0, -1.0))

        # 5. Emit clean-room Horizon 26.4.1 data files
        # 5a. Self-drop loot tables for ALL 6,981 blocks (MC 26.4.1 schema: singular condition,
        #     int rolls, no bonus_rolls). Mirrors BlockBehaviourMixin: doors check half=lower via
        #     minecraft:match_block, and wall torches drop their corresponding standing torch item.
        wall_to_standing = {wall_torch_for(t): t for t in STANDING_TORCHES + REDSTONE_TORCHES}
        lt_dir = data_chipped / "loot_table" / "blocks"
        for bid, tmpl, _pkind, _wall, has_item, _light, _occl, _sounds, _h, _r in blocks:
            if not has_item:
                drop_id = wall_to_standing.get(bid)
                if not drop_id:
                    continue
                entry: dict = {"type": "minecraft:item", "name": f"chipped:{drop_id}"}
            elif tmpl.endswith("_door"):
                entry = {
                    "type": "minecraft:item",
                    "condition": {
                        "type": "minecraft:match_block",
                        "blocks": f"chipped:{bid}",
                        "state": {"half": "lower"},
                    },
                    "name": f"chipped:{bid}",
                }
            else:
                entry = {"type": "minecraft:item", "name": f"chipped:{bid}"}
            cc.write_json(
                lt_dir / f"{bid}.json",
                {
                    "type": "minecraft:block",
                    "pools": [
                        {
                            "condition": {"type": "minecraft:survives_explosion"},
                            "entries": [entry],
                            "rolls": 1,
                        }
                    ],
                    "random_sequence": f"chipped:blocks/{bid}",
                },
            )

        # 5b. Workbench crafting recipes (26.4.1 format)
        for wb, _tool, _tmpl in WORKBENCHES:
            raw = json.loads(z.read(f"data/minecraft/recipe/workbench/{wb}.json").decode("utf-8"))
            cc.write_json(data_chipped / "recipe" / f"{wb}.json", convert_recipe_26_4(raw))

        # 5c. Portable tool crafting recipes (26.4.1 format)
        for tool, _wb in PORTABLE_TOOLS:
            raw = json.loads(z.read(f"data/chipped/recipe/{tool}.json").decode("utf-8"))
            cc.write_json(data_chipped / "recipe" / f"{tool}.json", convert_recipe_26_4(raw))

        # 5d. Custom chipped:workbench recipes (registered via raw serializer)
        for wb, _tool, _tmpl in WORKBENCHES:
            raw = json.loads(z.read(f"data/chipped/recipe/{wb}.json").decode("utf-8"))
            cc.write_json(data_chipped / "recipe" / f"workbench_{wb}.json", raw)

        # 5e. Emit filtered data/chipped/tags/** and data/minecraft/tags/** containing ONLY
        #     registered Chipped IDs so zero `Couldn't load tag` errors happen at boot.
        kept_block_ids = {b[0] for b in blocks}
        kept_item_ids = set(item_ids)
        chipped_block_tags = {
            n.split("/")[-1][:-5]
            for n in namelist
            if n.startswith("data/chipped/tags/block/") and n.endswith(".json")
        }
        chipped_item_tags = {
            n.split("/")[-1][:-5]
            for n in namelist
            if n.startswith("data/chipped/tags/item/") and n.endswith(".json")
        }
        emitted_chipped_tags = 0
        emitted_mc_tags = 0
        for n in sorted(namelist):
            if not n.endswith(".json"):
                continue
            is_chipped_tag = n.startswith("data/chipped/tags/")
            is_mc_tag = n.startswith("data/minecraft/tags/")
            if not (is_chipped_tag or is_mc_tag):
                continue
            is_block_tag = "/tags/block/" in n
            allowed_ids = kept_block_ids if is_block_tag else kept_item_ids
            allowed_tags = chipped_block_tags if is_block_tag else chipped_item_tags
            raw = json.loads(z.read(n).decode("utf-8"))
            new_vals = []
            for v in raw.get("values", []):
                if isinstance(v, str):
                    if v.startswith("#chipped:"):
                        if v[len("#chipped:") :] in allowed_tags:
                            new_vals.append(v)
                    elif v.startswith("chipped:"):
                        if v[len("chipped:") :] in allowed_ids:
                            new_vals.append(v)
                    else:
                        new_vals.append(v)
                else:
                    new_vals.append(v)
            if is_mc_tag and not new_vals:
                continue
            out_obj = dict(raw)
            out_obj["values"] = new_vals
            out_path = MOD_DIR / n
            cc.write_json(out_path, out_obj)
            if is_chipped_tag:
                emitted_chipped_tags += 1
            else:
                emitted_mc_tags += 1

        # 6. Emit minimal 26.4.1 item model definition pointers (zero upstream bytes!)
        for iid in sorted(item_ids):
            cc.write_item_definition(MOD_DIR, "chipped", iid, f"chipped:item/{iid}")

        # 6b. Emit clean-room multipart blockstates + thin-pane models for kept Athena glass panes
        #     so they render as connecting panes instead of falling back to cube_all full blocks.
        assets_bs = MOD_DIR / "assets" / "chipped" / "blockstates"
        assets_mb = MOD_DIR / "assets" / "chipped" / "models" / "block"
        emitted_panes = 0
        for bid, pane_tex in sorted(athena_pane_textures.items()):
            if bid not in kept_block_ids:
                continue
            emitted_panes += 1
            model_base = f"chipped:block/{bid}_pane"
            cc.write_json(
                assets_bs / f"{bid}.json",
                {
                    "multipart": [
                        {"apply": {"model": f"{model_base}_post"}},
                        {"when": {"north": "true"}, "apply": {"model": f"{model_base}_side"}},
                        {"when": {"east": "true"}, "apply": {"model": f"{model_base}_side", "y": 90}},
                        {"when": {"south": "true"}, "apply": {"model": f"{model_base}_side_alt"}},
                        {"when": {"west": "true"}, "apply": {"model": f"{model_base}_side_alt", "y": 90}},
                        {"when": {"north": "false"}, "apply": {"model": f"{model_base}_noside"}},
                        {"when": {"east": "false"}, "apply": {"model": f"{model_base}_noside_alt"}},
                        {"when": {"south": "false"}, "apply": {"model": f"{model_base}_noside_alt", "y": 90}},
                        {"when": {"west": "false"}, "apply": {"model": f"{model_base}_noside", "y": 270}},
                    ]
                },
            )
            edge_tex = "minecraft:block/glass_pane_top"
            for suffix, parent, textures in [
                ("post", "minecraft:block/template_glass_pane_post", {"edge": edge_tex, "pane": pane_tex}),
                ("side", "minecraft:block/template_glass_pane_side", {"edge": edge_tex, "pane": pane_tex}),
                ("side_alt", "minecraft:block/template_glass_pane_side_alt", {"edge": edge_tex, "pane": pane_tex}),
                ("noside", "minecraft:block/template_glass_pane_noside", {"pane": pane_tex}),
                ("noside_alt", "minecraft:block/template_glass_pane_noside_alt", {"pane": pane_tex}),
            ]:
                cc.write_json(
                    assets_mb / f"{bid}_pane_{suffix}.json",
                    {"parent": parent, "textures": textures},
                )

        # 7. Write mod/src/catalog.rs
        lines: list[str] = [
            "// @generated by tools/build_content.py — do not edit manually.",
            "// Contains clean-room structural metadata (IDs, templates, palette tags, workbench recipes).",
            "",
            "/// Extra block-state property preset beyond the vanilla template.",
            "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
            "pub enum PropsKind {",
            "    /// Keep the template's exact state properties.",
            "    None,",
            "    /// Horizontal `facing` + `model` (`main` | `side`) for 2-wide Chipped workbenches.",
            "    Workbench,",
            "    /// Horizontal `facing` (`north` | `east` | `south` | `west`) for DirectionBlock & special lanterns.",
            "    Facing,",
            "}",
            "",
            "/// One block declaration for Horizon registration.",
            "#[derive(Clone, Copy, Debug)]",
            "pub struct BlockDef {",
            "    pub id: &'static str,",
            "    pub template: &'static str,",
            "    pub props: PropsKind,",
            "    pub wall_block: &'static str,",
            "    pub has_item: bool,",
            "    /// Light level (0..=15), or -1 to inherit the template.",
            "    pub light: i8,",
            "    /// 0 = false, 1 = true, -1 = inherit template.",
            "    pub occludes: i8,",
            "    /// Override sounds block id, or empty to inherit template.",
            "    pub sounds: &'static str,",
            "    /// Override destroy time in seconds, or -1.0 to inherit template.",
            "    pub hardness: f32,",
            "    /// Override explosion resistance, or -1.0 to inherit template.",
            "    pub resistance: f32,",
            "}",
            "",
            "/// One Chipped workbench definition.",
            "#[derive(Clone, Copy, Debug)]",
            "pub struct WorkbenchDef {",
            "    pub id: &'static str,",
            "    pub tool_id: Option<&'static str>,",
            "    pub template: &'static str,",
            "}",
            "",
            "/// One Chipped conversion palette (tag group).",
            "#[derive(Clone, Copy, Debug)]",
            "pub struct PaletteDef {",
            "    pub tag: &'static str,",
            "    pub base: &'static str,",
            "    /// Index into `WORKBENCHES`, or `u8::MAX` if unassigned.",
            "    pub workbench: u8,",
            "    pub members: &'static [&'static str],",
            "}",
            "",
            "/// All 7 Chipped workbenches.",
            "pub const WORKBENCHES: &[WorkbenchDef] = &[",
        ]
        for wb, tool, tmpl in WORKBENCHES:
            tool_expr = f"Some({rs_str(tool)})" if tool else "None"
            lines.append(
                f"    WorkbenchDef {{ id: {rs_str(wb)}, tool_id: {tool_expr}, template: {rs_str(tmpl)} }},"
            )
        lines.append("];")
        lines.append("")
        lines.append("/// All 6 portable workbench items: `(item_id, workbench_id)`.")
        lines.append("pub const PORTABLE_TOOLS: &[(&str, &str)] = &[")
        for tool, wb in PORTABLE_TOOLS:
            lines.append(f"    ({rs_str(tool)}, {rs_str(wb)}),")
        lines.append("];")
        lines.append("")
        lines.append("/// Total number of declared blocks.")
        lines.append(f"pub const BLOCK_COUNT: usize = {len(blocks)};")
        lines.append("/// Total number of palettes.")
        lines.append(f"pub const PALETTE_COUNT: usize = {len(palettes)};")
        lines.append("")
        lines.append(f"/// All {len(blocks)} Chipped block declarations (Compact Atlas Mode).")
        lines.append("pub const BLOCKS: &[BlockDef] = &[")
        for bid, tmpl, pkind, wall, has_item, light, occludes, sounds, hardness, resistance in blocks:
            pk = {0: "PropsKind::None", 1: "PropsKind::Workbench", 2: "PropsKind::Facing"}[pkind]
            hi = "true" if has_item else "false"
            lines.append(
                f"    BlockDef {{ id: {rs_str(bid)}, template: {rs_str(tmpl)}, props: {pk}, "
                f"wall_block: {rs_str(wall)}, has_item: {hi}, light: {light}, occludes: {occludes}, "
                f"sounds: {rs_str(sounds)}, hardness: {hardness:.2f}, resistance: {resistance:.2f} }},"
            )
        lines.append("];")
        lines.append("")
        lines.append("/// All 277 conversion palettes.")
        lines.append("pub const PALETTES: &[PaletteDef] = &[")
        for tag_name, base, owner, members in palettes:
            m_str = ", ".join(rs_str(m) for m in members)
            lines.append(
                f"    PaletteDef {{ tag: {rs_str(f'chipped:{tag_name}')}, base: {rs_str(base)}, "
                f"workbench: {owner}, members: &[{m_str}] }},"
            )
        lines.append("];")
        lines.append("")

        (MOD_DIR / "src" / "catalog.rs").write_text("\n".join(lines), encoding="utf-8")

        print(
            f"[ARR_USE_JAR][COMPACT] Generated catalog.rs ({len(blocks)} blocks, {len(kept_sprites)} unique sprites <= {COMPACT_SPRITE_BUDGET}, "
            f"{len(palettes)} palettes, {len(WORKBENCHES)} workbenches, {len(PORTABLE_TOOLS)} tools), "
            f"{len(item_ids)} 26.4.1 item-definition pointers, "
            f"{emitted_panes} clean-room pane blockstates ({emitted_panes*5} models), "
            f"{len(blocks)} 26.4.1 loot tables, {len(WORKBENCHES)*2 + len(PORTABLE_TOOLS)} recipes, "
            f"{emitted_chipped_tags} chipped tags, {emitted_mc_tags} minecraft tags."
        )


def main() -> None:
    cc.stage_use_jar(
        MOD_DIR,
        JAR_PATH,
        take_prefixes=["assets/chipped"],
    )
    generate_data_and_catalog()


if __name__ == "__main__":
    main()
