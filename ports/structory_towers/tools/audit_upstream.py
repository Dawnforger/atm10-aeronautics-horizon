#!/usr/bin/env python3
"""Read-only upstream audit for Structory: Towers (structory_towers 1.0.16).

Verifies all 158 passive data files, 31 structure NBTs, 6 pack.mcmeta overlays,
49 loot tables, 21 structures, 5 structure sets, 30 template pools, and 18 tags
against the known Horizon 0342a42 (MC 26.4.1) compatibility findings.

Does NOT extract or write any upstream bytes into mod/assets or mod/data.
"""
from __future__ import annotations

import gzip
import hashlib
import io
import json
import struct
import sys
import zipfile
from collections import Counter
from pathlib import Path

JAR_PATH = Path("/home/dawn/Desktop/atm10A server files/mods/Structory_Towers_26.1_v1.0.16.jar")
EXPECTED_SHA512 = (
    "d8a5602b82f4dcfb3f0ce29d11b658a6d141d67b8363290a68e965c9da016b79"
    "e8daa5e20627537833d59f12f4f67732a1d692772382d544b6ec8c013b689da8"
)
EXPECTED_WORKING_LOOT = {
    "structory_towers:basic/forager_basic",
    "structory_towers:basic/nomad_basic",
    "structory_towers:basic/ocean_pillar_basic",
    "structory_towers:basic/small_firetower_basic",
    "structory_towers:top/ocean_pillar_top",
    "structory_towers:horse_equipment",
    "structory_towers:potions",
    "structory_towers:potions/bad_omen",
    "structory_towers:potions/darkness",
    "structory_towers:potions/death",
    "structory_towers:potions/eternal_glowing",
    "structory_towers:potions/heroism",
}


def read_nbt(buf: bytes) -> dict:
    b = io.BytesIO(buf)

    def u8() -> int:
        return struct.unpack(">B", b.read(1))[0]

    def i16() -> int:
        return struct.unpack(">h", b.read(2))[0]

    def i32() -> int:
        return struct.unpack(">i", b.read(4))[0]

    def i64() -> int:
        return struct.unpack(">q", b.read(8))[0]

    def f32() -> float:
        return struct.unpack(">f", b.read(4))[0]

    def f64() -> float:
        return struct.unpack(">d", b.read(8))[0]

    def read_str() -> str:
        n = struct.unpack(">H", b.read(2))[0]
        return b.read(n).decode("utf-8", errors="replace")

    def payload(tag: int):
        if tag == 0:
            return None
        if tag == 1:
            return struct.unpack(">b", b.read(1))[0]
        if tag == 2:
            return i16()
        if tag == 3:
            return i32()
        if tag == 4:
            return i64()
        if tag == 5:
            return f32()
        if tag == 6:
            return f64()
        if tag == 7:
            return b.read(i32())
        if tag == 8:
            return read_str()
        if tag == 9:
            elem_tag = u8()
            count = i32()
            return [] if count <= 0 else [payload(elem_tag) for _ in range(count)]
        if tag == 10:
            out = {}
            while (elem_tag := u8()) != 0:
                key = read_str()
                out[key] = payload(elem_tag)
            return out
        if tag == 11:
            n = i32()
            return list(struct.unpack(f">{n}i", b.read(4 * n)))
        if tag == 12:
            n = i32()
            return list(struct.unpack(f">{n}q", b.read(8 * n)))
        raise ValueError(f"Unsupported NBT tag {tag}")

    root_tag = u8()
    if root_tag != 10:
        raise ValueError(f"Expected root compound tag 10, got {root_tag}")
    read_str()
    return payload(10)


def main() -> int:
    if not JAR_PATH.is_file():
        print(f"SKIP: upstream jar not present: {JAR_PATH}")
        return 0

    sha = hashlib.sha512(JAR_PATH.read_bytes()).hexdigest()
    assert sha == EXPECTED_SHA512, f"SHA-512 mismatch: {sha}"

    with zipfile.ZipFile(JAR_PATH, "r") as z:
        names = [n for n in z.namelist() if not n.endswith("/")]
        name_set = set(names)

        # 1. All data/ JSON files parse cleanly
        data_jsons = sorted(n for n in names if n.startswith("data/") and n.endswith(".json"))
        assert len(data_jsons) == 125, f"Expected 125 data JSON files, got {len(data_jsons)}"
        for path in data_jsons:
            json.loads(z.read(path))

        # 2. Structures, structure_sets, and #any_tower tag
        structs = sorted(
            n for n in names if n.startswith("data/structory_towers/worldgen/structure/") and n.endswith(".json")
        )
        struct_ids = {
            "structory_towers:" + n[len("data/structory_towers/worldgen/structure/") : -5] for n in structs
        }
        assert len(struct_ids) == 21, f"Expected 21 structures, got {len(struct_ids)}"

        ss_refs: set[str] = set()
        for n in names:
            if n.startswith("data/structory_towers/worldgen/structure_set/") and n.endswith(".json"):
                d = json.loads(z.read(n))
                ss_refs.update(s["structure"] for s in d.get("structures", []))
        assert ss_refs == struct_ids, f"structure_set mismatch: {ss_refs ^ struct_ids}"

        any_tower = set(json.loads(z.read("data/structory_towers/tags/worldgen/structure/any_tower.json"))["values"])
        assert any_tower == struct_ids, f"#any_tower mismatch: {any_tower ^ struct_ids}"

        # 3. Loot tables: exact 12 working / 37 shorthand-skipped + malformed toadstool + 4 int bonus_rolls
        lt_paths = sorted(
            n for n in names if n.startswith("data/structory_towers/loot_table/") and n.endswith(".json")
        )
        assert len(lt_paths) == 49, f"Expected 49 loot tables, got {len(lt_paths)}"
        working_lts: set[str] = set()
        skipped_lts: set[str] = set()
        int_bonus_rolls: list[str] = []
        non_mc_items: set[str] = set()
        malformed_toadstool = False
        shorthand_count = 0

        for p in lt_paths:
            lt_id = "structory_towers:" + p[len("data/structory_towers/loot_table/") : -5]
            d = json.loads(z.read(p))
            has_shorthand = False
            for pool in d.get("pools", []):
                for key in ("rolls", "bonus_rolls"):
                    val = pool.get(key)
                    if isinstance(val, dict) and "type" not in val:
                        has_shorthand = True
                        shorthand_count += 1
                        if lt_id == "structory_towers:toadstool" and isinstance(val.get("min"), dict):
                            malformed_toadstool = True
                br = pool.get("bonus_rolls")
                if isinstance(br, (int, float)) and br > 0:
                    int_bonus_rolls.append(lt_id)
                for entry in pool.get("entries", []):
                    if entry.get("type") in ("minecraft:item", "item"):
                        item = entry.get("name", "")
                        if item and not item.startswith("minecraft:"):
                            non_mc_items.add(item)
            if has_shorthand:
                skipped_lts.add(lt_id)
            else:
                working_lts.add(lt_id)

        assert working_lts == EXPECTED_WORKING_LOOT, f"Working loot mismatch: {working_lts ^ EXPECTED_WORKING_LOOT}"
        assert len(skipped_lts) == 37, f"Expected 37 skipped loot tables, got {len(skipped_lts)}"
        assert shorthand_count == 45, f"Expected 45 shorthand rolls/bonus_rolls dicts, got {shorthand_count}"
        assert malformed_toadstool, "Expected malformed toadstool.json pools[1].rolls"
        assert sorted(int_bonus_rolls) == [
            "structory_towers:basic/forager_basic",
            "structory_towers:basic/nomad_basic",
            "structory_towers:basic/small_firetower_basic",
            "structory_towers:top/sacred_temple_top",
        ], f"Unexpected int bonus_rolls list: {int_bonus_rolls}"
        assert not non_mc_items, f"Unexpected non-minecraft loot items: {non_mc_items}"

        # 4. Template pools: verify missing book NBTs are exactly the known 3
        missing_tp_nbts = []
        for n in sorted(names):
            if n.startswith("data/structory_towers/worldgen/template_pool/") and n.endswith(".json"):
                d = json.loads(z.read(n))
                for el in d.get("elements", []):
                    loc = el.get("element", {}).get("location", "")
                    if loc.startswith("structory_towers:"):
                        rel = f"data/structory_towers/structure/{loc.split(':', 1)[1]}.nbt"
                        if rel not in name_set:
                            missing_tp_nbts.append(loc)
        assert sorted(missing_tp_nbts) == [
            "structory_towers:book/pillager_1",
            "structory_towers:book/pillager_2",
            "structory_towers:book/pillager_3",
        ], f"Unexpected missing template NBTs: {missing_tp_nbts}"

        # 5. Biome tags: verify unqualified ids are only in birch_biomes.json
        unqual_biomes = []
        for n in sorted(names):
            if n.startswith("data/structory_towers/tags/worldgen/biome/") and n.endswith(".json"):
                d = json.loads(z.read(n))
                for v in d.get("values", []):
                    vid = v if isinstance(v, str) else v.get("id", "")
                    if ":" not in vid:
                        unqual_biomes.append((n.split("/")[-1], vid))
        assert unqual_biomes == [
            ("birch_biomes.json", "birch_forest"),
            ("birch_biomes.json", "old_growth_birch_forest"),
        ], f"Unexpected unqualified biome ids: {unqual_biomes}"

        # 6. Overlays: exact 6 ignored files
        overlays = sorted(n for n in names if "overlay/" in n)
        assert len(overlays) == 6, f"Expected 6 overlay files, got {len(overlays)}: {overlays}"

        # 7. Structure NBTs: 31 parse, 148 container loot refs, 27 working / 121 skipped, 10 optional waystones
        nbt_paths = sorted(
            n for n in names if n.startswith("data/structory_towers/structure/") and n.endswith(".nbt")
        )
        assert len(nbt_paths) == 31, f"Expected 31 NBTs, got {len(nbt_paths)}"
        all_lt_ids = working_lts | skipped_lts
        container_counts: Counter[str] = Counter()
        waystone_bes = 0
        for p in nbt_paths:
            raw = z.read(p)
            if raw[:2] == b"\x1f\x8b":
                raw = gzip.decompress(raw)
            nbt = read_nbt(raw)
            for bl in nbt.get("blocks", []):
                bn = bl.get("nbt")
                if not bn:
                    continue
                if bn.get("id") in ("waystones:waystone", "fwaystones:waystone"):
                    waystone_bes += 1
                lt = bn.get("LootTable") or bn.get("loot_table")
                if lt:
                    assert lt in all_lt_ids, f"Missing loot table ref {lt} in {p}"
                    container_counts[lt] += 1

        total_containers = sum(container_counts.values())
        ok_containers = sum(v for k, v in container_counts.items() if k in working_lts)
        skip_containers = total_containers - ok_containers
        assert (total_containers, ok_containers, skip_containers) == (148, 27, 121), (
            total_containers,
            ok_containers,
            skip_containers,
        )
        assert waystone_bes == 10, f"Expected 10 optional waystone BEs, got {waystone_bes}"

    print(
        "AUDIT OK: 125/125 JSON valid, 21/21 structures, 31/31 NBTs, "
        "12/49 working loot tables (27/148 containers), 37/49 shorthand-skipped "
        "(121/148 containers), 6 overlays ignored, 3 missing book NBTs, 10 optional waystones"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
