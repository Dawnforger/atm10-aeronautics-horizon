#!/usr/bin/env python3
"""Generate clean-room Horizon 26.4.1 data for Living Things (`livingthings`).

Asset policy: ARR_USE_JAR
- NEVER copies upstream textures, models, sounds, or lang files into `mod/assets/` or `.hmod`.
- Wires the player's local jar via `[[jar]]` (`cargo-horizon-mod horizon-mod use-jar`) taking ONLY
  client-side asset prefixes (`textures`, `models`, `blockstates`, `sounds`, `sounds.json`, `lang`).
- Generates clean-room Horizon 26.4.1 `data/livingthings/horizon/*`, recipes, tags, loot tables,
  and biome spawn modifiers matching Living Things 1.21.1-2.3.2 behavior (verified via javap).
- Generates minimal clean-room 26.4.1 item model definitions in `assets/livingthings/items/*.json`
  that point at `livingthings:item/<id>` (resolved from the player's local jar at runtime).
"""
from __future__ import annotations

import shutil
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/livingthings-neoforge-1.21.1-2.3.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "livingthings"

# Client-only asset prefixes layered from the player's local jar (NO data/, NO patchouli_books/).
USE_JAR_PREFIXES = [
    "assets/livingthings/textures",
    "assets/livingthings/models",
    "assets/livingthings/blockstates",
    "assets/livingthings/sounds",
    "assets/livingthings/sounds.json",
    "assets/livingthings/lang",
]

# Clean-room entity definitions matching Living Things 1.21.1-2.3.2 config defaults mapped onto
# Horizon 0342a42's supported living templates.
# Tuple: (id, template, health, speed, attack_damage_or_None, width, height, peaceful)
# Note: Shark (1.05) and Mantaray (1.0) use aquatic swim multipliers in Java; capped to 0.50 on
# minecraft:guardian template so land/water motion remains playable.
ENTITIES = [
    ("elephant",          "minecraft:ravager",          60.0,  0.25, 7.0,  1.85, 2.70, True),
    ("giraffe",           "minecraft:wandering_trader", 30.0,  0.30, None, 1.50, 3.20, True),
    ("lion",              "minecraft:wolf",             20.0,  0.33, 5.0,  1.25, 1.50, True),
    ("shark",             "minecraft:guardian",         22.0,  0.50, 6.0,  1.40, 1.10, True),
    ("penguin",           "minecraft:parrot",           10.0,  0.25, None, 0.80, 1.45, True),
    ("ostrich",           "minecraft:wandering_trader", 20.0,  0.25, None, 0.60, 1.80, True),
    ("flamingo",          "minecraft:parrot",           10.0,  0.25, None, 0.60, 1.25, True),
    ("crab",              "minecraft:silverfish",       10.0,  0.25, 2.0,  0.40, 0.40, True),
    ("mantaray",          "minecraft:guardian",         10.0,  0.50, None, 0.75, 0.45, True),
    ("raccoon",           "minecraft:cat",              10.0,  0.23, 2.0,  0.50, 0.75, True),
    ("owl",               "minecraft:parrot",           10.0,  0.25, None, 0.50, 0.99, True),
    ("ancient_blaze",     "minecraft:blaze",            250.0, 0.25, 6.0,  0.70, 2.99, False),
    ("koala",             "minecraft:cat",              10.0,  0.17, None, 0.60, 0.75, True),
    ("snail",             "minecraft:slime",            4.0,   0.10, None, 0.60, 0.70, True),
    ("monkey",            "minecraft:cat",              6.0,   0.23, 3.0,  0.60, 0.70, True),
    ("nether_knight",     "minecraft:wither_skeleton",  180.0, 0.26, 10.0, 0.70, 2.30, False),
    ("shroomie",          "minecraft:villager",         10.0,  0.20, None, 0.50, 0.99, True),
    ("seahorse",          "minecraft:guardian",         4.0,   0.20, None, 0.20, 0.70, True),
    ("baby_ender_dragon", "minecraft:parrot",           10.0,  0.30, None, 0.75, 0.75, True),
    ("peacock",           "minecraft:parrot",           8.0,   0.25, None, 0.60, 1.25, True),
]

# Templates that possess `minecraft:attack_damage` in Horizon 0342a42.
HAS_ATTACK_DAMAGE = {
    "minecraft:ravager", "minecraft:wolf", "minecraft:guardian", "minecraft:parrot",
    "minecraft:silverfish", "minecraft:cat", "minecraft:blaze", "minecraft:slime",
    "minecraft:wither_skeleton",
}

# Foods matching ModFoods.java: (id, nutrition, saturation_modifier)
FOODS = [
    ("crab",            2, 0.2),
    ("cooked_crab",     5, 0.5),
    ("ostrich",         3, 0.4),
    ("cooked_ostrich",  6, 0.7),
    ("banana",          4, 0.3),
    ("elephant",        4, 0.6),
    ("cooked_elephant", 7, 0.9),
    ("lion",            3, 0.5),
    ("cooked_lion",     6, 0.8),
    ("giraffe",         3, 0.5),
    ("cooked_giraffe",  6, 0.8),
]

COOKABLE_PAIRS = [
    ("crab",     "cooked_crab"),
    ("ostrich",  "cooked_ostrich"),
    ("elephant", "cooked_elephant"),
    ("lion",     "cooked_lion"),
    ("giraffe",  "cooked_giraffe"),
]

# Biome spawns extracted from com.tristankechlo.livingthings.config.entity.*Config
# Each entry: (modifier_file_stem, entity_id, weight, min_count, max_count, [biomes...])
BIOME_SPAWNS = [
    ("spawn_crab", "crab", 60, 5, 8, [
        "minecraft:river", "minecraft:beach", "minecraft:swamp", "minecraft:mangrove_swamp",
    ]),
    ("spawn_elephant", "elephant", 15, 3, 5, [
        "minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna",
    ]),
    ("spawn_flamingo", "flamingo", 26, 3, 6, [
        "minecraft:river", "minecraft:swamp",
    ]),
    ("spawn_giraffe", "giraffe", 15, 3, 5, [
        "minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna",
    ]),
    ("spawn_koala", "koala", 50, 3, 8, [
        "minecraft:jungle", "minecraft:sparse_jungle",
    ]),
    ("spawn_koala_bamboo", "koala", 25, 3, 8, [
        "minecraft:bamboo_jungle",
    ]),
    ("spawn_koala_savanna", "koala", 10, 3, 8, [
        "minecraft:savanna_plateau",
    ]),
    ("spawn_lion", "lion", 12, 2, 4, [
        "minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna",
    ]),
    ("spawn_mantaray", "mantaray", 12, 2, 5, [
        "minecraft:ocean", "minecraft:deep_ocean", "minecraft:frozen_ocean",
        "minecraft:deep_frozen_ocean", "minecraft:cold_ocean", "minecraft:deep_cold_ocean",
        "minecraft:warm_ocean", "minecraft:lukewarm_ocean", "minecraft:deep_lukewarm_ocean",
        "minecraft:river",
    ]),
    ("spawn_monkey", "monkey", 50, 4, 7, [
        "minecraft:jungle", "minecraft:windswept_savanna", "minecraft:sparse_jungle",
    ]),
    ("spawn_monkey_bamboo", "monkey", 25, 4, 7, [
        "minecraft:bamboo_jungle",
    ]),
    ("spawn_ostrich", "ostrich", 15, 3, 5, [
        "minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna",
    ]),
    ("spawn_owl", "owl", 22, 3, 6, [
        "minecraft:forest", "minecraft:birch_forest", "minecraft:old_growth_birch_forest",
        "minecraft:dark_forest", "minecraft:flower_forest", "minecraft:wooded_badlands",
        "minecraft:taiga", "minecraft:old_growth_pine_taiga", "minecraft:old_growth_spruce_taiga",
        "minecraft:cherry_grove",
    ]),
    ("spawn_peacock_savanna", "peacock", 15, 3, 5, [
        "minecraft:savanna", "minecraft:savanna_plateau", "minecraft:windswept_savanna",
    ]),
    ("spawn_peacock_jungle", "peacock", 50, 4, 7, [
        "minecraft:jungle", "minecraft:windswept_savanna", "minecraft:sparse_jungle",
    ]),
    ("spawn_peacock_bamboo", "peacock", 25, 4, 7, [
        "minecraft:bamboo_jungle",
    ]),
    ("spawn_penguin", "penguin", 12, 3, 6, [
        "minecraft:snowy_plains", "minecraft:snowy_slopes", "minecraft:snowy_beach",
    ]),
    ("spawn_penguin_taiga", "penguin", 15, 3, 6, [
        "minecraft:snowy_taiga",
    ]),
    ("spawn_raccoon", "raccoon", 16, 2, 5, [
        "minecraft:plains", "minecraft:forest", "minecraft:birch_forest",
        "minecraft:old_growth_birch_forest", "minecraft:sunflower_plains",
        "minecraft:dark_forest", "minecraft:flower_forest", "minecraft:cherry_grove",
    ]),
    ("spawn_seahorse", "seahorse", 19, 4, 7, [
        "minecraft:warm_ocean", "minecraft:lukewarm_ocean", "minecraft:deep_lukewarm_ocean",
        "minecraft:ocean", "minecraft:deep_ocean",
    ]),
    ("spawn_shark", "shark", 13, 2, 3, [
        "minecraft:ocean", "minecraft:deep_ocean", "minecraft:frozen_ocean",
        "minecraft:deep_frozen_ocean", "minecraft:cold_ocean", "minecraft:deep_cold_ocean",
        "minecraft:warm_ocean", "minecraft:lukewarm_ocean", "minecraft:deep_lukewarm_ocean",
    ]),
    ("spawn_shroomie", "shroomie", 20, 5, 7, [
        "minecraft:mushroom_fields",
    ]),
    ("spawn_snail", "snail", 12, 3, 5, [
        "minecraft:plains", "minecraft:sunflower_plains", "minecraft:swamp",
        "minecraft:forest", "minecraft:birch_forest", "minecraft:flower_forest",
        "minecraft:river", "minecraft:cherry_grove",
    ]),
    ("spawn_snail_mushroom", "snail", 10, 4, 6, [
        "minecraft:mushroom_fields",
    ]),
]


def saturation_value(nutrition: int, mod: float) -> float:
    return round(nutrition * mod * 2.0, 2)


def clear_generated() -> None:
    for sub in (
        MOD_DIR / "data" / NS,
        MOD_DIR / "data" / "minecraft",
        MOD_DIR / "data" / "c",
        MOD_DIR / "assets" / NS,
    ):
        if sub.exists():
            shutil.rmtree(sub)


def write_entities() -> int:
    count = 0
    for ent_id, tpl, hp, speed, atk, width, height, peaceful in ENTITIES:
        attrs: dict[str, float] = {
            "minecraft:max_health": hp,
            "minecraft:movement_speed": speed,
        }
        if atk is not None and tpl in HAS_ATTACK_DAMAGE:
            attrs["minecraft:attack_damage"] = atk
        if ent_id in ("ancient_blaze", "nether_knight"):
            attrs["minecraft:follow_range"] = 48.0
        data = {
            "template": tpl,
            "width": width,
            "height": height,
            "allowed_in_peaceful": peaceful,
            "attributes": attrs,
        }
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "entity_type" / f"{ent_id}.json", data)
        count += 1

    # Thrown ostrich egg projectile (deals 1.0 thrown damage on hit per ThrownOstrichEgg.java)
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "entity_type" / "thrown_ostrich_egg.json",
        {
            "template": "minecraft:snowball",
            "item": f"{NS}:ostrich_egg",
            "damage": 1.0,
        },
    )
    return count + 1


def write_blocks() -> int:
    # Exact OstrichNestBlock.java shapes:
    # EMPTY_NEST_SHAPE = box(2, 0, 2, 14, 4, 14) -> [0.125, 0, 0.125, 0.875, 0.25, 0.875]
    # FULL_NEST_SHAPE  = EMPTY | box(4, 0, 4, 12, 8, 12) -> + [0.25, 0, 0.25, 0.75, 0.5, 0.75]
    nest = {
        "template": "minecraft:hay_block",
        "item": True,
        "properties": {
            "hardness": 0.5,
            "explosion_resistance": 0.5,
            "sounds": "minecraft:grass_block",
            "requires_tool": False,
            "occludes": False,
            "push_reaction": "POPPED",
            "random_ticks": {
                "property": "egg",
                "values": ["true"],
            },
        },
        "state_properties": {
            "egg": {"type": "boolean"},
            "hatch": {"type": "enum", "values": ["0", "1", "2"]},
        },
        "default_state": {
            "egg": "false",
            "hatch": "0",
        },
        "shapes": {
            "properties": ["egg"],
            "values": {
                "false": [[0.125, 0.0, 0.125, 0.875, 0.25, 0.875]],
                "true": [
                    [0.125, 0.0, 0.125, 0.875, 0.25, 0.875],
                    [0.25, 0.0, 0.25, 0.75, 0.5, 0.75],
                ],
            },
        },
    }
    cc.write_json(MOD_DIR / "data" / NS / "horizon" / "block" / "ostrich_nest.json", nest)
    return 1


def write_items() -> list[str]:
    ids: list[str] = []

    def emit(item_id: str, obj: dict) -> None:
        cc.write_json(MOD_DIR / "data" / NS / "horizon" / "item" / f"{item_id}.json", obj)
        cc.write_item_definition(MOD_DIR, NS, item_id)
        ids.append(f"{NS}:{item_id}")

    # Foods
    for food_id, nutrition, sat_mod in FOODS:
        emit(
            food_id,
            {
                "template": "minecraft:cooked_beef" if food_id.startswith("cooked_") else "minecraft:beef",
                "components": {
                    "minecraft:food": {
                        "nutrition": nutrition,
                        "saturation": saturation_value(nutrition, sat_mod),
                    },
                    "minecraft:consumable": {},
                },
            },
        )

    # Misc crafting/mob drop items
    emit("shark_tooth", {"template": "minecraft:bone"})
    emit("crab_shell", {"template": "minecraft:turtle_scute"})
    emit(
        "ostrich_egg",
        {
            "template": "minecraft:snowball",
            "max_stack_size": 16,
        },
    )
    emit(
        "lexicon",
        {
            "template": "minecraft:book",
            "max_stack_size": 1,
        },
    )
    emit(
        "seahorse_bucket",
        {
            "template": "minecraft:cod_bucket",
            "max_stack_size": 1,
        },
    )

    # Ancient Helmet (ModArmorMaterial.ANCIENT: defense 3, toughness 2.0, enchantability 20, netherite_ingot repair)
    emit(
        "ancient_helmet",
        {
            "template": "minecraft:netherite_helmet",
            "max_stack_size": 1,
            "components": {
                "minecraft:max_damage": 407,
                "minecraft:enchantable": {"value": 20},
                "minecraft:equippable": {"slot": "head"},
                "minecraft:repairable": {"items": "minecraft:netherite_ingot"},
                "minecraft:attribute_modifiers": [
                    {
                        "type": "minecraft:armor",
                        "id": f"{NS}:ancient_helmet_armor",
                        "amount": 3.0,
                        "operation": "add_value",
                        "slot": "head",
                    },
                    {
                        "type": "minecraft:armor_toughness",
                        "id": f"{NS}:ancient_helmet_toughness",
                        "amount": 2.0,
                        "operation": "add_value",
                        "slot": "head",
                    },
                ],
            },
        },
    )

    # 20 spawn eggs wired to their Living Things entity_type
    for ent_id, *_ in ENTITIES:
        egg_id = f"{ent_id}_spawn_egg"
        emit(
            egg_id,
            {
                "template": "minecraft:pig_spawn_egg",
                "components": {
                    "minecraft:entity_data": {"id": f"{NS}:{ent_id}"},
                },
            },
        )

    # Creative tab
    cc.write_json(
        MOD_DIR / "data" / NS / "horizon" / "creative_tab" / f"{NS}.json",
        {
            "title": "itemGroup.livingthings.livingthings",
            "icon": f"{NS}:ostrich_egg",
            "items": [f"{NS}:ostrich_nest"] + ids,
        },
    )
    # Clean-room block item definition for ostrich_nest
    cc.write_item_definition(MOD_DIR, NS, "ostrich_nest", f"{NS}:block/ostrich_nest_empty")
    return ids


def write_recipes() -> int:
    rdir = MOD_DIR / "data" / NS / "recipe"
    count = 0
    for raw, cooked in COOKABLE_PAIRS:
        cc.write_json(
            rdir / f"{cooked}.json",
            {
                "type": "minecraft:smelting",
                "ingredient": f"{NS}:{raw}",
                "result": {"id": f"{NS}:{cooked}"},
                "experience": 0.3,
                "cookingtime": 150,
            },
        )
        cc.write_json(
            rdir / f"{cooked}_from_smoking.json",
            {
                "type": "minecraft:smoking",
                "ingredient": f"{NS}:{raw}",
                "result": {"id": f"{NS}:{cooked}"},
                "experience": 0.3,
                "cookingtime": 100,
            },
        )
        cc.write_json(
            rdir / f"{cooked}_from_campfire_cooking.json",
            {
                "type": "minecraft:campfire_cooking",
                "ingredient": f"{NS}:{raw}",
                "result": {"id": f"{NS}:{cooked}"},
                "experience": 0.3,
                "cookingtime": 550,
            },
        )
        count += 3

    cc.write_json(
        rdir / "arrow_from_shark_tooth.json",
        {
            "type": "minecraft:crafting_shaped",
            "group": "arrow",
            "pattern": ["T", "I", "F"],
            "key": {
                "T": f"{NS}:shark_tooth",
                "I": f"#{NS}:stick",
                "F": "minecraft:feather",
            },
            "result": {"id": "minecraft:arrow", "count": 4},
        },
    )
    cc.write_json(
        rdir / "bone_meal_from_shark_tooth.json",
        {
            "type": "minecraft:crafting_shapeless",
            "group": "bonemeal",
            "ingredients": [f"{NS}:shark_tooth"],
            "result": {"id": "minecraft:bone_meal", "count": 3},
        },
    )
    cc.write_json(
        rdir / "lexicon.json",
        {
            "type": "minecraft:crafting_shapeless",
            "ingredients": ["minecraft:book", "minecraft:lapis_lazuli"],
            "result": {"id": f"{NS}:lexicon", "count": 1},
        },
    )
    return count + 3


def write_tags() -> int:
    count = 0
    # Own namespace tags
    own_block = {
        "drops_bananas": ["minecraft:jungle_leaves"],
    }
    for name, vals in own_block.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "tags" / "block" / f"{name}.json",
            {"replace": False, "values": vals},
        )
        count += 1

    own_item = {
        "stick": ["minecraft:stick"],
    }
    for name, vals in own_item.items():
        cc.write_json(
            MOD_DIR / "data" / NS / "tags" / "item" / f"{name}.json",
            {"replace": False, "values": vals},
        )
        count += 1

    # Vanilla gameplay tags matching jar data/minecraft/tags/*
    mc_entity = {
        "aquatic": [f"{NS}:mantaray", f"{NS}:seahorse", f"{NS}:shark"],
        "can_breathe_under_water": [
            f"{NS}:crab", f"{NS}:mantaray", f"{NS}:penguin", f"{NS}:seahorse", f"{NS}:shark",
        ],
        "freeze_immune_entity_types": [f"{NS}:penguin"],
        "impact_projectiles": [f"{NS}:thrown_ostrich_egg"],
        "powder_snow_walkable_mobs": [f"{NS}:penguin"],
        "undead": [f"{NS}:nether_knight"],
    }
    for name, vals in mc_entity.items():
        cc.write_json(
            MOD_DIR / "data" / "minecraft" / "tags" / "entity_type" / f"{name}.json",
            {"replace": False, "values": vals},
        )
        count += 1

    mc_item = {
        "eggs": [f"{NS}:ostrich_egg"],
        "head_armor": [f"{NS}:ancient_helmet"],
        "meat": [
            f"{NS}:crab", f"{NS}:cooked_crab",
            f"{NS}:ostrich", f"{NS}:cooked_ostrich",
            f"{NS}:elephant", f"{NS}:cooked_elephant",
            f"{NS}:lion", f"{NS}:cooked_lion",
            f"{NS}:giraffe", f"{NS}:cooked_giraffe",
        ],
    }
    for name, vals in mc_item.items():
        cc.write_json(
            MOD_DIR / "data" / "minecraft" / "tags" / "item" / f"{name}.json",
            {"replace": False, "values": vals},
        )
        count += 1
    return count


def write_biome_modifiers() -> int:
    bdir = MOD_DIR / "data" / NS / "neoforge" / "biome_modifier"
    count = 0
    for stem, ent_id, weight, min_c, max_c, biomes in BIOME_SPAWNS:
        cc.write_json(
            bdir / f"{stem}.json",
            {
                "type": "neoforge:add_spawns",
                "biomes": biomes,
                "spawners": {
                    "type": f"{NS}:{ent_id}",
                    "weight": weight,
                    "minCount": min_c,
                    "maxCount": max_c,
                },
            },
        )
        count += 1

    # Nether Knight spawns in Nether Fortresses (weight=15, min=1, max=2 per NetherKnightConfig)
    sdir = MOD_DIR / "data" / NS / "neoforge" / "structure_modifier"
    cc.write_json(
        sdir / "spawn_nether_knight.json",
        {
            "type": "neoforge:add_spawns",
            "structures": "minecraft:fortress",
            "spawners": {
                "type": f"{NS}:nether_knight",
                "weight": 15,
                "minCount": 1,
                "maxCount": 2,
            },
        },
    )
    count += 1
    return count


def write_loot_tables() -> int:
    # Ostrich nest: silk touch drops nest, otherwise 1-3 sticks.
    cc.write_json(
        MOD_DIR / "data" / NS / "loot_table" / "blocks" / "ostrich_nest.json",
        {
            "type": "minecraft:block",
            "pools": [
                {
                    "rolls": 1,
                    "entries": [
                        {
                            "type": "minecraft:alternatives",
                            "children": [
                                {
                                    "type": "minecraft:item",
                                    "name": f"{NS}:ostrich_nest",
                                    "conditions": [
                                        {
                                            "condition": "minecraft:match_tool",
                                            "predicate": {
                                                "predicates": {
                                                    "minecraft:enchantments": [
                                                        {
                                                            "enchantments": "minecraft:silk_touch",
                                                            "levels": {"min": 1},
                                                        }
                                                    ]
                                                }
                                            },
                                        }
                                    ],
                                },
                                {
                                    "type": "minecraft:item",
                                    "name": "minecraft:stick",
                                    "functions": [
                                        {
                                            "function": "minecraft:set_count",
                                            "count": {"min": 1, "max": 3},
                                        }
                                    ],
                                },
                            ],
                        }
                    ],
                }
            ],
        },
    )

    def item_drop(
        item: str,
        lo: int,
        hi: int,
        *,
        smeltable: bool = False,
        looting: tuple[int, int] | None = None,
    ) -> dict:
        funcs: list[dict] = [
            {
                "function": "minecraft:set_count",
                "count": {"type": "minecraft:uniform", "min": lo, "max": hi},
            }
        ]
        if looting is not None:
            funcs.append(
                {
                    "function": "minecraft:enchanted_count_increase",
                    "enchantment": "minecraft:looting",
                    "count": {"min": looting[0], "max": looting[1]},
                }
            )
        if smeltable:
            funcs.append(
                {
                    "function": "minecraft:furnace_smelt",
                    "conditions": [
                        {
                            "condition": "minecraft:entity_properties",
                            "entity": "this",
                            "predicate": {"flags": {"is_on_fire": True}},
                        }
                    ],
                }
            )
        return {"type": "minecraft:item", "name": item, "functions": funcs}

    def pool(entries: list[dict], *, rolls: object = 1, killed_by_player: bool = False) -> dict:
        p: dict = {"rolls": rolls, "entries": entries}
        if killed_by_player:
            p["conditions"] = [{"condition": "minecraft:killed_by_player"}]
        return p

    entity_loot: dict[str, list[dict]] = {
        "ancient_blaze": [
            pool([item_drop("minecraft:blaze_rod", 2, 4, looting=(1, 3))]),
            # Guaranteed boss drop (matches AncientBlazeEntity.dropCustomDeathLoot)
            pool([item_drop(f"{NS}:ancient_helmet", 1, 1)]),
        ],
        "baby_ender_dragon": [
            pool([
                item_drop("minecraft:chorus_flower", 0, 1),
                item_drop("minecraft:chorus_fruit", 0, 2),
            ]),
            pool([item_drop("minecraft:ender_pearl", 0, 1)]),
        ],
        "crab": [
            pool([item_drop(f"{NS}:crab", 1, 2, smeltable=True, looting=(0, 2))]),
            pool([item_drop(f"{NS}:crab_shell", 0, 1)]),
        ],
        "elephant": [
            pool([item_drop("minecraft:leather", 1, 2, looting=(0, 1))]),
            pool([item_drop("minecraft:bone", 0, 1, looting=(0, 1))], killed_by_player=True),
            pool([item_drop(f"{NS}:elephant", 1, 2, smeltable=True, looting=(0, 3))]),
        ],
        "flamingo": [
            pool([item_drop("minecraft:feather", 1, 2, looting=(0, 2))]),
            pool([item_drop("minecraft:pink_dye", 0, 1, looting=(0, 1))]),
        ],
        "giraffe": [
            pool([item_drop("minecraft:leather", 1, 2, looting=(0, 1))]),
            pool([item_drop(f"{NS}:giraffe", 2, 3, smeltable=True, looting=(0, 2))]),
        ],
        "koala": [pool([item_drop("minecraft:leather", 0, 1)])],
        "lion": [
            pool([item_drop("minecraft:leather", 1, 2, looting=(0, 1))]),
            pool([item_drop(f"{NS}:lion", 2, 3, smeltable=True, looting=(0, 2))]),
        ],
        "mantaray": [pool([item_drop("minecraft:cod", 1, 2, smeltable=True)])],
        "monkey": [
            pool([item_drop("minecraft:leather", 1, 2, looting=(0, 1))]),
            pool([item_drop(f"{NS}:banana", 0, 1, looting=(0, 1))]),
        ],
        "nether_knight": [pool([item_drop("minecraft:bone", 0, 3, looting=(1, 3))])],
        "ostrich": [
            pool([item_drop("minecraft:feather", 1, 2, looting=(0, 2))]),
            pool([item_drop(f"{NS}:ostrich", 1, 2, smeltable=True, looting=(0, 3))]),
        ],
        "owl": [pool([item_drop("minecraft:feather", 1, 2)])],
        "peacock": [pool([item_drop("minecraft:feather", 1, 2)])],
        "penguin": [
            pool([
                item_drop("minecraft:cod", 1, 2, smeltable=True, looting=(0, 2)),
                item_drop("minecraft:salmon", 1, 2, smeltable=True, looting=(0, 2)),
            ]),
        ],
        "raccoon": [pool([item_drop("minecraft:leather", 0, 1)])],
        "seahorse": [
            pool([
                {
                    "type": "minecraft:item",
                    "name": "minecraft:heart_of_the_sea",
                    "functions": [
                        {
                            "function": "minecraft:set_count",
                            "count": {"type": "minecraft:binomial", "n": 1, "p": 0.25},
                        }
                    ],
                }
            ]),
            pool([item_drop("minecraft:kelp", 2, 5)]),
            pool(
                [
                    {"type": "minecraft:item", "name": "minecraft:brain_coral"},
                    {"type": "minecraft:item", "name": "minecraft:tube_coral"},
                    {"type": "minecraft:item", "name": "minecraft:bubble_coral"},
                    {"type": "minecraft:item", "name": "minecraft:fire_coral"},
                    {"type": "minecraft:item", "name": "minecraft:horn_coral"},
                ],
                rolls={"min": 0, "max": 1},
            ),
        ],
        "shark": [
            pool([item_drop("minecraft:cod", 1, 2, smeltable=True, looting=(0, 1))]),
            pool([item_drop(f"{NS}:shark_tooth", 0, 3, looting=(0, 2))]),
        ],
        "shroomie": [pool([item_drop("minecraft:red_mushroom", 1, 2)])],
        "snail": [pool([item_drop("minecraft:slime_ball", 1, 2)])],
    }

    count = 1
    for ent_id, pools in entity_loot.items():
        table = {"type": "minecraft:entity", "pools": pools}
        cc.write_json(MOD_DIR / "data" / NS / "loot_table" / "entities" / f"{ent_id}.json", table)
        count += 1
    return count


def main() -> None:
    clear_generated()
    n_ent = write_entities()
    n_blk = write_blocks()
    items = write_items()
    n_rec = write_recipes()
    n_tag = write_tags()
    n_bio = write_biome_modifiers()
    n_loot = write_loot_tables()

    # Wire player's local jar for client-only ARR assets via [[jar]] layer (never copies asset bytes into mod/).
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=USE_JAR_PREFIXES)

    print(
        f"[ARR_USE_JAR] Generated clean-room data: entities={n_ent} blocks={n_blk} "
        f"items={len(items)} recipes={n_rec} tags={n_tag} biome_mods={n_bio} loot={n_loot}; "
        f"staged [[jar]] prefixes={USE_JAR_PREFIXES}"
    )


if __name__ == "__main__":
    main()
