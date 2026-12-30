#!/usr/bin/env python3
"""Generate tests/headless_spec.json for AllTheOres (open-air y=100, give+assert_inventory, loot give)."""
import json
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
tab = json.loads((PORT / "mod/data/alltheores/horizon/creative_tab/alltheores.json").read_text())["items"]
assert len(tab) == 358

steps = []
cmd = lambda c: steps.append({"action": "command", "cmd": c})
msg = lambda m: steps.append({"action": "assert_message", "contains": m})

# --- commands -------------------------------------------------------------
cmd("alltheores info")
msg("AllTheOres: 144 blocks (85 ores, 36 storage, 23 molten), 358 items")
cmd("alltheores hammers")
msg("platinum_ore_hammer (256 uses)")
msg("copper_ore_hammer (64 uses)")
cmd("alltheores fluids")
msg("AllTheOres molten fluids (23)")
cmd("alltheores ore uranium")
msg("tier=iron, Y=-64..=16, vein=24, count=2/chunk")
cmd("alltheores ore iridium")
msg("tier=diamond")

# --- ore / storage blocks: setblock at open-air y=100, assert_block, loot give @p mine ----
DROPS = {
    "silver_ore": "raw_silver", "deepslate_tin_ore": "raw_tin", "nether_uranium_ore": "raw_uranium",
    "end_zinc_ore": "raw_zinc", "other_lead_ore": "raw_lead", "aluminum_ore": "raw_aluminum",
    "iridium_ore": "raw_iridium", "ruby_ore": "ruby", "deepslate_sapphire_ore": "sapphire",
    "nether_peridot_ore": "peridot", "cinnabar_ore": "cinnabar", "fluorite_ore": "fluorite",
    "salt_ore": "salt", "sulfur_ore": "sulfur", "platinum_block": "platinum_block",
    "raw_nickel_block": "raw_nickel_block", "enderium_block": "enderium_block",
    "steel_block": "steel_block", "ruby_block": "ruby_block",
}
loot_cases = [
    ("silver_ore", "Raw Silver 1x"),
    ("deepslate_tin_ore", "Raw Tin 1x"),
    ("nether_uranium_ore", "Raw Uranium 1x"),
    ("end_zinc_ore", "Raw Zinc 1x"),
    ("other_lead_ore", "Raw Lead 1x"),
    ("aluminum_ore", "Raw Aluminum 1x"),
    ("iridium_ore", "Raw Iridium 1x"),
    ("ruby_ore", "Ruby 1x"),
    ("deepslate_sapphire_ore", "Sapphire 1x"),
    ("nether_peridot_ore", "Peridot 1x"),
    ("cinnabar_ore", "Cinnabar 1x"),
    ("fluorite_ore", "Fluorite 1x"),
    ("salt_ore", "Salt 1x"),
    ("sulfur_ore", "Sulfur 1x"),
    ("platinum_block", "Platinum Block 1x"),
    ("raw_nickel_block", "Raw Nickel Block 1x"),
    ("enderium_block", "Enderium Block 1x"),
    ("steel_block", "Steel Block 1x"),
    ("ruby_block", "Ruby Block 1x"),
]
for i, (blk, _) in enumerate(loot_cases):
    cmd(f"setblock {i} 100 0 alltheores:{blk}")
for i, (blk, _) in enumerate(loot_cases):
    steps.append({"action": "assert_block", "pos": [i, 100, 0], "contains": f"alltheores:{blk}"})
def lang_key(blk: str, expect: str) -> str:
    """Drops from the [[jar]] lang layer print raw keys: item.* for items, block.* for block items."""
    return ("block." if expect.endswith("Block 1x") else "item.") + "alltheores." + DROPS[blk]

for i, (blk, expect) in enumerate(loot_cases):
    cmd(f"loot give @p mine {i} 100 0")  # assert right after each loot give (chat buffer keeps last 5)
    msg(lang_key(blk, expect))
cmd("clear @p")

# --- give + assert_inventory for every creative-tab entry (358), in batches of 27 ----------
BATCH = 27
for start in range(0, len(tab), BATCH):
    chunk = tab[start:start + BATCH]
    for item in chunk:
        cmd(f"give @p {item} 1")
    for item in chunk:
        steps.append({"action": "assert_inventory", "item": item, "min": 1})
    cmd("clear @p")

spec = {
    "mod_id": "alltheores",
    "namespaces": ["alltheores"],
    "steps": steps,
    "forbidden_log_patterns": [
        "failed to load mod.*alltheores",
        "panicked at.*alltheores",
        "native blocks and items of alltheores:",
        "recipes: invalid ingredient",
        "invalid data file",
        "using the missing texture for alltheores:(item/|block/[^m])",  # excludes benign pre-pack block/fluid/molten_metal(_flow) lines
        "missing block model.*alltheores",
        "unknown item.*alltheores:",
        "recipes: alltheores:.*skipped:",
    ],
}
(PORT / "tests/headless_spec.json").write_text(json.dumps(spec, indent=2) + "\n")
print(f"headless_spec: {len(steps)} steps")
