"""Reusable massive-swarm workflow script for porting a wave/batch of ATM10A mods to Horizon 26.4.1.

Invoke via `run_workflow`:
  Args = {
    "wave": 1,
    "mod_ids": ["nullscape", "moogs_end_structures", ...],
    "model": "pro"   # optional, defaults to "inherit"
  }
"""
import json
import os
import subprocess
from pathlib import Path

ROOT = "/home/dawn/Documents/Claude/atm10a-horizon-ports"
INVENTORY = f"{ROOT}/manifest/atm10a_inventory.json"
SCAFFOLD = f"{ROOT}/scaffold"
PORTS = f"{ROOT}/ports"
DIST = f"{ROOT}/dist"
CHM = "/home/dawn/Documents/Claude/occultism-port/.work/horizon-tool-target/release/cargo-horizon-mod"
HORIZON_SRC = "/home/dawn/Documents/Claude/occultism-port/.work/horizon-src-0342a42/src/horizon-0342a42"

wave = args.get("wave", 1)
target_ids = args.get("mod_ids")
model_tier = args.get("model") or "inherit"
batch_size = int(args.get("batch_size", 10))
force_rerun = bool(args.get("force", False))

inv = json.loads(Path(INVENTORY).read_text(encoding="utf-8"))
if target_ids:
    wanted = set(target_ids)
    mods = [m for m in inv["mods"] if m["port_id"] in wanted]
else:
    mods = [m for m in inv["mods"] if m["category"] == "to_port" and m["wave"] == wave]

if not force_rerun:
    filtered = []
    skipped = []
    for m in mods:
        sp = Path(PORTS) / m["port_id"] / "STATUS.json"
        if sp.exists():
            try:
                st = json.loads(sp.read_text(encoding="utf-8"))
                if st.get("status") in ("verified", "check_passed"):
                    skipped.append(m["port_id"])
                    continue
            except Exception:
                pass
        filtered.append(m)
    if skipped:
        log(f"Wave {wave}: skipping {len(skipped)} already built/verified mod(s): {skipped}")
    mods = filtered

log(f"Wave {wave}: {len(mods)} mod(s) selected: {[m['port_id'] for m in mods]}")

# Phase A: Deterministic pre-scaffold
phase(f"Wave {wave} - Scaffold & Dossiers")
for m in mods:
    pid = m["port_id"]
    mode = m.get("mode", "native")
    jar = m["jar_path"]
    res = subprocess.run(
        ["python3", f"{SCAFFOLD}/new_mod_port.py", pid, "--jar", jar, "--mode", mode],
        text=True, capture_output=True,
    )
    if res.returncode != 0:
        log(f"WARN scaffold {pid}: {res.stderr.strip()[:200]}")
    else:
        log(res.stdout.strip())

# Phase B: Massive parallel agent fan-out
phase(f"Wave {wave} - Parallel Mod Porting ({len(mods)} agents)")

WORKER_SCHEMA = {
    "type": "object",
    "properties": {
        "port_id": {"type": "string"},
        "ok": {"type": "boolean"},
        "mode": {"type": "string"},
        "parity_pct": {"type": "number"},
        "tests_summary": {"type": "string"},
        "headless": {"type": "string"},
        "gaps": {"type": "array", "items": {"type": "string"}},
        "notes": {"type": "string"},
    },
    "required": ["port_id", "ok", "parity_pct", "tests_summary"],
}


def build_worker_prompt(m):
    pid = m["port_id"]
    mode = m.get("mode", "native")
    policy = m["asset_policy"]
    jar = m["jar_path"]
    pdir = f"{PORTS}/{pid}"
    return f"""Port ATM10 Aeronautics mod `{pid}` ({m['name']}) to Horizon Nightly `nightly-2026-12-25-0342a42` (MC 26.4.1).

## Ownership & Hard Boundaries
- You OWN ONLY `{pdir}/` (plus your output `.hmod` copied by `check.sh` into `{DIST}/`).
- DO NOT touch any other mod's folder, `/home/dawn/Documents/Claude/Project-Hisora/`, `/home/dawn/Documents/Claude/occultism-port/`, or `~/.local/share/horizon/instances/`.
- NO git push, NO releases, NO registry PRs.
- Asset policy for this mod is **`{policy}`**:
  - If `PERMISSIVE_EXTRACT`: you may extract & convert `assets/` and `data/` from `{jar}` via `{pdir}/tools/build_content.py` (which uses `{SCAFFOLD}/content_converter.py`) and keep upstream LICENSE/NOTICE attribution.
  - If `ARR_USE_JAR`: **NEVER** copy upstream textures/models/sounds/lang files into `mod/assets/` or `.hmod`. Implement 100% clean-room Rust behavior. For content/data mods or ARR mods that need assets, prefer clean-room procedural assets or wire the player's local jar via `content_converter.stage_use_jar(MOD_DIR, JAR_PATH, take_prefixes=[...])` (check whether `use-jar` works for your prefixes).

## First Steps
1. Read `{pdir}/DOSSIER.md` and `{pdir}/STATUS.json`.
2. Inspect the source jar `{jar}` (Python `zipfile` + `javap` if needed) to understand its EXACT blocks, items, entities, recipes, worldgen data, mechanics, numbers, commands, and hooks. (For bundled jars, inspect `META-INF/jarjar/*.jar`.)
3. Query Horizon 0342a42's mod API hooks using:
   `{CHM} horizon-mod hooks <keyword>`
   Reference docs & SDK:
   - `{pdir}/mod/.horizon/sdk/api/crates/horizon-mod-api/src/`
   - `{HORIZON_SRC}/docs/modding/src/`
   - Example gold standard: `/home/dawn/Documents/Claude/occultism-port/mod/src/lib.rs` (read-only)

## Implementation Requirements (Follow Occultism Scaffold)
- **Mode `{mode}`:**
  - `content` mods: update `tools/build_content.py` to convert/normalize all Horizon-compatible data/worldgen/structures/recipes/loot (26.4.1 format: strip `neoforge:conditions`, `block_state_property -> match_block`), declare valid `horizon-mod.toml` (keep `capabilities = ["registries"]`, `namespaces` matching data), run `./check.sh`, and run live headless verification:
    `python3 {SCAFFOLD}/headless_test_runner.py --dev-mod {DIST}/{pid}.hmod --spec {pdir}/tests/headless_spec.json --out {pdir}/tests/headless_result.json`
  - `native` mods:
    - Implement pure-Rust rules/math/state machines in `mod/src/rules.rs` (plus extra clean modules as needed) with ZERO Horizon types, tested thoroughly in `tests/logic/`.
    - Implement real Horizon `Hooks`, `Parts`, `Registrar`, commands, tick/event handlers, block/item declarations in `mod/src/lib.rs` (and `game.rs`), tested thoroughly with `mod_api::testing::FakeHost` and `testing::with_mods`.
    - IMPORTANT: keep `features = ["testing"]` ONLY in `[dev-dependencies]` of `mod/Cargo.toml`, NEVER in `[dependencies]`.
    - Update `tools/build_content.py` so `./check.sh` cleanly regenerates content and passes `cargo-horizon-mod build` + `check`.
    - Update `tests/headless_spec.json` with real mod-specific live assertions (e.g. giving a mod item, placing a mod block, running a mod command, checking messages/inventory/block state).
    - Do NOT run `horizon-launcher native-build` yourself (the orchestrator runs a wave-level `native-build` after all workers finish so builds never collide on `atm10a-test`!).
- Do NOT declare shared compat or parent-mod namespaces (`curios`, `trinkets`, `accessories`, `jei`, `emi`, `rei`, `patchouli`, `kubejs`, `modonomicon`, `ftbquests`, `ftblibrary`, `guideme`, `ae2`, `create`, `mekanism`, `refinedstorage`, `ars_nouveau`, `botanypots`, `mysticalagriculture`, `occultism`, `sophisticatedstorage`, `productivebees`, `oritech`, `sable`) in `horizon-mod.toml` `namespaces = [...]` or emit files under `data/<foreign_ns>/` — otherwise two addons collide and Horizon refuses to load content! Keep all addon files under your own `<pkg_id>` namespace (plus `minecraft`/`c` tags).
- In `data/<ns>/horizon/block/*.json`, `"sounds"` MUST be a real block ID (`"minecraft:iron_block"`, `"minecraft:oak_planks"`, `"minecraft:white_wool"`, `"minecraft:grass_block"`), NOT sound-group names (`"minecraft:metal"`, `"minecraft:wood"`, `"minecraft:wool"`, `"minecraft:grass"`).
- In `Command::new(...)`, use `<name:id>` for namespaced identifiers (`ns:thing`) and `<name:integer>` for integers (never bare `<name>`, `<name:int>`, or `<name:word>` for colon IDs).
- `BlockEntityPart: BlockPart`, so for a block with a block entity, call ONLY `r.block_entity_part(&be, Part)` (do NOT also call `r.block_part(block, Part)` with the same struct or Horizon refuses startup with `Part is attached twice`).
- Verify everything passes by running: `bash {pdir}/check.sh`
- Update `{pdir}/STATUS.json` (`status`: `"verified"` for content mods passing headless or `"check_passed"` for native mods passing `check.sh`; accurate `parity_pct`, `tests_summary`, `headless`, `gaps`), and `{pdir}/TESTING.md`.
- If a feature hits a hard Horizon 0342a42 API gap (e.g., Curios slots, custom shaders, Mixin bytecode), implement the closest honest Horizon equivalent or document the exact gap in `STATUS.json["gaps"]` — NEVER stub silently or fake tests.
- Clean up `{pdir}/.work/target` ONLY if disk space is critical; otherwise leave it intact.
- Return the concise structured result via `finish`.
"""


async def port_one(m):
    pid = m["port_id"]
    try:
        res = await agent(
            build_worker_prompt(m),
            schema=WORKER_SCHEMA,
            role=f"Port {pid}",
            type_name="mod-porter",
            model=model_tier,
        )
        return res
    except Exception as exc:
        log(f"ERROR worker {pid}: {exc}")
        return {
            "port_id": pid,
            "ok": False,
            "mode": m.get("mode", "native"),
            "parity_pct": 0,
            "tests_summary": "worker_error",
            "headless": "error",
            "gaps": [str(exc)[:300]],
            "notes": f"Exception: {exc}",
        }


results = []
for bi in range(0, len(mods), batch_size):
    batch = mods[bi:bi + batch_size]
    phase(f"Wave {wave} - Batch {bi // batch_size + 1} ({len(batch)} parallel agents)")
    bres = await parallel(batch, port_one)
    results.extend(bres)
    bok = sum(1 for r in bres if r.get("ok"))
    log(f"Batch {bi // batch_size + 1} complete: {bok}/{len(bres)} succeeded")

ok_cnt = sum(1 for r in results if r.get("ok"))
log(f"Wave {wave} worker phase complete: {ok_cnt}/{len(results)} succeeded")
for r in results:
    log(f"  {r['port_id']}: ok={r['ok']} parity={r.get('parity_pct',0)}% tests={r.get('tests_summary','-')} hl={r.get('headless','-')}")
subprocess.run(["python3", f"{ROOT}/manifest/build_inventory.py"], text=True, capture_output=True)
print(json.dumps({"wave": wave, "ok": ok_cnt, "total": len(results), "results": results}, indent=2))
