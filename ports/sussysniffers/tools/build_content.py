#!/usr/bin/env python3
"""Generate clean-room data tags for Sussy Sniffers (`sussysniffers`).

Asset policy: CLEAN_ROOM_ORIGINAL
- NEVER extracts or copies upstream textures, models, sounds, or lang files into
  `mod/assets/` or `.hmod`.
- Writes only the two clean-room tag JSON files referencing vanilla/optional ids.
- `mod/horizon-mod.toml` declares `[[jar]]` with the exact SHA-512 of
  `sussysniffers-1.21.1-0.1.3.jar` (`take = ["assets/sussysniffers"]`) per CLEAN_ROOM_ORIGINAL.
  Note: `cargo-horizon-mod check` currently reports "not found by SHA-512" because
  this CurseForge jar is absent from Modrinth's SHA-512 index, and Horizon 0342a42
  does not expose a hook to swap a vanilla `SnifferRenderer`'s base texture.
"""
import sys
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/sussysniffers-1.21.1-0.1.3.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSET_POLICY = "CLEAN_ROOM_ORIGINAL"


def write_clean_room_tags() -> None:
    # Clean-room expansion of #minecraft:sniffer_diggable_block
    # (suspicious sand & gravel + optional Allthemodium suspicious blocks).
    cc.write_json(
        MOD_DIR / "data" / "minecraft" / "tags" / "block" / "sniffer_diggable_block.json",
        {
            "replace": False,
            "values": [
                "minecraft:suspicious_sand",
                "minecraft:suspicious_gravel",
                {"id": "allthemodium:suspicious_soul_sand", "required": False},
                {"id": "allthemodium:suspicious_clay", "required": False},
            ],
        },
    )

    # Clean-room definition of #sussysniffers:sniffer_tame.
    cc.write_json(
        MOD_DIR / "data" / "sussysniffers" / "tags" / "item" / "sniffer_tame.json",
        {
            "replace": False,
            "values": [
                "minecraft:pitcher_plant",
                "minecraft:torchflower",
            ],
        },
    )


def ensure_no_arr_assets() -> None:
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        files = [p for p in assets_dir.rglob("*") if p.is_file()]
        if files:
            raise RuntimeError(
                f"CLEAN_ROOM_ORIGINAL policy violation: unexpected files in {assets_dir}: {files}"
            )


def main() -> None:
    assert ASSET_POLICY == "CLEAN_ROOM_ORIGINAL"
    ensure_no_arr_assets()
    write_clean_room_tags()
    print("[CLEAN_ROOM_ORIGINAL] Wrote 2 clean-room tag files; 0 upstream assets copied.")


if __name__ == "__main__":
    main()
