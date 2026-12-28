#!/usr/bin/env python3
"""Build a clean-room MC 26.4.1 Resource Pack providing ONLY missing `assets/<ns>/items/*.json`
model pointers for older-Horizon (26.3) registry mods installed in `atm10a-live` (e.g. mekanism,
mekanismtools, integrateddynamics, functionalstorage, etc.).

Zero third-party `.hmod` files are modified and zero artwork is copied.
"""
import json
import zipfile
from pathlib import Path

BASE = Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
DIST = BASE / "dist"
LIVE_DIR = Path.home() / ".local" / "share" / "horizon" / "instances" / "atm10a-live"
OUT_ZIP = DIST / "atm10a_26_4_1_registry_item_models.zip"

HOT_WORDS = ("molten", "lava", "magma", "blazing", "fiery", "blaze", "hell", "pyro", "slag", "plasma")


def pick_bucket_model(name: str) -> str:
    low = name.lower()
    return "minecraft:item/lava_bucket" if any(w in low for w in HOT_WORDS) else "minecraft:item/water_bucket"


def main():
    our_ids = {p.stem for p in DIST.glob("*.hmod")}
    our_ids.add("occultism_horizon")

    added: dict[str, str] = {}
    counts: dict[str, int] = {}

    for sub in ("horizon-native-mods", "horizon-mods"):
        mdir = LIVE_DIR / sub
        if not mdir.exists():
            continue
        for hp in sorted(mdir.glob("*.hmod")):
            pid = hp.stem
            if pid in our_ids:
                continue
            with zipfile.ZipFile(hp) as z:
                names = set(z.namelist())
                existing_items = {n for n in names if n.startswith("assets/") and "/items/" in n and n.endswith(".json")}
                block_models: dict[str, set[str]] = {}
                for n in names:
                    if n.startswith("assets/") and "/models/block/" in n and n.endswith(".json"):
                        parts = n.split("/")
                        if len(parts) == 5 and parts[1] != "minecraft":
                            block_models.setdefault(parts[1], set()).add(parts[4][:-5])

                mod_added = 0
                # 1. Every models/item/<name>.json lacking assets/<ns>/items/<name>.json
                for n in sorted(names):
                    if not n.startswith("assets/") or "/models/item/" not in n or not n.endswith(".json"):
                        continue
                    parts = n.split("/")
                    if len(parts) != 5 or parts[1] == "minecraft":
                        continue
                    ns, fname = parts[1], parts[4][:-5]
                    item_key = f"assets/{ns}/items/{fname}.json"
                    if item_key in existing_items or item_key in added:
                        continue
                    raw = z.read(n).decode("utf-8", errors="ignore")
                    if "neoforge:fluid_container" in raw or "forge:fluid_container" in raw or "neoforge:item/bucket" in raw:
                        target_model = pick_bucket_model(fname)
                    else:
                        target_model = f"{ns}:item/{fname}"
                    added[item_key] = json.dumps({"model": {"type": "minecraft:model", "model": target_model}}, indent=2) + "\n"
                    mod_added += 1

                # 2. Every horizon/block/<name>.json (item != false) lacking items/<name>.json & models/item/<name>.json
                for n in sorted(names):
                    if not n.startswith("data/") or "/horizon/block/" not in n or not n.endswith(".json"):
                        continue
                    parts = n.split("/")
                    if len(parts) != 5 or parts[1] == "minecraft":
                        continue
                    ns, fname = parts[1], parts[4][:-5]
                    item_key = f"assets/{ns}/items/{fname}.json"
                    if item_key in existing_items or item_key in added:
                        continue
                    try:
                        bobj = json.loads(z.read(n).decode("utf-8", errors="replace"))
                    except Exception:
                        continue
                    if bobj.get("item") is False:
                        continue
                    if fname in block_models.get(ns, ()):
                        added[item_key] = json.dumps({"model": {"type": "minecraft:model", "model": f"{ns}:block/{fname}"}}, indent=2) + "\n"
                        mod_added += 1

                if mod_added:
                    counts[pid] = mod_added

    mcmeta = {
        "pack": {
            "description": "Clean-room MC 26.4.1 item model pointers for 26.3 Horizon registry mods (ATM10A Live)",
            "pack_format": 104,
            "min_format": [104, 0],
            "max_format": [104, 0],
        }
    }

    OUT_ZIP.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(OUT_ZIP, "w", compression=zipfile.ZIP_DEFLATED) as zout:
        zout.writestr("pack.mcmeta", json.dumps(mcmeta, indent=2) + "\n")
        for k, v in sorted(added.items()):
            zout.writestr(k, v)

    print(f"Wrote {OUT_ZIP} ({len(added)} item pointers across {len(counts)} registry mods)")
    for k, v in sorted(counts.items(), key=lambda x: -x[1]):
        print(f"  {k:30s}: {v}")


if __name__ == "__main__":
    main()
