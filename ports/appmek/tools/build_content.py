#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content declarations for Applied Mekanistics (`appmek`).

Asset policy: ARR_USE_JAR
- Upstream textures, models, sounds, and lang files are NOT copied into `mod/assets/` or `.hmod`.
- Client-side upstream assets are wired via `[[jar]]` in `mod/horizon-mod.toml` (`use-jar`,
  taking only `assets/appmek` and `assets/ae2/screens/terminals/portable_chemical_cell.json`).
- Clean-room standalone item models (`assets/appmek/models/item/standalone_*.json`) replace
  upstream parent/layer references to absent `ae2:*` assets so standalone Horizon renders
  every item cleanly using only `appmek:*` textures from the verified `[[jar]]` layer.
- A minimal `assets/minecraft/atlases/blocks.json` registers `appmek:part/p2p_tunnel_chemical`
  so the P2P tunnel texture is stitched into the blocks atlas.
- Cross-mod recipes and recipe-unlock advancements referencing `ae2:*` / `#c:ingots/osmium`
  are emitted as Rust constants in `mod/src/gated_data.rs` and injected via
  `Hooks::data_pack_files` only when `ae2` (and `mekanism` for `chemical_cell_housing`) are loaded.
"""
from __future__ import annotations

import json
import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/Applied-Mekanistics-1.6.3.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

TIERS = ["1k", "4k", "16k", "64k", "256k"]

ITEM_SPECS: list[tuple[str, str, int]] = [
    ("chemical_cell_housing", "minecraft:iron_ingot", 64),
    *[(f"chemical_storage_cell_{tier}", "minecraft:paper", 1) for tier in TIERS],
    *[(f"portable_chemical_cell_{tier}", "minecraft:paper", 1) for tier in TIERS],
    ("chemical_p2p_tunnel", "minecraft:paper", 64),
]

P2P_ATTUNEMENT_TANKS = [
    "mekanism:basic_chemical_tank",
    "mekanism:advanced_chemical_tank",
    "mekanism:elite_chemical_tank",
    "mekanism:ultimate_chemical_tank",
    "mekanism:creative_chemical_tank",
]


def clean_generated() -> None:
    for sub in ("data", "assets"):
        p = MOD_DIR / sub
        if p.exists():
            shutil.rmtree(p)


def write_items_and_bridges() -> int:
    count = 0
    models_dir = MOD_DIR / "assets" / "appmek" / "models" / "item"

    for item_id, template, max_stack in ITEM_SPECS:
        decl: dict[str, object] = {"template": template}
        if max_stack != 64:
            decl["max_stack_size"] = max_stack
        cc.write_json(MOD_DIR / "data" / "appmek" / "horizon" / "item" / f"{item_id}.json", decl)

        if item_id == "chemical_cell_housing":
            # Upstream model only uses appmek:item/chemical_cell_housing (no ae2 refs).
            cc.write_item_definition(MOD_DIR, "appmek", item_id, f"appmek:item/{item_id}")
        elif item_id.startswith("chemical_storage_cell_"):
            # Clean-room standalone model dropping missing ae2:item/storage_cell_led layer.
            standalone_name = f"standalone_{item_id}"
            cc.write_json(
                models_dir / f"{standalone_name}.json",
                {
                    "parent": "minecraft:item/generated",
                    "textures": {
                        "layer0": f"appmek:item/{item_id}",
                    },
                },
            )
            cc.write_item_definition(MOD_DIR, "appmek", item_id, f"appmek:item/{standalone_name}")
        elif item_id.startswith("portable_chemical_cell_"):
            # Clean-room standalone model dropping missing ae2:item/portable_cell_{led,screen} layers.
            standalone_name = f"standalone_{item_id}"
            cc.write_json(
                models_dir / f"{standalone_name}.json",
                {
                    "parent": "minecraft:item/generated",
                    "textures": {
                        "layer0": "appmek:item/portable_chemical_cell_housing",
                        "layer1": f"appmek:item/{item_id}",
                    },
                },
            )
            cc.write_item_definition(MOD_DIR, "appmek", item_id, f"appmek:item/{standalone_name}")
        elif item_id == "chemical_p2p_tunnel":
            # Clean-room standalone model replacing missing ae2:item/p2p_tunnel_base parent.
            standalone_name = f"standalone_{item_id}"
            cc.write_json(
                models_dir / f"{standalone_name}.json",
                {
                    "parent": "minecraft:item/generated",
                    "textures": {
                        "layer0": "appmek:part/p2p_tunnel_chemical",
                    },
                },
            )
            cc.write_item_definition(MOD_DIR, "appmek", item_id, f"appmek:item/{standalone_name}")
        count += 1

    # Stitch appmek:part/p2p_tunnel_chemical into the blocks atlas so the standalone
    # chemical_p2p_tunnel item model always resolves its sprite.
    cc.write_json(
        MOD_DIR / "assets" / "minecraft" / "atlases" / "blocks.json",
        {
            "sources": [
                {
                    "type": "minecraft:single",
                    "resource": "appmek:part/p2p_tunnel_chemical",
                }
            ]
        },
    )
    return count


def write_creative_tab() -> None:
    # Matches upstream AMItems.lambda$static$0(): icon is appmek:chemical_storage_cell_64k.
    cc.write_json(
        MOD_DIR / "data" / "appmek" / "horizon" / "creative_tab" / "appmek.json",
        {
            "title": "text.appmek.creative_tab",
            "icon": "appmek:chemical_storage_cell_64k",
            "items": [f"appmek:{item_id}" for item_id, _, _ in ITEM_SPECS],
        },
    )


def write_tags() -> None:
    cc.write_json(
        MOD_DIR / "data" / "appmek" / "tags" / "item" / "p2p_attunements" / "chemical_p2p_tunnel.json",
        {
            "values": [
                {"id": tank, "required": False}
                for tank in P2P_ATTUNEMENT_TANKS
            ]
        },
    )


def build_gated_data_entries() -> list[tuple[str, str, dict[str, object]]]:
    """Return `(gate, overlay_path, json_payload)` entries for `Hooks::data_pack_files`.

    Gates:
    - `"ae2_and_mekanism"`: requires both `ae2` and `mekanism` loaded.
    - `"ae2"`: requires `ae2` loaded.
    """
    entries: list[tuple[str, str, dict[str, object]]] = []

    def add_recipe_and_adv(
        gate: str,
        name: str,
        recipe: dict[str, object],
        criterion_name: str,
        trigger_item: str,
    ) -> None:
        recipe_id = f"appmek:{name}"
        entries.append((gate, f"recipe/{recipe_id}", recipe))
        entries.append(
            (
                gate,
                f"advancement/appmek:recipes/misc/{name}",
                {
                    "parent": "minecraft:recipes/root",
                    "criteria": {
                        criterion_name: {
                            "conditions": {
                                "items": [{"items": trigger_item}],
                            },
                            "trigger": "minecraft:inventory_changed",
                        },
                        "has_the_recipe": {
                            "conditions": {
                                "recipe": recipe_id,
                            },
                            "trigger": "minecraft:recipe_unlocked",
                        },
                    },
                    "requirements": [["has_the_recipe", criterion_name]],
                    "rewards": {"recipes": [recipe_id]},
                },
            )
        )

    add_recipe_and_adv(
        "ae2_and_mekanism",
        "chemical_cell_housing",
        {
            "type": "minecraft:crafting_shaped",
            "category": "misc",
            "key": {
                "O": "#c:ingots/osmium",
                "Q": "ae2:quartz_glass",
                "R": "#c:dusts/redstone",
            },
            "pattern": ["QRQ", "R R", "OOO"],
            "result": {"count": 1, "id": "appmek:chemical_cell_housing"},
        },
        "has_dusts/redstone",
        "#c:dusts/redstone",
    )

    for tier in TIERS:
        add_recipe_and_adv(
            "ae2",
            f"chemical_storage_cell_{tier}",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [
                    "appmek:chemical_cell_housing",
                    f"ae2:cell_component_{tier}",
                ],
                "result": {"count": 1, "id": f"appmek:chemical_storage_cell_{tier}"},
            },
            "has_chemical_cell_housing",
            "appmek:chemical_cell_housing",
        )
        add_recipe_and_adv(
            "ae2",
            f"portable_chemical_cell_{tier}",
            {
                "type": "minecraft:crafting_shapeless",
                "category": "misc",
                "ingredients": [
                    "ae2:chest",
                    f"ae2:cell_component_{tier}",
                    "ae2:energy_cell",
                    "appmek:chemical_cell_housing",
                ],
                "result": {"count": 1, "id": f"appmek:portable_chemical_cell_{tier}"},
            },
            "has_chemical_cell_housing",
            "appmek:chemical_cell_housing",
        )

    return entries


def rust_raw_string(text: str) -> str:
    hashes = "#"
    while f'"{hashes}' in text:
        hashes += "#"
    return f'r{hashes}"{text}"{hashes}'


def write_gated_data_rs(entries: list[tuple[str, str, dict[str, object]]]) -> tuple[int, int]:
    recipes = sum(1 for _, p, _ in entries if p.startswith("recipe/"))
    advs = sum(1 for _, p, _ in entries if p.startswith("advancement/"))

    lines = [
        "//! Generated by `tools/build_content.py` — do not edit by hand.",
        "//!",
        "//! Cross-mod recipes and recipe-unlock advancements referencing `ae2` / `mekanism`.",
        "//! Injected via `Hooks::data_pack_files` only when their dependency mods are loaded,",
        "//! so standalone Horizon produces zero invalid data file errors.",
        "",
        "/// Required dependency gate for a data pack overlay entry.",
        "#[derive(Clone, Copy, Debug, PartialEq, Eq)]",
        "pub enum Gate {",
        "    /// Requires `ae2` to be loaded.",
        "    Ae2,",
        "    /// Requires both `ae2` and `mekanism` to be loaded.",
        "    Ae2AndMekanism,",
        "}",
        "",
        "/// Generated gated data pack entries `(gate, overlay_path, json)`.",
        "pub const GATED_ENTRIES: &[(Gate, &str, &str)] = &[",
    ]
    for gate, path, payload in entries:
        variant = "Gate::Ae2AndMekanism" if gate == "ae2_and_mekanism" else "Gate::Ae2"
        rendered = json.dumps(payload, separators=(",", ":"), sort_keys=True)
        lines.append(f'    ({variant}, "{path}", {rust_raw_string(rendered)}),')
    lines.extend(
        [
            "];",
            "",
            "/// Return overlay `(path, bytes)` entries enabled by the currently loaded mods.",
            "pub fn collect_gated_files(has_ae2: bool, has_mekanism: bool) -> Vec<(String, Vec<u8>)> {",
            "    if !has_ae2 {",
            "        return Vec::new();",
            "    }",
            "    GATED_ENTRIES",
            "        .iter()",
            "        .filter(|(gate, _, _)| match gate {",
            "            Gate::Ae2 => true,",
            "            Gate::Ae2AndMekanism => has_mekanism,",
            "        })",
            "        .map(|(_, path, json)| ((*path).to_string(), json.as_bytes().to_vec()))",
            "        .collect()",
            "}",
            "",
        ]
    )
    out = MOD_DIR / "src" / "gated_data.rs"
    out.write_text("\n".join(lines), encoding="utf-8")
    return recipes, advs


def main() -> None:
    clean_generated()
    items = write_items_and_bridges()
    write_creative_tab()
    write_tags()
    entries = build_gated_data_entries()
    recipes, advs = write_gated_data_rs(entries)
    # Keep ARR policy strict: verify jar exists only for reporting; [[jar]] is already wired
    # in mod/horizon-mod.toml via `cargo-horizon-mod horizon-mod use-jar`.
    manifest = (MOD_DIR / "horizon-mod.toml").read_text(encoding="utf-8")
    jar_wired = "[[jar]]" in manifest
    print(
        f"[ARR_USE_JAR] items={items} standalone_models=11 creative_tabs=1 tags=1 "
        f"gated_recipes={recipes} gated_advancements={advs} jar_wired={jar_wired} "
        f"source={JAR_PATH.name}"
    )


if __name__ == "__main__":
    main()
