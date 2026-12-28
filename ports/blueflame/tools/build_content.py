#!/usr/bin/env python3
"""Content staging script for Blue Flame Burning (`blueflame`).

Asset policy: ARR_USE_JAR

The upstream jar (`blueflame-1.21.1-1.1.1.jar`) contains:
- 0 textures, 0 models, 0 sounds, 0 lang files (it reuses vanilla `block/soul_fire_0` & `block/soul_fire_1`)
- 1 fluid tag (`data/blueflame/tags/fluid/soul_flame_source.json`) listing optional ATM10 fluids
  (`allthemodium:soul_lava`, `allthemodium:flowing_soul_lava`).

To honor `ARR_USE_JAR` strictly and avoid blocking headless server loads when the original jar
is not staged in `<game home>/jars/`, we do NOT copy any jar files into `mod/assets/` or `mod/data/`.
Instead, the clean-room Rust rules check the live merged `#blueflame:soul_flame_source` tag via
`Host::fluid_in_tag` AND recognize the functional ATM10 default IDs in `rules.rs`.
"""
from pathlib import Path

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/blueflame-1.21.1-1.1.1.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "ARR_USE_JAR"


def main():
    assets_dir = MOD_DIR / "assets"
    data_dir = MOD_DIR / "data"
    assets_files = [p for p in assets_dir.rglob("*") if p.is_file()] if assets_dir.exists() else []
    data_files = [p for p in data_dir.rglob("*") if p.is_file()] if data_dir.exists() else []
    if assets_files or data_files:
        raise SystemExit(
            f"[ARR] Refusing unexpected extracted files in mod/: "
            f"assets={len(assets_files)} data={len(data_files)}"
        )
    print(
        f"[ARR] {JAR_PATH.name}: clean-room native port (0 copied assets, 0 copied data files; "
        "soul_flame_source defaults handled in rules.rs + live tag query)."
    )


if __name__ == "__main__":
    main()
