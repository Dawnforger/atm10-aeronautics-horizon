# Testing Notes: Strut Your Stuff (`struts`)

- **Mode:** `native` | **Asset policy:** `PERMISSIVE_EXTRACT` (MIT)
- **Source jar:** `/home/dawn/Desktop/atm10A server files/mods/struts-1.3.1.jar`
- **Declared blocks:** 1 (`struts:girder_strut_structure`, `item: false`) | **Declared items:** 0
- **Output artifact:** `/home/dawn/Documents/Claude/atm10a-horizon-ports/dist/struts.hmod` (30,910 bytes, SHA-256 `1fb854c3ba355901e8cb21ff77a57b24d846e703d56ec620207a9d2437d7949b`, 13 entries incl. `NOTICE`)
- **Pinned Horizon:** `0342a42bd8279d6d5ba4b06ef6f3271b797f5667` (MC 26.4.1, portable)

## Deep Audit Fixes (81 Upstream Classes via `javap`)
1. `StrutModelType.DEFAULT_VOXEL_SHAPE_RESOLUTION`: fixed `16` -> `4` (plus `with_resolution` clamping `< 1` to `1`, `DEFAULT_WIDTH_PX = 8`, `DEFAULT_HEIGHT_PX = 12`).
2. `StrutPackets.register`: fixed payload registrar protocol version `"1"` -> `"1.0.0"`.
3. `StrutBlockEntity.toggleAllCableTension` / `syncTensionToPeer`: `StrutGraph::toggle_all_cable_tension` now syncs tension state to connected peer anchors.
4. `StrutBreakerHelper.breakStrut`: added `BreakOutcome::deliver_to_inventory` and `StrutGraph::break_strut_with_mode` distinguishing survival wrench breaks (inventory first) from non-wrench breaks (midpoint drop).
5. `StrutBlocks.GIRDER_STRUT_STRUCTURE`: added `replaceable: true` and `map_color: 6` (`MapColor.METAL`) in `girder_strut_structure.json`, plus `BlockPart::piston_push_reaction` (`PushReaction::Popped` = `DESTROY`), `on_destroyed_by_push_reaction`, and `map_color` (`6`) on `StructureBlockPart`.
6. `GirderStrutStructureBlock.onRemove`: `block_changed` now clears connections only when replaced by `minecraft:air` (matching `newState.isAir()`), preserving struts when a replaceable structure block is overwritten.
7. `SurfaceClippingHelper` & constants: fixed `clip_segment_to_plane` denominator guard (`<= MIN_LENGTH_SQR = 1e-12`), fixed `perpendicular_unit` cross-product handedness to `(0,1,0) x dir` with `(1,0,0) x dir` fallback, added `resolve_placement_pos`, and added exact constants (`RAY_EPSILON`, `SURFACE_CLIP_EPSILON`, `TANGENT_EXTENSION`, `ADJACENT_BLOCK_TOLERANCE`, `TENSION_SOUND_VOLUME`, `TENSION_TIGHT_PITCH`, `TENSION_SLACK_PITCH`).
8. Content & license compliance: copied `NOTICE` into `mod/NOTICE` so it is bundled at the root of `dist/struts.hmod`, and added `block.struts.girder_strut_structure` display key to `assets/struts/lang/en_us.json` alongside extracted `message.bits_n_bobs.girder_strut.missing_anchors`.

## Automated Checks (`bash ports/struts/check.sh`)
1. **Pure-Rust logic tests (`tests/logic/`):** 21 passed, 0 failed, 0 warnings.
   - Upstream IDs & exact constants (`DEFAULT_VOXEL_SHAPE_RESOLUTION=4`, `PROTOCOL_VERSION="1.0.0"`, `MAP_COLOR_METAL=6`, tension sound constants, ray/clip epsilons, `MAX_SPAN=30`, `SURFACE_OFFSET=0.376`, `CLIP_PLANE_OFFSET=-0.626`)
   - `BlockPos` Y/Z/X ordering matching MC `Vec3i.compareTo`, array/relative/distance helpers
   - `ConnectionKey` canonicalization & midpoint calculation
   - `GirderConnectionNode` relative offset round-trip
   - `Direction` parse / id / opposite round-trip
   - `validate_connection` exact rules (including `18^2 + 24^2 = 900` Pythagorean boundary, negative coords, `<3` non-zero axes, no purely vertical struts, `MAX_ANGLE_DEGREES=90°` IEEE-754 edge)
   - `resolve_placement_pos` all 4 branches (clicked strut, adj replaceable, adj strut, solid blocked)
   - `PlacementState` two-click selection, `is_foil`, missing-anchor retention, creative zero-cost, invalid-clear, shift-clear
   - `get_attachment_base_shape` exact pixel boxes (`[-5..21]` / `[0..16]`)
   - `CableStrutInfo` & parabolic `sag_point` / `sample_cable_curve_points` / `with_zero_sag`
   - `SurfaceClippingHelper` plane distance, segment clipping (1-plane, 2-plane, parallel `<= 1e-12`), Sutherland-Hodgman polygon clipping, exact upstream `perpendicular_unit` handedness, OBB ray intersection
   - `straight_line` intermediate voxel traversal
   - `StrutGraph` connection management, tension toggle with peer sync, wrench vs non-wrench break delivery, shared anchor survival, structure block break cascade, anchor break, creative drop suppression, `clear()`
   - `BreakStrutPayload` 25-byte codec round-trip & invalid-flag/length rejection
   - `StrutModelType` default 4 px resolution, 8x12 defaults, and `<1` clamping
2. **FakeHost SDK tests (`mod/`):** 5 passed, 0 failed, 0 warnings.
   - Command & component type declarations (`struts info`, `struts stats`, `struts validate` 6-arg & 8-arg; `struts:girder_strut_from`, `struts:girder_strut_from_face`)
   - Command execution for `info`, `stats`, valid horizontal/diagonal spans, invalid `PurelyVertical`, 8-arg `validate` (`FromAngleExceeded`, `ToAngleExceeded`, `ThreeAxisDiagonal`, `ExceedsMaxSpan`, `SamePosition`, invalid faces), and `Flow::Continue` for unrelated commands
   - `StrutsState` break payload execution (wrench inventory delivery vs non-wrench midpoint drop vs creative zero drop) and crossing-strut structure-block cascade cleanup
   - `StructureBlockPart` `PushReaction::Popped`, `MapColor.METAL (6)`, and `ServerTickEnd`-only cleanup flushing
3. **Content build (`tools/build_content.py`):**
   - Extracted `data/struts/tags/item/wrenches.json` (`create:wrench` optional)
   - Extracted `assets/struts/lang/en_us.json` + added `block.struts.girder_strut_structure`
   - Copied `NOTICE` into `mod/NOTICE` (verified inside `dist/struts.hmod`)
   - Emitted `data/struts/horizon/block/girder_strut_structure.json` (`replaceable: true`, `map_color: 6`, `hardness: 3.0`, `explosion_resistance: 6.0`, `sounds: minecraft:netherite_block`, `occludes: false`, empty shapes/collision_shapes, `waterlogged` default `"false"`, `item: false`)
   - Emitted clean-room invisible blockstate & block model under `assets/struts/`
4. **Texture audit (`scaffold/texture_audit.py struts`):** `tex=100% ok=True blk=1/1 itm=0/0 furn=0 fb=0 ldr=0(up:0) mtex=0 arr=0`.
5. **Pack & check (`cargo-horizon-mod build` + `check`):** PASSED (portable native mod, `struts.hmod`).

## Headless Live Spec (`tests/headless_spec.json`)
Ready for `@verifier` re-run at open-air `y=100`:
- `struts info` -> `max_span=30`
- `struts stats` -> `connections=0`
- `struts validate 0 100 0 10 100 0` -> `VALID`
- `struts validate 0 100 0 0 106 0` -> `PurelyVertical`
- `struts validate 0 100 0 18 124 0 east west` -> `dist=30.00`
- `struts validate 0 100 0 3 103 3 east west` -> `ThreeAxisDiagonal`
- `struts validate 0 100 0 31 100 0 east west` -> `ExceedsMaxSpan`
- `struts validate 0 100 0 5 100 0 west west` -> `FromAngleExceeded`
- `struts validate 0 100 0 5 100 0 sideways west` -> `invalid face 'sideways'`
- `setblock 0 100 0 struts:girder_strut_structure` -> `struts:girder_strut_structure[waterlogged=false]`
- `setblock 0 100 0 struts:girder_strut_structure[waterlogged=true]` -> `struts:girder_strut_structure[waterlogged=true]`
- `setblock 0 100 0 minecraft:air` -> `minecraft:air`
