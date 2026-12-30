#!/usr/bin/env python3
"""Generate mod/assets and mod/data for Mekanistic Routers from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT license, Matyrobbrt).
"""
import io
import json
import shutil
import sys
import zipfile
from pathlib import Path

from PIL import Image, ImageDraw

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/mekanisticrouters-1.2.0.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["mekanisticrouters"]
MOD_ID = "mekanisticrouters"

# Exact upstream TintColor RGB values from the decompiled Java classes.
ITEMS = {
    "chemical_module_mk1": {
        "kind": "module",
        "tint": (219, 149, 249),
        "overlay": "assets/mekanisticrouters/textures/item/module/chemical_module_mk1.png",
        "template": "minecraft:paper",
        "max_stack": 64,
    },
    "chemical_module_mk2": {
        "kind": "module",
        "tint": (237, 204, 251),
        "overlay": "assets/mekanisticrouters/textures/item/module/chemical_module_mk2.png",
        "template": "minecraft:paper",
        "max_stack": 64,
    },
    "chemical_refill_module": {
        "kind": "module",
        "tint": (175, 114, 249),
        "overlay": "assets/mekanisticrouters/textures/item/module/chemical_refill_module.png",
        "template": "minecraft:paper",
        "max_stack": 64,
    },
    "chemical_upgrade": {
        "kind": "upgrade",
        "tint": (229, 182, 249),
        "overlay": "assets/mekanisticrouters/textures/item/upgrade/chemical_upgrade.png",
        "template": "minecraft:paper",
        "max_stack": 64,
    },
}


def make_card_base(kind: str, tint: tuple[int, int, int], size: int) -> Image.Image:
    """Create a clean-room procedural module/upgrade card base matching the overlay size."""
    s = size
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    r, g, b = tint
    dark = (max(0, r - 80), max(0, g - 80), max(0, b - 80), 255)
    mid = (r, g, b, 255)
    light = (min(255, r + 35), min(255, g + 35), min(255, b + 35), 255)
    frame_dark = (44, 42, 52, 255)
    frame_light = (92, 88, 108, 255)

    pad = max(1, s // 16)
    if kind == "module":
        # Rounded circuit module card with top gold/iron contacts.
        draw.rounded_rectangle([pad, pad * 2, s - pad - 1, s - pad - 1], radius=max(1, s // 8), fill=frame_dark, outline=frame_light)
        inner = pad * 2
        draw.rounded_rectangle([inner, inner + pad, s - inner - 1, s - inner - 1], radius=max(1, s // 12), fill=mid, outline=dark)
        draw.line([inner + 1, inner + pad + 1, s - inner - 2, inner + pad + 1], fill=light)
        # Contact pins along top edge.
        pin_h = max(1, s // 16)
        for px in range(inner + pad, s - inner - pad, max(2, s // 5)):
            draw.rectangle([px, pad, px + max(1, s // 16) - 1, pad + pin_h], fill=(214, 186, 98, 255))
    else:
        # Diamond/chamfered upgrade chip.
        draw.rounded_rectangle([pad * 2, pad, s - pad * 2 - 1, s - pad - 1], radius=max(1, s // 6), fill=frame_dark, outline=frame_light)
        inner = pad * 3
        draw.rounded_rectangle([inner, pad * 2, s - inner - 1, s - pad * 2 - 1], radius=max(1, s // 8), fill=mid, outline=dark)
        draw.line([inner + 1, pad * 2 + 1, s - inner - 2, pad * 2 + 1], fill=light)
        # Corner rivets.
        for rx, ry in [(inner, pad * 2), (s - inner - 1, pad * 2), (inner, s - pad * 2 - 1), (s - inner - 1, s - pad * 2 - 1)]:
            draw.point((rx, ry), fill=light)
    return img


def composite_item_icon(z: zipfile.ZipFile, spec: dict, out_path: Path) -> None:
    """Composite the MIT-licensed overlay PNG over a clean-room tinted card base."""
    overlay_bytes = z.read(spec["overlay"])
    overlay = Image.open(io.BytesIO(overlay_bytes)).convert("RGBA")
    size = max(16, overlay.width, overlay.height)
    base = make_card_base(spec["kind"], spec["tint"], size)
    if overlay.size != (size, size):
        overlay = overlay.resize((size, size), Image.NEAREST)
    combined = Image.alpha_composite(base, overlay)
    out_path.parent.mkdir(parents=True, exist_ok=True)
    combined.save(out_path, format="PNG")


def normalize_lang(mod_dir: Path) -> None:
    lang_path = mod_dir / "assets" / MOD_ID / "lang" / "en_us.json"
    if not lang_path.exists():
        return
    lang = json.loads(lang_path.read_text(encoding="utf-8"))
    # Fix minor formatting typo in upstream en_us.json ("§a§Chemical..." -> "§a§nChemical...").
    for k, v in list(lang.items()):
        if isinstance(v, str) and "§a§Chemical" in v:
            lang[k] = v.replace("§a§Chemical", "§a§nChemical")
    # Ensure item titles exist for all 4 declared items and add concise port helper keys.
    lang.setdefault("item.mekanisticrouters.chemical_module_mk1", "Chemical Module Mk1")
    lang.setdefault("item.mekanisticrouters.chemical_module_mk2", "Chemical Module Mk2")
    lang.setdefault("item.mekanisticrouters.chemical_refill_module", "Chemical Refill Module")
    lang.setdefault("item.mekanisticrouters.chemical_upgrade", "Chemical Transfer Upgrade")
    lang["mekanisticrouters.command.header"] = "Mekanistic Routers (Horizon Port)"
    cc.write_json(lang_path, lang)


def normalize_advancements(mod_dir: Path) -> int:
    """Convert 1.21.1 advancement schemas to Horizon 26.4.1 (`recipe_unlocked`: `recipe` -> `recipes`)."""
    adv_dir = mod_dir / "data" / MOD_ID / "advancement"
    if not adv_dir.exists():
        return 0
    updated = 0
    for path in sorted(adv_dir.rglob("*.json")):
        data = json.loads(path.read_text(encoding="utf-8"))
        changed = False
        criteria = data.get("criteria")
        if isinstance(criteria, dict):
            for crit in criteria.values():
                if not isinstance(crit, dict):
                    continue
                if crit.get("trigger") == "minecraft:recipe_unlocked":
                    cond = crit.get("conditions")
                    if isinstance(cond, dict) and "recipe" in cond and "recipes" not in cond:
                        cond["recipes"] = cond.pop("recipe")
                        changed = True
        if changed:
            cc.write_json(path, data)
            updated += 1
    return updated


def stage_cross_mod_data(mod_dir: Path, port_dir: Path) -> tuple[int, int]:
    """Move recipes referencing absent mods/tags out of active `mod/data/` into `optional_data/`.

    For the 3 active recipes (`mk2`, `mk2_x4`, `refill`), rewrite their advancement trigger
    to unlock on the active `mekanisticrouters:*` input instead of absent `modularrouters:blank_module`.
    """
    opt_root = port_dir / "optional_data" / "modularrouters"
    if opt_root.exists():
        shutil.rmtree(opt_root)

    active_recipe_dir = mod_dir / "data" / MOD_ID / "recipe"
    active_adv_dir = mod_dir / "data" / MOD_ID / "advancement" / "recipes" / "misc"
    opt_recipe_dir = opt_root / "recipe"
    opt_adv_dir = opt_root / "advancement" / "recipes" / "misc"

    def refs_absent_ns(text: str) -> bool:
        return '"modularrouters:' in text or '"c:' in text

    staged_recipes = 0
    active_recipes: set[str] = set()
    if active_recipe_dir.exists():
        for path in sorted(active_recipe_dir.glob("*.json")):
            raw = path.read_text(encoding="utf-8")
            if refs_absent_ns(raw):
                opt_recipe_dir.mkdir(parents=True, exist_ok=True)
                shutil.move(str(path), str(opt_recipe_dir / path.name))
                staged_recipes += 1
            else:
                active_recipes.add(path.stem)

    active_adv_inputs = {
        "chemical_module_mk2": ("has_mk1", "mekanisticrouters:chemical_module_mk1"),
        "chemical_module_mk2_x4": ("has_mk1", "mekanisticrouters:chemical_module_mk1"),
        "chemical_refill_module": ("has_mk2", "mekanisticrouters:chemical_module_mk2"),
    }

    staged_advs = 0
    if active_adv_dir.exists():
        for path in sorted(active_adv_dir.glob("*.json")):
            data = json.loads(path.read_text(encoding="utf-8"))
            # Always keep a 26.4.1-migrated copy of upstream advancements referencing modularrouters:
            if refs_absent_ns(json.dumps(data)):
                opt_adv_dir.mkdir(parents=True, exist_ok=True)
                cc.write_json(opt_adv_dir / path.name, data)
            if path.stem not in active_recipes:
                path.unlink()
                staged_advs += 1
                continue
            if path.stem in active_adv_inputs:
                crit_name, item_id = active_adv_inputs[path.stem]
                clean_adv = {
                    "parent": data.get("parent", "minecraft:recipes/root"),
                    "criteria": {
                        crit_name: {
                            "conditions": {"items": [{"items": item_id}]},
                            "trigger": "minecraft:inventory_changed",
                        },
                        "has_the_recipe": {
                            "conditions": {"recipes": f"{MOD_ID}:{path.stem}"},
                            "trigger": "minecraft:recipe_unlocked",
                        },
                    },
                    "requirements": [["has_the_recipe", crit_name]],
                    "rewards": {"recipes": [f"{MOD_ID}:{path.stem}"]},
                }
                cc.write_json(path, clean_adv)
    return staged_recipes, staged_advs


def main() -> None:
    # Clean generated directories for deterministic rebuilds.
    for sub in (MOD_DIR / "data" / MOD_ID, MOD_DIR / "assets" / MOD_ID):
        if sub.exists():
            shutil.rmtree(sub)

    counts = cc.extract_filtered_data(JAR_PATH, MOD_DIR, NAMESPACES, convert_loot=True)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)

    # Declare items, self-contained models (no broken modularrouters:* layer refs), and 26.4.1 item defs.
    with zipfile.ZipFile(JAR_PATH) as z:
        for item_id, spec in ITEMS.items():
            # 1. Horizon item declaration
            cc.write_json(
                MOD_DIR / "data" / MOD_ID / "horizon" / "item" / f"{item_id}.json",
                {
                    "template": spec["template"],
                    "max_stack_size": spec["max_stack"],
                },
            )
            # 2. Composite self-contained icon (MIT overlay + clean-room tinted card base)
            composite_item_icon(
                z,
                spec,
                MOD_DIR / "assets" / MOD_ID / "textures" / "item" / f"{item_id}.png",
            )
            # 3. Self-contained item model JSON
            cc.write_json(
                MOD_DIR / "assets" / MOD_ID / "models" / "item" / f"{item_id}.json",
                {
                    "parent": "minecraft:item/generated",
                    "textures": {
                        "layer0": f"{MOD_ID}:item/{item_id}",
                    },
                },
            )
            # 4. Horizon 26.4.1 item model definition
            cc.write_item_definition(MOD_DIR, MOD_ID, item_id)

    adv_fixed = normalize_advancements(MOD_DIR)
    staged_recipes, staged_advs = stage_cross_mod_data(MOD_DIR, PORT_DIR)
    normalize_lang(MOD_DIR)
    # Keep MIT NOTICE inside mod/ so cargo-horizon-mod packs it into the .hmod root.
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
    print(
        f"[PERMISSIVE] data={counts} adv_fixed={adv_fixed} "
        f"staged_recipes={staged_recipes} staged_advs={staged_advs} "
        f"assets_extracted={assets} items_declared={len(ITEMS)}"
    )


if __name__ == "__main__":
    main()
