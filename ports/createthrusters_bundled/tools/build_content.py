#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 content data for Create Gadgets & Gizmos Bundled.

Asset policy: ARR_USE_JAR
IMPORTANT:
  - ZERO upstream assets (textures, models, sounds, shaders, ponder, lang) are copied.
  - ZERO upstream data files are copied verbatim.
  - All block/item declarations, loot tables, tags, and recipes below are clean-room
    Horizon 26.4.1 JSON authored strictly under `createthrusters_bundled` (plus
    vanilla `minecraft:tags/block/mineable/pickaxe.json` / `needs_iron_tool.json`).
  - Note: the upstream outer jar `gadgets-and-gizmos-bundled-2.0-pre-release-4.jar` is a
    JarJar wrapper containing nested jars under `META-INF/jarjar/`, so `use-jar --take`
    cannot expose nested `assets/createthrusters` directly. All blocks and items use
    vanilla template references so rendering, collision, and sounds work out of the box.
"""
from __future__ import annotations

import json
import shutil
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "createthrusters_bundled"

# Clean-room block declarations:
# (id, template, hardness, resistance, sounds_block_id, requires_tool, occludes, needs_iron, mass)
BLOCKS: list[tuple[str, str, float, float, str, bool, bool, bool, float]] = [
    # Propulsion
    ("thruster", "minecraft:blast_furnace", 3.5, 6.0, "minecraft:iron_block", True, True, True, 1.0),
    ("rcs_thruster", "minecraft:dispenser", 3.0, 5.0, "minecraft:iron_block", True, False, True, 0.5),
    ("creative_rcs_thruster", "minecraft:dispenser", 50.0, 1200.0, "minecraft:netherite_block", True, False, True, 0.5),
    ("fuel_oxidizer", "minecraft:furnace", 3.5, 6.0, "minecraft:iron_block", True, True, True, 1.0),
    # Bearings & Kinetics
    ("thruster_bearing", "minecraft:piston", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.5),
    ("aileron_bearing", "minecraft:piston", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.5),
    ("vector_bearing", "minecraft:piston", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.5),
    ("bidirectional_gearbox", "minecraft:observer", 2.5, 4.0, "minecraft:oak_planks", True, True, False, 0.5),
    ("variable_transmission", "minecraft:observer", 2.5, 4.0, "minecraft:oak_planks", True, True, False, 0.5),
    ("bi_directional_gearshift", "minecraft:repeater", 2.5, 4.0, "minecraft:oak_planks", True, True, False, 0.5),
    ("ratchet_cogwheel", "minecraft:iron_block", 2.0, 3.0, "minecraft:oak_planks", True, False, False, 0.25),
    ("large_ratchet_cogwheel", "minecraft:iron_block", 2.0, 3.0, "minecraft:oak_planks", True, False, False, 0.5),
    ("scissor_piston", "minecraft:sticky_piston", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.75),
    ("scissor_piston_arm", "minecraft:iron_bars", 2.5, 4.0, "minecraft:iron_block", True, False, False, 0.25),
    ("scissor_piston_link", "minecraft:iron_block", 2.5, 4.0, "minecraft:iron_block", True, True, False, 0.25),
    # Power & Storage
    ("alternator", "minecraft:copper_block", 3.5, 6.0, "minecraft:copper_block", True, True, True, 1.0),
    ("industrial_motor", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", True, True, True, 1.0),
    ("smart_battery", "minecraft:copper_block", 4.0, 7.0, "minecraft:copper_block", True, True, True, 1.5),
    ("smart_tank", "minecraft:glass", 2.5, 4.0, "minecraft:copper_block", True, False, False, 0.75),
    ("smart_vault", "minecraft:iron_block", 4.0, 8.0, "minecraft:iron_block", True, True, True, 1.25),
    ("andesite_cable", "minecraft:iron_chain", 1.5, 3.0, "minecraft:copper_block", True, False, False, 0.1),
    # Control & Navigation
    ("gyroscope_link", "minecraft:daylight_detector", 2.5, 4.0, "minecraft:copper_block", True, False, False, 0.25),
    ("analogue_joystick", "minecraft:lever", 2.0, 3.0, "minecraft:iron_block", False, False, False, 0.25),
    ("analogue_contraption_controller", "minecraft:lectern", 3.0, 5.0, "minecraft:oak_planks", False, False, False, 0.5),
    ("advanced_contraption_controller", "minecraft:iron_block", 3.5, 6.0, "minecraft:iron_block", True, True, True, 0.001),
    ("advanced_navigation_table", "minecraft:cartography_table", 2.5, 4.0, "minecraft:oak_planks", False, True, False, 0.25),
    ("ship_control_module", "minecraft:observer", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.5),
    ("ship_coupler", "minecraft:lodestone", 3.5, 6.0, "minecraft:iron_block", True, True, True, 0.75),
    ("ship_dock", "minecraft:lodestone", 3.5, 6.0, "minecraft:iron_block", True, True, True, 1.0),
    ("shipping_manifest", "minecraft:lectern", 2.0, 3.0, "minecraft:oak_planks", False, False, False, 0.25),
    # Displays & Utility
    ("acc_display", "minecraft:black_concrete", 2.0, 4.0, "minecraft:glass", False, False, False, 0.05),
    ("acc_display_block", "minecraft:black_concrete", 2.5, 5.0, "minecraft:glass", False, True, False, 0.25),
    ("acc_display_half_panel", "minecraft:black_concrete", 2.0, 4.0, "minecraft:glass", False, False, False, 0.025),
    ("acc_display_panel", "minecraft:black_concrete", 2.0, 4.0, "minecraft:glass", False, False, False, 0.05),
    ("acc_display_slab", "minecraft:black_concrete", 2.0, 4.0, "minecraft:glass", False, False, False, 0.125),
    ("universal_display_adapter", "minecraft:observer", 2.5, 4.0, "minecraft:iron_block", True, False, False, 0.25),
    ("camera", "minecraft:dispenser", 2.0, 3.0, "minecraft:iron_block", False, False, False, 0.25),
    ("claw", "minecraft:hopper", 3.0, 5.0, "minecraft:iron_block", True, False, True, 0.5),
    ("copycat_double_button", "minecraft:stone_button", 1.0, 2.0, "minecraft:stone", False, False, False, 0.005),
    ("double_button", "minecraft:stone_button", 1.0, 2.0, "minecraft:stone", False, False, False, 0.1),
    ("entity_launcher_anchor", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, False, True, 0.5),
    ("powered_zipline", "minecraft:iron_chain", 2.0, 4.0, "minecraft:iron_block", True, False, False, 0.25),
    ("rope_knot", "minecraft:white_wool", 0.8, 1.0, "minecraft:white_wool", False, False, False, 0.1),
    # Physics Gantry
    ("physics_gantry_belt_wheel", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, False, True, 0.75),
    ("physics_gantry_carriage", "minecraft:iron_block", 3.0, 5.0, "minecraft:iron_block", True, True, True, 0.75),
    ("physics_gantry_shaft", "minecraft:iron_bars", 2.5, 4.0, "minecraft:iron_block", True, False, False, 0.25),
    # Blackstone Structural
    ("blackstone_alloy_block", "minecraft:polished_blackstone", 4.5, 10.0, "minecraft:blackstone", True, True, True, 1.5),
    ("blackstone_casing", "minecraft:polished_blackstone", 3.0, 6.0, "minecraft:blackstone", True, True, False, 0.75),
    ("blackstone_encased_shaft", "minecraft:polished_blackstone", 3.0, 6.0, "minecraft:blackstone", True, True, False, 0.5),
    ("blackstone_encased_cogwheel", "minecraft:polished_blackstone", 3.0, 6.0, "minecraft:blackstone", True, True, False, 0.5),
    ("blackstone_encased_large_cogwheel", "minecraft:polished_blackstone", 3.0, 6.0, "minecraft:blackstone", True, True, False, 0.75),
]

# Clean-room standalone item declarations: (id, template)
ITEMS: list[tuple[str, str]] = [
    ("small_thruster", "minecraft:fire_charge"),
    ("ion_thruster", "minecraft:end_crystal"),
    ("thruster_lense", "minecraft:spyglass"),
    # Propulsion upgrades
    ("propulsion_upgrade_t1", "minecraft:copper_ingot"),
    ("propulsion_upgrade_t2", "minecraft:iron_ingot"),
    ("propulsion_upgrade_t3", "minecraft:gold_ingot"),
    ("propulsion_upgrade_t4", "minecraft:netherite_ingot"),
    # Processing upgrades
    ("processing_upgrade_smelting_t1", "minecraft:blaze_powder"),
    ("processing_upgrade_smelting_t2", "minecraft:blaze_powder"),
    ("processing_upgrade_smelting_t3", "minecraft:blaze_rod"),
    ("processing_upgrade_smelting_t4", "minecraft:nether_star"),
    ("processing_upgrade_smoking_t1", "minecraft:coal"),
    ("processing_upgrade_smoking_t2", "minecraft:charcoal"),
    ("processing_upgrade_smoking_t3", "minecraft:dried_kelp"),
    ("processing_upgrade_smoking_t4", "minecraft:magma_cream"),
    ("processing_upgrade_haunting_t1", "minecraft:soul_sand"),
    ("processing_upgrade_haunting_t2", "minecraft:soul_soil"),
    ("processing_upgrade_haunting_t3", "minecraft:ghast_tear"),
    ("processing_upgrade_haunting_t4", "minecraft:echo_shard"),
    # Fuels
    ("oxidized_solid_fuel", "minecraft:coal"),
    ("scorching_oxidized_solid_fuel", "minecraft:blaze_powder"),
    ("oxidized_creative_blaze_cake", "minecraft:magma_cream"),
    # Materials & tools
    ("blackstone_alloy", "minecraft:iron_ingot"),
    ("blackstone_sheet", "minecraft:iron_nugget"),
    ("computation_mechanism", "minecraft:clock"),
    ("incomplete_computation_mechanism", "minecraft:compass"),
    ("configuration_clipboard", "minecraft:paper"),
    ("contraption_network_linker", "minecraft:compass"),
    ("diagnostic_tablet", "minecraft:filled_map"),
    ("entity_launcher", "minecraft:crossbow"),
    ("physics_goggles", "minecraft:spyglass"),
    ("physics_staff", "minecraft:breeze_rod"),
    ("pilot_cap", "minecraft:leather_helmet"),
    ("scissor_arms", "minecraft:shears"),
    ("shipping_schedule", "minecraft:paper"),
    # Vertical variants
    ("vertical_bidirectional_gearbox", "minecraft:redstone"),
    ("vertical_variable_transmission", "minecraft:redstone"),
]


def write_json(path: Path, data: object) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def main() -> None:
    # Ensure ARR compliance: mod/assets must remain empty of upstream ARR assets.
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        for child in list(assets_dir.iterdir()):
            if child.is_dir():
                shutil.rmtree(child)
            else:
                child.unlink()
    assets_dir.mkdir(parents=True, exist_ok=True)

    # Clean & regenerate mod/data
    data_dir = MOD_DIR / "data"
    if data_dir.exists():
        shutil.rmtree(data_dir)
    data_dir.mkdir(parents=True, exist_ok=True)

    pickaxe_tags: list[str] = []
    iron_tags: list[str] = []

    for bid, tpl, hard, res, sounds, req_tool, occludes, needs_iron, _mass in BLOCKS:
        write_json(
            data_dir / NS / "horizon" / "block" / f"{bid}.json",
            {
                "template": tpl,
                "item": True,
                "properties": {
                    "hardness": hard,
                    "explosion_resistance": res,
                    "sounds": sounds,
                    "requires_tool": req_tool,
                    "occludes": occludes,
                },
            },
        )
        # Clean-room self-drop loot table (Horizon 26.4.1 format)
        write_json(
            data_dir / NS / "loot_table" / "blocks" / f"{bid}.json",
            {
                "type": "minecraft:block",
                "pools": [
                    {
                        "rolls": 1,
                        "entries": [
                            {"type": "minecraft:item", "name": f"{NS}:{bid}"}
                        ],
                        "conditions": [
                            {"condition": "minecraft:survives_explosion"}
                        ],
                    }
                ],
            },
        )
        if req_tool:
            pickaxe_tags.append(f"{NS}:{bid}")
        if needs_iron:
            iron_tags.append(f"{NS}:{bid}")

    for iid, tpl in ITEMS:
        write_json(
            data_dir / NS / "horizon" / "item" / f"{iid}.json",
            {"template": tpl},
        )

    # Vanilla mining tags
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "mineable" / "pickaxe.json",
        {"replace": False, "values": sorted(pickaxe_tags)},
    )
    write_json(
        data_dir / "minecraft" / "tags" / "block" / "needs_iron_tool.json",
        {"replace": False, "values": sorted(iron_tags)},
    )

    # Clean-room vanilla-compatible recipes (strictly minecraft: and createthrusters_bundled: IDs)
    recipes = {
        "blackstone_alloy": {
            "type": "minecraft:crafting_shapeless",
            "ingredients": ["minecraft:blackstone", "minecraft:iron_ingot"],
            "result": {"id": f"{NS}:blackstone_alloy", "count": 2},
        },
        "blackstone_alloy_block": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["AAA", "AAA", "AAA"],
            "key": {"A": f"{NS}:blackstone_alloy"},
            "result": {"id": f"{NS}:blackstone_alloy_block", "count": 1},
        },
        "blackstone_sheet": {
            "type": "minecraft:crafting_shapeless",
            "ingredients": [f"{NS}:blackstone_alloy", f"{NS}:blackstone_alloy"],
            "result": {"id": f"{NS}:blackstone_sheet", "count": 2},
        },
        "computation_mechanism": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" R ", "GCG", " R "],
            "key": {
                "R": "minecraft:redstone",
                "G": "minecraft:gold_ingot",
                "C": "minecraft:copper_ingot",
            },
            "result": {"id": f"{NS}:computation_mechanism", "count": 1},
        },
        "thruster": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["BBB", "CFC", "I I"],
            "key": {
                "B": f"{NS}:blackstone_alloy",
                "C": "minecraft:copper_ingot",
                "F": "minecraft:furnace",
                "I": "minecraft:iron_ingot",
            },
            "result": {"id": f"{NS}:thruster", "count": 1},
        },
        "rcs_thruster": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" C ", "IFI", " B "],
            "key": {
                "C": "minecraft:copper_ingot",
                "I": "minecraft:iron_ingot",
                "F": "minecraft:dispenser",
                "B": f"{NS}:blackstone_alloy",
            },
            "result": {"id": f"{NS}:rcs_thruster", "count": 2},
        },
        "alternator": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["CCC", "IRI", "BBB"],
            "key": {
                "C": "minecraft:copper_ingot",
                "I": "minecraft:iron_ingot",
                "R": "minecraft:redstone_block",
                "B": f"{NS}:blackstone_alloy",
            },
            "result": {"id": f"{NS}:alternator", "count": 1},
        },
        "industrial_motor": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["BBB", "IMI", "CCC"],
            "key": {
                "B": f"{NS}:blackstone_alloy",
                "I": "minecraft:iron_ingot",
                "M": f"{NS}:computation_mechanism",
                "C": "minecraft:copper_ingot",
            },
            "result": {"id": f"{NS}:industrial_motor", "count": 1},
        },
        "smart_battery": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["CRC", "IBI", "CRC"],
            "key": {
                "C": "minecraft:copper_block",
                "R": "minecraft:redstone_block",
                "I": "minecraft:iron_ingot",
                "B": f"{NS}:blackstone_alloy",
            },
            "result": {"id": f"{NS}:smart_battery", "count": 1},
        },
        "smart_tank": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["CGC", "G G", "CGC"],
            "key": {
                "C": "minecraft:copper_ingot",
                "G": "minecraft:glass",
            },
            "result": {"id": f"{NS}:smart_tank", "count": 1},
        },
        "smart_vault": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["BBB", "BGB", "BBB"],
            "key": {
                "B": f"{NS}:blackstone_alloy",
                "G": "minecraft:barrel",
            },
            "result": {"id": f"{NS}:smart_vault", "count": 1},
        },
        "fuel_oxidizer": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["CIC", "BFB", "CCC"],
            "key": {
                "C": "minecraft:copper_ingot",
                "I": "minecraft:iron_block",
                "B": f"{NS}:blackstone_alloy",
                "F": "minecraft:blast_furnace",
            },
            "result": {"id": f"{NS}:fuel_oxidizer", "count": 1},
        },
        "oxidized_solid_fuel": {
            "type": "minecraft:crafting_shapeless",
            "ingredients": ["minecraft:coal", "minecraft:blaze_powder"],
            "result": {"id": f"{NS}:oxidized_solid_fuel", "count": 2},
        },
        "propulsion_upgrade_t1": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" C ", "CMC", " C "],
            "key": {"C": "minecraft:copper_ingot", "M": f"{NS}:computation_mechanism"},
            "result": {"id": f"{NS}:propulsion_upgrade_t1", "count": 1},
        },
        "propulsion_upgrade_t2": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" I ", "IUI", " I "],
            "key": {"I": "minecraft:iron_ingot", "U": f"{NS}:propulsion_upgrade_t1"},
            "result": {"id": f"{NS}:propulsion_upgrade_t2", "count": 1},
        },
        "propulsion_upgrade_t3": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" G ", "GUG", " G "],
            "key": {"G": "minecraft:gold_ingot", "U": f"{NS}:propulsion_upgrade_t2"},
            "result": {"id": f"{NS}:propulsion_upgrade_t3", "count": 1},
        },
        "propulsion_upgrade_t4": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" N ", "NUN", " N "],
            "key": {"N": "minecraft:netherite_ingot", "U": f"{NS}:propulsion_upgrade_t3"},
            "result": {"id": f"{NS}:propulsion_upgrade_t4", "count": 1},
        },
        "gyroscope_link": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" E ", "CMC", " B "],
            "key": {
                "E": "minecraft:ender_pearl",
                "C": "minecraft:copper_ingot",
                "M": f"{NS}:computation_mechanism",
                "B": f"{NS}:blackstone_alloy",
            },
            "result": {"id": f"{NS}:gyroscope_link", "count": 1},
        },
        "contraption_network_linker": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" C ", "EPE", " B "],
            "key": {
                "C": "minecraft:copper_ingot",
                "E": "minecraft:ender_pearl",
                "P": "minecraft:compass",
                "B": f"{NS}:blackstone_alloy",
            },
            "result": {"id": f"{NS}:contraption_network_linker", "count": 1},
        },
        "diagnostic_tablet": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["BGB", "GMG", "BCB"],
            "key": {
                "B": f"{NS}:blackstone_alloy",
                "G": "minecraft:glass_pane",
                "M": f"{NS}:computation_mechanism",
                "C": "minecraft:copper_ingot",
            },
            "result": {"id": f"{NS}:diagnostic_tablet", "count": 1},
        },
        "thruster_lense": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" C ", "GAG", " C "],
            "key": {
                "C": "minecraft:copper_ingot",
                "G": "minecraft:glass_pane",
                "A": "minecraft:amethyst_shard",
            },
            "result": {"id": f"{NS}:thruster_lense", "count": 1},
        },
        "thruster_bearing": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" B ", "CPC", " B "],
            "key": {
                "B": f"{NS}:blackstone_alloy",
                "C": "minecraft:copper_ingot",
                "P": "minecraft:piston",
            },
            "result": {"id": f"{NS}:thruster_bearing", "count": 1},
        },
        "aileron_bearing": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" I ", "CPC", " I "],
            "key": {
                "I": "minecraft:iron_ingot",
                "C": "minecraft:copper_ingot",
                "P": "minecraft:piston",
            },
            "result": {"id": f"{NS}:aileron_bearing", "count": 1},
        },
        "vector_bearing": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" G ", "CPC", " B "],
            "key": {
                "G": "minecraft:gold_ingot",
                "C": "minecraft:copper_ingot",
                "P": "minecraft:piston",
                "B": f"{NS}:blackstone_alloy",
            },
            "result": {"id": f"{NS}:vector_bearing", "count": 1},
        },
        "scissor_piston": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["B B", " P ", "I I"],
            "key": {
                "B": f"{NS}:blackstone_alloy",
                "P": "minecraft:sticky_piston",
                "I": "minecraft:iron_ingot",
            },
            "result": {"id": f"{NS}:scissor_piston", "count": 1},
        },
        "scissor_arms": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["I I", " B ", "I I"],
            "key": {
                "I": "minecraft:iron_ingot",
                "B": f"{NS}:blackstone_sheet",
            },
            "result": {"id": f"{NS}:scissor_arms", "count": 1},
        },
        "acc_display_half_panel": {
            "type": "minecraft:crafting_shapeless",
            "ingredients": [f"{NS}:acc_display_panel"],
            "result": {"id": f"{NS}:acc_display_half_panel", "count": 2},
        },
        "acc_display_slab": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["AAA"],
            "key": {"A": f"{NS}:acc_display_panel"},
            "result": {"id": f"{NS}:acc_display_slab", "count": 1},
        },
        "copycat_double_button": {
            "type": "minecraft:crafting_shapeless",
            "ingredients": [f"{NS}:double_button", "minecraft:iron_nugget"],
            "result": {"id": f"{NS}:copycat_double_button", "count": 1},
        },
        "double_button": {
            "type": "minecraft:crafting_shapeless",
            "ingredients": ["minecraft:stone_button", "minecraft:stone_button"],
            "result": {"id": f"{NS}:double_button", "count": 1},
        },
        "scorching_oxidized_solid_fuel": {
            "type": "minecraft:crafting_shapeless",
            "ingredients": [f"{NS}:oxidized_solid_fuel", "minecraft:blaze_powder"],
            "result": {"id": f"{NS}:scorching_oxidized_solid_fuel", "count": 1},
        },
        "processing_upgrade_smelting_t1": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" F ", "FMF", " F "],
            "key": {"F": "minecraft:blaze_powder", "M": f"{NS}:computation_mechanism"},
            "result": {"id": f"{NS}:processing_upgrade_smelting_t1", "count": 1},
        },
        "processing_upgrade_smoking_t1": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" F ", "FMF", " F "],
            "key": {"F": "minecraft:charcoal", "M": f"{NS}:computation_mechanism"},
            "result": {"id": f"{NS}:processing_upgrade_smoking_t1", "count": 1},
        },
        "processing_upgrade_haunting_t1": {
            "type": "minecraft:crafting_shaped",
            "pattern": [" F ", "FMF", " F "],
            "key": {"F": "minecraft:soul_sand", "M": f"{NS}:computation_mechanism"},
            "result": {"id": f"{NS}:processing_upgrade_haunting_t1", "count": 1},
        },
        "entity_launcher": {
            "type": "minecraft:crafting_shaped",
            "pattern": ["B B", "ICI", " S "],
            "key": {
                "B": f"{NS}:blackstone_alloy",
                "I": "minecraft:iron_ingot",
                "C": "minecraft:crossbow",
                "S": "minecraft:string",
            },
            "result": {"id": f"{NS}:entity_launcher", "count": 1},
        },
    }
    for rname, rdata in recipes.items():
        write_json(data_dir / NS / "recipe" / f"{rname}.json", rdata)

    print(
        f"[ARR clean-room] Generated {len(BLOCKS)} blocks, {len(ITEMS)} items, "
        f"{len(BLOCKS)} loot tables, {len(recipes)} recipes under '{NS}'. Zero ARR assets copied."
    )


if __name__ == "__main__":
    main()
