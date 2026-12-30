# Testing — Retro Factory Manager (`retrofactorymanager`)

- **Mode:** `native` (`PERMISSIVE_EXTRACT`, MIT license by Saereth)
- **Source jar:** `/home/dawn/Desktop/atm10A server files/mods/retrofactorymanager-1.21.1-1.0.4.jar`
- **Pinned Horizon build:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/retrofactorymanager.hmod` (40,636 bytes, SHA-256 `5ec6884272cd6a777f16f30744c8992d5c3da8791f94434baf220b43d0c4cc3d`, portable, `NOTICE` included inside `.hmod`)
- **Declared blocks/items:** `0` blocks, `0` items (visual blueprint editor & SFML engine)

## Audit Fixes Applied (Wave 3 Deep Audit)

1. **Critical node ordering bug (`BlueprintGraph`):** Upstream uses `LinkedHashMap` (insertion order), whereas the initial port used `BTreeMap` keyed by scrambled `deterministic_uuid` values. In the prior live headless run, `/rfm connect 1 exec 2` and `2 exec 3` actually wired `Timer -> Output -> Input` (`OUTPUT TO furnace` before `INPUT FROM raw_ore`)! Fixed by maintaining an insertion-order `Vec<String>` alongside `BTreeMap` and adding `BlueprintGraph::index_of(&id)` used by `/rfm add`, `/rfm nodes`, and `/rfm edges`.
2. **Edge pin validation (`BlueprintGraph::from_parts`):** Now filters out deserialized edges whose `from_pin` or `to_pin` does not exist on the endpoint node type (matching upstream `BlueprintGraph(name, nodes, edges)` constructor).
3. **`NodeSettings::default_for(NodeType::If)`:** Now seeds `rows: vec![ConditionRow::default_redstone()]` matching upstream `ConditionRow.DEFAULT`.
4. **`summary_lines` (`NodeSummaries`) parity:**
   - `io_summary_lines` now emits each active `LimitEntry` on its own line, abbreviates `>2` resources as `<first> +N more`, and renders `Round robin: By label` / `Round robin: By block`.
   - `if` summary now returns `"TRUE"` (not `"(no condition)"`) when `!use_text && rows.is_empty()`.
5. **`SfmlImporter` tag filter parsing:** Unparenthesized `WITH #tag` / `WITHOUT #tag` now consumes a single tag instead of swallowing `FROM <label>`, and parenthesized tag trees track nesting depth so outer `)` tokens are consumed cleanly.
6. **Added `/rfm rename <name:word>`, `/rfm disconnect <from_index:integer> <pin:word>`, and `/rfm remove <index:integer>`** (23 commands total, all placeholders verified `<name:kind>`).
7. **License attribution:** Copied `NOTICE` into `mod/NOTICE` so it is packaged inside `dist/retrofactorymanager.hmod`.

## Automated Checks (`bash check.sh`)

| Stage | Result | Details |
| --- | --- | --- |
| Texture audit (`scaffold/texture_audit.py`) | **PASS (100%, N/A)** | `blk=0/0 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`, `assets=2`. |
| 1/4 Logic unit tests (`tests/logic`) | **PASS (14/14)** | Node types/pins/categories, UUID helpers, cycle/self-connect/missing/pin validation, insertion-order preservation & `from_parts` pin filtering, label quoting & all 64 SFML keywords, `LimitEntry` & `ConditionRow` formatting, `default_for(If)` & `NodeSummaries` parity (per-limit lines, `+N more`, `Round robin`, `TRUE`), `SfmlGenerator` + 1-based `line_owners`, `GraphSerde` gzip+base64 round-trip / CRLF / invalid payload / legacy IO decode, `SfmlImporter` (round-trip, unparen & nested tags, parenthesized `IF`, quoted keywords, `SECONDS`, `EXCEPT`, `FORGET`), `NodeLayout` + validation + slot edge cases, `EditorSession` undo/redo/clipboard/zoom/snap/`RfmConfig`. |
| 2/4 FakeHost SDK tests (`tests/fake_host`) | **PASS (7/7)** | `register_commands` registers all 23 `/rfm` usages on `FakeHost`; all placeholders use `<name:kind>`; `run_mod_command` cancels on `/rfm` and continues on foreign commands; end-to-end `/rfm new` → `add` → `connect` → cycle reject → `generate` (asserting `INPUT` strictly precedes `OUTPUT`) → `embed` → `import` (lossless) → `validate`; `rename`/`nodes`/`edges`/`disconnect`/`remove`/plain `import`; negative indices/unknown editor/unknown pin error paths; `undo`/`redo`/`snap`/`editor` switching (`setBlueprintAsDefaultEditor=false`). |
| 3/4 Content build (`tools/build_content.py`) | **PASS** | Extracted `assets/retrofactorymanager/lang/en_us.json` and `pt_br.json` (`data=0, assets=2`). Zero foreign namespaces declared. |
| 4/4 Pack & check `.hmod` | **PASS** | Compiled `libretrofactorymanager.so` against pinned SDK `0342a42`, verified `NOTICE` is inside `.hmod`, and passed `cargo-horizon-mod horizon-mod check`. |

## Headless Live Spec

`tests/headless_spec.json` exercises live `/rfm` commands (`new`, `add timer/input/output`, `connect`, cycle rejection, `generate` asserting exact `INPUT FROM raw_ore\n    OUTPUT TO furnace` order, `nodes`, `edges`, `rename`, `disconnect`, `undo`, `remove`, `validate`, `editor sfm:v1`).
Status: **`pending`** (re-run serialized through `@verifier`).

## Known Horizon `0342a42` API Gaps

1. **Missing `sfm` mod & editor registry:** Upstream registers `retrofactorymanager:blueprint` into `ca.teamdman.sfm.client.registry.SFMTextEditors.REGISTRY_ID` and reads/writes `SFMConfig.CLIENT_TEXT_EDITOR_CONFIG`. SFM is not present on Horizon `0342a42`.
2. **No standalone non-menu client `Screen` hook:** Horizon `0342a42` exposes `screen` / `menu_screen` hooks only for mod blocks or content menus. The visual drag-and-drop canvas (`RFMBlueprintEditorScreen`), item-index autocomplete popup, and `RFMEditorConfigScreenTweaks` cannot open from SFM's manager GUI yet.
3. **Clean-room `SfmlImporter`:** Implemented in pure Rust without `ca.teamdman.sfml.program_builder.ProgramBuilder`. Complex nested parenthesized boolean expressions stay in `use_text` mode; overly complex `WITH`/`WITHOUT` tag trees are dropped with an advisory note (matching upstream).
4. **Staging `[dev-dependencies]` quirk:** `cargo-horizon-mod`'s `strip_sdk_dependencies` (`dev.rs:800`) leaves `[dev-dependencies]` path entries referencing `.horizon/sdk/...` inside the stage directory during `horizon-mod check`. FakeHost SDK tests are therefore placed in `tests/fake_host/` so `mod/Cargo.toml` matches `occultism-port/mod/Cargo.toml` and passes staged checks cleanly.
