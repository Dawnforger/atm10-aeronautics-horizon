#!/usr/bin/env python3
"""Generate clean-room Horizon assets for AE2:Crafting Tree (`ae2ct`).

Asset policy: CLEAN_ROOM_ORIGINAL
IMPORTANT: We NEVER copy upstream textures, models, sounds, screen JSONs, or
lang files from ae2ct-1.21.1-1.1.1.jar into mod/assets/ or the .hmod.
All GUI frames/connectors are rendered procedurally in Rust (mod/src/ui.rs),
and the lang file below contains 100% original clean-room wording for the
Horizon port's settings page and commands.
"""
import json
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"

# 100% original clean-room English strings for Horizon's Options > Mods screen
# and in-game labels (NOT copied from the upstream jar).
CLEAN_ROOM_LANG_EN_US = {
    "ae2ct.setting.use_compact_tree": "Compact Tree Layout",
    "ae2ct.setting.use_compact_tree.tooltip": "Pack sibling recipe branches tightly instead of spacing each leaf column apart.",
    "ae2ct.setting.screenshot_show_count": "Include Counts in Export",
    "ae2ct.setting.screenshot_show_count.tooltip": "Overlay item and fluid quantities onto exported crafting tree PNG diagrams.",
    "ae2ct.setting.show_missing_only_by_default": "Filter Missing Only by Default",
    "ae2ct.setting.show_missing_only_by_default.tooltip": "Open the crafting tree showing only branches that have missing ingredients.",
}


def main() -> None:
    lang_path = MOD_DIR / "assets" / "ae2ct" / "lang" / "en_us.json"
    lang_path.parent.mkdir(parents=True, exist_ok=True)
    lang_path.write_text(
        json.dumps(CLEAN_ROOM_LANG_EN_US, indent=2, ensure_ascii=False) + "\n",
        encoding="utf-8",
    )
    print(f"[ARR clean-room] Wrote {len(CLEAN_ROOM_LANG_EN_US)} original lang keys to {lang_path.relative_to(PORT_DIR)}")


if __name__ == "__main__":
    main()
