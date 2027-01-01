//! Horizon port of Macaw's Lights and Lamps (`mcwlights`).
//!
//! Pure domain rules live in [`rules`] (zero Horizon types); Horizon host glue lives here and in `game.rs`.
//! Asset policy: `CLEAN_ROOM_ORIGINAL` — 100% original clean-room synthesized textures, models, blockstates, and lang.

mod game;
pub mod rules;

use mod_api::*;

use crate::rules::{
    ALL_BLOCKS, AttachFace, BlockDef, DyeColor, LightKind, TallPart, ToggleSound, TooltipKind,
    can_toggle_lit, compute_tall_state, fuel_item_count, redstone_update, tiki_can_survive, toggle_sound,
    toggleable_count, torch_can_survive, torch_placement, wall_facing,
};

/// Color used for clean-room gray item tooltips (`ChatFormatting.GRAY`).
const TOOLTIP_GRAY: u32 = 0xFFAAAAAA;

/// Main Horizon mod entry point for `mcwlights`.
#[derive(Default)]
pub struct Mcwlights;

/// What a right click does to one of the lights.
#[derive(Debug, PartialEq, Eq)]
enum Click {
    /// `(property, value)` of the new state, and the sound that goes with it.
    Set(&'static str, &'static str, ToggleSound),
    /// Nothing of ours: the held item is used.
    Item,
}

/// The click on `def` in `state`. Dyeing comes before toggling (no sound in Java).
fn light_click(def: &BlockDef, property: impl Fn(&str) -> Option<String>, held: Option<&str>, hand: Hand) -> Click {
    if def.has_dye_color
        && let Some(dye) = held.and_then(DyeColor::from_dye_item_id)
        && property("dye_color").as_deref() != Some(dye.as_str())
    {
        return Click::Set("dye_color", dye.as_str(), ToggleSound::None);
    }
    let part = property("part").and_then(|part| TallPart::parse(&part));
    let held_same = held.and_then(|id| id.strip_prefix("mcwlights:")) == Some(def.path);
    if hand != Hand::Main || !can_toggle_lit(def.kind, part, held_same) {
        return Click::Item;
    }
    let lit = property("lit").as_deref() == Some("false");
    Click::Set("lit", if lit { "true" } else { "false" }, toggle_sound(def.kind, lit))
}

/// The light a player clicks and what the click does, as the client and the server both see it.
/// None where the click isn't a light's: another block, a spectator, sneaking with something in hand.
fn clicked(host: &dyn Host, click: &BlockClick<'_>) -> Option<(LevelRef, BlockState, Click)> {
    let level = host.level(click.dimension.key().id())?;
    let state = level.block_state(host, click.pos)?;
    let states = host.block_states();
    let def = rules::block_def(states.name(state.block()).ok()?.strip_prefix("mcwlights:")?)?;
    let player = host.player(click.player)?;
    let full = |hand| host.living(player.entity()).and_then(|living| living.hand_item(host, hand)).is_some();
    if player.is_spectator(host) == Some(true)
        || player.entity().is_shift_key_down(host) == Some(true) && (full(Hand::Main) || full(Hand::Off))
    {
        return None;
    }
    let held = click.stack.map(|stack| game::stack_item_id(host, stack));
    let does = light_click(def, |key| level.block_property(host, click.pos, key), held.as_deref(), click.hand);
    Some((level, state, does))
}

/// Shared `BlockPart` handling redstone updates, tall stacking, support, and placement.
struct LightBlockPart {
    def: &'static BlockDef,
    block_key: BlockKey,
    full_id: String,
}

impl LightBlockPart {
    fn new(def: &'static BlockDef, block_key: BlockKey) -> Self {
        Self {
            def,
            block_key,
            full_id: format!("mcwlights:{}", def.path),
        }
    }

    fn resolve_tall_state(
        &self,
        level: &dyn LevelHost,
        pos: [i32; 3],
        state: BlockState,
    ) -> Option<BlockState> {
        let same_above = game::is_same_block(level, [pos[0], pos[1] + 1, pos[2]], &self.full_id);
        let same_below = game::is_same_block(level, [pos[0], pos[1] - 1, pos[2]], &self.full_id);
        let cur_lit = level
            .state_property(state, "lit")
            .map(|v| v == "true")
            .unwrap_or(true);
        let cur_part = level.state_property(state, "part").and_then(TallPart::parse);

        let (new_part, new_lit) = compute_tall_state(self.def.kind, same_above, same_below, cur_lit);
        if cur_part == Some(new_part) && cur_lit == new_lit {
            return None;
        }
        let s = level.state_with_property(state, "part", new_part.as_str())?;
        level.state_with_property(s, "lit", if new_lit { "true" } else { "false" })
    }
}

impl BlockPart for LightBlockPart {
    fn block_subscribed(&self) -> &'static [Option<HookId>] {
        &[
            Some(HookId::StateForPlacement),
            Some(HookId::UpdateShape),
            Some(HookId::NeighborChanged),
            Some(HookId::CanSurvive),
        ]
    }

    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let mut state = event.state;
        let mut changed = false;
        let placer = game::facing_from_yaw(event.context.yaw);
        let clicked_face = game::direction_name(event.context.face);

        if self.def.has_attach_face {
            let (face, facing) = torch_placement(clicked_face, placer);
            if let Some(s) = level
                .state_with_property(state, "face", face.as_str())
                .and_then(|s| level.state_with_property(s, "facing", facing.as_str()))
            {
                state = s;
                changed = true;
            }
        } else if self.def.has_facing {
            let facing = if self.def.has_part {
                // DoubleStreet uses getHorizontalDirection().getCounterClockWise() in Java.
                placer.counter_clockwise()
            } else {
                // WallLamp, WallLantern, WallCandle, DoubleCandle, TripleCandle use getOpposite().
                wall_facing(placer)
            };
            if let Some(s) = level.state_with_property(state, "facing", facing.as_str()) {
                state = s;
                changed = true;
            }
        }

        if self.def.has_part {
            let pos = [event.context.pos.x, event.context.pos.y, event.context.pos.z];
            if let Some(s) = self.resolve_tall_state(level, pos, state) {
                state = s;
                changed = true;
            }
        }

        changed.then_some(Some(state))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        // The stone template stands anywhere, so a light that lost its ground is broken here.
        if survives(level, self.def.kind, [event.pos.x, event.pos.y, event.pos.z], event.state) == Some(false) {
            return level.block_state_id("minecraft:air");
        }
        if !self.def.has_part {
            return None;
        }
        if !matches!(event.direction, Direction::Up | Direction::Down) {
            return None;
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        self.resolve_tall_state(level, pos, event.state)
    }

    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        if !self.def.kind.supports_redstone() {
            return;
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(signal) = level.try_has_neighbor_signal(pos) else {
            return;
        };
        let cur_powered = level
            .state_property(event.state, "powered")
            .map(|v| v == "true")
            .unwrap_or(false);
        let cur_lit = level
            .state_property(event.state, "lit")
            .map(|v| v == "true")
            .unwrap_or(true);

        if redstone_update(cur_lit, cur_powered, signal).is_none() {
            return;
        }
        let _ = level.schedule_block_tick(pos, self.block_key, 1);
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        survives(level, self.def.kind, [event.pos.x, event.pos.y, event.pos.z], event.state)
    }
}

/// Whether a light of `kind` can stay at `pos` in `state`. None: it has no rule of its own, or the
/// level can't say.
fn survives(level: &dyn LevelHost, kind: LightKind, pos: [i32; 3], state: BlockState) -> Option<bool> {
    if kind == LightKind::Torch {
        // TorchObject.canSurvive explicitly rejects ceiling attachment.
        let (attach, offset, face, support) = match level.state_property(state, "face")? {
            "floor" => (AttachFace::Floor, [0, -1, 0], BlockFace::Up, SupportType::Center),
            "ceiling" => (AttachFace::Ceiling, [0, 1, 0], BlockFace::Down, SupportType::Center),
            _ => {
                // It points away from its wall.
                let (offset, face) = match level.state_property(state, "facing")? {
                    "north" => ([0, 0, 1], BlockFace::North),
                    "south" => ([0, 0, -1], BlockFace::South),
                    "west" => ([1, 0, 0], BlockFace::West),
                    _ => ([-1, 0, 0], BlockFace::East),
                };
                (AttachFace::Wall, offset, face, SupportType::Full)
            }
        };
        let holder = [pos[0] + offset[0], pos[1] + offset[1], pos[2] + offset[2]];
        return if torch_can_survive(attach) { level.face_sturdy(holder, face, support) } else { Some(false) };
    }
    if !kind.is_tiki() {
        return None;
    }
    let below = level.block_state([pos[0], pos[1] - 1, pos[2]])?;
    let below = level.state_block(below)?;
    let below_is_air = matches!(below, "minecraft:air" | "minecraft:cave_air" | "minecraft:void_air");
    // Any non-air block (including lava blocks) satisfies TikiTorch.canSurvive.
    Some(tiki_can_survive(below_is_air, below == "minecraft:lava"))
}

/// Separate `BlockPart` applying scheduled redstone state transitions.
struct RedstoneApplyPart(LightKind);

impl BlockPart for RedstoneApplyPart {
    fn block_subscribed(&self) -> &'static [Option<HookId>] {
        &[Some(HookId::TickBlock)]
    }

    fn tick_block(&self, level: &mut dyn LevelWriteHost, event: &mut TickBlockEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(signal) = level.try_has_neighbor_signal(pos) else {
            return Flow::Continue;
        };
        let cur_powered = level
            .state_property(event.state, "powered")
            .map(|v| v == "true")
            .unwrap_or(false);
        let cur_lit = level
            .state_property(event.state, "lit")
            .map(|v| v == "true")
            .unwrap_or(true);

        let Some((new_lit, new_powered, _play_sound)) =
            redstone_update(cur_lit, cur_powered, signal)
        else {
            return Flow::Continue;
        };
        // The posts below a lamp stay dark, as compute_tall_state has them.
        let part = level.state_property(event.state, "part").and_then(TallPart::parse);
        let new_lit = new_lit && can_toggle_lit(self.0, part, false);
        if let Some(s) = level
            .state_with_property(event.state, "powered", if new_powered { "true" } else { "false" })
            .and_then(|s| level.state_with_property(s, "lit", if new_lit { "true" } else { "false" }))
        {
            let _ = level.set_block(pos, s, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS);
            return Flow::Cancel;
        }
        Flow::Continue
    }
}

/// Clean-room tooltip `ItemPart` for `Stackable`, `DyeableInfo`, and `TikiTorchInfo` items.
struct LightTooltipPart(TooltipKind);

impl ItemPart for LightTooltipPart {
    fn item_subscribed(&self) -> &'static [Option<HookId>] {
        &[Some(HookId::Tooltip)]
    }

    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if let Some(text) = self.0.text() {
            event.lines.push((Text::literal(text), TOOLTIP_GRAY));
        }
    }
}

fn format_command_reply(literals: &[&str], block_arg: Option<&str>) -> Option<String> {
    match literals {
        ["mcwlights", "stats"] => Some(format!(
            "Macaw's Lights and Lamps: {} blocks, {} toggleable, {} redstone-capable, {} fuel items (300t), {} dyeable",
            ALL_BLOCKS.len(),
            toggleable_count(),
            ALL_BLOCKS.iter().filter(|d| d.kind.supports_redstone()).count(),
            fuel_item_count(),
            ALL_BLOCKS.iter().filter(|d| d.kind.is_dyeable()).count(),
        )),
        ["mcwlights", "info"] => {
            let raw = block_arg.unwrap_or("");
            Some(if let Some(def) = rules::block_def(raw) {
                format!(
                    "mcwlights:{} | kind={:?} | max_light={} | tall={} | redstone={} | dyeable={} | fuel={:?}",
                    def.path,
                    def.kind,
                    def.max_light,
                    def.has_part,
                    def.kind.supports_redstone(),
                    def.kind.is_dyeable(),
                    def.burn_time,
                )
            } else {
                format!("Unknown mcwlights block: {raw}")
            })
        }
        _ => None,
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mcwlights {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for def in ALL_BLOCKS {
            let full_id = format!("mcwlights:{}", def.path);
            let needs_part = def.kind.is_toggleable()
                || def.has_facing
                || def.has_attach_face
                || def.has_part;
            if needs_part {
                let block = r.block_key(&full_id);
                r.block_part(block, LightBlockPart::new(def, block));
                if def.kind.supports_redstone() {
                    let block = r.block_key(&full_id);
                    r.block_part(block, RedstoneApplyPart(def.kind));
                }
            }
            if def.tooltip != TooltipKind::None {
                let item = r.item_key(&full_id);
                r.item_part(item, LightTooltipPart(def.tooltip));
            }
        }
    }

    /// Switches or dyes a light. A block part's `use_item_on` runs on the server alone: the client
    /// went on to the off hand, whose click switched the light straight back.
    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let click = event.click;
        match host {
            HostSide::Client(host) => {
                let Some((_, _, Click::Set(..))) = clicked(&*host, click) else {
                    return Flow::Continue;
                };
                *event.cancellation_result = InteractionResult::Success;
            }
            HostSide::Server(host) => {
                let Some((level, state, Click::Set(key, value, sound))) = clicked(&*host, click) else {
                    return Flow::Continue;
                };
                let Ok(state) = state.with(&host.block_states(), key, value) else {
                    return Flow::Continue;
                };
                let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
                if !level.set_block(host, click.pos, state, flags).unwrap_or(false) {
                    return Flow::Continue;
                }
                game::play_toggle_sound(host, click.player, click.pos, sound);
                if key == "dye_color" {
                    game::consume_one_if_survival(host, click.player, click.hand);
                }
                *event.cancellation_result = InteractionResult::Success;
            }
        }
        Flow::Cancel
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("mcwlights stats"));
        event.commands.push(Command::new("mcwlights info <block:id>"));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let lits: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let block_id = event
            .command
            .arguments
            .iter()
            .find(|a| a.name == "block")
            .and_then(|a| match &a.value {
                CommandArgumentValue::Id(id) => Some(id.to_string()),
                CommandArgumentValue::String(s) => Some(s.clone()),
                _ => None,
            });
        let Some(msg) = format_command_reply(&lits, block_id.as_deref()) else {
            return Flow::Continue;
        };
        let _ = host.commands().feedback(Text::literal(msg));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_140_blocks_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("mcwlights", Box::new(Mcwlights::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert_eq!(ALL_BLOCKS.len(), 140);
            assert_eq!(rules::fuel_item_count(), 38);
            assert!(rules::block_def("mcwlights:white_lamp").is_some());
            assert!(rules::block_def("mcwlights:soul_oak_tiki_torch").is_some());
        });
    }

    #[test]
    fn commands_register_and_format_replies_on_fake_host() {
        let entries = vec![ModEntry::new("mcwlights", Box::new(Mcwlights::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
            Mcwlights::default().register_commands(&mut host, &mut reg_ev);
            assert_eq!(cmds.len(), 2);
            assert_eq!(cmds[0].usage, "mcwlights stats");
            assert_eq!(cmds[1].usage, "mcwlights info <block:id>");

            let stats = format_command_reply(&["mcwlights", "stats"], None).unwrap();
            assert!(stats.contains("140 blocks"));
            assert!(stats.contains("38 fuel items"));

            let info = format_command_reply(
                &["mcwlights", "info"],
                Some("mcwlights:soul_oak_tiki_torch"),
            )
            .unwrap();
            assert!(info.contains("max_light=10"));
            assert!(info.contains("tall=true"));
            assert!(info.contains("fuel=Some(300)"));

            let bare_info = format_command_reply(
                &["mcwlights", "info"],
                Some("double_street_lamp"),
            )
            .unwrap();
            assert!(bare_info.contains("DoubleStreet"));
            assert!(bare_info.contains("tall=true"));
            assert!(bare_info.contains("redstone=true"));

            let chain_info = format_command_reply(
                &["mcwlights", "info"],
                Some("mcwlights:copper_chain"),
            )
            .unwrap();
            assert!(chain_info.contains("max_light=0"));

            let dye_info = format_command_reply(
                &["mcwlights", "info"],
                Some("mcwlights:wall_lamp"),
            )
            .unwrap();
            assert!(dye_info.contains("dyeable=true"));

            let unknown = format_command_reply(&["mcwlights", "info"], Some("mcwlights:nope")).unwrap();
            assert!(unknown.contains("Unknown mcwlights block"));
        });
    }

    #[test]
    fn run_mod_command_accepts_id_and_string_arguments() {
        let entries = vec![ModEntry::new("mcwlights", Box::new(Mcwlights::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_inst = Mcwlights::default();
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let dim = DimensionKey::OVERWORLD;

            let stats_cmd = CommandInvocation::new(
                vec!["mcwlights".into(), "stats".into()],
                vec![],
                dim,
                [0.0, 100.0, 0.0],
            );
            let mut stats_ev = RunModCommandEvent {
                source: &source,
                command: &stats_cmd,
                cancelled: false,
            };
            assert_eq!(mod_inst.run_mod_command(&mut host, &mut stats_ev), Flow::Cancel);

            let id_cmd = CommandInvocation::new(
                vec!["mcwlights".into(), "info".into()],
                vec![CommandArgument::new(
                    "block".into(),
                    CommandArgumentValue::Id(Identifier::parse("mcwlights:white_lamp").unwrap()),
                )],
                dim,
                [0.0, 100.0, 0.0],
            );
            let mut id_ev = RunModCommandEvent {
                source: &source,
                command: &id_cmd,
                cancelled: false,
            };
            assert_eq!(mod_inst.run_mod_command(&mut host, &mut id_ev), Flow::Cancel);

            let str_cmd = CommandInvocation::new(
                vec!["mcwlights".into(), "info".into()],
                vec![CommandArgument::new(
                    "block".into(),
                    CommandArgumentValue::String("mcwlights:bell_lantern".into()),
                )],
                dim,
                [0.0, 100.0, 0.0],
            );
            let mut str_ev = RunModCommandEvent {
                source: &source,
                command: &str_cmd,
                cancelled: false,
            };
            assert_eq!(mod_inst.run_mod_command(&mut host, &mut str_ev), Flow::Cancel);

            let other_cmd = CommandInvocation::new(
                vec!["other".into(), "cmd".into()],
                vec![],
                dim,
                [0.0, 100.0, 0.0],
            );
            let mut other_ev = RunModCommandEvent {
                source: &source,
                command: &other_cmd,
                cancelled: false,
            };
            assert_eq!(mod_inst.run_mod_command(&mut host, &mut other_ev), Flow::Continue);
        });
    }

    #[test]
    fn a_click_switches_once_and_leaves_the_held_item_its_use() {
        let lamp = rules::block_def("white_lamp").unwrap();
        let state = |part: &'static str, lit: &'static str| {
            move |key: &str| match key {
                "part" => Some(part.to_owned()),
                "lit" => Some(lit.to_owned()),
                "dye_color" => Some("white".to_owned()),
                _ => None,
            }
        };
        let off = Click::Set("lit", "false", ToggleSound::LeverClick);
        let on = Click::Set("lit", "true", ToggleSound::LeverClick);
        assert_eq!(light_click(lamp, state("base", "true"), None, Hand::Main), off);
        assert_eq!(light_click(lamp, state("top", "false"), Some("minecraft:stick"), Hand::Main), on);
        // The off hand's click comes after the main hand's: it must not switch back.
        assert_eq!(light_click(lamp, state("base", "false"), None, Hand::Off), Click::Item);
        // A post, and a lamp to stack on top, are the item's.
        assert_eq!(light_click(lamp, state("middle", "false"), None, Hand::Main), Click::Item);
        assert_eq!(light_click(lamp, state("base", "true"), Some("mcwlights:white_lamp"), Hand::Main), Click::Item);
        // Nothing to switch: food, bows and buckets work in front of it.
        let lantern = rules::block_def("bell_wall_lantern").unwrap();
        assert_eq!(light_click(lantern, state("base", "true"), Some("minecraft:bread"), Hand::Main), Click::Item);
        // A dye colours, but not with the colour it has.
        let wall = rules::block_def("wall_lamp").unwrap();
        let red = Click::Set("dye_color", "red", ToggleSound::None);
        assert_eq!(light_click(wall, state("base", "true"), Some("minecraft:red_dye"), Hand::Main), red);
        assert_eq!(light_click(wall, state("base", "true"), Some("minecraft:white_dye"), Hand::Main), off);
    }

    #[test]
    fn wall_and_double_street_facing_match_upstream_bytecode() {
        // DoubleStreet faces counter-clockwise of horizontal facing.
        assert_eq!(game::facing_from_yaw(0.0).counter_clockwise(), rules::Facing::East);
        assert_eq!(game::facing_from_yaw(180.0).counter_clockwise(), rules::Facing::West);
        // WallLamp / WallLantern / WallCandle face opposite of horizontal facing.
        assert_eq!(rules::wall_facing(game::facing_from_yaw(0.0)), rules::Facing::North);
        assert_eq!(rules::wall_facing(game::facing_from_yaw(90.0)), rules::Facing::East);
    }

    #[test]
    fn torch_and_tiki_survival_rules_covered() {
        assert!(!rules::torch_can_survive(AttachFace::Ceiling));
        assert!(rules::torch_can_survive(AttachFace::Floor));
        assert!(rules::torch_can_survive(AttachFace::Wall));
        assert!(!rules::tiki_can_survive(true, false));
        assert!(rules::tiki_can_survive(true, true));
        assert!(rules::tiki_can_survive(false, false));
    }

    #[test]
    fn facing_from_yaw_matches_vanilla_quadrants() {
        assert_eq!(game::facing_from_yaw(0.0), rules::Facing::South);
        assert_eq!(game::facing_from_yaw(90.0), rules::Facing::West);
        assert_eq!(game::facing_from_yaw(180.0), rules::Facing::North);
        assert_eq!(game::facing_from_yaw(-90.0), rules::Facing::East);
        assert_eq!(game::facing_from_yaw(270.0), rules::Facing::East);
    }

    #[test]
    fn direction_name_covers_all_six_faces() {
        assert_eq!(game::direction_name(Direction::Down), "down");
        assert_eq!(game::direction_name(Direction::Up), "up");
        assert_eq!(game::direction_name(Direction::North), "north");
        assert_eq!(game::direction_name(Direction::South), "south");
        assert_eq!(game::direction_name(Direction::West), "west");
        assert_eq!(game::direction_name(Direction::East), "east");
    }
}
