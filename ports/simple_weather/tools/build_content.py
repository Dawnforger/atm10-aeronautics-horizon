#!/usr/bin/env python3
"""Generate clean-room Horizon assets for Simple Weather (`simple_weather`).

Asset policy: CLEAN_ROOM_ORIGINAL
IMPORTANT: This script NEVER reads or copies any texture, model, sound, or lang
file from the upstream jar. It synthesizes 100% original clean-room procedural
particle assets required by Horizon's particle provider system.
"""
import json
import struct
import zlib
from pathlib import Path

PORT_DIR = Path(__file__).resolve().parent.parent
MOD_DIR = PORT_DIR / "mod"
ASSETS_DIR = MOD_DIR / "assets" / "simple_weather"


def _png_chunk(tag: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(tag + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)


def _encode_rgba_png(width: int, height: int, pixels: bytes) -> bytes:
    assert len(pixels) == width * height * 4
    rows = bytearray()
    stride = width * 4
    for y in range(height):
        rows.append(0)  # filter type None
        rows.extend(pixels[y * stride : (y + 1) * stride])
    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(rows), level=9)
    return b"\x89PNG\r\n\x1a\n" + _png_chunk(b"IHDR", ihdr) + _png_chunk(b"IDAT", idat) + _png_chunk(b"IEND", b"")


def _generate_rain_streak_png() -> bytes:
    """Create a clean-room 4x16 white translucent vertical raindrop streak.

    White base allows biome water tint multiplication via `ModParticle::rgba`.
    """
    w, h = 4, 16
    buf = bytearray(w * h * 4)
    for y in range(h):
        # Taper softly at top tail and brighten toward leading bottom tip.
        t = y / float(h - 1)
        vertical_alpha = int(round(40 + 205 * (t ** 1.4)))
        if y == 0:
            vertical_alpha = 24
        elif y == h - 1:
            vertical_alpha = 180
        for x in range(w):
            # Center columns hold the crisp core; outer columns add a soft halo.
            core = 1.0 if x in (1, 2) else 0.30
            a = max(0, min(255, int(round(vertical_alpha * core))))
            if a == 0:
                continue
            i = (y * w + x) * 4
            buf[i] = 255
            buf[i + 1] = 255
            buf[i + 2] = 255
            buf[i + 3] = a
    return _encode_rgba_png(w, h, bytes(buf))


def main():
    particles_dir = ASSETS_DIR / "particles"
    tex_dir = ASSETS_DIR / "textures" / "particle"
    particles_dir.mkdir(parents=True, exist_ok=True)
    tex_dir.mkdir(parents=True, exist_ok=True)

    # Clean-room procedural rain sprite (zero bytes copied from upstream jar).
    rain_png = tex_dir / "rain.png"
    rain_png.write_bytes(_generate_rain_streak_png())

    # Particle definitions with Horizon spawn defaults matching SimpleWeatherConfig defaults.
    rain_json = {
        "textures": ["simple_weather:rain"],
        "horizon:behaviour": {
            "lifetime": 70,
            # Without one the game scatters and shortens the speed a drop is given.
            "velocity": [0.0, 0.0, 0.0],
            "gravity": 0.0125,
            "friction": 1.0,
            "size": [0.165, 0.1485],
            "alpha": [0.8, 0.8],
        },
    }
    snow_json = {
        "textures": ["minecraft:generic_0"],
        "horizon:behaviour": {
            "lifetime": 30,
            # Without one the game scatters and shortens the speed a drop is given.
            "velocity": [0.0, 0.0, 0.0],
            "gravity": 0.0125,
            "friction": 0.96,
            "size": [0.14, 0.126],
            "alpha": [1.0, 1.0],
        },
    }

    (particles_dir / "rain.json").write_text(json.dumps(rain_json, indent=2) + "\n", encoding="utf-8")
    (particles_dir / "snow.json").write_text(json.dumps(snow_json, indent=2) + "\n", encoding="utf-8")

    # Ensure no upstream lang file is accidentally present under ARR policy.
    lang_dir = ASSETS_DIR / "lang"
    if lang_dir.exists():
        for p in lang_dir.iterdir():
            p.unlink()
        lang_dir.rmdir()

    print(f"[ARR clean-room] Generated procedural assets: {rain_png.name} ({rain_png.stat().st_size}B), rain.json, snow.json")


if __name__ == "__main__":
    main()
