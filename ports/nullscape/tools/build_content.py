#!/usr/bin/env python3
"""Wire Nullscape's unmodified ATM10A jar via Horizon's [[jar]] external layer.

Asset policy: ARR_USE_JAR (Stardust Labs License).
NEVER copy upstream files from the jar into mod/ or the .hmod package.
Instead, `cargo-horizon-mod horizon-mod use-jar` records the exact SHA-512
reference in mod/horizon-mod.toml and stages the unmodified jar into
<game home>/jars/<sha512>.jar.
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/Nullscape_1.21.x_v1.2.14.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ['nullscape']
ASSET_POLICY = 'ARR_USE_JAR'

# Prefixes from Nullscape_1.21.x_v1.2.14.jar that Horizon 0342a42 loads cleanly
# without schema errors or breaking minecraft:the_end.
# Deliberately excluded due to verified Horizon 0342a42 / MC 26.4.1 gaps:
# - data/minecraft/{dimension,dimension_type,worldgen/biome,worldgen/noise_settings,
#   worldgen/density_function}: refused by mod_content.rs ("a mod may not change
#   vanilla's terrain; a world's data pack may").
# - data/nullscape/worldgen/biome: 1.21.0 schema triggers `invalid world generation
#   field: type` and prevents opening minecraft:the_end ([[jar]] ignores 1-21-2-overlay).
# - data/nullscape/worldgen/noise: rejected (`invalid world generation field: base_octave`).
# - data/nullscape/worldgen/density_function: rejected (`invalid world generation field: left`).
# - data/nullscape/worldgen/{configured_feature,configured_carver}: ignored (26.3+
#   renamed these to `feature` and `carver`).
# - data/nullscape/advancement: skipped (`No key type in minecraft:loot_condition_type`).
TAKE_PREFIXES = [
    "data/nullscape/tags",
    "data/nullscape/structure",
    "data/nullscape/worldgen/structure",
    "data/nullscape/worldgen/structure_set",
    "data/nullscape/worldgen/template_pool",
    "data/nullscape/worldgen/processor_list",
    "data/nullscape/worldgen/placed_feature",
    "data/nullscape/function",
    "data/minecraft/tags",
    "data/minecraft/loot_table",
    "data/minecraft/worldgen/structure_set",
    "data/c/tags",
    "data/forge/tags",
]


def main():
    if ASSET_POLICY != "ARR_USE_JAR":
        raise SystemExit(f"Unexpected asset policy {ASSET_POLICY!r} for nullscape")
    if not JAR_PATH.is_file():
        raise SystemExit(f"Source jar missing: {JAR_PATH}")
    cc.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=TAKE_PREFIXES)
    print(f"[ARR_USE_JAR] Staged {JAR_PATH.name} with {len(TAKE_PREFIXES)} take prefixes.")


if __name__ == "__main__":
    main()
