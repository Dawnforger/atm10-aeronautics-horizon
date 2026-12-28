# Testing Notes: Strut Your Stuff (`struts`)

- **Mode:** `native` | **Asset policy:** `PERMISSIVE_EXTRACT` (MIT)
- **Source jar:** `/home/dawn/Desktop/atm10A server files/mods/struts-1.3.1.jar`
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/struts.hmod` (27,444 bytes, SHA-256 `d49ffb41ce362aa633322bb6b62fd11c96e35262a3d9d7ae82ac9a67e68c0442`)
- **Pinned Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1, portable)

## Automated Checks (`bash ports/struts/check.sh`)
1. **Pure-Rust logic tests (`tests/logic/`):** 18 passed, 0 failed, 0 warnings.
   - `BlockPos` Y/Z/X ordering matching MC `Vec3i.compareTo`, array/relative/distance helpers
   - `ConnectionKey` canonicalization & midpoint calculation
   - `GirderConnectionNode` relative offset round-trip
   - `Direction` parse / id / opposite round-trip
   - `validate_connection` exact rules (`MAX_SPAN=30`, `<3` non-zero axes, no purely vertical struts, `MAX_ANGLE_DEGREES=90°` using `cos(toRadians(90.0))` matching upstream Java IEEE-754 edge behavior)
   - `PlacementState` two-click selection, `is_foil`, missing-anchor retention, creative zero-cost, invalid-clear, shift-clear
   - `get_attachment_base_shape` exact pixel boxes (`[-5..21]` / `[0..16]`)
   - `CableStrutInfo` & parabolic `sag_point` / `sample_cable_curve_points` / `with_zero_sag`
   - `SurfaceClippingHelper` plane distance, segment clipping (1-plane & 2-plane), Sutherland-Hodgman polygon clipping, `perpendicular_unit`, OBB ray intersection
   - `straight_line` intermediate voxel traversal
   - `StrutGraph` connection management, tension toggle, shared anchor survival, structure block break cascade, anchor break, creative drop suppression, `clear()`
   - `BreakStrutPayload` 25-byte codec round-trip & invalid-flag/length rejection
   - `StrutModelType` default 16 px resolution
2. **FakeHost SDK tests (`mod/`):** 3 passed, 0 failed, 0 warnings.
   - Command & component type declarations (`struts info`, `struts stats`, `struts validate` 6-arg & 8-arg; `struts:girder_strut_from`, `struts:girder_strut_from_face`)
   - Command execution output for `info`, `stats`, valid horizontal span, and invalid `PurelyVertical` span
   - `StrutsState` break payload execution and crossing-strut structure-block cascade cleanup
3. **Content build (`tools/build_content.py`):**
   - Extracted `data/struts/tags/item/wrenches.json` (normalized `create:wrench` to `{"id": "create:wrench", "required": false}` for clean loading without Create)
   - Extracted `assets/struts/lang/en_us.json` (`message.bits_n_bobs.girder_strut.missing_anchors`)
   - Emitted `data/struts/horizon/block/girder_strut_structure.json` (`template: minecraft:glass`, `item: false`, `hardness: 3.0`, `explosion_resistance: 6.0`, `sounds: minecraft:netherite_block`, `occludes: false`, empty shapes/collision_shapes, boolean `waterlogged` default `"false"`)
   - Emitted clean-room invisible blockstate & block model under `assets/struts/`
4. **Pack & check (`cargo-horizon-mod build` + `check`):** PASSED (portable native mod, `struts.hmod`).

## Headless Live Spec (`tests/headless_spec.json`)
Awaiting wave-level `horizon-launcher native-build` (not executed by worker per swarm rules). Verifies:
- `struts info` -> `max_span=30`
- `struts stats` -> `connections=0`
- `struts validate 0 64 0 10 64 0` -> `VALID`
- `struts validate 0 64 0 0 70 0` -> `PurelyVertical`
- `setblock 0 66 0 struts:girder_strut_structure` -> block present at `[0, 66, 0]`
