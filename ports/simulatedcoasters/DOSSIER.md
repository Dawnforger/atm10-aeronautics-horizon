# Dossier: Create: Coasters Simulated (`simulatedcoasters`)

- **Jar:** `/home/dawn/Desktop/atm10A server files/mods/simulatedcoasters-0.1.5.jar`
- **SHA-512:** `1fd31aaac63755e7cdf76de1498c9e0b38973977e66aaf49e380774ec30a1b09834f1c44e3e9ccc965403d440e4cafc46bce42f83307979bf790b6689d3cfb1f`
- **Size:** 1,892,119 bytes
- **Loader:** neoforge | **Version:** 0.1.5
- **License:** MIT → **Policy:** `PERMISSIVE_EXTRACT`
- **Authors:** ?
- **URL:** -
- **Dependencies:** create, flywheel, sable
- **Totals:** 475 classes, 5 blockstates, 6 item models, 112 en_us lang keys

## Description

Create add-on: rollercoasters using Create mechanisms with Sable physics.

## License Rule

Permissive license detected. You may extract/convert `assets/` and `data/` via `tools/build_content.py` while keeping the original `LICENSE` / `NOTICE` attribution.

## Data Inventory (`data/`)

- **`data/create/`**: `tags`: 2
- **`data/minecraft/`**: `tags`: 1
- **`data/simulatedcoasters/`**: `recipe`: 5, `loot_table`: 4, `physics_block_properties`: 3, `floating_materials`: 1

## Asset Inventory (`assets/`)

- **`assets/simulatedcoasters/`**: `textures`: 53, `models`: 40, `blockstates`: 5, `sounds`: 4, `ponder`: 3, `flywheel`: 2, `sounds.json`: 1, `lang`: 1, `particles`: 1

## Recipe Types

- `minecraft:crafting_shaped`: 4
- `create:sequenced_assembly`: 1

## Top Java Packages

- `dev.silvergold.simulatedcoasters.client.track` (87 classes)
- `dev.silvergold.simulatedcoasters.track` (76 classes)
- `dev.silvergold.simulatedcoasters.track.cart` (56 classes)
- `dev.silvergold.simulatedcoasters.mixin` (52 classes)
- `dev.silvergold.simulatedcoasters.track.graph` (31 classes)
- `dev.silvergold.simulatedcoasters.client.cart` (30 classes)
- `dev.silvergold.simulatedcoasters.rivet` (26 classes)
- `dev.silvergold.simulatedcoasters.track.chainlift` (24 classes)
- `dev.silvergold.simulatedcoasters.balloon` (21 classes)
- `dev.silvergold.simulatedcoasters.track.anchor` (14 classes)
- `dev.silvergold.simulatedcoasters.ponder` (9 classes)
- `dev.silvergold.simulatedcoasters` (8 classes)
- `dev.silvergold.simulatedcoasters.client.rivet` (7 classes)
- `dev.silvergold.simulatedcoasters.client.item` (4 classes)
- `dev.silvergold.simulatedcoasters.mixin.ponder` (4 classes)
- `dev.silvergold.simulatedcoasters.ponder.elements` (4 classes)
- `dev.silvergold.simulatedcoasters.client.sound` (3 classes)
- `dev.silvergold.simulatedcoasters.ponder.scenes` (3 classes)
- `dev.silvergold.simulatedcoasters.client` (2 classes)
- `dev.silvergold.simulatedcoasters.client.balloon` (2 classes)

## Key Java Classes (Sample)

### config
- `dev/silvergold/simulatedcoasters/Config`
- `dev/silvergold/simulatedcoasters/track/BezierHandleUiConfig`
- `dev/silvergold/simulatedcoasters/track/chainlift/ChainLiftConfig`

### blocks
- `dev/silvergold/simulatedcoasters/SimulatedCoastersBlocks`

### events
- `dev/silvergold/simulatedcoasters/SimulatedCoastersSoundEvents`
- `dev/silvergold/simulatedcoasters/balloon/BalloonEvents`
- `dev/silvergold/simulatedcoasters/mixin/AssemblyTransformAccessor`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionBankSmoothMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionBezieratorBankSmoothMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionBezieratorDegenerateMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionBezieratorFaceNormalSlerpCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionBezieratorIndependentHandlesMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionFaceNormalSlerpCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionGetBoundsClientCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionGetBoundsCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionGetHandleLengthCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionGetNormalDegenerateMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionIndependentHandleRuntimeMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionRailGaugeBakeMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionRasteriseCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionResolveCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionRuntimeMinSegmentsMixin`
- `dev/silvergold/simulatedcoasters/mixin/BezierConnectionSegmentAnglesCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BigOutlinesCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BlockBalloonDropMixin`
- `dev/silvergold/simulatedcoasters/mixin/BlockItemRivetCollisionMixin`
- `dev/silvergold/simulatedcoasters/mixin/BlockPlaceContextRivetCollisionMixin`
- `dev/silvergold/simulatedcoasters/mixin/BlockRenderDispatcherCoasterMixin`
- `dev/silvergold/simulatedcoasters/mixin/BlockRivetDropMixin`

### block_entities
- `dev/silvergold/simulatedcoasters/balloon/BalloonBlockEntity`
- `dev/silvergold/simulatedcoasters/mixin/CoasterAnchorpointBlockEntityClientMixin`
- `dev/silvergold/simulatedcoasters/mixin/compat/MergingGlueBlockEntityRivetMixin`
- `dev/silvergold/simulatedcoasters/rivet/RivetBlockEntity`
- `dev/silvergold/simulatedcoasters/track/anchor/CoasterAnchorpointBlockEntity`

### items
- `dev/silvergold/simulatedcoasters/client/item/BalloonItemTooltips`
- `dev/silvergold/simulatedcoasters/client/item/RivetItemTooltips`
- `dev/silvergold/simulatedcoasters/client/item/RivetPlacementHud`
- `dev/silvergold/simulatedcoasters/client/item/RivetPlacementOutlineClient`
- `dev/silvergold/simulatedcoasters/item/CoasterCartItem`

### network
- `dev/silvergold/simulatedcoasters/rivet/RivetPlaceAnimPayload`
- `dev/silvergold/simulatedcoasters/rivet/RivetPlacePayload`
- `dev/silvergold/simulatedcoasters/track/BezierHandleEditPayload`
- `dev/silvergold/simulatedcoasters/track/BezierLiftEditPayload`
- `dev/silvergold/simulatedcoasters/track/BezierOpenEndExtensionEditPayload`
- `dev/silvergold/simulatedcoasters/track/BezierTiltEditPayload`
- `dev/silvergold/simulatedcoasters/track/ClearCoasterTrackHotbarSelectionPayload`
- `dev/silvergold/simulatedcoasters/track/CoasterCurveDyeApplyPayload`
- `dev/silvergold/simulatedcoasters/track/CoasterCurveUndyeApplyPayload`
- `dev/silvergold/simulatedcoasters/track/CoasterTrackAnchorFirstFromCurvePayload`
- `dev/silvergold/simulatedcoasters/track/CoasterTrackAnchorSecondFromCurvePayload`
- `dev/silvergold/simulatedcoasters/track/CoasterTrackHotbarSelectionSyncPayload`
- `dev/silvergold/simulatedcoasters/track/CoasterTrackPlacementNeighborSmoothSuppressPayload`
- `dev/silvergold/simulatedcoasters/track/anchor/AnchorPeerCurveDestroyPayload`
- `dev/silvergold/simulatedcoasters/track/cart/CoasterCartLinkDistanceEditPayload`
- `dev/silvergold/simulatedcoasters/track/cart/CoasterCartLinkSnapSuppressPayload`
- `dev/silvergold/simulatedcoasters/track/cart/CoasterCartMidTrackPlacePayload`
- `dev/silvergold/simulatedcoasters/track/chainlift/ChainLiftCommitPayload`
- `dev/silvergold/simulatedcoasters/track/chainlift/ChainLiftRemovePayload`
- `dev/silvergold/simulatedcoasters/track/chainlift/ChainLiftShaftCyclePayload`

