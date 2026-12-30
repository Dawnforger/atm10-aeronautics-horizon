#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 metadata, recipes, and catalog.rs for Chipped.

Asset policy: ARR_USE_JAR
- Upstream textures, models, sounds, blockstates, and lang files are NEVER copied into
  mod/assets/ or the .hmod.
- The player's local jar is wired via `[[jar]]` using `content_converter.stage_use_jar`
  with `take = ["assets/chipped", "data/chipped/tags", "data/minecraft/tags"]`.
- Only clean-room Horizon 26.4.1 metadata is emitted:
  - `mod/src/catalog.rs`: block/item/palette/workbench registry tables & tag-graph rules
  - `mod/data/chipped/loot_table/blocks/<wb>.json`: 7 workbench self-drop loot tables (26.4.1 schema)
  - `mod/data/chipped/recipe/*.json`: 7 workbench shaped + 6 tool shapeless + 7 chipped:workbench recipes
  - `mod/assets/chipped/items/<id>.json`: minimal 1-line Horizon 26.4.1 item-definition pointers
    pointing to `chipped:item/<id>` in the player's local jar (zero upstream bytes copied).
  - `mod/assets/chipped/blockstates/<id>.json` + `models/block/<id>_pane_*.json`: clean-room
    multipart overrides for the 110 `athena:pane_ctm` / `athena:pane_pillar` glass panes so they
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


def generate_data_and_catalog() -> None:
    data_chipped = MOD_DIR / "data" / "chipped"
    assets_items = MOD_DIR / "assets" / "chipped" / "items"
    if data_chipped.exists():
        shutil.rmtree(data_chipped)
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

        # 4. Build full block catalog (7 workbenches + 6,960 variants + 14 wall torches = 6,981)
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

        # Tagged variant blocks
        for bid in sorted(block_to_palette.keys()):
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

        # 6. Emit minimal 26.4.1 item model definition pointers (zero upstream bytes!)
        for iid in sorted(item_ids):
            cc.write_item_definition(MOD_DIR, "chipped", iid, f"chipped:item/{iid}")

        # 6b. Emit clean-room multipart blockstates + thin-pane models for the 110 Athena glass panes
        #     so they render as connecting panes instead of falling back to cube_all full blocks.
        assets_bs = MOD_DIR / "assets" / "chipped" / "blockstates"
        assets_mb = MOD_DIR / "assets" / "chipped" / "models" / "block"
        for bid, pane_tex in sorted(athena_pane_textures.items()):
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
        lines.append("/// All 6,981 Chipped block declarations.")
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
            f"[ARR_USE_JAR] Generated catalog.rs ({len(blocks)} blocks, {len(palettes)} palettes, "
            f"{len(WORKBENCHES)} workbenches, {len(PORTABLE_TOOLS)} tools), "
            f"{len(item_ids)} 26.4.1 item-definition pointers, "
            f"{len(athena_pane_textures)} clean-room pane blockstates ({len(athena_pane_textures)*5} models), "
            f"{len(blocks)} 26.4.1 loot tables, {len(WORKBENCHES)*2 + len(PORTABLE_TOOLS)} recipes."
        )


def main() -> None:
    cc.stage_use_jar(
        MOD_DIR,
        JAR_PATH,
        take_prefixes=["assets/chipped", "data/chipped/tags", "data/minecraft/tags"],
    )
    generate_data_and_catalog()


if __name__ == "__main__":
    main()
