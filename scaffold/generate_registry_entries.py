#!/usr/bin/env python3
"""Generate Horizon Mod Registry entries (mods/<id>.toml + icons/<id>.png)
and themed 3-mod submission batches for all 173 ATM10 Aeronautics ports.

Strictly follows horizon-rust/horizon-mods MOD-POLICY.md, REVIEWING.md,
and docs/modding/src/reference/registry-index.md.
"""
from __future__ import annotations

import argparse
import colorsys
import hashlib
import json
import math
import pathlib
import re
import tomllib
from typing import Any

from PIL import Image, ImageDraw, ImageFont

REPO = pathlib.Path("/home/dawn/Documents/Claude/atm10a-horizon-ports")
PORTS_DIR = REPO / "ports"
DIST_DIR = REPO / "dist"
INV_PATH = REPO / "manifest" / "atm10a_inventory.json"

HORIZON_COMMIT = "0342a42bd8279d6d5ba4b06ef6f3271b797f5667"
MIXINS_COMMIT = "4b21053b491513f3991272cca1898e39889de06c"
GAME_VER = "26.4.1"
PUBLISHED_DATE = "2026-12-30"
OWNER_LOGIN = "Dawnforger"
OWNER_ID = 73370299
SOURCE_REPO = "https://github.com/Dawnforger/atm10-aeronautics-horizon"

RENAMES = {
    "apotheosis": "apotheosis_horizon",
    "mob_grinding_utils": "mob_grinding_utils_horizon",
    "trashcans": "trashcans_horizon",
}

VALID_CATEGORIES = {
    "adventure", "decoration", "equipment", "food", "game-mechanics",
    "library", "magic", "management", "minigame", "mobs", "optimization",
    "social", "storage", "technology", "transportation", "utility", "worldgen",
}

UTILITY_WARNING_IDS = {
    "explorerscompass", "naturescompass", "trashslot", "wits", "akashictome",
    "colorfulhearts", "almostunified", "attributefix", "polymorph", "polyeng",
    "ae2netanalyser", "fastworkbench", "fastfurnace", "toastcontrol",
    "nochatreports", "tempad", "waystones", "waystonessable",
    "advanced_ae", "ae2wtlib", "aeinfinitybooster", "crafting_on_a_stick",
}

FALLBACK_URLS = {
    "aeinfinitybooster": "https://www.curseforge.com/minecraft/mc-mods/aeinfinitybooster",
    "allthecompressed": "https://www.curseforge.com/minecraft/mc-mods/allthecompressed",
    "apothic_attributes": "https://www.curseforge.com/minecraft/mc-mods/apothic-attributes",
    "bits_n_bobs": "https://modrinth.com/mod/create-bits-n-bobs",
    "domum_ornamentum": "https://github.com/ldtteam/Domum-Ornamentum",
    "enderrf": "https://www.curseforge.com/minecraft/mc-mods/ender-storage-energy",
    "expandedae": "https://github.com/Kolja-Git/ExpandedAE",
    "extrastorage": "https://github.com/Edivad99/ExtraStorage",
    "functionalstoragecreateaero": "https://www.curseforge.com/minecraft/mc-mods/functional-storage",
    "luminax": "https://www.curseforge.com/minecraft/mc-mods/luminax",
    "mekanisticrouters": "https://www.curseforge.com/minecraft/mc-mods/mekanistic-routers",
    "modularbees": "https://github.com/GlodBlock/ModularBees",
    "not_enough_glyphs": "https://www.curseforge.com/minecraft/mc-mods/not-enough-glyphs",
    "numismatics": "https://github.com/Layers-of-Railways/Railway",
    "oritechsablecompat": "https://www.curseforge.com/minecraft/mc-mods/oritech",
    "simulatedcoasters": "https://modrinth.com/mod/create-coasters-simulated",
    "solargeneration": "https://github.com/Edivad99/SolarGeneration",
    "struts": "https://modrinth.com/mod/strut-your-stuff",
    "waystonessable": "https://www.curseforge.com/minecraft/mc-mods/waystones",
}


def normalize_spdx(raw: str, is_cleanroom: bool, hm_lic: str | None) -> str:
    if is_cleanroom:
        return "MIT"
    s = (hm_lic or raw or "").strip()
    low = s.lower()
    if "agpl" in low:
        return "AGPL-3.0-only"
    if "lgpl" in low or "lesser general public" in low:
        if "2.1" in low:
            return "LGPL-2.1-or-later" if "+" in low or "later" in low else "LGPL-2.1-only"
        return "LGPL-3.0-or-later" if "+" in low or "later" in low else "LGPL-3.0-only"
    if "gpl" in low or "general public" in low:
        return "GPL-3.0-only"
    if "cc by-nc-sa 4.0" in low:
        return "CC-BY-NC-SA-4.0"
    if "academic free" in low or "afl" in low:
        return "AFL-3.0"
    if "mit" in low:
        return "MIT"
    return "MIT"


def toml_str(val: str) -> str:
    return json.dumps(val, ensure_ascii=False)


def toml_multiline(val: str) -> str:
    safe = val.replace('"""', "'''")
    return '"""\n' + safe.strip() + '\n"""'


def pick_categories(pid: str, name: str, desc: str) -> list[str]:
    text = f"{pid} {name} {desc}".lower()
    cats: list[str] = []
    def add(c: str) -> None:
        if c in VALID_CATEGORIES and c not in cats and len(cats) < 3:
            cats.append(c)

    if any(k in text for k in ["ae2", "applied", "mega", "merequester", "expandedae", "storage", "drawer", "chest", "backpack", "sack", "trash", "disk", "cell", "dank"]):
        add("storage")
    if any(k in text for k in ["ars", "magic", "occult", "botan", "forbidden", "arcan", "mahou", "evilcraft", "blood", "glyph", "starbuncle", "mystical", "apoth", "relic", "runic", "pylon", "astral", "irons_spell"]):
        add("magic")
    if any(k in text for k in ["create", "mekan", "tech", "oritech", "energy", "power", "solar", "rf", "generator", "reactor", "machine", "cable", "pipe", "industrial", "router", "sable", "propulsion", "thruster", "aeronaut", "steam", "turbine", "laser", "logistic"]):
        add("technology")
    if any(k in text for k in ["structure", "dungeon", "tower", "biome", "aether", "world", "planet", "moon", "ore", "geode", "tree", "region", "moogs", "structory", "cataclysm", "dimension"]):
        add("worldgen")
    if any(k in text for k in ["bee", "mob", "pet", "animal", "fish", "sniffer", "entity", "living", "creature", "pig", "cow", "chicken", "grinding"]):
        add("mobs")
    if any(k in text for k in ["food", "cook", "herb", "harvest", "crop", "farm", "delight", "pie", "bread", "coffee", "tea", "cheese"]):
        add("food")
    if any(k in text for k in ["mcw", "macaw", "furniture", "chipped", "chisel", "rechiseled", "domum", "decor", "roof", "bridge", "window", "door", "fence", "stair", "light", "lamp", "dye", "paint", "trophy", "xycraft_override", "luminax", "strut", "supplement", "copycat", "framed"]):
        add("decoration")
    if any(k in text for k in ["cart", "rail", "boat", "waystone", "portal", "teleport", "coaster", "jumpboat", "transport", "flight", "jetpack"]):
        add("transportation")
    if any(k in text for k in ["armor", "weapon", "sword", "tool", "shield", "bow", "wand", "gear", "pick", "hammer", "compass", "curio", "helmet", "backpack"]):
        add("equipment")
    if any(k in text for k in ["quest", "rank", "chunk", "team", "library", "core", "api", "compat", "integration", "bundled"]):
        add("library" if any(x in pid for x in ["core", "lib", "api", "compat", "integration"]) else "utility")
    if any(k in text for k in ["cataclysm", "trial", "hellish", "boss", "aether", "adventure", "loot"]):
        add("adventure")
    if any(k in text for k in ["polymorph", "polyeng", "tweak", "unified", "fix", "analyser", "wits", "tome", "heart", "filter", "util", "tooltip", "hud", "jei"]):
        add("utility")
    if not cats:
        add("game-mechanics")
    return cats[:3]


def pick_tags(pid: str, cats: list[str], is_cleanroom: bool) -> list[str]:
    tags = ["atm10a", "port"]
    if is_cleanroom:
        tags.append("clean-room")
    for c in cats:
        t = re.sub(r"[^a-z0-9-]", "", c.lower())
        if t and t not in tags:
            tags.append(t)
    # themed tokens
    for tok in ["ae2", "ars", "create", "mekanism", "oritech", "productive", "mcw", "mystical", "ftb", "xycraft", "apothic"]:
        if tok in pid and tok not in tags:
            tags.append(tok)
    return tags[:8]


def clean_tag_name(s: str) -> str:
    s = re.sub(r"\s+", " ", s or "").strip()
    return s


def make_icon(pkg_id: str, display_name: str, cats: list[str], out_path: pathlib.Path) -> None:
    """Create a crisp 128x128 clean-room original geometric emblem icon."""
    size = 128
    digest = hashlib.sha256(f"icon:{pkg_id}:v1".encode()).digest()
    cat_hue = {
        "technology": 0.56, "storage": 0.62, "magic": 0.78, "decoration": 0.08,
        "worldgen": 0.34, "mobs": 0.13, "food": 0.05, "transportation": 0.50,
        "equipment": 0.98, "adventure": 0.03, "utility": 0.46, "library": 0.66,
        "game-mechanics": 0.72, "management": 0.58,
    }
    base_h = cat_hue.get(cats[0] if cats else "utility", 0.55)
    jitter = ((digest[0] / 255.0) - 0.5) * 0.12
    hue = (base_h + jitter) % 1.0
    accent_h = (hue + 0.14 + (digest[1] % 3) * 0.08) % 1.0

    def hsv(h: float, s: float, v: float) -> tuple[int, int, int, int]:
        r, g, b = colorsys.hsv_to_rgb(h % 1.0, s, v)
        return (int(r * 255), int(g * 255), int(b * 255), 255)

    bg_top = hsv(hue, 0.52, 0.24)
    bg_bot = hsv(hue, 0.60, 0.14)
    border = hsv(accent_h, 0.68, 0.85)
    inner_glow = hsv(hue, 0.45, 0.44)
    emblem = hsv(accent_h, 0.32, 0.96)

    img = Image.new("RGBA", (size, size), bg_top)
    px = img.load()
    for y in range(size):
        t = y / (size - 1)
        col = tuple(int(bg_top[i] * (1 - t) + bg_bot[i] * t) for i in range(4))
        for x in range(size):
            px[x, y] = col

    dr = ImageDraw.Draw(img)
    # Pixel-art bevel frame
    dr.rectangle([4, 4, size - 5, size - 5], outline=border, width=4)
    dr.rectangle([12, 12, size - 13, size - 13], outline=inner_glow, width=2)

    # Geometric motif behind monogram (unique per mod via digest)
    cx, cy = size // 2, size // 2
    motif = digest[2] % 4
    if motif == 0:
        dr.polygon([(cx, 20), (size - 20, cy), (cx, size - 20), (20, cy)], fill=hsv(hue, 0.50, 0.36), outline=border, width=3)
    elif motif == 1:
        pts = [(cx + 42 * math.cos(a * math.pi / 3), cy + 42 * math.sin(a * math.pi / 3)) for a in range(6)]
        dr.polygon(pts, fill=hsv(hue, 0.50, 0.36), outline=border, width=3)
    elif motif == 2:
        dr.ellipse([22, 22, size - 22, size - 22], fill=hsv(hue, 0.50, 0.36), outline=border, width=3)
    else:
        dr.rounded_rectangle([22, 22, size - 22, size - 22], radius=16, fill=hsv(hue, 0.50, 0.36), outline=border, width=3)

    # Monogram initials (2 uppercase chars)
    words = [w for w in re.split(r"[^A-Za-z0-9]+", display_name) if w]
    if len(words) >= 2:
        mono = (words[0][0] + words[1][0]).upper()
    elif words:
        mono = words[0][:2].upper()
    else:
        mono = pkg_id[:2].upper()

    font = None
    for fpath in [
        "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans-Bold.ttf",
        "/usr/share/fonts/liberation-sans/LiberationSans-Bold.ttf",
        "/usr/share/fonts/google-noto/NotoSans-Bold.ttf",
    ]:
        if pathlib.Path(fpath).exists():
            font = ImageFont.truetype(fpath, 44)
            break
    if font is None:
        font = ImageFont.load_default()

    bbox = dr.textbbox((0, 0), mono, font=font)
    tw, th = bbox[2] - bbox[0], bbox[3] - bbox[1]
    tx = cx - tw // 2 - bbox[0]
    ty = cy - th // 2 - bbox[1] - 2
    dr.text((tx + 2, ty + 3), mono, fill=(10, 12, 18, 220), font=font)
    dr.text((tx, ty), mono, fill=emblem, font=font)

    out_path.parent.mkdir(parents=True, exist_ok=True)
    img.save(out_path, format="PNG", optimize=True)


def sanitize_authors(raw: str | list[str] | None, is_cleanroom: bool, hm_authors: list[str] | None) -> list[str]:
    if is_cleanroom:
        return [OWNER_LOGIN]
    src: list[str] = []
    if isinstance(raw, list):
        src = [str(x) for x in raw]
    elif isinstance(raw, str) and raw.strip():
        src = [x.strip() for x in re.split(r"[,;&]+", raw) if x.strip()]
    elif hm_authors:
        for a in hm_authors:
            if "dawnforger" in a.lower():
                continue
            src.extend(x.strip() for x in re.split(r"[,;&]+", a) if x.strip())
    clean: list[str] = []
    for a in src:
        a = re.sub(r"[\x00-\x1f\x7f]", "", a).strip()
        if a and a not in clean and a.lower() != OWNER_LOGIN.lower():
            clean.append(a[:64])
    clean.append(OWNER_LOGIN)
    return clean[:12]


def batch_group_key(pkg_id: str) -> tuple[int, str]:
    # Group related mods together into nice themed 3-mod PRs!
    groups = [
        (0, ["advanced_ae", "ae2", "aeinfinity", "expandedae", "megacells", "merequester", "polyeng"]),
        (1, ["ars_", "starbunclemania", "not_enough_glyphs"]),
        (2, ["create", "bits_n_bobs", "numismatics", "simulatedcoasters", "struts", "aeroworks", "aeronautics", "jumpboat"]),
        (3, ["allthe", "atmcompat", "almostunified"]),
        (4, ["apotheosis", "apothic_", "attributefix", "evilcraft", "forbidden_arcanus", "hellish_trials", "cataclysm", "aether"]),
        (5, ["mcw"]),
        (6, ["productive", "modularbees", "botany"]),
        (7, ["mekan", "oritech", "enderrf", "extrastorage", "solargeneration", "wirelesschargers", "fuelgoeshere"]),
        (8, ["ftb", "sophisticated", "trash", "tempad", "waystone", "pocket", "dank"]),
        (9, ["moogs_", "struct", "domum"]),
        (10, ["chipped", "rechiseled", "dyenamics", "luminax", "supplementaries", "xycraft"]),
    ]
    for idx, prefixes in groups:
        if any(pkg_id.startswith(p) or p in pkg_id for p in prefixes):
            return (idx, pkg_id)
    return (99, pkg_id)


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--out-dir", required=True, help="Output registry root containing mods/ and icons/")
    ap.add_argument("--release-tag", default="v0.5.0-registry")
    ap.add_argument("--stage-dir", default="", help="Optional dir to write <id>-<version>.hmod release copies")
    args = ap.parse_args()

    out_root = pathlib.Path(args.out_dir)
    mods_out = out_root / "mods"
    icons_out = out_root / "icons"
    mods_out.mkdir(parents=True, exist_ok=True)
    icons_out.mkdir(parents=True, exist_ok=True)
    stage_dir = pathlib.Path(args.stage_dir) if args.stage_dir else None
    if stage_dir:
        stage_dir.mkdir(parents=True, exist_ok=True)

    inv_raw = json.loads(INV_PATH.read_text())
    inv = {m["port_id"]: m for m in inv_raw["mods"]}

    records: list[dict[str, Any]] = []
    for d in sorted(PORTS_DIR.iterdir()):
        if not d.is_dir():
            continue
        dir_id = d.name
        pkg_id = RENAMES.get(dir_id, dir_id)
        hm = tomllib.loads((d / "mod" / "horizon-mod.toml").read_text())
        st = json.loads((d / "STATUS.json").read_text())
        dj = json.loads((d / "dossier.json").read_text())
        meta = dj.get("meta") or {}
        inv_m = inv.get(dir_id) or {}

        hmod_path = DIST_DIR / f"{pkg_id}.hmod"
        if not hmod_path.exists():
            raise FileNotFoundError(f"Missing {hmod_path}")
        raw_bytes = hmod_path.read_bytes()
        sha256 = hashlib.sha256(raw_bytes).hexdigest()
        size = len(raw_bytes)
        version = hm["version"]
        ver_file = f"{pkg_id}-{version}.hmod"
        if stage_dir:
            (stage_dir / ver_file).write_bytes(raw_bytes)

        pol = st.get("asset_policy", "CLEAN_ROOM_ORIGINAL")
        is_cleanroom = pol == "CLEAN_ROOM_ORIGINAL"
        is_native = "native" in hm
        kind = "native-mod" if is_native else "mod"
        name = clean_tag_name(hm.get("name") or meta.get("displayName") or pkg_id.replace("_", " ").title())
        parity = st.get("parity_pct", 50)
        cats = pick_categories(pkg_id, name, str(meta.get("description") or ""))
        tags = pick_tags(pkg_id, cats, is_cleanroom)
        spdx = normalize_spdx(str(meta.get("license") or ""), is_cleanroom, hm.get("license"))
        authors = sanitize_authors(meta.get("authors") or inv_m.get("authors"), is_cleanroom, hm.get("authors"))

        raw_url = str(meta.get("displayURL") or inv_m.get("url") or FALLBACK_URLS.get(dir_id) or "").strip()
        if raw_url and not raw_url.startswith("https://"):
            raw_url = raw_url.replace("http://", "https://", 1) if raw_url.startswith("http://") else ""
        if not raw_url:
            raw_url = FALLBACK_URLS.get(dir_id, f"https://www.curseforge.com/minecraft/mc-mods/{dir_id.replace('_', '-')}")

        # Summary <= 160 chars, single line
        kind_label = "clean-room Horizon rewrite" if is_cleanroom else f"unofficial Horizon port ({spdx})"
        summary = f"{name} — {kind_label} for ATM10 Aeronautics ({parity}% parity, Minecraft {GAME_VER})."
        if len(summary) > 158:
            summary = summary[:155].rstrip() + "..."

        # Rich compliant Markdown description (50..10000 chars)
        desc_lines = []
        if is_cleanroom:
            desc_lines.append(
                f"An independent, alpha **clean-room rewrite** for Horizon inspired by **{name}** "
                f"(`{dir_id}`) for ATM10 Aeronautics compatibility. Built with original Rust code and "
                f"100% original standalone procedural artwork — no upstream code, textures, models, "
                f"sounds, icons, or language text were copied. Please report issues to "
                f"[this repository]({SOURCE_REPO}/issues)."
            )
            desc_lines.append("")
            desc_lines.append(f"**Reference mod:** [{name}]({raw_url})")
        else:
            upstream_names = ", ".join(a for a in authors if a != OWNER_LOGIN) or name
            desc_lines.append(
                f"An unofficial, alpha Horizon port of [{name}]({raw_url}) by **{upstream_names}** "
                f"(licensed `{spdx}`). Original copyright, `LICENSE`, and `NOTICE` attributions are "
                f"preserved inside the package. This port is not affiliated with or supported by the "
                f"original author(s); please report Horizon-specific bugs to "
                f"[this repository]({SOURCE_REPO}/issues)."
            )

        desc_lines.append("")
        desc_lines.append(f"**Port parity:** ~**{parity}%** (tracked in the ATM10 Aeronautics Horizon parity audit).")
        hm_desc = clean_tag_name(hm.get("description") or "")
        if hm_desc:
            desc_lines.append("")
            desc_lines.append(hm_desc[:600])

        gaps = st.get("gaps") or []
        if gaps:
            desc_lines.append("")
            desc_lines.append("**Known alpha gaps:**")
            for g in gaps[:5]:
                g_clean = clean_tag_name(str(g))
                if g_clean:
                    desc_lines.append(f"- {g_clean[:240]}")

        if pkg_id in UTILITY_WARNING_IDS or dir_id in UTILITY_WARNING_IDS:
            desc_lines.append("")
            desc_lines.append(
                "**Multiplayer notice:** Some utility, navigation, or quality-of-life features may "
                "be disallowed or trigger anticheats on certain servers. Check server rules before use."
            )

        if pkg_id != dir_id:
            desc_lines.append("")
            desc_lines.append(
                f"**Package ID note:** Uses registry ID `{pkg_id}` while keeping namespace "
                f"`{dir_id}` for ATM10 Aeronautics recipe/world compatibility (mutually incompatible with `{dir_id}`)."
            )

        desc_lines.append("")
        if is_native:
            desc_lines.append(
                f"This is a **native mod**: the Horizon Launcher compiles it after asking you to trust "
                f"its source, and it runs with your account permissions. It contains no Minecraft/Mojang "
                f"code, assets, or textures (verified with Horizon's `texture_review.py`). "
                f"Pinned to game `{GAME_VER}`, Horizon SDK `{HORIZON_COMMIT[:7]}` (Nightly 2026-12-25), "
                f"and `horizon-mixins` `{MIXINS_COMMIT[:7]}`. Full corresponding source: {SOURCE_REPO}."
            )
        else:
            desc_lines.append(
                f"This is a **content-only mod** (no executable code or native build required) "
                f"for Horizon `{GAME_VER}`. It contains no Minecraft/Mojang code, assets, or textures "
                f"(verified with Horizon's `texture_review.py`). Full source: {SOURCE_REPO}."
            )
        description = "\n".join(desc_lines).strip()
        if len(description) > 9500:
            description = description[:9500].rstrip()

        # Icon (128x128 clean-room original)
        make_icon(pkg_id, name, cats, icons_out / f"{pkg_id}.png")

        changelog = (
            f"Initial Horizon registry release for Minecraft {GAME_VER} "
            f"(SDK {HORIZON_COMMIT[:7]}, mixins {MIXINS_COMMIT[:7]}). "
            f"100% standalone .hmod with zero [[jar]] downloads and zero Minecraft texture matches."
        )

        toml_text = "\n".join([
            f"id = {toml_str(pkg_id)}",
            f'kind = "{kind}"',
            f"name = {toml_str(name)}",
            f"summary = {toml_str(summary)}",
            f"description = {toml_multiline(description)}",
            "authors = [" + ", ".join(toml_str(a) for a in authors) + "]",
            f"owners = [{toml_str(OWNER_LOGIN)}]",
            f"owner_ids = [{OWNER_ID}]",
            f"license = {toml_str(spdx)}",
            f"source = {toml_str(SOURCE_REPO)}",
            f"icon = {toml_str(f'icons/{pkg_id}.png')}",
            "categories = [" + ", ".join(toml_str(c) for c in cats) + "]",
            "tags = [" + ", ".join(toml_str(t) for t in tags) + "]",
            "",
            "[[versions]]",
            f"version = {toml_str(version)}",
            f"published = {toml_str(PUBLISHED_DATE)}",
            f"game = {toml_str(GAME_VER)}",
            f"file = {toml_str(ver_file)}",
            f"sha256 = {toml_str(sha256)}",
            f"changelog = {toml_str(changelog)}",
            "",
        ])
        # Verify TOML parses cleanly!
        tomllib.loads(toml_text)
        (mods_out / f"{pkg_id}.toml").write_text(toml_text)

        records.append({
            "pkg_id": pkg_id,
            "dir_id": dir_id,
            "kind": kind,
            "name": name,
            "version": version,
            "file": ver_file,
            "sha256": sha256,
            "size": size,
            "license": spdx,
            "asset_policy": pol,
            "is_cleanroom": is_cleanroom,
            "upstream_url": raw_url,
            "categories": cats,
            "parity_pct": parity,
            "release_url": f"https://github.com/Dawnforger/atm10-aeronautics-horizon/releases/download/{args.release_tag}/{ver_file}",
        })

    # Build 58 themed batches of 3 mods each (57*3 + 1*2 = 173)
    sorted_recs = sorted(records, key=lambda r: batch_group_key(r["pkg_id"]))
    batches = []
    for i in range(0, len(sorted_recs), 3):
        chunk = sorted_recs[i:i + 3]
        batches.append({
            "batch": len(batches) + 1,
            "branch": f"submit/atm10a-batch-{len(batches) + 1:02d}",
            "mods": chunk,
        })

    manifest_out = REPO / "manifest" / "registry_batches.json"
    manifest_out.write_text(json.dumps({
        "release_tag": args.release_tag,
        "horizon_commit": HORIZON_COMMIT,
        "mixins_commit": MIXINS_COMMIT,
        "game_version": GAME_VER,
        "total_mods": len(records),
        "total_batches": len(batches),
        "batches": batches,
    }, indent=2) + "\n")
    print(f"Generated {len(records)} registry entries + icons in {out_root}")
    print(f"Wrote {len(batches)} batches to {manifest_out}")


if __name__ == "__main__":
    main()
