#!/usr/bin/env python3
"""Content preparation script for Sable (`sable`).

Asset policy: CLEAN_ROOM_ORIGINAL (PolyForm Shield License 1.0.0)
Upstream Sable contains 0 block/item textures, 0 blockstates, 0 item models, and 0 sounds
(only Flywheel/Veil GLSL shaders and assets/sable/lang/en_us.json). Under CLEAN_ROOM_ORIGINAL we
MUST NOT copy upstream assets, shaders, lang files, or data files into mod/assets/ or mod/data/.
All physics definitions, material tables, and command logic live in clean-room Rust code.
"""
from pathlib import Path

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/sable-neoforge-1.21.1-2.0.6.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["sable"]
ASSET_POLICY = "CLEAN_ROOM_ORIGINAL"


def main() -> None:
    assets_dir = MOD_DIR / "assets"
    data_dir = MOD_DIR / "data"
    assets_dir.mkdir(parents=True, exist_ok=True)
    data_dir.mkdir(parents=True, exist_ok=True)

    leaked_assets = [p for p in assets_dir.rglob("*") if p.is_file()]
    leaked_data = [p for p in data_dir.rglob("*") if p.is_file()]
    if leaked_assets or leaked_data:
        raise SystemExit(
            f"[ARR] Refusing to pack upstream files in mod/: "
            f"assets={len(leaked_assets)} data={len(leaked_data)}"
        )

    print(
        f"[CLEAN_ROOM_ORIGINAL] {JAR_PATH.name}: 0 files staged (clean-room Rust port; "
        f"no textures/models/sounds in upstream jar)."
    )


if __name__ == "__main__":
    main()
