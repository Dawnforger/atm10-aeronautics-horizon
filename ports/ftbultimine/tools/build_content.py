#!/usr/bin/env python3
"""Generate clean-room functional data tags for FTB Ultimine (`ftbultimine`).

Asset policy: CLEAN_ROOM_ORIGINAL
No upstream textures, models, sounds, lang files, or tag files are copied from the jar.
Only clean-room functional JSON tags under `data/ftbultimine/tags/` are generated so
server/data-pack integrations can customize block/tool allow & deny lists.
"""
import json
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

CLEAN_ROOM_TAGS = {
    "data/ftbultimine/tags/block/block_whitelist.json": {
        "replace": False,
        "values": [],
    },
    "data/ftbultimine/tags/block/excluded_blocks.json": {
        "replace": False,
        "values": [],
    },
    "data/ftbultimine/tags/block/farmland_tillable.json": {
        "replace": False,
        "values": [
            {"id": "#forge:dirt", "required": False},
            {"id": "#c:dirt", "required": False},
            "minecraft:dirt",
            "minecraft:grass_block",
            "minecraft:coarse_dirt",
        ],
    },
    "data/ftbultimine/tags/block/shovel_flattenable.json": {
        "replace": False,
        "values": [
            {"id": "#forge:dirt", "required": False},
            {"id": "#c:dirt", "required": False},
            "minecraft:dirt",
            "minecraft:grass_block",
            "minecraft:coarse_dirt",
        ],
    },
    "data/ftbultimine/tags/block/single_crop_harvesting_blacklist.json": {
        "replace": False,
        "values": [],
    },
    "data/ftbultimine/tags/item/excluded_tools.json": {
        "replace": False,
        "values": [
            {"id": "#ftbultimine:excluded_tools/strict", "required": False},
        ],
    },
    "data/ftbultimine/tags/item/excluded_tools/strict.json": {
        "replace": False,
        "values": [
            {"id": "mininggadgets:mininggadget", "required": False},
            {"id": "ars_nouveau:wand", "required": False},
            {"id": "ars_nouveau:novice_spell_book", "required": False},
            {"id": "ars_nouveau:creative_spell_book", "required": False},
            {"id": "ars_nouveau:archmage_spell_book", "required": False},
            {"id": "ars_nouveau:apprentice_spell_book", "required": False},
        ],
    },
    "data/ftbultimine/tags/item/included_tools.json": {
        "replace": False,
        "values": [],
    },
}


def validate_tag_safety(rel: str, body: dict) -> None:
    """Enforce MC 26.4.1 tag safety: non-minecraft/non-self refs must have required=false."""
    for entry in body.get("values", []):
        if isinstance(entry, str):
            raw = entry.lstrip("#")
            ns = raw.split(":", 1)[0] if ":" in raw else "minecraft"
            if ns not in ("minecraft", "ftbultimine"):
                raise SystemExit(
                    f"Tag safety violation in {rel}: foreign ref {entry!r} missing required=false"
                )
        elif isinstance(entry, dict):
            raw = str(entry.get("id", "")).lstrip("#")
            ns = raw.split(":", 1)[0] if ":" in raw else "minecraft"
            if ns not in ("minecraft", "ftbultimine") and entry.get("required") is not False:
                raise SystemExit(
                    f"Tag safety violation in {rel}: foreign ref {entry!r} must set required=false"
                )


def main():
    # Ensure NO assets from upstream ARR jar are present.
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        entries = list(assets_dir.rglob("*"))
        if any(p.is_file() for p in entries):
            raise SystemExit(
                f"CLEAN_ROOM_ORIGINAL violation: unexpected asset files in {assets_dir}"
            )

    written = 0
    for rel, body in CLEAN_ROOM_TAGS.items():
        validate_tag_safety(rel, body)
        out = MOD_DIR / rel
        out.parent.mkdir(parents=True, exist_ok=True)
        out.write_text(json.dumps(body, indent=2) + "\n", encoding="utf-8")
        written += 1
    print(f"[ARR clean-room] wrote {written} data tag files under data/ftbultimine/tags/ (0 assets copied)")


if __name__ == "__main__":
    main()
