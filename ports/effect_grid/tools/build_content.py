#!/usr/bin/env python3
"""Content verifier for Effect Grid (client-only mod with MIT icon and lang)."""
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
MOD = ROOT / "mod"

icon = MOD / "assets" / "effectgrid" / "icon.png"
lang = MOD / "assets" / "effectgrid" / "lang" / "en_us.json"
assert icon.is_file(), f"Missing {icon}"
assert lang.is_file(), f"Missing {lang}"
data = json.loads(lang.read_text(encoding="utf-8"))
assert "key.effectgrid.config" in data
print(f"OK: effectgrid assets verified ({len(data)} lang keys)")
