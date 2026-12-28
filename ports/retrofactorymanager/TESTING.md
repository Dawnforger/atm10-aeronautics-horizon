# Testing — Retro Factory Manager (`retrofactorymanager`)

- **Mode:** `native` (`PERMISSIVE_EXTRACT`, MIT license by Saereth)
- **Source jar:** `/home/dawn/Desktop/atm10A server files/mods/retrofactorymanager-1.21.1-1.0.4.jar`
- **Pinned Horizon build:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1, mixins `4b21053b491513f3991272cca1898e39889de06c`)
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/retrofactorymanager.hmod` (39,780 bytes, SHA-256 `542e0aced632f0baddb13a532a6b80a9163d9aa76295e7a0556c2d2b260ea110`, portable)

## Automated Checks (`bash check.sh`)

| Stage | Result | Details |
| --- | --- | --- |
| 1/4 Logic unit tests (`tests/logic`) | **PASS (10/10)** | Node types/pins/categories, UUID helpers, cycle/self-connect/missing/pin validation, label quoting & all 64 SFML keywords, `LimitEntry` & `ConditionRow` formatting, `SfmlGenerator` + 1-based `line_owners`, `GraphSerde` gzip+base64 round-trip & legacy IO decode, `SfmlImporter` clean-room parse & round-trip losslessness, `NodeLayout` + segment hit-testing + validation (fast-timer, energy-only suppression, offset >= interval, invalid slots), `EditorSession` undo/redo/clipboard/zoom/snap/`RfmConfig`. |
| 2/4 FakeHost SDK tests (`tests/fake_host`) | **PASS (4/4)** | `register_commands` registers all 20 `/rfm` usages on `FakeHost`; `run_mod_command` cancels on `/rfm` and continues on foreign commands; end-to-end `/rfm new` → `add` → `connect` → cycle reject → `generate` → `embed` → `import` (lossless) → `validate`; `undo`/`redo`/`snap`/`editor` switching (`setBlueprintAsDefaultEditor=false`). |
| 3/4 Content build (`tools/build_content.py`) | **PASS** | Extracted `assets/retrofactorymanager/lang/en_us.json` and `pt_br.json` (`data=0, assets=2`). Zero foreign namespaces declared. |
| 4/4 Pack & check `.hmod` | **PASS** | Compiled `libretrofactorymanager.so` against pinned SDK `0342a42` and passed `cargo-horizon-mod horizon-mod check`. |

## Headless Live Spec

`tests/headless_spec.json` exercises live `/rfm` commands (`new`, `add timer/input/output`, `connect`, cycle rejection, `generate`, `validate`, `editor sfm:v1`).
Status: **`pending`** (wave-level `native-build` is run by the orchestrator, not this worker).

## Known Horizon `0342a42` API Gaps

1. **Missing `sfm` mod & editor registry:** Upstream registers `retrofactorymanager:blueprint` into `ca.teamdman.sfm.client.registry.SFMTextEditors.REGISTRY_ID` and reads/writes `SFMConfig.CLIENT_TEXT_EDITOR_CONFIG`. SFM is not present on Horizon `0342a42`.
2. **No standalone non-menu client `Screen` hook:** Horizon `0342a42` exposes `screen` / `menu_screen` hooks only for mod blocks or content menus. The visual drag-and-drop canvas (`RFMBlueprintEditorScreen`), item-index autocomplete popup, and `RFMEditorConfigScreenTweaks` cannot open from SFM's manager GUI yet.
3. **Clean-room `SfmlImporter`:** Implemented in pure Rust without `ca.teamdman.sfml.program_builder.ProgramBuilder`. Complex nested parenthesized boolean expressions stay in `use_text` mode; overly complex `WITH`/`WITHOUT` tag trees are dropped with an advisory note (matching upstream).
4. **Staging `[dev-dependencies]` quirk:** `cargo-horizon-mod`'s `strip_sdk_dependencies` (`dev.rs:800`) leaves `[dev-dependencies]` path entries referencing `.horizon/sdk/...` inside the stage directory during `horizon-mod check`. FakeHost SDK tests are therefore placed in `tests/fake_host/` so `mod/Cargo.toml` matches `occultism-port/mod/Cargo.toml` and passes staged checks cleanly.
