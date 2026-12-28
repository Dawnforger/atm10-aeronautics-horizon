#!/usr/bin/env python3
"""Generate mod/assets and mod/data for AttributeFix from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (LGPL 2.1)
Upstream jar has 0 blockstates, 0 item models, 0 lang keys, and 0 data files.
This script extracts upstream license attribution and logo, and emits clean
en_us.json keys for Horizon's Options > Mods settings screen.
"""
import json
import sys
import zipfile
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path('/home/dawn/Desktop/atm10A server files/mods/attributefix-neoforge-1.21.1-21.1.3.jar')
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ['attributefix']
ASSET_POLICY = 'PERMISSIVE_EXTRACT'

LANG_KEYS = {
    "attributefix.setting.enabled": "Enable AttributeFix",
    "attributefix.setting.enabled.tooltip": "Apply configured attribute bound widenings on game start (requires restart).",
    "attributefix.setting.max_health": "Max Health Cap",
    "attributefix.setting.max_health.tooltip": "Upper bound for minecraft:max_health (default 1000000, requires restart).",
    "attributefix.setting.armor": "Armor Cap",
    "attributefix.setting.armor.tooltip": "Upper bound for minecraft:armor (default 1000000, requires restart).",
    "attributefix.setting.armor_toughness": "Armor Toughness Cap",
    "attributefix.setting.armor_toughness.tooltip": "Upper bound for minecraft:armor_toughness (default 1000000, requires restart).",
    "attributefix.setting.attack_damage": "Attack Damage Cap",
    "attributefix.setting.attack_damage.tooltip": "Upper bound for minecraft:attack_damage (default 1000000, requires restart).",
    "attributefix.setting.attack_knockback": "Attack Knockback Cap",
    "attributefix.setting.attack_knockback.tooltip": "Upper bound for minecraft:attack_knockback (default 1000000, requires restart).",
}


def extract_logo() -> bool:
    with zipfile.ZipFile(JAR_PATH) as zf:
        if "logo_attributefix.png" in zf.namelist():
            out_dir = MOD_DIR / "assets" / "attributefix"
            out_dir.mkdir(parents=True, exist_ok=True)
            (out_dir / "logo.png").write_bytes(zf.read("logo_attributefix.png"))
            return True
    return False


def write_lang() -> int:
    lang_dir = MOD_DIR / "assets" / "attributefix" / "lang"
    lang_dir.mkdir(parents=True, exist_ok=True)
    lang_path = lang_dir / "en_us.json"
    lang_path.write_text(json.dumps(LANG_KEYS, indent=2) + "\n", encoding="utf-8")
    return len(LANG_KEYS)


def extract_license() -> bool:
    with zipfile.ZipFile(JAR_PATH) as zf:
        if "license_attributefix.txt" in zf.namelist():
            (PORT_DIR / "LICENSE-UPSTREAM.txt").write_bytes(zf.read("license_attributefix.txt"))
            return True
    return False


def main():
    if ASSET_POLICY == "PERMISSIVE_EXTRACT":
        counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
        assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
        cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
        lic = extract_license()
        logo = extract_logo()
        lang_count = write_lang()
        print(f"[PERMISSIVE] data={counts} assets={assets} license={lic} logo={logo} lang_keys={lang_count}")
    else:
        print(f"[ARR] Skipping asset extraction for {JAR_PATH.name}.")


if __name__ == "__main__":
    main()
