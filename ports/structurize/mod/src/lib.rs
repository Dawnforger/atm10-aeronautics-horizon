//! Horizon port of Structurize (`structurize`).
//!
//! Pure domain rules, shape math, rotation/mirror transforms, caliper formatting,
//! scan selections, tag anchors, blueprint serialization (`.sbp`), and the ticked
//! undo/redo operation queue live in [`rules`] (zero Horizon types).
//! Horizon host glue, parts, block entity, tick loop, and typed commands live here.

pub mod rules;
mod game;

use game::lock;
use mod_api::*;
use rules::{
    BE_TAG_SUBSTITUTION, BLOCK_TAG_SUBSTITUTION, BlockEdit, BlueprintData, BlueprintStore,
    ITEM_BUILD_TOOL, ITEM_CALIPER, ITEM_SCAN_TOOL, ITEM_SHAPE_TOOL, ITEM_TAG_TOOL, MAX_SHAPE_DIM,
    OperationQueue, PosSelection, RotationMirror, DEFAULT_SCHEMATIC_BLOCK_LIMIT, ScanToolState,
    ShapeParams, TagAnchorData, UndoRedoError,
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Per-player session state for the Tag Tool (`structurize:sceptertag`).
#[derive(Clone, Debug, Default)]
struct TagToolSession {
    anchor: Option<[i32; 3]>,
    active_tag: String,
}

/// Shared runtime state held across hooks and parts.
#[derive(Default)]
pub struct State {
    pub blueprints: Mutex<BlueprintStore>,
    pub ops: Mutex<OperationQueue>,
    pending_anchors: Mutex<HashMap<(String, [i32; 3]), TagAnchorData>>,
    calipers: Mutex<HashMap<u128, PosSelection>>,
    scans: Mutex<HashMap<u128, ScanToolState>>,
    shapes: Mutex<HashMap<u128, ShapeParams>>,
    tag_tools: Mutex<HashMap<u128, TagToolSession>>,
    build_anchors: Mutex<HashMap<u128, [i32; 3]>>,
}

impl State {
    /// Load the bundled `big_well.sbp` blueprint from server data if not already loaded.
    fn load_bundled_blueprints(&self, host: &dyn Host) {
        if lock(&self.blueprints).get("big_well").is_some() {
            return;
        }
        if let Some(text) = game::read_data_text(host, "structurize:schematics/big_well.sbp")
            && let Ok(bp) = BlueprintData::from_sbp(&text)
        {
            lock(&self.blueprints).save(bp.name.clone(), bp);
        }
    }

    /// Remove transient tool session state when a player disconnects.
    fn clear_player(&self, player: u128) {
        lock(&self.calipers).remove(&player);
        lock(&self.scans).remove(&player);
        lock(&self.shapes).remove(&player);
        lock(&self.tag_tools).remove(&player);
        lock(&self.build_anchors).remove(&player);
    }

    /// Apply one queued tick batch of block edits while respecting substitution placeholders.
    fn process_tick(&self, host: &mut dyn ServerHost) {
        let batch = lock(&self.ops).pop_tick_batch();
        for (record_id, player, dimension, is_replay, edit) in batch {
            let Some(level) = host.level(&dimension) else {
                continue;
            };
            let existing = game::block_id_at(&*host, level, edit.pos)
                .unwrap_or_else(|| "minecraft:air".to_string());
            let target = if is_replay {
                Some(edit.new_block.as_str())
            } else {
                rules::resolve_placeholder(
                    &edit.new_block,
                    &existing,
                    "minecraft:dirt",
                    "minecraft:water",
                )
            };
            let Some(block_to_place) = target else {
                continue;
            };
            if let Some(old) = game::set_block(host, level, edit.pos, block_to_place)
                && !is_replay
            {
                if block_to_place == BLOCK_TAG_SUBSTITUTION
                    && let Some(anchor_data) = lock(&self.pending_anchors).remove(&(dimension.clone(), edit.pos))
                {
                    let _ = write_anchor_data(host, level, edit.pos, &anchor_data);
                }
                lock(&self.ops).record_applied(
                    record_id,
                    player,
                    BlockEdit {
                        pos: edit.pos,
                        new_block: block_to_place.to_string(),
                        old_block: Some(old),
                    },
                );
            }
        }
    }
}

#[derive(Default)]
pub struct Structurize {
    s: Arc<State>,
}

// ============================================================================
// Block Entity Part: Tag Anchor Block (`structurize:blocktagsubstitution`)
// ============================================================================

struct TagSubstitutionPart;

#[mod_api::horizon_part]
impl BlockPart for TagSubstitutionPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let dim = event.click.dimension.key().id();
        let pos = event.click.pos;
        let player = event.click.player;
        let level = host.level(dim)?;
        let data = read_anchor_data(&*host, level, pos);
        let msg = if data.tags.is_empty() {
            format!(
                "Structurize Tag Anchor at ({}, {}, {}): no tags stored.",
                pos[0], pos[1], pos[2]
            )
        } else {
            format!(
                "Structurize Tag Anchor at ({}, {}, {}): {} tags across {} positions (schematic: {}).",
                pos[0],
                pos[1],
                pos[2],
                data.total_tag_count(),
                data.tags.len(),
                if data.schematic_name.is_empty() {
                    "-"
                } else {
                    &data.schematic_name
                }
            )
        };
        game::tell(host, player, msg);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TagSubstitutionPart {
    fn block_entity(
        &self,
        _level: LevelSide,
        _event: &mut BlockEntityEvent<'_>,
    ) -> Option<Compound> {
        let mut nbt = Compound::new();
        game::write_tag_nbt(&mut nbt, "");
        Some(nbt)
    }
}

fn read_anchor_data(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> TagAnchorData {
    let encoded = host
        .block_entity(level, pos)
        .and_then(|be| be.data(host))
        .map(|nbt| game::read_tag_nbt(&nbt))
        .unwrap_or_default();
    TagAnchorData::decode(&encoded)
}

fn write_anchor_data(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    data: &TagAnchorData,
) -> bool {
    let Some(be) = host.block_entity(level, pos) else {
        return false;
    };
    let mut nbt = be.data(&*host).unwrap_or_default();
    game::write_tag_nbt(&mut nbt, &data.encode());
    be.replace_data(host, nbt).unwrap_or(false)
}

// ============================================================================
// Tool Item Parts
// ============================================================================

struct CaliperPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for CaliperPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let player = event.player;
        let pos = event.pos;
        let msg = {
            let mut map = lock(&self.0.calipers);
            let sel = map.entry(player).or_default();
            let corner = sel.set_next_corner(pos);
            if corner == "pos1" {
                format!(
                    "Caliper first position set to ({}, {}, {}).",
                    pos[0], pos[1], pos[2]
                )
            } else if let (Some(a), Some(b)) = (sel.pos1, sel.pos2) {
                rules::measure_caliper(a, b).format_message()
            } else {
                format!("Caliper position set to ({}, {}, {}).", pos[0], pos[1], pos[2])
            }
        };
        game::tell(host, player, msg);
        Some(InteractionResult::Success)
    }
}

struct ScanToolPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for ScanToolPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let player = event.player;
        let pos = event.pos;
        let sneaking = game::is_sneaking(&*host, player);
        let msg = {
            let mut map = lock(&self.0.scans);
            let state = map.entry(player).or_default();
            let slot_idx = state.active_slot;
            let sel = state.current_mut();
            if sneaking {
                sel.anchor = Some(pos);
                format!(
                    "Scan slot {slot_idx}: anchor set to ({}, {}, {}).",
                    pos[0], pos[1], pos[2]
                )
            } else {
                let corner = sel.set_next_corner(pos);
                if let Some(size) = sel.size() {
                    let vol = sel.volume().unwrap_or(0);
                    format!(
                        "Scan slot {slot_idx}: {corner} set to ({}, {}, {}). Box: {}x{}x{} ({vol} blocks). Run /structurize scan <name> <pos1> <pos2> or paste.",
                        pos[0], pos[1], pos[2], size[0], size[1], size[2]
                    )
                } else {
                    format!(
                        "Scan slot {slot_idx}: {corner} set to ({}, {}, {}).",
                        pos[0], pos[1], pos[2]
                    )
                }
            }
        };
        game::tell(host, player, msg);
        Some(InteractionResult::Success)
    }
}

struct BuildToolPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for BuildToolPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let player = event.player;
        let target = [
            event.pos[0] + event.face[0],
            event.pos[1] + event.face[1],
            event.pos[2] + event.face[2],
        ];
        lock(&self.0.build_anchors).insert(player, target);
        self.0.load_bundled_blueprints(&*host);
        let names: Vec<String> = lock(&self.0.blueprints)
            .names()
            .into_iter()
            .map(String::from)
            .collect();
        let list = if names.is_empty() {
            "(none)".to_string()
        } else {
            names.join(", ")
        };
        game::tell(
            host,
            player,
            format!(
                "Build anchor set to ({}, {}, {}). Blueprints: {list}. Use /structurize paste <name> {} {} {}",
                target[0], target[1], target[2], target[0], target[1], target[2]
            ),
        );
        Some(InteractionResult::Success)
    }
}

struct ShapeToolPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for ShapeToolPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let player = event.player;
        let sneaking = game::is_sneaking(&*host, player);
        let msg = if sneaking {
            let mut map = lock(&self.0.shapes);
            let params = map.entry(player).or_default();
            params.shape = params.shape.next();
            format!(
                "Shape Tool switched to {} ({}x{}x{}, {}). Right-click a block to place, or use /structurize shape.",
                params.shape.as_str(),
                params.length,
                params.width,
                params.height,
                if params.hollow { "hollow" } else { "solid" }
            )
        } else {
            let params = lock(&self.0.shapes).entry(player).or_default().clone();
            let origin = [
                event.pos[0] + event.face[0],
                event.pos[1] + event.face[1],
                event.pos[2] + event.face[2],
            ];
            let bp = rules::generate_shape(&params);
            let edits: Vec<BlockEdit> = bp
                .placed_blocks(origin, RotationMirror::None)
                .into_iter()
                .map(|(p, b)| BlockEdit {
                    pos: p,
                    new_block: b,
                    old_block: None,
                })
                .collect();
            let count = edits.len();
            let op_id = lock(&self.0.ops).enqueue(
                player,
                host.dimension(),
                format!("shape:{}", params.shape.as_str()),
                edits,
            );
            format!(
                "Queued shape '{}' ({count} blocks) at ({}, {}, {}) [op #{op_id}]. Sneak-click to cycle shape.",
                params.shape.as_str(),
                origin[0],
                origin[1],
                origin[2]
            )
        };
        game::tell(host, player, msg);
        Some(InteractionResult::Success)
    }
}

struct TagToolPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for TagToolPart {
    fn use_on(&self, host: HostSide, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        if event.hand != Hand::Main {
            return None;
        }
        let player = event.player;
        let dim = host.dimension().to_string();
        let Some(level) = host.level(&dim) else {
            return Some(InteractionResult::Fail);
        };
        let clicked_block = game::block_id_at(&*host, level, event.pos).unwrap_or_default();
        if game::is_sneaking(&*host, player) {
            if clicked_block == BLOCK_TAG_SUBSTITUTION {
                let data = read_anchor_data(&*host, level, event.pos);
                lock(&self.0.tag_tools).entry(player).or_default().anchor = Some(event.pos);
                game::tell(
                    host,
                    player,
                    format!(
                        "Bound Tag Tool to anchor at ({}, {}, {}) ({} tags).",
                        event.pos[0],
                        event.pos[1],
                        event.pos[2],
                        data.total_tag_count()
                    ),
                );
            } else {
                game::tell(
                    host,
                    player,
                    "This is not a valid anchor block; sneak-click a Tag Anchor Block.",
                );
            }
            return Some(InteractionResult::Success);
        }

        let session = lock(&self.0.tag_tools).get(&player).cloned().unwrap_or_default();
        let Some(anchor) = session.anchor else {
            game::tell(
                host,
                player,
                "Choose a valid anchor block first with shift + right-click.",
            );
            return Some(InteractionResult::Success);
        };
        if session.active_tag.is_empty() {
            game::tell(
                host,
                player,
                "Set a tag first with /structurize tag set <tag>.",
            );
            return Some(InteractionResult::Success);
        }
        let mut data = read_anchor_data(&*host, level, anchor);
        match data.add_tag(anchor, event.pos, &session.active_tag) {
            Ok(true) => {
                write_anchor_data(host, level, anchor, &data);
                game::tell(
                    host,
                    player,
                    format!(
                        "Added tag '{}' to ({}, {}, {}).",
                        session.active_tag, event.pos[0], event.pos[1], event.pos[2]
                    ),
                );
            }
            Ok(false) => {
                data.remove_tag(anchor, event.pos, &session.active_tag);
                write_anchor_data(host, level, anchor, &data);
                game::tell(
                    host,
                    player,
                    format!(
                        "Tag '{}' removed from ({}, {}, {}).",
                        session.active_tag, event.pos[0], event.pos[1], event.pos[2]
                    ),
                );
            }
            Err(err) => game::tell(host, player, format!("Invalid tag: {err}")),
        }
        Some(InteractionResult::Success)
    }
}

// ============================================================================
// Horizon Hooks
// ============================================================================

#[mod_api::horizon_mod]
impl Hooks for Structurize {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = &self.s;
        // BlockEntityPart: BlockPart — attach ONLY via block_entity_part (never also block_part).
        let be = r
            .block_entity_type(
                BE_TAG_SUBSTITUTION
                    .split_once(':')
                    .map_or(BE_TAG_SUBSTITUTION, |(_, p)| p),
            )
            .blocks(&[BLOCK_TAG_SUBSTITUTION])
            .build();
        let _ = r.block_entity_part(&be, TagSubstitutionPart);

        let caliper = r.item_key(ITEM_CALIPER);
        r.item_part(caliper, CaliperPart(s.clone()));

        let scan_tool = r.item_key(ITEM_SCAN_TOOL);
        r.item_part(scan_tool, ScanToolPart(s.clone()));

        let build_tool = r.item_key(ITEM_BUILD_TOOL);
        r.item_part(build_tool, BuildToolPart(s.clone()));

        let shape_tool = r.item_key(ITEM_SHAPE_TOOL);
        r.item_part(shape_tool, ShapeToolPart(s.clone()));

        let tag_tool = r.item_key(ITEM_TAG_TOOL);
        r.item_part(tag_tool, TagToolPart(s.clone()));
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        self.s.load_bundled_blueprints(&*host);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        self.s.process_tick(host);
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        self.s.clear_player(event.player);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match run_command(&self.s, host, event.source, event.command) {
            None => Flow::Continue,
            Some(line) => {
                if let Some(msg) = line {
                    let _ = host.commands().feedback(Text::literal(msg));
                }
                Flow::Cancel
            }
        }
    }
}

// ============================================================================
// Server Commands (all using typed Horizon arguments: <name:id>, <name:integer>)
// ============================================================================

const COMMANDS: [&str; 19] = [
    "structurize help",
    "structurize list",
    "structurize caliper <a:block_pos> <b:block_pos>",
    "structurize scan <name:word> <from:block_pos> <to:block_pos>",
    "structurize paste <name:word> <pos:block_pos>",
    "structurize paste <name:word> <pos:block_pos> <rot:word>",
    "structurize shape <kind:word> <pos:block_pos> <length:integer> <width:integer> <height:integer> <block:id>",
    "structurize shape_hollow <kind:word> <pos:block_pos> <length:integer> <width:integer> <height:integer> <block:id>",
    "structurize replace <from:block_pos> <to:block_pos> <old:id> <new:id>",
    "structurize remove <from:block_pos> <to:block_pos> <target:id>",
    "structurize undo",
    "structurize undo <id:integer>",
    "structurize redo",
    "structurize redo <id:integer>",
    "structurize history",
    "structurize tag set <tag:word>",
    "structurize tag add <anchor:block_pos> <target:block_pos> <tag:word>",
    "structurize tag remove <anchor:block_pos> <target:block_pos> <tag:word>",
    "structurize tag list <anchor:block_pos>",
];

fn actor_uuid(source: &CommandSource) -> u128 {
    match source {
        CommandSource::Player { player, .. } => player.uuid(),
        _ => 0,
    }
}

fn arg_pos(cmd: &CommandInvocation, name: &str) -> Option<[i32; 3]> {
    match cmd.argument(name)? {
        CommandArgumentValue::BlockPos(p) => Some(*p),
        _ => None,
    }
}

fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match cmd.argument(name)? {
        CommandArgumentValue::Integer(v) => Some(*v),
        _ => None,
    }
}

fn arg_str<'a>(cmd: &'a CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        _ => None,
    }
}

fn normalize_box(a: [i32; 3], b: [i32; 3]) -> ([i32; 3], [i32; 3]) {
    (
        [a[0].min(b[0]), a[1].min(b[1]), a[2].min(b[2])],
        [a[0].max(b[0]), a[1].max(b[1]), a[2].max(b[2])],
    )
}

fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    cmd: &CommandInvocation,
) -> Option<Option<String>> {
    let words: Vec<&str> = cmd.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"structurize") {
        return None;
    }
    let player = actor_uuid(source);
    let dim = game::dimension_id(&*host, cmd.dimension);

    let msg = match words.as_slice() {
        ["structurize", "help"] => {
            "Structurize commands: list, caliper, scan, paste, shape, shape_hollow, replace, remove, undo, redo, history, tag {set,add,remove,list}".to_string()
        }
        ["structurize", "list"] => {
            s.load_bundled_blueprints(&*host);
            let names: Vec<String> = lock(&s.blueprints)
                .names()
                .into_iter()
                .map(String::from)
                .collect();
            if names.is_empty() {
                "Loaded blueprints: (none)".to_string()
            } else {
                format!("Loaded blueprints ({}): {}", names.len(), names.join(", "))
            }
        }
        ["structurize", "caliper"] => {
            let (Some(a), Some(b)) = (arg_pos(cmd, "a"), arg_pos(cmd, "b")) else {
                return Some(Some("Usage: /structurize caliper <a> <b>".to_string()));
            };
            rules::measure_caliper(a, b).format_message()
        }
        ["structurize", "scan"] => {
            let (Some(name), Some(from), Some(to)) =
                (arg_str(cmd, "name"), arg_pos(cmd, "from"), arg_pos(cmd, "to"))
            else {
                return Some(Some("Usage: /structurize scan <name> <from> <to>".to_string()));
            };
            if !rules::is_valid_blueprint_name(&name) {
                return Some(Some("Invalid blueprint name (use letters, digits, _ or -).".to_string()));
            }
            let (min, max) = normalize_box(from, to);
            let size = [max[0] - min[0] + 1, max[1] - min[1] + 1, max[2] - min[2] + 1];
            let vol = i64::from(size[0]) * i64::from(size[1]) * i64::from(size[2]);
            if vol > DEFAULT_SCHEMATIC_BLOCK_LIMIT as i64 {
                return Some(Some(format!(
                    "Selection too large ({vol} > {DEFAULT_SCHEMATIC_BLOCK_LIMIT} blocks)."
                )));
            }
            let Some(level) = host.level(&dim) else {
                return Some(Some("Dimension not loaded.".to_string()));
            };
            let mut bp = BlueprintData::new(name.clone(), size);
            for y in min[1]..=max[1] {
                for z in min[2]..=max[2] {
                    for x in min[0]..=max[0] {
                        if let Some(id) = game::block_id_at(&*host, level, [x, y, z])
                            && id != "minecraft:air"
                        {
                            bp.blocks.insert([x - min[0], y - min[1], z - min[2]], id);
                        }
                    }
                }
            }
            let stored = bp.blocks.len();
            lock(&s.blueprints).save(name.clone(), bp);
            format!(
                "Scan successfully saved: '{name}' ({}x{}x{}, {stored} non-air blocks).",
                size[0], size[1], size[2]
            )
        }
        ["structurize", "paste"] => {
            s.load_bundled_blueprints(&*host);
            let (Some(name), Some(pos)) = (arg_str(cmd, "name"), arg_pos(cmd, "pos")) else {
                return Some(Some("Usage: /structurize paste <name> <pos> [rot]".to_string()));
            };
            let rot = arg_str(cmd, "rot")
                .map(|r| RotationMirror::parse(&r))
                .unwrap_or(Some(RotationMirror::None));
            let Some(rot) = rot else {
                return Some(Some(
                    "Invalid rotation/mirror (NONE, R90, R180, R270, MIR_NONE, MIR_R90, MIR_R180, MIR_R270)."
                        .to_string(),
                ));
            };
            let bp = lock(&s.blueprints).get(&name).cloned();
            let Some(bp) = bp else {
                return Some(Some(format!("The specified blueprint '{name}' does not exist.")));
            };
            let edits: Vec<BlockEdit> = bp
                .placed_blocks(pos, rot)
                .into_iter()
                .map(|(p, b)| BlockEdit {
                    pos: p,
                    new_block: b,
                    old_block: None,
                })
                .collect();
            let count = edits.len();
            if !bp.tags.is_empty() {
                let mut anchor_data = TagAnchorData {
                    schematic_name: bp.name.clone(),
                    ..Default::default()
                };
                for (&rel, list) in &bp.tags {
                    let rrel = rot.transform_offset(rel);
                    anchor_data.tags.insert(rrel, list.clone());
                }
                lock(&s.pending_anchors).insert((dim.clone(), pos), anchor_data);
            }
            let op_id = lock(&s.ops).enqueue(player, dim, format!("paste:{name}"), edits);
            format!(
                "Paste successfully triggered: '{name}' ({count} blocks, rot {}) at ({}, {}, {}) [op #{op_id}].",
                rot.as_str(),
                pos[0],
                pos[1],
                pos[2]
            )
        }
        ["structurize", verb @ ("shape" | "shape_hollow")] => {
            let (Some(kind), Some(pos), Some(length), Some(width), Some(height), Some(block)) = (
                arg_str(cmd, "kind"),
                arg_pos(cmd, "pos"),
                arg_int(cmd, "length"),
                arg_int(cmd, "width"),
                arg_int(cmd, "height"),
                arg_str(cmd, "block"),
            ) else {
                return Some(Some(
                    "Usage: /structurize shape <kind> <pos> <length> <width> <height> <block>".to_string(),
                ));
            };
            let Some(shape) = rules::Shape::parse(&kind) else {
                return Some(Some(
                    "Unknown shape (cube, sphere, half_sphere, bowl, wave, wave_3d, diamond, pyramid, upside_down_pyramid, cylinder, cone)."
                        .to_string(),
                ));
            };
            let params = ShapeParams {
                shape,
                length: length.clamp(1, MAX_SHAPE_DIM),
                width: width.clamp(1, MAX_SHAPE_DIM),
                height: height.clamp(1, MAX_SHAPE_DIM),
                frequency: 2,
                hollow: *verb == "shape_hollow",
                main_block: block.clone(),
                fill_block: block,
            };
            let bp = rules::generate_shape(&params);
            let edits: Vec<BlockEdit> = bp
                .placed_blocks(pos, RotationMirror::None)
                .into_iter()
                .map(|(p, b)| BlockEdit {
                    pos: p,
                    new_block: b,
                    old_block: None,
                })
                .collect();
            let count = edits.len();
            let op_id = lock(&s.ops).enqueue(player, dim, format!("shape:{}", shape.as_str()), edits);
            format!(
                "Queued {} {} ({count} blocks) at ({}, {}, {}) [op #{op_id}].",
                if params.hollow { "hollow" } else { "solid" },
                shape.as_str(),
                pos[0],
                pos[1],
                pos[2]
            )
        }
        ["structurize", "replace"] => {
            let (Some(from), Some(to), Some(old_id), Some(new_id)) = (
                arg_pos(cmd, "from"),
                arg_pos(cmd, "to"),
                arg_str(cmd, "old"),
                arg_str(cmd, "new"),
            ) else {
                return Some(Some("Usage: /structurize replace <from> <to> <old> <new>".to_string()));
            };
            let Some(level) = host.level(&dim) else {
                return Some(Some("Dimension not loaded.".to_string()));
            };
            let (min, max) = normalize_box(from, to);
            let vol = i64::from(max[0] - min[0] + 1)
                * i64::from(max[1] - min[1] + 1)
                * i64::from(max[2] - min[2] + 1);
            if vol > DEFAULT_SCHEMATIC_BLOCK_LIMIT as i64 {
                return Some(Some(format!(
                    "Selection too large ({vol} > {DEFAULT_SCHEMATIC_BLOCK_LIMIT} blocks)."
                )));
            }
            let mut edits = Vec::new();
            for y in min[1]..=max[1] {
                for z in min[2]..=max[2] {
                    for x in min[0]..=max[0] {
                        if game::block_id_at(&*host, level, [x, y, z]).as_deref() == Some(old_id.as_str()) {
                            edits.push(BlockEdit {
                                pos: [x, y, z],
                                new_block: new_id.clone(),
                                old_block: Some(old_id.clone()),
                            });
                        }
                    }
                }
            }
            let count = edits.len();
            if count == 0 {
                format!("No '{old_id}' blocks found in region.")
            } else {
                let op_id = lock(&s.ops).enqueue(player, dim, format!("replace:{old_id}->{new_id}"), edits);
                format!("Queued replacement of {count} '{old_id}' -> '{new_id}' [op #{op_id}].")
            }
        }
        ["structurize", "remove"] => {
            let (Some(from), Some(to), Some(target)) = (
                arg_pos(cmd, "from"),
                arg_pos(cmd, "to"),
                arg_str(cmd, "target"),
            ) else {
                return Some(Some("Usage: /structurize remove <from> <to> <target>".to_string()));
            };
            let Some(level) = host.level(&dim) else {
                return Some(Some("Dimension not loaded.".to_string()));
            };
            let (min, max) = normalize_box(from, to);
            let vol = i64::from(max[0] - min[0] + 1)
                * i64::from(max[1] - min[1] + 1)
                * i64::from(max[2] - min[2] + 1);
            if vol > DEFAULT_SCHEMATIC_BLOCK_LIMIT as i64 {
                return Some(Some(format!(
                    "Selection too large ({vol} > {DEFAULT_SCHEMATIC_BLOCK_LIMIT} blocks)."
                )));
            }
            let mut edits = Vec::new();
            for y in min[1]..=max[1] {
                for z in min[2]..=max[2] {
                    for x in min[0]..=max[0] {
                        if game::block_id_at(&*host, level, [x, y, z]).as_deref() == Some(target.as_str()) {
                            edits.push(BlockEdit {
                                pos: [x, y, z],
                                new_block: "minecraft:air".to_string(),
                                old_block: Some(target.clone()),
                            });
                        }
                    }
                }
            }
            let count = edits.len();
            if count == 0 {
                format!("No '{target}' blocks found in region.")
            } else {
                let op_id = lock(&s.ops).enqueue(player, dim, format!("remove:{target}"), edits);
                format!("Queued removal of {count} '{target}' blocks [op #{op_id}].")
            }
        }
        ["structurize", "undo"] => match lock(&s.ops).undo(player, arg_int(cmd, "id")) {
            Ok(id) => format!("Adding undo of operation #{id} to processing."),
            Err(UndoRedoError::NotFound) => "Could not undo, operation not found.".to_string(),
            Err(UndoRedoError::InProgress) => "Could not undo, operation currently in progress.".to_string(),
        },
        ["structurize", "redo"] => match lock(&s.ops).redo(player, arg_int(cmd, "id")) {
            Ok(id) => format!("Adding redo of operation #{id} to processing."),
            Err(UndoRedoError::NotFound) => "Could not redo, operation not found.".to_string(),
            Err(UndoRedoError::InProgress) => "Could not redo, operation currently in progress.".to_string(),
        },
        ["structurize", "history"] => {
            let guard = lock(&s.ops);
            let hist = guard.history(player);
            if hist.is_empty() {
                "Operation history: (empty)".to_string()
            } else {
                let items: Vec<String> = hist
                    .into_iter()
                    .take(10)
                    .map(|(id, desc, done, undone, n)| {
                        let status = if !done {
                            "pending"
                        } else if undone {
                            "undone"
                        } else {
                            "done"
                        };
                        format!("#{id} {desc} ({n} blocks, {status})")
                    })
                    .collect();
                format!("Operation history: {}", items.join("; "))
            }
        }
        ["structurize", "tag", "set"] => {
            let Some(tag) = arg_str(cmd, "tag") else {
                return Some(Some("Usage: /structurize tag set <tag>".to_string()));
            };
            if !rules::is_valid_tag_name(&tag) {
                return Some(Some("Invalid tag name.".to_string()));
            }
            lock(&s.tag_tools).entry(player).or_default().active_tag = tag.clone();
            format!("Active Tag Tool tag set to '{tag}'.")
        }
        ["structurize", "tag", "add"] => {
            let (Some(anchor), Some(target), Some(tag)) =
                (arg_pos(cmd, "anchor"), arg_pos(cmd, "target"), arg_str(cmd, "tag"))
            else {
                return Some(Some("Usage: /structurize tag add <anchor> <target> <tag>".to_string()));
            };
            let Some(level) = host.level(&dim) else {
                return Some(Some("Dimension not loaded.".to_string()));
            };
            let mut data = read_anchor_data(&*host, level, anchor);
            match data.add_tag(anchor, target, &tag) {
                Ok(_) => {
                    if write_anchor_data(host, level, anchor, &data) {
                        format!(
                            "Added tag '{tag}' to ({}, {}, {}) on anchor ({}, {}, {}).",
                            target[0], target[1], target[2], anchor[0], anchor[1], anchor[2]
                        )
                    } else {
                        "No Tag Anchor block entity at that position.".to_string()
                    }
                }
                Err(err) => format!("Invalid tag: {err}"),
            }
        }
        ["structurize", "tag", "remove"] => {
            let (Some(anchor), Some(target), Some(tag)) =
                (arg_pos(cmd, "anchor"), arg_pos(cmd, "target"), arg_str(cmd, "tag"))
            else {
                return Some(Some(
                    "Usage: /structurize tag remove <anchor> <target> <tag>".to_string(),
                ));
            };
            let Some(level) = host.level(&dim) else {
                return Some(Some("Dimension not loaded.".to_string()));
            };
            let mut data = read_anchor_data(&*host, level, anchor);
            if data.remove_tag(anchor, target, &tag) {
                if write_anchor_data(host, level, anchor, &data) {
                    format!(
                        "Removed tag '{tag}' from ({}, {}, {}) on anchor ({}, {}, {}).",
                        target[0], target[1], target[2], anchor[0], anchor[1], anchor[2]
                    )
                } else {
                    "No Tag Anchor block entity at that position.".to_string()
                }
            } else {
                format!(
                    "Tag '{tag}' not found at ({}, {}, {}) on anchor ({}, {}, {}).",
                    target[0], target[1], target[2], anchor[0], anchor[1], anchor[2]
                )
            }
        }
        ["structurize", "tag", "list"] => {
            let Some(anchor) = arg_pos(cmd, "anchor") else {
                return Some(Some("Usage: /structurize tag list <anchor>".to_string()));
            };
            let Some(level) = host.level(&dim) else {
                return Some(Some("Dimension not loaded.".to_string()));
            };
            let data = read_anchor_data(&*host, level, anchor);
            if data.tags.is_empty() {
                format!(
                    "Tag Anchor ({}, {}, {}): no tags.",
                    anchor[0], anchor[1], anchor[2]
                )
            } else {
                let entries: Vec<String> = data
                    .tags
                    .iter()
                    .map(|(rel, list)| format!("({},{},{}): [{}]", rel[0], rel[1], rel[2], list.join(",")))
                    .collect();
                format!(
                    "Tag Anchor ({}, {}, {}): {}",
                    anchor[0],
                    anchor[1],
                    anchor[2],
                    entries.join("; ")
                )
            }
        }
        _ => return None,
    };
    Some(Some(msg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn test_dim() -> DimensionKey {
        DimensionKey::OVERWORLD
    }

    #[test]
    fn registers_all_parts_and_commands_on_fake_host() {
        let mod_inst = Structurize::default();
        let entries = vec![ModEntry::new("structurize", Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = FakeHost::new();
            let cmds: Vec<String> = COMMANDS.iter().map(|s| (*s).to_string()).collect();
            assert_eq!(cmds.len(), 19);
            // Verify caliper command dispatches cleanly via FakeHost
            let inv = CommandInvocation::new(
                vec!["structurize".into(), "caliper".into()],
                vec![
                    CommandArgument::new("a".into(), CommandArgumentValue::BlockPos([0, 64, 0])),
                    CommandArgument::new("b".into(), CommandArgumentValue::BlockPos([3, 64, 4])),
                ],
                test_dim(),
                [0.0, 64.0, 0.0],
            );
            let s = State::default();
            let res = run_command(&s, &mut host, &CommandSource::Console { permission: PermissionLevel::Owners }, &inv);
            assert_eq!(res, Some(Some("That's a 4 by 5 blocks square".to_string())));
        });
    }

    #[test]
    fn paste_help_and_guards_on_fake_host() {
        let entries = vec![ModEntry::new("structurize", Box::new(Structurize::default()))];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = FakeHost::new();
            let s = State::default();
            let src = CommandSource::Console { permission: PermissionLevel::Owners };

            // Load bundled blueprint manually for FakeHost (no pack FS)
            let bp = BlueprintData::from_sbp(include_str!("../assets/structurize/schematics/big_well.sbp")).unwrap();
            lock(&s.blueprints).save(bp.name.clone(), bp);

            // Help lists tag remove
            let help = run_command(
                &s,
                &mut host,
                &src,
                &CommandInvocation::new(vec!["structurize".into(), "help".into()], vec![], test_dim(), [0.0, 100.0, 0.0]),
            )
            .flatten()
            .unwrap();
            assert!(help.contains("tag {set,add,remove,list}"), "unexpected help: {help}");

            // Paste with valid rotation queues edits and stores rotated anchor tags
            let paste = run_command(
                &s,
                &mut host,
                &src,
                &CommandInvocation::new(
                    vec!["structurize".into(), "paste".into()],
                    vec![
                        CommandArgument::new("name".into(), CommandArgumentValue::String("big_well".into())),
                        CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([25, 100, 25])),
                        CommandArgument::new("rot".into(), CommandArgumentValue::String("R90".into())),
                    ],
                    test_dim(),
                    [0.0, 100.0, 0.0],
                ),
            )
            .flatten()
            .unwrap();
            assert!(paste.contains("644 blocks") && paste.contains("rot R90"), "unexpected paste: {paste}");
            let saved_anchor = lock(&s.pending_anchors)
                .get(&("minecraft:overworld".to_string(), [25, 100, 25]))
                .cloned()
                .expect("pending anchor tags stored");
            // Original TAG is (0, -2, 2) -> R90 (-z, y, x) = (-2, -2, 0)
            assert_eq!(saved_anchor.tags.get(&[-2, -2, 0]), Some(&vec!["groundlevel".to_string()]));

            // Invalid rotation rejected
            let bad_rot = run_command(
                &s,
                &mut host,
                &src,
                &CommandInvocation::new(
                    vec!["structurize".into(), "paste".into()],
                    vec![
                        CommandArgument::new("name".into(), CommandArgumentValue::String("big_well".into())),
                        CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([0, 100, 0])),
                        CommandArgument::new("rot".into(), CommandArgumentValue::String("FLIP_Z".into())),
                    ],
                    test_dim(),
                    [0.0, 100.0, 0.0],
                ),
            )
            .flatten()
            .unwrap();
            assert!(bad_rot.contains("Invalid rotation"), "unexpected: {bad_rot}");

            // tag set validation
            let bad_tag = run_command(
                &s,
                &mut host,
                &src,
                &CommandInvocation::new(
                    vec!["structurize".into(), "tag".into(), "set".into()],
                    vec![CommandArgument::new("tag".into(), CommandArgumentValue::String("bad tag".into()))],
                    test_dim(),
                    [0.0, 100.0, 0.0],
                ),
            )
            .flatten()
            .unwrap();
            assert!(bad_tag.contains("Invalid tag"), "unexpected: {bad_tag}");

            // undo/redo on empty history
            let undo_empty = run_command(
                &s,
                &mut host,
                &src,
                &CommandInvocation::new(vec!["structurize".into(), "undo".into()], vec![], test_dim(), [0.0, 100.0, 0.0]),
            )
            .flatten()
            .unwrap();
            assert!(undo_empty.contains("not found"), "unexpected: {undo_empty}");
            let redo_empty = run_command(
                &s,
                &mut host,
                &src,
                &CommandInvocation::new(vec!["structurize".into(), "redo".into()], vec![], test_dim(), [0.0, 100.0, 0.0]),
            )
            .flatten()
            .unwrap();
            assert!(redo_empty.contains("not found"), "unexpected: {redo_empty}");
        });
    }

    #[test]
    fn shape_command_enqueues_and_undo_reverses() {
        let entries = vec![ModEntry::new("structurize", Box::new(Structurize::default()))];
        testing::with_mods(entries.into(), || {
            let _phase = mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = FakeHost::new();
            let s = State::default();
            let inv = CommandInvocation::new(
                vec!["structurize".into(), "shape".into()],
                vec![
                    CommandArgument::new("kind".into(), CommandArgumentValue::String("cube".into())),
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos([0, 64, 0])),
                    CommandArgument::new("length".into(), CommandArgumentValue::Integer(3)),
                    CommandArgument::new("width".into(), CommandArgumentValue::Integer(3)),
                    CommandArgument::new("height".into(), CommandArgumentValue::Integer(3)),
                    CommandArgument::new(
                        "block".into(),
                        CommandArgumentValue::Id(Identifier::parse("minecraft:stone").unwrap()),
                    ),
                ],
                test_dim(),
                [0.0, 64.0, 0.0],
            );
            let msg = run_command(&s, &mut host, &CommandSource::Console { permission: PermissionLevel::Owners }, &inv)
                .flatten()
                .expect("shape message");
            assert!(msg.contains("27 blocks"), "unexpected: {msg}");
            assert_eq!(lock(&s.ops).pending_blocks(), 27);
        });
    }

    #[test]
    fn bundled_big_well_sbp_loads_cleanly() {
        let text = include_str!("../assets/structurize/schematics/big_well.sbp");
        let bp = BlueprintData::from_sbp(text).expect("big_well.sbp parses");
        assert_eq!(bp.name, "big_well");
        assert_eq!(bp.size, [9, 13, 9]);
        assert_eq!(bp.anchor, [4, 7, 6]);
        assert_eq!(bp.blocks.len(), 644);
        assert_eq!(bp.blocks.get(&bp.anchor).map(String::as_str), Some(BLOCK_TAG_SUBSTITUTION));
        assert!(bp.tags.values().any(|v| v.iter().any(|t| t == "groundlevel")));
        // Every structurize:* block in big_well must be one of the 4 declared blocks
        for b in bp.blocks.values() {
            if b.starts_with("structurize:") {
                assert!(rules::is_substitution_block(b), "undeclared structurize block in big_well: {b}");
            }
        }
    }

    #[test]
    fn tag_anchor_encode_decode_roundtrip() {
        let mut data = TagAnchorData::default();
        data.schematic_name = "big_well".to_string();
        assert_eq!(data.add_tag([4, 7, 6], [4, 5, 8], "groundlevel"), Ok(true));
        assert_eq!(data.add_tag([4, 7, 6], [4, 5, 8], "groundlevel"), Ok(false));
        let encoded = data.encode();
        let decoded = TagAnchorData::decode(&encoded);
        assert_eq!(decoded, data);
    }

    #[test]
    fn command_grammar_uses_typed_args_only() {
        for usage in COMMANDS {
            for tok in usage.split_whitespace() {
                if tok.starts_with('<') {
                    assert!(tok.contains(':'), "untyped arg {tok} in {usage}");
                    assert!(!tok.ends_with(":int>"), "use :integer not :int in {usage}");
                    assert!(!tok.ends_with(":greedy>"), "use :text not :greedy in {usage}");
                }
            }
        }
    }
}
