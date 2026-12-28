#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 registry declarations for L_Ender's Cataclysm (`cataclysm`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into mod/assets/ or .hmod.
- Wires the player's local Cataclysm jar via `cargo-horizon-mod horizon-mod use-jar`
  with `--take assets/cataclysm --take assets/minecraft/atlases` (client-only passive layer).
- Generates clean-room Horizon registry JSONs under mod/data/cataclysm/horizon/:
    block/         (all 138 blocks mapped to vanilla templates with real block sound IDs)
    item/          (all 117 non-block non-egg items mapped to vanilla templates)
    mob_effect/    (all 12 registered Cataclysm MobEffects with exact colors & categories)
    entity_type/   (all 8 main bosses + 4 minibosses with exact javap-extracted attributes)
    creative_tab/  (cataclysm.json tab)
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/L_Ender's Cataclysm 1.21.1-3.33.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
MANIFEST = MOD_DIR / "horizon-mod.toml"
HORIZON_DATA = MOD_DIR / "data" / "cataclysm" / "horizon"

# Client-only asset layer prefixes — keeps 0 ARR bytes in mod/assets/ or .hmod
# and skips 1.21.1 data/ (incompatible loot/neoforge conditions/curios namespaces).
TAKE_PREFIXES = ["assets/cataclysm", "assets/minecraft/atlases"]

# Blocks that have no standalone item form (wall variants / multiblock helper parts)
NO_ITEM_BLOCKS = {
    "aptrgangr_wall_head",
    "door_of_seal_part",
    "draugr_wall_head",
    "kobolediator_wall_skull",
}

# Exact MobEffects extracted from com.github.L_Ender.cataclysm.effects.* via javap
MOB_EFFECTS = {
    "monstrous":            ("beneficial", 8803127),
    "blazing_brand":        ("harmful",    14423100),
    "stun":                 ("harmful",    16747520),
    "abyssal_burn":         ("harmful",    6619391),
    "bone_fracture":        ("harmful",    11381677),
    "abyssal_fear":         ("harmful",    7609087),
    "abyssal_curse":        ("harmful",    9060095),
    "blessing_of_amethyst": ("beneficial", 16698342),
    "curse_of_desert":      ("harmful",    16773835),
    "ghost_form":           ("beneficial", 3789490),
    "ghost_sickness":       ("harmful",    9722673),
    "wetness":              ("harmful",    5928654),
}

# Exact boss & miniboss attributes extracted from Entity classes via javap
ENTITY_TYPES = {
    "netherite_monstrosity": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 600.0,
            "minecraft:attack_damage": 25.0,
            "minecraft:movement_speed": 0.25,
            "minecraft:armor": 12.0,
            "minecraft:armor_toughness": 5.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "ignis": {
        "template": "minecraft:wither_skeleton",
        "attributes": {
            "minecraft:max_health": 450.0,
            "minecraft:attack_damage": 14.0,
            "minecraft:movement_speed": 0.33,
            "minecraft:armor": 10.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "ancient_remnant": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 450.0,
            "minecraft:attack_damage": 25.0,
            "minecraft:movement_speed": 0.33,
            "minecraft:armor": 12.0,
            "minecraft:armor_toughness": 4.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 70.0,
        },
    },
    "maledictus": {
        "template": "minecraft:wither_skeleton",
        "attributes": {
            "minecraft:max_health": 420.0,
            "minecraft:attack_damage": 13.0,
            "minecraft:movement_speed": 0.33,
            "minecraft:armor": 10.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "the_leviathan": {
        "template": "minecraft:elder_guardian",
        "attributes": {
            "minecraft:max_health": 400.0,
            "minecraft:attack_damage": 15.0,
            "minecraft:movement_speed": 0.15,
            "minecraft:armor": 10.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 64.0,
        },
    },
    "the_harbinger": {
        "template": "minecraft:wither",
        "attributes": {
            "minecraft:max_health": 390.0,
            "minecraft:attack_damage": 9.0,
            "minecraft:movement_speed": 0.60,
            "minecraft:flying_speed": 0.60,
            "minecraft:armor": 12.0,
            "minecraft:knockback_resistance": 0.5,
            "minecraft:follow_range": 40.0,
        },
    },
    "scylla": {
        "template": "minecraft:drowned",
        "attributes": {
            "minecraft:max_health": 390.0,
            "minecraft:attack_damage": 18.0,
            "minecraft:movement_speed": 0.31,
            "minecraft:armor": 12.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "ender_guardian": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 333.0,
            "minecraft:attack_damage": 16.0,
            "minecraft:movement_speed": 0.27,
            "minecraft:armor": 20.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 50.0,
        },
    },
    "clawdian": {
        "template": "minecraft:husk",
        "attributes": {
            "minecraft:max_health": 225.0,
            "minecraft:attack_damage": 16.0,
            "minecraft:movement_speed": 0.28,
            "minecraft:armor": 12.0,
            "minecraft:armor_toughness": 3.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 30.0,
        },
    },
    "amethyst_crab": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 200.0,
            "minecraft:attack_damage": 13.0,
            "minecraft:movement_speed": 0.28,
            "minecraft:armor": 10.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 20.0,
        },
    },
    "ender_golem": {
        "template": "minecraft:ravager",
        "attributes": {
            "minecraft:max_health": 150.0,
            "minecraft:attack_damage": 10.0,
            "minecraft:movement_speed": 0.28,
            "minecraft:armor": 12.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 20.0,
        },
    },
    "ignited_revenant": {
        "template": "minecraft:blaze",
        "attributes": {
            "minecraft:max_health": 80.0,
            "minecraft:attack_damage": 6.0,
            "minecraft:movement_speed": 0.28,
            "minecraft:armor": 12.0,
            "minecraft:knockback_resistance": 1.0,
            "minecraft:follow_range": 20.0,
        },
    },
}

# Featured items ordered nicely for the Cataclysm creative tab
FEATURED_TAB_ITEMS = [
    # Eyes
    "monstrous_eye", "flame_eye", "void_eye", "mech_eye",
    "abyss_eye", "desert_eye", "cursed_eye", "storm_eye",
    # Functional blocks & altars
    "mechanical_fusion_anvil", "altar_of_fire", "altar_of_abyss",
    "altar_of_void", "altar_of_amethyst", "cursed_tombstone",
    "boss_respawner", "emp", "door_of_seal", "goddess_statue", "abyssal_egg",
    # Signature boss weapons
    "the_incinerator", "soul_render", "the_annihilator", "the_immolator",
    "infernal_forge", "void_forge", "brontes", "gauntlet_of_guard",
    "gauntlet_of_bulwark", "gauntlet_of_maelstrom", "tidal_claws",
    "meat_shredder", "astrape", "ceraunus", "ancient_spear",
    "coral_spear", "coral_bardiche", "khopesh", "athame", "zweiender", "final_fractal",
    # Ranged & shields
    "bulwark_of_the_flame", "black_steel_targe", "azure_sea_shield",
    "cursed_bow", "wrath_of_the_desert", "laser_gatling",
    "wither_assault_shoulder_weapon", "void_assault_shoulder_weapon",
    # Armor
    "ignitium_helmet", "ignitium_chestplate", "ignitium_elytra_chestplate",
    "ignitium_leggings", "ignitium_boots",
    "cursium_helmet", "cursium_chestplate", "cursium_leggings", "cursium_boots",
    "bone_reptile_helmet", "bone_reptile_chestplate",
    "bloom_stone_pauldrons", "monstrous_helm",
    # Boss summoning catalysts & materials
    "burning_ashes", "abyssal_sacrifice", "void_core", "strange_key",
    "ignitium_ingot", "cursium_ingot", "witherite_ingot", "enderite_ingot",
    "ancient_metal_ingot", "black_steel_ingot", "blazing_bone", "monstrous_horn",
    "void_shard", "void_jaw", "essence_of_the_storm", "lacrima", "dying_ember",
    "amethyst_crab_meat", "blessed_amethyst_crab_meat",
    # Relics / curios
    "vitality_ankh", "belt_of_beginner", "belt_of_monstrosity",
    "berserker_soul_amulet", "blazing_grips", "chitin_claw",
    "sandstorm_in_a_bottle", "sticky_gloves", "sturdy_boots",
    "unbreakable_skull", "necklace_of_the_desert", "ring_of_grudged",
]


def block_decl(bid: str) -> dict:
    """Return a clean-room Horizon block declaration with a real vanilla block ID for `sounds`."""
    # Sound block selection (MUST be a real block ID, never sound-group names!)
    if any(k in bid for k in ("chorus_planks", "chorus_slab", "chorus_stairs", "chorus_fence", "chorus_trapdoor", "chorus_stem")):
        sounds = "minecraft:oak_planks"
        hardness, resist, req_tool = 2.0, 3.0, False
    elif any(k in bid for k in ("black_steel", "witherite", "ignitium", "ancient_metal", "cursium", "enderite", "emp", "mechanical_fusion_anvil", "boss_respawner")):
        sounds = "minecraft:iron_block"
        hardness, resist, req_tool = 50.0 if any(m in bid for m in ("ignitium", "witherite", "cursium", "enderite")) else 8.0, 1200.0, True
    elif "obsidian" in bid:
        sounds = "minecraft:obsidian"
        hardness, resist, req_tool = 50.0, 1200.0, True
    elif "end_stone" in bid:
        sounds = "minecraft:end_stone"
        hardness, resist, req_tool = 3.0, 9.0, True
    elif "purpur" in bid:
        sounds = "minecraft:purpur_block"
        hardness, resist, req_tool = 1.5, 6.0, True
    elif "sandstone" in bid:
        sounds = "minecraft:sandstone"
        hardness, resist, req_tool = 2.0, 6.0, True
    elif "blackstone" in bid:
        sounds = "minecraft:blackstone"
        hardness, resist, req_tool = 2.5, 6.0, True
    elif "prismarine" in bid or "azure_seastone" in bid:
        sounds = "minecraft:prismarine_bricks"
        hardness, resist, req_tool = 2.5, 6.0, True
    elif "amethyst" in bid or "void_crystal" in bid:
        sounds = "minecraft:amethyst_block"
        hardness, resist, req_tool = 2.5, 6.0, True
    elif "frosted" in bid or "icicle" in bid:
        sounds = "minecraft:packed_ice"
        hardness, resist, req_tool = 1.8, 6.0, True
    elif "netherrack" in bid:
        sounds = "minecraft:netherrack"
        hardness, resist, req_tool = 0.6, 0.6, True
    elif "abyssal_egg" in bid:
        sounds = "minecraft:dragon_egg"
        hardness, resist, req_tool = 3.0, 9.0, False
    else:
        sounds = "minecraft:stone"
        hardness, resist, req_tool = 3.0, 9.0, True

    # Special indestructible/dungeon blocks
    light = 0
    if bid in ("altar_of_fire", "altar_of_void", "altar_of_abyss", "altar_of_amethyst", "door_of_seal", "door_of_seal_part", "cursed_tombstone"):
        hardness, resist = 50.0, 3600000.0
    if bid in ("void_lantern_block", "altar_of_fire", "void_crystal"):
        light = 15
    elif bid in ("altar_of_void", "altar_of_abyss", "altar_of_amethyst", "abyssal_egg", "emp"):
        light = 7

    # Exact state-property-matching template selection
    if bid.endswith("_slab"):
        template = "minecraft:oak_slab" if bid.startswith("chorus_") else "minecraft:stone_brick_slab"
    elif bid.endswith("_stairs"):
        template = "minecraft:oak_stairs" if bid.startswith("chorus_") else "minecraft:stone_brick_stairs"
    elif bid.endswith("_wall") and bid not in ("aptrgangr_wall_head", "draugr_wall_head", "kobolediator_wall_skull"):
        template = "minecraft:stone_brick_wall"
    elif bid.endswith("_fence"):
        template = "minecraft:oak_fence" if bid.startswith("chorus_") else "minecraft:nether_brick_fence"
    elif bid.endswith("_trapdoor"):
        template = "minecraft:oak_trapdoor"
    elif bid.endswith("_pillar") or bid == "chorus_stem":
        template = "minecraft:quartz_pillar"
    elif bid == "pointed_icicle":
        template = "minecraft:pointed_dripstone"
    elif bid == "melting_netherrack":
        template = "minecraft:frosted_ice"
    elif bid == "sandstone_poison_dart_trap":
        template = "minecraft:furnace"
    elif bid in ("end_stone_teleport_trap_bricks", "obsidian_explosion_trap_bricks", "purpur_void_rune_trap_block", "sandstone_ignite_trap"):
        template = "minecraft:redstone_lamp"
    elif bid in ("azure_seastone_tiles", "chiseled_azure_seastone"):
        template = "minecraft:white_glazed_terracotta"
    elif bid == "mechanical_fusion_anvil":
        template = "minecraft:iron_block"
    elif bid == "abyssal_egg":
        template = "minecraft:stone"
    elif bid in ("void_lantern_block",):
        template = "minecraft:sea_lantern"
    elif bid in ("black_steel_block", "witherite_block", "ignitium_block", "ancient_metal_block", "cursium_block", "enderite_block"):
        template = "minecraft:iron_block"
    else:
        template = "minecraft:stone"

    props = {
        "hardness": hardness,
        "explosion_resistance": resist,
        "sounds": sounds,
        "requires_tool": req_tool,
    }
    if light > 0:
        props["light"] = light
    if bid in ("void_crystal", "pointed_icicle", "abyssal_egg", "emp", "goddess_statue", "mechanical_fusion_anvil") or bid.startswith("altar_of_"):
        props["occludes"] = False

    return {
        "template": template,
        "properties": props,
        "item": bid not in NO_ITEM_BLOCKS,
    }


def item_decl(iid: str) -> dict:
    """Return a clean-room Horizon item declaration mapped to a vanilla template."""
    # Weapons
    if iid in ("the_incinerator", "soul_render", "the_annihilator", "the_immolator", "final_fractal", "khopesh", "athame", "zweiender", "black_steel_sword"):
        tpl, stack, rarity = "minecraft:netherite_sword", 1, "epic" if iid != "black_steel_sword" else "uncommon"
    elif iid in ("infernal_forge", "void_forge", "brontes", "ceraunus"):
        tpl, stack, rarity = "minecraft:mace", 1, "epic"
    elif iid in ("gauntlet_of_guard", "gauntlet_of_bulwark", "gauntlet_of_maelstrom", "tidal_claws", "meat_shredder"):
        tpl, stack, rarity = "minecraft:netherite_sword", 1, "epic"
    elif iid in ("astrape", "ancient_spear", "coral_spear", "coral_bardiche"):
        tpl, stack, rarity = "minecraft:trident", 1, "epic" if iid in ("astrape", "ancient_spear") else "rare"
    elif iid in ("black_steel_axe",):
        tpl, stack, rarity = "minecraft:iron_axe", 1, "uncommon"
    elif iid in ("black_steel_pickaxe",):
        tpl, stack, rarity = "minecraft:iron_pickaxe", 1, "uncommon"
    elif iid in ("black_steel_shovel",):
        tpl, stack, rarity = "minecraft:iron_shovel", 1, "uncommon"
    elif iid in ("black_steel_hoe",):
        tpl, stack, rarity = "minecraft:iron_hoe", 1, "uncommon"
    elif iid in ("cursed_bow", "wrath_of_the_desert"):
        tpl, stack, rarity = "minecraft:bow", 1, "epic"
    elif iid in ("laser_gatling", "wither_assault_shoulder_weapon", "void_assault_shoulder_weapon"):
        tpl, stack, rarity = "minecraft:crossbow", 1, "epic"
    elif iid in ("bulwark_of_the_flame", "black_steel_targe", "azure_sea_shield"):
        tpl, stack, rarity = "minecraft:shield", 1, "epic" if iid == "bulwark_of_the_flame" else "rare"
    elif iid == "void_scatter_arrow":
        tpl, stack, rarity = "minecraft:arrow", 64, "uncommon"
    # Armor
    elif iid.endswith("_helmet") or iid == "monstrous_helm":
        tpl, stack, rarity = "minecraft:netherite_helmet", 1, "epic"
    elif iid == "ignitium_elytra_chestplate":
        tpl, stack, rarity = "minecraft:elytra", 1, "epic"
    elif iid.endswith("_chestplate") or iid == "bloom_stone_pauldrons":
        tpl, stack, rarity = "minecraft:netherite_chestplate", 1, "epic"
    elif iid.endswith("_leggings"):
        tpl, stack, rarity = "minecraft:netherite_leggings", 1, "epic"
    elif iid.endswith("_boots") and iid != "sturdy_boots":
        tpl, stack, rarity = "minecraft:netherite_boots", 1, "epic"
    # Eyes & catalysts
    elif iid.endswith("_eye"):
        tpl, stack, rarity = "minecraft:ender_eye", 16, "rare"
    elif iid in ("burning_ashes", "abyssal_sacrifice", "void_core", "strange_key", "netherite_effigy"):
        tpl, stack, rarity = "minecraft:nether_star", 16, "rare"
    # Food
    elif iid in ("amethyst_crab_meat", "blessed_amethyst_crab_meat", "lionfish"):
        tpl, stack, rarity = "minecraft:cooked_beef", 64, "rare" if iid.startswith("blessed_") else "common"
    # Buckets
    elif iid.endswith("_bucket"):
        tpl, stack, rarity = "minecraft:axolotl_bucket", 1, "rare"
    # Music discs
    elif iid.startswith("music_disc_"):
        tpl, stack, rarity = "minecraft:music_disc_pigstep", 1, "rare"
    # Smithing templates
    elif iid.endswith("_smithing_template"):
        tpl, stack, rarity = "minecraft:netherite_upgrade_smithing_template", 64, "rare"
    # Relics / Curios
    elif iid in (
        "vitality_ankh", "belt_of_beginner", "belt_of_monstrosity",
        "berserker_soul_amulet", "blazing_grips", "chitin_claw",
        "sandstorm_in_a_bottle", "sticky_gloves", "sturdy_boots",
        "unbreakable_skull", "necklace_of_the_desert", "ring_of_grudged",
    ):
        tpl, stack, rarity = "minecraft:totem_of_undying", 1, "rare"
    # Ingots & nuggets & gems
    elif iid.endswith("_ingot"):
        tpl, stack, rarity = "minecraft:netherite_ingot", 64, "rare"
    elif iid.endswith("_nugget"):
        tpl, stack, rarity = "minecraft:gold_nugget", 64, "uncommon"
    else:
        tpl, stack, rarity = "minecraft:blaze_rod", 64, "uncommon"

    return {
        "template": tpl,
        "max_stack_size": stack,
        "rarity": rarity,
    }


def ensure_use_jar() -> None:
    """Wire the player's local Cataclysm jar via [[jar]] (client-only assets)."""
    if not MANIFEST.exists():
        raise FileNotFoundError(f"Missing manifest: {MANIFEST}")
    text = MANIFEST.read_text(encoding="utf-8")
    if "[[jar]]" in text and 'id = "cataclysm"' in text:
        print(f"[ARR] [[jar]] already wired in {MANIFEST.name}.")
        return
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    print(f"[ARR] Wired [[jar]] for {JAR_PATH.name} (take={TAKE_PREFIXES}).")


def main() -> None:
    # 1. Verify NO upstream ARR assets live inside mod/assets/
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        files = [p for p in assets_dir.rglob("*") if p.is_file()]
        if files:
            raise RuntimeError(f"ARR policy violation: found {len(files)} files in mod/assets/!")

    # 2. Wire external client-only [[jar]] asset layer (never copied into .hmod)
    ensure_use_jar()

    # 3. Read IDs only (never copy upstream bytes) from the jar to keep registry IDs 1:1 with assets
    with zipfile.ZipFile(JAR_PATH) as z:
        blocks = sorted(
            n.split("/")[-1][:-5]
            for n in z.namelist()
            if n.startswith("assets/cataclysm/blockstates/") and n.endswith(".json")
        )
        raw_items = sorted(
            n.split("/")[-1][:-5]
            for n in z.namelist()
            if n.startswith("assets/cataclysm/models/item/") and n.endswith(".json")
        )

    skip_suffixes = ("_blocking", "_throwing", "_using")
    skip_exact = {"coral_chunk_1", "coral_chunk_2", "coral_chunk_3"}
    block_set = set(blocks)
    items = [
        x for x in raw_items
        if x not in block_set
        and not x.endswith(skip_suffixes)
        and x not in skip_exact
        and not x.endswith("_spawn_egg")
    ]

    # 4. Regenerate clean-room Horizon registry declarations
    if HORIZON_DATA.exists():
        shutil.rmtree(HORIZON_DATA)

    for bid in blocks:
        cc.write_json(HORIZON_DATA / "block" / f"{bid}.json", block_decl(bid))

    for iid in items:
        cc.write_json(HORIZON_DATA / "item" / f"{iid}.json", item_decl(iid))

    for eid, (category, color) in MOB_EFFECTS.items():
        cc.write_json(
            HORIZON_DATA / "mob_effect" / f"{eid}.json",
            {"category": category, "color": color},
        )

    for ent_id, spec in ENTITY_TYPES.items():
        cc.write_json(HORIZON_DATA / "entity_type" / f"{ent_id}.json", spec)

    valid_ids = set(items) | (block_set - NO_ITEM_BLOCKS)
    tab_items = [f"cataclysm:{x}" for x in FEATURED_TAB_ITEMS if x in valid_ids]
    cc.write_json(
        HORIZON_DATA / "creative_tab" / "cataclysm.json",
        {
            "title": "itemGroup.cataclysm.cataclysm",
            "icon": "cataclysm:the_incinerator",
            "items": tab_items,
        },
    )

    print(
        f"[OK] Generated clean-room Horizon registry declarations: "
        f"blocks={len(blocks)} items={len(items)} mob_effects={len(MOB_EFFECTS)} "
        f"entity_types={len(ENTITY_TYPES)} tab_items={len(tab_items)}"
    )


if __name__ == "__main__":
    main()
