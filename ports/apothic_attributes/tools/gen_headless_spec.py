#!/usr/bin/env python3
"""Generate tests/headless_spec.json from the built mod/ content (commands, effects, potions, damage types)."""
from __future__ import annotations

import json
from pathlib import Path

PORT = Path(__file__).resolve().parent.parent
MOD = PORT / "mod"
NS = "apothic_attributes"

lang = json.loads((MOD / "assets" / NS / "lang" / "en_us.json").read_text(encoding="utf-8"))
steps: list[dict] = []


def cmd(c: str) -> None:
    steps.append({"action": "command", "cmd": c})


def expect(text: str) -> None:
    steps.append({"action": "assert_message", "contains": text})


# --- commands ---------------------------------------------------------------------------------------
cmd("apoth_attrs")
expect("Apothic Attributes (22 registered)")
expect("crit_chance: 5.0%")
expect("crit_damage: 150.0%")
cmd("apoth_attr_info crit_chance")  # bare path: `<attribute:id>` delivers minecraft:crit_chance, remapped
expect("apothic_attributes:crit_chance")
cmd("apoth_attr_info apothic_attributes:life_steal")
expect("apothic_attributes:life_steal")
cmd("apoth_attr_info bogus_attribute")
expect("Unknown Apothic attribute")
cmd("add_bonus_modifier apothic_attributes:crit_chance add_value 0.25")
expect("Added modifier add_value 0.25")
cmd("apoth_attr_info crit_chance")
expect("current=30.0%")
cmd("add_bonus_modifier dodge_chance add_value 0.0")  # bare path remap (0.0: keeps /damage deterministic)
expect("on apothic_attributes:dodge_chance")
cmd("add_bonus_modifier apothic_attributes:crit_chance bogus_op 1")
expect("Invalid op")

# --- 7 mob effects ----------------------------------------------------------------------------------------
for eff in ("bleeding", "detonation", "grievous", "knowledge", "sundering", "vitality", "flying"):
    cmd(f"effect give @p {NS}:{eff} 30 0")
    expect("Applied 1 effect")
cmd(f"effect give @p {NS}:knowledge 30 3")
expect("Applied 1 effect")
cmd(f"effect give @p {NS}:sundering 30 1")
expect("Applied 1 effect")
cmd("apoth_attr_info healing_received")  # grievous (-40%) + vitality (+20%) already applied
expect("healing_received")
cmd("effect clear @p")

# --- 31 potions (+ splash / lingering forms) -----------------------------------------------------------------
potions = sorted(p.stem for p in (MOD / "data" / NS / "horizon" / "potion").glob("*.json"))
for pid in potions:
    obj = json.loads((MOD / "data" / NS / "horizon" / "potion" / f"{pid}.json").read_text(encoding="utf-8"))
    name = lang[f"item.minecraft.potion.effect.{obj['name']}"]
    cmd(f'give @p minecraft:potion[minecraft:potion_contents={{potion:"{NS}:{pid}"}}] 1')
    expect(f"Gave 1 [{name}]")
for pid in ("sundering", "strong_knowledge", "extra_long_flying", "long_grievous"):
    obj = json.loads((MOD / "data" / NS / "horizon" / "potion" / f"{pid}.json").read_text(encoding="utf-8"))
    for kind, item in (("splash", "splash_potion"), ("lingering", "lingering_potion")):
        name = lang[f"item.minecraft.{item}.effect.{obj['name']}"]
        cmd(f'give @p minecraft:{item}[minecraft:potion_contents={{potion:"{NS}:{pid}"}}] 1')
        expect(f"Gave 1 [{name}]")

# --- 5 damage types (survival player; unknown type => command error => step fails) -------------------------------
cmd("gamemode survival @p")
for dt in ("bleeding", "cold_damage", "current_hp_damage", "detonation", "fire_damage"):
    steps.append({"action": "wait", "seconds": 1.2})  # clear the 10-tick hurt cooldown between hits
    cmd(f"damage @p 1 {NS}:{dt}")
    expect("damage to")

spec = {
    "mod_id": NS,
    "namespaces": [NS],
    "steps": steps,
    "forbidden_log_patterns": [
        f"failed to load mod.*{NS}",
        f"panicked at.*{NS}",
        "recipes: invalid ingredient",
        "invalid data file",
        f"recipes: {NS}:.*skipped",
        f"using the missing texture for {NS}:",
        f"unknown (mob effect|effect|potion|damage type).*{NS}",
        f"damage tag .*unresolved required entries",
        f"Couldn't load tag .*{NS}",
        f"Couldn't load tag minecraft:bypasses",
        f"mod {NS}: invalid data file",
    ],
}
out = PORT / "tests" / "headless_spec.json"
out.write_text(json.dumps(spec, indent=2) + "\n", encoding="utf-8")
print(f"wrote {out} ({len(steps)} steps)")
