#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Not Enough Glyphs from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL v2.1+).
All emitted assets and data stay strictly under the `not_enough_glyphs` namespace
so no foreign/parent-mod namespaces (`ars_nouveau`, `toomanyglyphs`, `arsomega`,
`ars_elemental`, `ars_controle`, `ars_scalaes`, `ars_trinkets`) collide in Horizon.
"""
from __future__ import annotations

import json
import shutil
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/not_enough_glyphs-1.21.1-4.6.2.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NS = "not_enough_glyphs"

# Complete catalog of glyphs from ArsNouveauRegistry (45 glyphs across all categories).
# Format: (id, display_name, category, fallback_texture, orig_model_path_in_jar)
GLYPHS: list[tuple[str, str, str, str, str | None]] = [
    # Effects (8)
    ("glyph_plow", "Plow", "effect", "effect", "assets/not_enough_glyphs/models/item/glyph_plow.json"),
    ("glyph_momentum", "Momentum", "effect", "effect", "assets/not_enough_glyphs/models/item/glyph_momentum.json"),
    ("glyph_ride", "Ride", "effect", "ride", "assets/not_enough_glyphs/models/item/glyph_ride.json"),
    ("glyph_feed", "Feed", "effect", "feed", "assets/not_enough_glyphs/models/item/glyph_feed.json"),
    ("glyph_chaining", "Chaining", "effect", "chaining", "assets/toomanyglyphs/models/item/glyph_chaining.json"),
    ("glyph_flatten", "Flatten", "effect", "flatten", "assets/arsomega/models/item/glyph_flatten.json"),
    ("glyph_resize", "Resize", "effect", "resize", "assets/ars_scalaes/models/item/glyph_resize.json"),
    ("glyph_reverse_direction", "Redirect Placement", "effect", "reverse_direction", "assets/toomanyglyphs/models/item/glyph_reverse_direction.json"),
    # Forms / Methods (6)
    ("glyph_trail", "Trail", "form", "trail", "assets/not_enough_glyphs/models/item/glyph_trail.json"),
    ("glyph_ray", "Ray", "form", "ray", "assets/toomanyglyphs/models/item/glyph_ray.json"),
    ("glyph_missile", "Missile", "form", "missile", "assets/arsomega/models/item/glyph_missile.json"),
    ("glyph_overhead", "Overhead", "form", "overhead", "assets/arsomega/models/item/glyph_overhead.json"),
    ("glyph_arc_projectile", "Arc Projectile", "form", "arc_projectile", "assets/ars_elemental/models/item/glyph_arc_projectile.json"),
    ("glyph_homing_projectile", "Homing Projectile", "form", "homing_projectile", "assets/ars_elemental/models/item/glyph_homing_projectile.json"),
    # Propagators (8)
    ("glyph_propagate_plane", "Propagate Plane", "propagator", "propagator_base", "assets/not_enough_glyphs/models/item/glyph_propagate_plane.json"),
    ("glyph_propagate_underfoot", "Propagate Underfoot", "propagator", "propagator_base", "assets/arsomega/models/item/glyph_propagate_underfoot.json"),
    ("glyph_propagate_projectile", "Propagate Projectile", "propagator", "propagator_base", "assets/arsomega/models/item/glyph_propagate_projectile.json"),
    ("glyph_propagate_self", "Propagate Self", "propagator", "propagator_base", "assets/arsomega/models/item/glyph_propagate_self.json"),
    ("glyph_propagate_missile", "Propagate Missile", "propagator", "missile", "assets/arsomega/models/item/glyph_propagate_missile.json"),
    ("glyph_propagate_overhead", "Propagate Overhead", "propagator", "overhead", "assets/arsomega/models/item/glyph_propagate_overhead.json"),
    ("glyph_propagator_arc", "Propagate Arc", "propagator", "arc_projectile", "assets/ars_elemental/models/item/glyph_propagator_arc.json"),
    ("glyph_propagator_homing", "Propagate Homing", "propagator", "homing_projectile", "assets/ars_elemental/models/item/glyph_propagator_homing.json"),
    # Filters (16)
    ("glyph_filter_light", "Filter: Light", "filter", "filter_light", "assets/not_enough_glyphs/models/item/glyph_filter_light.json"),
    ("glyph_filter_dark", "Filter: Dark", "filter", "filter_light", "assets/not_enough_glyphs/models/item/glyph_filter_dark.json"),
    ("glyph_filter_block", "Filter: Block", "filter", "filter_block", "assets/toomanyglyphs/models/item/glyph_filter_block.json"),
    ("glyph_filter_entity", "Filter: Entity", "filter", "filter_entity", "assets/toomanyglyphs/models/item/glyph_filter_entity.json"),
    ("glyph_filter_living", "Filter: Living", "filter", "filter_living", "assets/toomanyglyphs/models/item/glyph_filter_living.json"),
    ("glyph_filter_living_not_monster", "Filter: Not Monster", "filter", "filter_monster", "assets/toomanyglyphs/models/item/glyph_filter_living_not_monster.json"),
    ("glyph_filter_living_not_player", "Filter: Not Player", "filter", "filter_player", "assets/toomanyglyphs/models/item/glyph_filter_living_not_player.json"),
    ("glyph_filter_monster", "Filter: Monster", "filter", "filter_monster", "assets/toomanyglyphs/models/item/glyph_filter_monster.json"),
    ("glyph_filter_player", "Filter: Player", "filter", "filter_player", "assets/toomanyglyphs/models/item/glyph_filter_player.json"),
    ("glyph_filter_item", "Filter: Item", "filter", "filter_item", "assets/toomanyglyphs/models/item/glyph_filter_item.json"),
    ("glyph_filter_animal", "Filter: Animal", "filter", "filter_animal", "assets/toomanyglyphs/models/item/glyph_filter_animal.json"),
    ("glyph_filter_is_baby", "Filter: Baby", "filter", "filter_is_baby", "assets/toomanyglyphs/models/item/glyph_filter_is_baby.json"),
    ("glyph_filter_is_mature", "Filter: Mature", "filter", "filter_is_baby", "assets/toomanyglyphs/models/item/glyph_filter_is_mature.json"),
    ("glyph_filter_self", "Filter: Self", "filter", "filter", "assets/ars_trinkets/models/item/glyph_filter_self.json"),
    ("glyph_filter_not_self", "Filter: Not Self", "filter", "filter", "assets/ars_trinkets/models/item/glyph_filter_not_self.json"),
    ("glyph_filter_random", "Random Filter", "filter", "filter_base", "assets/ars_controle/models/item/glyph_filter_random.json"),
    # Contingencies (7)
    ("glyph_contingency_fall", "Contingency: Fall", "contingency", "contingency_fall", "assets/not_enough_glyphs/models/item/glyph_contingency_fall.json"),
    ("glyph_contingency_heal", "Contingency: Heal", "contingency", "contingency_heal", "assets/not_enough_glyphs/models/item/glyph_contingency_heal.json"),
    ("glyph_contingency_health", "Contingency: Heroics", "contingency", "contingency_health", "assets/not_enough_glyphs/models/item/glyph_contingency_health.json"),
    ("glyph_contingency_death", "Contingency: Death", "contingency", "contingency_death", "assets/not_enough_glyphs/models/item/glyph_contingency_death.json"),
    ("glyph_contingency_fire", "Contingency: Fire", "contingency", "contingency_fire", "assets/not_enough_glyphs/models/item/glyph_contingency_fire.json"),
    ("glyph_contingency_blink", "Contingency: Blink", "contingency", "contingency_blink", "assets/not_enough_glyphs/models/item/glyph_contingency_blink.json"),
    ("glyph_contingency_time", "Contingency: Expire", "contingency", "contingency_time", "assets/not_enough_glyphs/models/item/glyph_contingency_time.json"),
]

THREADS: list[tuple[str, str]] = [
    ("thread_fire_focus", "Cover Sigil: Fire Focus"),
    ("thread_water_focus", "Cover Sigil: Water Focus"),
    ("thread_earth_focus", "Cover Sigil: Earth Focus"),
    ("thread_air_focus", "Cover Sigil: Air Focus"),
    ("thread_shaper_focus", "Cover Sigil: Shaping Focus"),
    ("thread_summon_focus", "Cover Sigil: Summoning Focus"),
    ("thread_wild_magic", "Cover Sigil: Wild Magic"),
    ("thread_cheap_damage", "Cover Sigil: Pacific"),
    ("thread_slow_power", "Cover Sigil: Heavy Spell"),
    ("thread_sharp_paper", "Cover Sigil: Paper Cut"),
    ("thread_knockback", "Cover Sigil: Heavy Cover"),
    ("thread_scritchance", "Cover Sigil: Precision"),
    ("thread_scritdamage", "Cover Sigil: Devastation"),
]

# Vanilla-compatible recipes for Horizon (upstream uses ars_nouveau:glyph / enchanting_apparatus).
RECIPES: dict[str, dict] = {
    "spell_binder": {
        "type": "minecraft:crafting_shaped",
        "pattern": ["LLL", "LWL", "LLL"],
        "key": {"L": "minecraft:leather", "W": "minecraft:writable_book"},
        "result": {"id": f"{NS}:spell_binder", "count": 1},
    },
    "glyph_plow": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:stone_hoe", "minecraft:clay_ball"],
        "result": {"id": f"{NS}:glyph_plow", "count": 1},
    },
    "glyph_ride": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:saddle", "minecraft:amethyst_shard"],
        "result": {"id": f"{NS}:glyph_ride", "count": 1},
    },
    "glyph_feed": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:bread", "minecraft:golden_carrot"],
        "result": {"id": f"{NS}:glyph_feed", "count": 1},
    },
    "glyph_flatten": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:iron_shovel", "minecraft:anvil"],
        "result": {"id": f"{NS}:glyph_flatten", "count": 1},
    },
    "glyph_resize": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:red_mushroom", "minecraft:brown_mushroom"],
        "result": {"id": f"{NS}:glyph_resize", "count": 1},
    },
    "glyph_chaining": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:iron_chain", "minecraft:lapis_lazuli"],
        "result": {"id": f"{NS}:glyph_chaining", "count": 1},
    },
    "glyph_ray": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:spyglass", "minecraft:glowstone_dust"],
        "result": {"id": f"{NS}:glyph_ray", "count": 1},
    },
    "glyph_filter_light": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:torch"],
        "result": {"id": f"{NS}:glyph_filter_light", "count": 1},
    },
    "glyph_filter_dark": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:torch", "minecraft:black_dye"],
        "result": {"id": f"{NS}:glyph_filter_dark", "count": 1},
    },
    "glyph_filter_random": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:comparator", "minecraft:amethyst_shard"],
        "result": {"id": f"{NS}:glyph_filter_random", "count": 1},
    },
    "glyph_contingency_fall": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:repeater", "minecraft:feather"],
        "result": {"id": f"{NS}:glyph_contingency_fall", "count": 1},
    },
    "glyph_contingency_heal": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:repeater", "minecraft:honey_bottle"],
        "result": {"id": f"{NS}:glyph_contingency_heal", "count": 1},
    },
    "glyph_contingency_health": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:repeater", "minecraft:leather_chestplate"],
        "result": {"id": f"{NS}:glyph_contingency_health", "count": 1},
    },
    "glyph_contingency_death": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:repeater", "minecraft:totem_of_undying"],
        "result": {"id": f"{NS}:glyph_contingency_death", "count": 1},
    },
    "glyph_contingency_fire": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:repeater", "minecraft:magma_cream"],
        "result": {"id": f"{NS}:glyph_contingency_fire", "count": 1},
    },
    "glyph_contingency_blink": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:repeater", "minecraft:ender_pearl"],
        "result": {"id": f"{NS}:glyph_contingency_blink", "count": 1},
    },
    "glyph_contingency_time": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:repeater", "minecraft:clock"],
        "result": {"id": f"{NS}:glyph_contingency_time", "count": 1},
    },
    "thread_sharp_paper": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:iron_sword"],
        "result": {"id": f"{NS}:thread_sharp_paper", "count": 1},
    },
    "thread_knockback": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:piston"],
        "result": {"id": f"{NS}:thread_knockback", "count": 1},
    },
    "thread_wild_magic": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:amethyst_shard"],
        "result": {"id": f"{NS}:thread_wild_magic", "count": 1},
    },
    # Additional vanilla-compatible recipes matching upstream craftable glyphs & threads
    # (excluding glyph_momentum, which is disabled by default and has no upstream recipe).
    "glyph_reverse_direction": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:glass_pane", "minecraft:lapis_lazuli"],
        "result": {"id": f"{NS}:glyph_reverse_direction", "count": 1},
    },
    "glyph_trail": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:dragon_breath", "minecraft:echo_shard", "minecraft:feather"],
        "result": {"id": f"{NS}:glyph_trail", "count": 1},
    },
    "glyph_missile": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:firework_rocket", "minecraft:blaze_powder"],
        "result": {"id": f"{NS}:glyph_missile", "count": 1},
    },
    "glyph_overhead": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:compass", "minecraft:feather"],
        "result": {"id": f"{NS}:glyph_overhead", "count": 1},
    },
    "glyph_arc_projectile": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:arrow", "minecraft:snowball", "minecraft:slime_ball", "minecraft:ender_pearl"],
        "result": {"id": f"{NS}:glyph_arc_projectile", "count": 1},
    },
    "glyph_homing_projectile": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:nether_star", "minecraft:ender_eye", "minecraft:lapis_lazuli"],
        "result": {"id": f"{NS}:glyph_homing_projectile", "count": 1},
    },
    "glyph_propagate_plane": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:diamond_block", "minecraft:firework_star", "minecraft:lapis_lazuli"],
        "result": {"id": f"{NS}:glyph_propagate_plane", "count": 1},
    },
    "glyph_propagate_underfoot": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:lapis_lazuli", "minecraft:leather_boots"],
        "result": {"id": f"{NS}:glyph_propagate_underfoot", "count": 1},
    },
    "glyph_propagate_projectile": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:lapis_lazuli", "minecraft:arrow"],
        "result": {"id": f"{NS}:glyph_propagate_projectile", "count": 1},
    },
    "glyph_propagate_self": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:lapis_lazuli", "minecraft:glass_bottle"],
        "result": {"id": f"{NS}:glyph_propagate_self", "count": 1},
    },
    "glyph_propagate_missile": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:lapis_lazuli", f"{NS}:glyph_missile"],
        "result": {"id": f"{NS}:glyph_propagate_missile", "count": 1},
    },
    "glyph_propagate_overhead": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:lapis_lazuli", f"{NS}:glyph_overhead"],
        "result": {"id": f"{NS}:glyph_propagate_overhead", "count": 1},
    },
    "glyph_propagator_arc": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:lapis_lazuli", f"{NS}:glyph_arc_projectile"],
        "result": {"id": f"{NS}:glyph_propagator_arc", "count": 1},
    },
    "glyph_propagator_homing": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:lapis_lazuli", f"{NS}:glyph_homing_projectile"],
        "result": {"id": f"{NS}:glyph_propagator_homing", "count": 1},
    },
    "glyph_filter_block": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:cobblestone"],
        "result": {"id": f"{NS}:glyph_filter_block", "count": 1},
    },
    "glyph_filter_entity": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:iron_nugget"],
        "result": {"id": f"{NS}:glyph_filter_entity", "count": 1},
    },
    "glyph_filter_living": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:dandelion"],
        "result": {"id": f"{NS}:glyph_filter_living", "count": 1},
    },
    "glyph_filter_living_not_monster": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:oxeye_daisy"],
        "result": {"id": f"{NS}:glyph_filter_living_not_monster", "count": 1},
    },
    "glyph_filter_living_not_player": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:blue_orchid"],
        "result": {"id": f"{NS}:glyph_filter_living_not_player", "count": 1},
    },
    "glyph_filter_monster": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:lily_of_the_valley"],
        "result": {"id": f"{NS}:glyph_filter_monster", "count": 1},
    },
    "glyph_filter_player": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:poppy"],
        "result": {"id": f"{NS}:glyph_filter_player", "count": 1},
    },
    "glyph_filter_item": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:emerald"],
        "result": {"id": f"{NS}:glyph_filter_item", "count": 1},
    },
    "glyph_filter_animal": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:beef"],
        "result": {"id": f"{NS}:glyph_filter_animal", "count": 1},
    },
    "glyph_filter_is_baby": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:egg"],
        "result": {"id": f"{NS}:glyph_filter_is_baby", "count": 1},
    },
    "glyph_filter_is_mature": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:chicken"],
        "result": {"id": f"{NS}:glyph_filter_is_mature", "count": 1},
    },
    "glyph_filter_self": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:cornflower"],
        "result": {"id": f"{NS}:glyph_filter_self", "count": 1},
    },
    "glyph_filter_not_self": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:paper", "minecraft:allium"],
        "result": {"id": f"{NS}:glyph_filter_not_self", "count": 1},
    },
    "thread_fire_focus": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:blaze_powder", "minecraft:magma_cream"],
        "result": {"id": f"{NS}:thread_fire_focus", "count": 1},
    },
    "thread_water_focus": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:prismarine_shard", "minecraft:heart_of_the_sea"],
        "result": {"id": f"{NS}:thread_water_focus", "count": 1},
    },
    "thread_earth_focus": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:iron_block", "minecraft:emerald"],
        "result": {"id": f"{NS}:thread_earth_focus", "count": 1},
    },
    "thread_air_focus": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:feather", "minecraft:phantom_membrane"],
        "result": {"id": f"{NS}:thread_air_focus", "count": 1},
    },
    "thread_shaper_focus": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:amethyst_shard", "minecraft:lapis_lazuli"],
        "result": {"id": f"{NS}:thread_shaper_focus", "count": 1},
    },
    "thread_summon_focus": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:bone", "minecraft:ender_pearl"],
        "result": {"id": f"{NS}:thread_summon_focus", "count": 1},
    },
    "thread_cheap_damage": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:ghast_tear", "minecraft:feather", "minecraft:emerald"],
        "result": {"id": f"{NS}:thread_cheap_damage", "count": 1},
    },
    "thread_slow_power": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:iron_block", "minecraft:blaze_powder"],
        "result": {"id": f"{NS}:thread_slow_power", "count": 1},
    },
    "thread_scritchance": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:bow", "minecraft:rabbit_foot", "minecraft:quartz"],
        "result": {"id": f"{NS}:thread_scritchance", "count": 1},
    },
    "thread_scritdamage": {
        "type": "minecraft:crafting_shapeless",
        "ingredients": ["minecraft:string", "minecraft:paper", "minecraft:golden_sword", "minecraft:dragon_breath"],
        "result": {"id": f"{NS}:thread_scritdamage", "count": 1},
    },
}


def clean_dir(path: Path) -> None:
    if path.exists():
        shutil.rmtree(path)
    path.mkdir(parents=True, exist_ok=True)


def extract_textures(zf: zipfile.ZipFile) -> set[str]:
    """Copy bundled item & mob_effect PNGs into assets/not_enough_glyphs/textures/."""
    item_tex_names: set[str] = set()
    for name in zf.namelist():
        if not name.endswith(".png"):
            continue
        if name.startswith("assets/ars_nouveau/textures/item/"):
            rel = name.split("assets/ars_nouveau/textures/item/", 1)[1]
            dst = MOD_DIR / "assets" / NS / "textures" / "item" / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            dst.write_bytes(zf.read(name))
            item_tex_names.add(Path(rel).stem)
        elif name.startswith("assets/not_enough_glyphs/textures/"):
            rel = name.split("assets/not_enough_glyphs/textures/", 1)[1]
            dst = MOD_DIR / "assets" / NS / "textures" / rel
            dst.parent.mkdir(parents=True, exist_ok=True)
            dst.write_bytes(zf.read(name))
            if rel.startswith("item/"):
                item_tex_names.add(Path(rel).stem)
    return item_tex_names


def resolve_model_textures(
    zf: zipfile.ZipFile,
    orig_model_path: str | None,
    available_item_tex: set[str],
    fallback_tex: str,
) -> dict[str, str]:
    """Map model texture layers strictly into `not_enough_glyphs:item/*`, using fallback when an
    upstream texture lives in Ars Nouveau's external jar rather than this jar.
    Re-indexes sequentially starting at `layer0` so no model ever leaves `layer0` undefined.
    """
    resolved: list[str] = []
    if orig_model_path and orig_model_path in zf.namelist():
        try:
            raw = json.loads(zf.read(orig_model_path).decode("utf-8"))
            for key in sorted(raw.get("textures", {}).keys()):
                val = raw["textures"][key]
                if not isinstance(val, str):
                    continue
                stem = val.split("/")[-1]
                if stem in available_item_tex:
                    resolved.append(f"{NS}:item/{stem}")
        except Exception:
            pass
    if not resolved:
        resolved.append(f"{NS}:item/{fallback_tex}")
    return {f"layer{idx}": tex for idx, tex in enumerate(resolved)}


def build_lang(zf: zipfile.ZipFile) -> dict[str, str]:
    raw_lang: dict[str, str] = {}
    lang_path = "assets/not_enough_glyphs/lang/en_us.json"
    if lang_path in zf.namelist():
        raw_lang = json.loads(zf.read(lang_path).decode("utf-8"))

    lang: dict[str, str] = {
        f"itemGroup.{NS}": "Not Enough Glyphs",
        f"itemGroup.{NS}.main": "Not Enough Glyphs",
        f"item.{NS}.spell_binder": "Spell Binder",
        f"effect.{NS}.grow": "Grow",
        f"effect.{NS}.shrink": "Shrink",
        f"effect.{NS}.stuffed": "Stuffed",
        f"entity.{NS}.trailing_projectile": "Trailing Spell Projectile",
        f"entity.{NS}.missile_projectile": "Missile Spell Projectile",
    }
    for gid, display, _cat, _fb, _mp in GLYPHS:
        lang[f"item.{NS}.{gid}"] = display
    for tid, display in THREADS:
        lang[f"item.{NS}.{tid}"] = display
    # Carry through useful NEG and re-namespaced compat description keys strictly under our namespace.
    for k, v in raw_lang.items():
        if k.startswith(f"{NS}."):
            lang[k] = v
        elif ".glyph_desc." in k:
            suffix = k.split(".glyph_desc.", 1)[1]
            lang.setdefault(f"{NS}.glyph_desc.{suffix}", v)
        elif ".perk_desc." in k:
            suffix = k.split(".perk_desc.", 1)[1]
            lang.setdefault(f"{NS}.perk_desc.{suffix}", v)
        elif ".augment_desc." in k:
            suffix = k.split(".augment_desc.", 1)[1]
            lang.setdefault(f"{NS}.augment_desc.{suffix}", v)
    return dict(sorted(lang.items()))


def main() -> None:
    clean_dir(MOD_DIR / "assets")
    clean_dir(MOD_DIR / "data")

    with zipfile.ZipFile(JAR_PATH) as zf:
        item_tex = extract_textures(zf)

        all_item_ids: list[str] = ["spell_binder"]

        # 1. Spell Binder
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "item" / "spell_binder.json",
            {"template": "minecraft:writable_book", "max_stack_size": 1, "rarity": "uncommon"},
        )
        cc.write_json(
            MOD_DIR / "assets" / NS / "models" / "item" / "spell_binder.json",
            {
                "parent": "minecraft:item/generated",
                "textures": {"layer0": f"{NS}:item/spell_binder"},
            },
        )
        cc.write_item_definition(MOD_DIR, NS, "spell_binder")

        # 2. All 45 glyph items
        for gid, _display, _cat, fallback_tex, orig_model in GLYPHS:
            all_item_ids.append(gid)
            cc.write_json(
                MOD_DIR / "data" / NS / "horizon" / "item" / f"{gid}.json",
                {"template": "minecraft:paper", "max_stack_size": 64},
            )
            textures = resolve_model_textures(zf, orig_model, item_tex, fallback_tex)
            cc.write_json(
                MOD_DIR / "assets" / NS / "models" / "item" / f"{gid}.json",
                {"parent": "minecraft:item/generated", "textures": textures},
            )
            cc.write_item_definition(MOD_DIR, NS, gid)

        # 3. All 13 focus thread items
        for tid, _display in THREADS:
            all_item_ids.append(tid)
            cc.write_json(
                MOD_DIR / "data" / NS / "horizon" / "item" / f"{tid}.json",
                {"template": "minecraft:string", "max_stack_size": 16, "rarity": "uncommon"},
            )
            textures = resolve_model_textures(
                zf,
                f"assets/not_enough_glyphs/models/item/{tid}.json",
                item_tex,
                "blank_book_thread",
            )
            cc.write_json(
                MOD_DIR / "assets" / NS / "models" / "item" / f"{tid}.json",
                {"parent": "minecraft:item/generated", "textures": textures},
            )
            cc.write_item_definition(MOD_DIR, NS, tid)

        # 4. 3 mob effects with exact upstream scale attribute modifiers
        effects = {
            "grow": {
                "category": "neutral",
                "color": 0x4CE64C,
                "attribute_modifiers": [
                    {
                        "attribute": "minecraft:scale",
                        "id": f"{NS}:effects.grow",
                        "amount": 0.5,
                        "operation": "add_value",
                    }
                ],
            },
            "shrink": {
                "category": "neutral",
                "color": 0x4C8CE6,
                "attribute_modifiers": [
                    {
                        "attribute": "minecraft:scale",
                        "id": f"{NS}:effects.shrink",
                        "amount": -0.2,
                        "operation": "add_value",
                    }
                ],
            },
            "stuffed": {
                "category": "neutral",
                "color": 0xE6A84C,
                "attribute_modifiers": [
                    {
                        "attribute": "minecraft:scale",
                        "id": f"{NS}:effects.stuffed",
                        "amount": 0.025,
                        "operation": "add_value",
                    }
                ],
            },
        }
        for eid, spec in effects.items():
            cc.write_json(MOD_DIR / "data" / NS / "horizon" / "mob_effect" / f"{eid}.json", spec)

        # 5. 2 thrown projectile entity types (bound to glyph_trail / glyph_missile)
        entities = {
            "trailing_projectile": {
                "template": "minecraft:snowball",
                "item": f"{NS}:glyph_trail",
                "damage": 0.0,
            },
            "missile_projectile": {
                "template": "minecraft:snowball",
                "item": f"{NS}:glyph_missile",
                "damage": 2.0,
            },
        }
        for ent_id, spec in entities.items():
            cc.write_json(MOD_DIR / "data" / NS / "horizon" / "entity_type" / f"{ent_id}.json", spec)

        # 6. Creative tab containing all 59 items
        cc.write_json(
            MOD_DIR / "data" / NS / "horizon" / "creative_tab" / "main.json",
            {
                "title": f"itemGroup.{NS}.main",
                "icon": f"{NS}:spell_binder",
                "items": [f"{NS}:{iid}" for iid in all_item_ids],
            },
        )

        # 7. Entity type tag (ride_blacklist)
        ride_tag = "data/not_enough_glyphs/tags/entity_type/ride_blacklist.json"
        if ride_tag in zf.namelist():
            cc.write_json(
                MOD_DIR / ride_tag,
                json.loads(zf.read(ride_tag).decode("utf-8")),
            )

        # 8. Vanilla-compatible crafting recipes under data/not_enough_glyphs/recipe/
        for rid, rec in RECIPES.items():
            cc.write_json(MOD_DIR / "data" / NS / "recipe" / f"{rid}.json", rec)

        # 9. Language file
        lang = build_lang(zf)
        cc.write_json(MOD_DIR / "assets" / NS / "lang" / "en_us.json", lang)

    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    # Bundle NOTICE inside mod/ so cargo-horizon-mod packs it into the .hmod archive.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
    print(
        f"[PERMISSIVE_EXTRACT] items={len(all_item_ids)} "
        f"(glyphs={len(GLYPHS)}, threads={len(THREADS)}, binder=1) "
        f"effects={len(effects)} entities={len(entities)} "
        f"recipes={len(RECIPES)} textures={len(item_tex)} lang_keys={len(lang)}"
    )


if __name__ == "__main__":
    main()
