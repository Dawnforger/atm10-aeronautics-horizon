#!/usr/bin/env python3
"""Generate mod/assets for Colorful Hearts from its ATM10A jar.

Asset policy: PERMISSIVE_EXTRACT (MIT, Terrails)

In addition to extracting upstream heart base textures and lang files, this
script pre-bakes the default palette's Photoshop Overlay + Screen-blended 9x9
RGBA heart sprites into `assets/colorfulhearts/textures/gui/sprites/heart/baked/`
and copies the four half-container sprites into `textures/gui/sprites/heart/`
so Horizon's packed GUI atlas serves them directly with zero runtime overhead
and pixel-exact parity with upstream's `ColoredHearts` atlas source.
"""
from __future__ import annotations

import json
import shutil
import struct
import sys
import zlib
from pathlib import Path

sys.path.insert(0, "/home/dawn/Documents/Claude/atm10a-horizon-ports/scaffold")
import content_converter as cc

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/colorfulhearts-neoforge-1.21.1-10.5.9.jar")
PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
NAMESPACES = ["colorfulhearts"]

VARIANTS = [
    "full",
    "full_blinking",
    "half",
    "half_blinking",
    "hardcore_full",
    "hardcore_full_blinking",
    "hardcore_half",
    "hardcore_half_blinking",
]

DEFAULT_PALETTES = {
    "health": [
        "#F06E14", "#F5DC23", "#2DB928", "#1EAFBE", "#7346E1",
        "#FA7DEB", "#EB375A", "#FF8278", "#AAFFFA", "#EBEBFF",
    ],
    "health/poisoned": ["#739B00"],
    "health/withered": ["#0F0F0F"],
    "health/frozen": ["#3E70E6"],
    "absorbing": [
        "#E1FA9B", "#A0FFAF", "#AAFFFA", "#AACDFF", "#D7B4FF",
        "#FAA5FF", "#FFB4B4", "#FFAA7D", "#D7F0FF", "#EBFFFA",
    ],
    "absorbing/poisoned": ["#BFF230", "#7AA15A"],
    "absorbing/withered": ["#787061", "#73625C"],
    "absorbing/frozen": ["#90D136", "#36D183"],
}

CONTAINER_HALF_SPRITES = [
    "container_half.png",
    "container_half_blinking.png",
    "container_hardcore_half.png",
    "container_hardcore_half_blinking.png",
]

EXTRA_EN_US = {
    "colorfulhearts.setting.enabled": "Enable Colorful Hearts",
    "colorfulhearts.setting.enabled.tooltip": "Replace multiple vanilla heart rows with a single colored heart row.",
    "colorfulhearts.setting.health_vanilla_hearts": "Health: Vanilla First Row",
    "colorfulhearts.setting.health_vanilla_hearts.tooltip": "Use vanilla red hearts for the first 10 health hearts (20 HP).",
    "colorfulhearts.setting.absorption_vanilla_hearts": "Absorption: Vanilla First Row",
    "colorfulhearts.setting.absorption_vanilla_hearts.tooltip": "Use vanilla golden hearts for the first absorption row.",
    "colorfulhearts.setting.color.health": "Health Tier %s Color",
    "colorfulhearts.setting.color.absorption": "Absorption Tier %s Color",
}
for _i in range(1, 11):
    EXTRA_EN_US[f"colorfulhearts.setting.health_color_{_i}"] = f"Health Color {_i}"
    EXTRA_EN_US[f"colorfulhearts.setting.absorption_color_{_i}"] = f"Absorption Color {_i}"


def decode_rgba_png(data: bytes) -> tuple[int, int, bytearray]:
    """Decode an 8-bit RGBA non-interlaced PNG into (width, height, rgba_bytes)."""
    assert data[:8] == b"\x89PNG\r\n\x1a\n", "Not a PNG"
    pos = 8
    width = height = 0
    idat = bytearray()
    while pos < len(data):
        length, ctype = struct.unpack(">I4s", data[pos:pos + 8])
        payload = data[pos + 8:pos + 8 + length]
        if ctype == b"IHDR":
            width, height, bd, ct, comp, filt, interlace = struct.unpack(">IIBBBBB", payload)
            assert bd == 8 and ct == 6 and comp == 0 and filt == 0 and interlace == 0, (
                f"Unsupported PNG format: bd={bd} ct={ct} comp={comp} filt={filt} interlace={interlace}"
            )
        elif ctype == b"IDAT":
            idat.extend(payload)
        elif ctype == b"IEND":
            break
        pos += 12 + length

    raw = zlib.decompress(bytes(idat))
    stride = width * 4
    out = bytearray(width * height * 4)
    prev = bytearray(stride)
    idx = 0
    for y in range(height):
        ftype = raw[idx]
        idx += 1
        row = bytearray(raw[idx:idx + stride])
        idx += stride
        if ftype == 1:  # Sub
            for x in range(4, stride):
                row[x] = (row[x] + row[x - 4]) & 0xFF
        elif ftype == 2:  # Up
            for x in range(stride):
                row[x] = (row[x] + prev[x]) & 0xFF
        elif ftype == 3:  # Average
            for x in range(stride):
                a = row[x - 4] if x >= 4 else 0
                row[x] = (row[x] + ((a + prev[x]) >> 1)) & 0xFF
        elif ftype == 4:  # Paeth
            for x in range(stride):
                a = row[x - 4] if x >= 4 else 0
                b = prev[x]
                c = prev[x - 4] if x >= 4 else 0
                p = a + b - c
                pa, pb, pc = abs(p - a), abs(p - b), abs(p - c)
                pr = a if pa <= pb and pa <= pc else (b if pb <= pc else c)
                row[x] = (row[x] + pr) & 0xFF
        elif ftype != 0:
            raise ValueError(f"Unsupported PNG filter {ftype}")
        out[y * stride:(y + 1) * stride] = row
        prev = row
    return width, height, out


def encode_rgba_png(width: int, height: int, rgba: bytes) -> bytes:
    """Encode 8-bit RGBA bytes into a valid PNG."""
    def chunk(ctype: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(ctype + data) & 0xFFFFFFFF
        return struct.pack(">I4s", len(data), ctype) + data + struct.pack(">I", crc)

    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)  # Filter None
        raw.extend(rgba[y * stride:(y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", zlib.compress(bytes(raw), 9)) + chunk(b"IEND", b"")


def clamp_u8(v: int) -> int:
    return 0 if v < 0 else (255 if v > 255 else v)


def trunc_div(a: int, b: int) -> int:
    """Integer division truncating toward zero (exact match to Java/Rust `/`)."""
    return -((-a) // b) if a < 0 else a // b


def apply_color_overlay(rgba: bytearray, rgb: int) -> None:
    """Exact match to upstream ImageUtils.getColorOverlayOperator(int rgb)."""
    kr = (rgb >> 16) & 0xFF
    kg = (rgb >> 8) & 0xFF
    kb = rgb & 0xFF

    def ov(c: int, k: int, a: int) -> int:
        if c < 128:
            return clamp_u8(2 * trunc_div(c * k, 255))
        return clamp_u8(255 - trunc_div(2 * (255 - c) * (a - k), 255))

    for i in range(0, len(rgba), 4):
        a = rgba[i + 3]
        if a == 0:
            continue
        rgba[i] = ov(rgba[i], kr, a)
        rgba[i + 1] = ov(rgba[i + 1], kg, a)
        rgba[i + 2] = ov(rgba[i + 2], kb, a)


def apply_screen_blend(base: bytearray, top: bytes) -> None:
    """Exact match to upstream ImageUtils.blendScreen(NativeImage, NativeImage)."""
    for i in range(0, len(base), 4):
        ba = base[i + 3]
        if ba == 0:
            base[i:i + 4] = top[i:i + 4]
            continue
        ta = top[i + 3]
        if ta == 0:
            continue
        base[i + 3] = max(ba, ta)
        for ch in range(3):
            b = base[i + ch]
            t = top[i + ch]
            base[i + ch] = clamp_u8(255 - ((255 - b) * (255 - t)) // 255)


def bake_sprites() -> int:
    heart_root = MOD_DIR / "assets" / "colorfulhearts" / "textures" / "heart"
    sprite_root = MOD_DIR / "assets" / "colorfulhearts" / "textures" / "gui" / "sprites" / "heart"
    baked_root = sprite_root / "baked"
    if sprite_root.exists():
        shutil.rmtree(sprite_root)
    baked_root.mkdir(parents=True, exist_ok=True)

    count = 0
    for name in CONTAINER_HALF_SPRITES:
        src = heart_root / name
        if src.exists():
            shutil.copy2(src, sprite_root / name)
            count += 1

    for category, hex_colors in DEFAULT_PALETTES.items():
        slug = category.replace("/", "_")
        for idx, hex_color in enumerate(hex_colors):
            rgb = int(hex_color.lstrip("#"), 16)
            for variant in VARIANTS:
                src = heart_root / category / f"{variant}.png"
                if not src.exists():
                    continue
                w, h, pixels = decode_rgba_png(src.read_bytes())
                apply_color_overlay(pixels, rgb)
                screen_src = heart_root / category / f"{variant}_screen.png"
                if screen_src.exists():
                    sw, sh, screen_pixels = decode_rgba_png(screen_src.read_bytes())
                    if (sw, sh) == (w, h):
                        apply_screen_blend(pixels, screen_pixels)
                out_path = baked_root / f"{slug}_{idx}_{variant}.png"
                out_path.write_bytes(encode_rgba_png(w, h, pixels))
                count += 1
    return count


def merge_lang_keys() -> None:
    en_us_path = MOD_DIR / "assets" / "colorfulhearts" / "lang" / "en_us.json"
    if en_us_path.exists():
        data = json.loads(en_us_path.read_text(encoding="utf-8"))
        for k, v in EXTRA_EN_US.items():
            data.setdefault(k, v)
        en_us_path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main() -> None:
    assets_dir = MOD_DIR / "assets"
    if assets_dir.exists():
        shutil.rmtree(assets_dir)
    assets = cc.extract_assets(JAR_PATH, MOD_DIR, NAMESPACES)
    cc.copy_license_files_from_jar(JAR_PATH, PORT_DIR)
    notice_src = PORT_DIR / "NOTICE"
    if notice_src.exists():
        shutil.copy2(notice_src, MOD_DIR / "NOTICE")
    baked = bake_sprites()
    merge_lang_keys()
    print(f"[PERMISSIVE] assets={assets} baked_sprites={baked}")


if __name__ == "__main__":
    main()
