//! Horizon port of Macaw's Holidays (`mcwholidays`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon `Hooks`, `BlockPart`s, `ItemPart`s, and commands live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{catalog, PlacementOrient};

/// Commands registered by `mcwholidays`.
const COMMANDS: &[&str] = &[
    "mcwholidays info",
    "mcwholidays toggle <x:integer> <y:integer> <z:integer>",
    "mcwholidays lookup <id:id>",
];

#[derive(Default)]
pub struct Mcwholidays;

/// Standard `FacingBlock` placement (`getHorizontalDirection().getClockWise()`).
struct FacingBlockPart;

#[mod_api::horizon_part]
impl BlockPart for FacingBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(game::apply_placement(
            level,
            event.state,
            PlacementOrient::Clockwise,
            event.context,
        ))
    }
}

/// Right-click toggle-swap decorations (ghosts 3-cycle, bats 2-cycle, 5 stocking color pairs).
struct ToggleSwapPart;

#[mod_api::horizon_part]
impl BlockPart for ToggleSwapPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(game::apply_placement(
            level,
            event.state,
            PlacementOrient::Clockwise,
            event.context,
        ))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let dim = host.dimension().to_owned();
        let _ = game::toggle_at(host, &dim, event.click.pos)?;
        Some(InteractionResult::Success)
    }
}

/// String lights: `FacingBlock` placement + right-click `twinkle` boolean cycle.
struct StringLightsPart;

#[mod_api::horizon_part]
impl BlockPart for StringLightsPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(game::apply_placement(
            level,
            event.state,
            PlacementOrient::Clockwise,
            event.context,
        ))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let dim = host.dimension().to_owned();
        let _ = game::toggle_at(host, &dim, event.click.pos)?;
        Some(InteractionResult::Success)
    }
}

/// Garlands: `horizontal` facing placement + stair-like corner auto-shaping.
struct GarlandPart;

#[mod_api::horizon_part]
impl BlockPart for GarlandPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let facing = rules::Facing::from_yaw(event.context.yaw);
        let p = event.context.pos;
        let shape = game::garland_shape_at(level, [p.x, p.y, p.z], facing);
        let out = level
            .state_with_property(event.state, "facing", facing.as_str())
            .and_then(|s| level.state_with_property(s, "shape", shape.as_str()));
        Some(out)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if matches!(event.direction, Direction::Up | Direction::Down) {
            return None;
        }
        let facing = rules::Facing::parse(level.state_property(event.state, "facing")?)?;
        let p = event.pos;
        let shape = game::garland_shape_at(level, [p.x, p.y, p.z], facing);
        let current = level.state_property(event.state, "shape");
        if current == Some(shape.as_str()) {
            return None;
        }
        level.state_with_property(event.state, "shape", shape.as_str())
    }
}

/// Slim candy canes: `opposite` facing placement + vertical `part` (`bottom` / `top`) stacking.
struct SlimCanePart;

#[mod_api::horizon_part]
impl BlockPart for SlimCanePart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let self_id = level.state_block(event.state)?.to_owned();
        let facing = rules::Facing::from_yaw(event.context.yaw).opposite();
        let p = event.context.pos;
        let part = game::candy_part_at(level, [p.x, p.y, p.z], &self_id);
        let out = level
            .state_with_property(event.state, "facing", facing.as_str())
            .and_then(|s| level.state_with_property(s, "part", part.as_str()));
        Some(out)
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        if !matches!(event.direction, Direction::Up | Direction::Down) {
            return None;
        }
        let self_id = level.state_block(event.state)?.to_owned();
        let p = event.pos;
        let part = game::candy_part_at(level, [p.x, p.y, p.z], &self_id);
        let current = level.state_property(event.state, "part");
        if current == Some(part.as_str()) {
            return None;
        }
        level.state_with_property(event.state, "part", part.as_str())
    }
}

/// `FaceAttachedHorizontalDirectionalBlock` placement + optional leaf flammability.
struct FaceAttachedPart {
    flammable: bool,
}

#[mod_api::horizon_part]
impl BlockPart for FaceAttachedPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(game::apply_placement(
            level,
            event.state,
            PlacementOrient::FaceAttached,
            event.context,
        ))
    }

    fn fire_odds(
        &self,
        _level: &dyn LevelHost,
        _event: &mut FireOddsEvent,
    ) -> Option<(i32, i32)> {
        self.flammable
            .then_some((rules::LEAVES_FIRE_SPREAD, rules::LEAVES_FLAMMABILITY))
    }
}

/// Full seasonal leaf blocks: NeoForge `getFireSpreadSpeed = 60` (ignite), `getFlammability = 30` (burn).
struct FlammableLeavesPart;

#[mod_api::horizon_part]
impl BlockPart for FlammableLeavesPart {
    fn fire_odds(
        &self,
        _level: &dyn LevelHost,
        _event: &mut FireOddsEvent,
    ) -> Option<(i32, i32)> {
        Some((rules::LEAVES_FIRE_SPREAD, rules::LEAVES_FLAMMABILITY))
    }
}

/// Six-directional cobweb (`pyramid_cobweb`): face-attached placement + cobweb slowdown.
struct SixDirectionalWebPart;

#[mod_api::horizon_part]
impl BlockPart for SixDirectionalWebPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        Some(game::apply_placement(
            level,
            event.state,
            PlacementOrient::FaceAttached,
            event.context,
        ))
    }

    fn entity_inside(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut EntityInsideEvent<'_>,
    ) {
        event
            .effects
            .run_before(InsideEffect::Freeze, EntityWrite::StuckIn(rules::COBWEB_SLOWDOWN));
    }
}

/// Unmeltable snow layer: suppresses random ticks so snow never melts.
struct UnmeltableSnowPart;

#[mod_api::horizon_part]
impl BlockPart for UnmeltableSnowPart {
    fn random_tick(
        &self,
        _level: &mut dyn LevelWriteHost,
        _event: &mut RandomTickEvent,
    ) -> Flow {
        Flow::Cancel
    }
}

/// `BlockToggleInfo` item tooltip (`mcwholidays.toggle.desc` in gray).
struct ToggleInfoItemPart;

#[mod_api::horizon_part]
impl ItemPart for ToggleInfoItemPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        event.lines.push((
            Text::translate_with_fallback(
                rules::TOGGLE_DESC_KEY,
                "Use the block to cycle decorative variants",
                Vec::new(),
            ),
            rules::TOGGLE_DESC_COLOR,
        ));
    }
}

fn lookup_description(id: &str) -> String {
    let full = if id.contains(':') {
        id.to_owned()
    } else {
        format!("{}:{id}", rules::MOD_ID)
    };
    let mut tags = Vec::new();
    if let Some(next) = rules::toggle_block_target(&full) {
        tags.push(format!("toggle->{next}"));
    }
    if rules::is_string_light(&full) {
        tags.push("string_lights(twinkle)".into());
    }
    if rules::is_garland(&full) {
        tags.push("garland(auto-shape)".into());
    }
    if rules::is_slim_cane(&full) {
        tags.push("slim_cane(vertical-part)".into());
    }
    if rules::is_flammable_leaves(&full) {
        tags.push(format!(
            "flammable_leaves(ignite={},burn={})",
            rules::LEAVES_FIRE_SPREAD,
            rules::LEAVES_FLAMMABILITY
        ));
    }
    if full == catalog::SIX_DIRECTIONAL_WEB {
        tags.push("six_directional_web(slowdown)".into());
    }
    if full == catalog::UNMELTABLE_SNOW {
        tags.push("unmeltable_snow(no-melt)".into());
    }
    if full == catalog::CANDY_CANE {
        tags.push(format!(
            "food(nutrition={},saturation={},consume={}s)",
            rules::CANDY_CANE_NUTRITION,
            rules::CANDY_CANE_SATURATION,
            rules::CANDY_CANE_CONSUME_SECONDS
        ));
    }
    if rules::is_toggle_info_item(&full) {
        tags.push("tooltip(toggle.desc)".into());
    }
    if tags.is_empty() {
        format!("{full}: decorative")
    } else {
        format!("{full}: {}", tags.join(", "))
    }
}

fn run_command(host: &mut dyn ServerHost, command: &CommandInvocation) -> Option<String> {
    if command.literals.first().map(String::as_str) != Some(rules::MOD_ID) {
        return None;
    }
    match command.literals.get(1).map(String::as_str) {
        Some("info") => Some(format!(
            "mcwholidays 1.1.2 (CLEAN_ROOM_ORIGINAL): {} blocks, {} items, {} recipes, {} loot tables, {} advancements (Halloween: {}, Christmas: {})",
            rules::BLOCK_COUNT,
            rules::ITEM_COUNT,
            rules::RECIPE_COUNT,
            rules::LOOT_TABLE_COUNT,
            rules::ADVANCEMENT_COUNT,
            rules::HALLOWEEN_TAB_COUNT,
            rules::CHRISTMAS_TAB_COUNT,
        )),
        Some("toggle") => {
            let (Some(CommandArgumentValue::Integer(x)), Some(CommandArgumentValue::Integer(y)), Some(CommandArgumentValue::Integer(z))) = (
                command.argument("x"),
                command.argument("y"),
                command.argument("z"),
            ) else {
                return Some("usage: /mcwholidays toggle <x> <y> <z>".into());
            };
            let dim = host.dimension().to_owned();
            Some(
                game::toggle_at(host, &dim, [*x, *y, *z])
                    .unwrap_or_else(|| format!("no toggleable mcwholidays block at {x} {y} {z}")),
            )
        }
        Some("lookup") => {
            let id = match command.argument("id") {
                Some(CommandArgumentValue::Id(ident)) => ident.to_string(),
                Some(CommandArgumentValue::String(s)) => s.clone(),
                _ => return Some("usage: /mcwholidays lookup <id>".into()),
            };
            Some(lookup_description(&id))
        }
        _ => Some("usage: /mcwholidays info | toggle <x> <y> <z> | lookup <id>".into()),
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mcwholidays {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for id in catalog::PLAIN_FACING_CLOCKWISE {
            let key = r.block_key(id);
            r.block_part(key, FacingBlockPart);
        }
        for id in catalog::TOGGLE_SWAP_BLOCKS {
            let key = r.block_key(id);
            r.block_part(key, ToggleSwapPart);
        }
        for id in catalog::STRING_LIGHTS {
            let key = r.block_key(id);
            r.block_part(key, StringLightsPart);
        }
        for id in catalog::GARLANDS {
            let key = r.block_key(id);
            r.block_part(key, GarlandPart);
        }
        for id in catalog::SLIM_CANES {
            let key = r.block_key(id);
            r.block_part(key, SlimCanePart);
        }
        for id in catalog::FACE_ATTACHED_PLAIN {
            let key = r.block_key(id);
            r.block_part(key, FaceAttachedPart { flammable: false });
        }
        for id in catalog::FLAMMABLE_LEAVES_CARPETS {
            let key = r.block_key(id);
            r.block_part(key, FaceAttachedPart { flammable: true });
        }
        for id in catalog::FLAMMABLE_LEAVES_FULL {
            let key = r.block_key(id);
            r.block_part(key, FlammableLeavesPart);
        }
        let web_key = r.block_key(catalog::SIX_DIRECTIONAL_WEB);
        r.block_part(web_key, SixDirectionalWebPart);

        let snow_key = r.block_key(catalog::UNMELTABLE_SNOW);
        r.block_part(snow_key, UnmeltableSnowPart);

        for id in catalog::TOGGLE_INFO_ITEMS {
            let key = r.item_key(id);
            r.item_part(key, ToggleInfoItemPart);
        }
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let Some(line) = run_command(host, event.command) else {
            return Flow::Continue;
        };
        game::reply(host, line);
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_parts_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("mcwholidays", Box::new(Mcwholidays::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert_eq!(catalog::PLAIN_FACING_CLOCKWISE.len(), 162);
            assert_eq!(catalog::TOGGLE_SWAP_BLOCKS.len(), 15);
            assert_eq!(catalog::STRING_LIGHTS.len(), 21);
            assert_eq!(catalog::GARLANDS.len(), 48);
            assert_eq!(catalog::SLIM_CANES.len(), 4);
            assert_eq!(catalog::FACE_ATTACHED_PLAIN.len(), 19);
            assert_eq!(catalog::FLAMMABLE_LEAVES_CARPETS.len(), 7);
            assert_eq!(catalog::FLAMMABLE_LEAVES_FULL.len(), 7);
            assert_eq!(catalog::TOGGLE_INFO_ITEMS.len(), 15);
        });
    }

    fn cmd(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            args,
            mod_api::__private::parts_installation::dimension_key(0),
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn commands_register_and_report_info_and_lookup() {
        let entries = vec![ModEntry::new("mcwholidays", Box::new(Mcwholidays::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut reg_event = RegisterCommandsEvent { commands: &mut cmds };
            Mcwholidays::default().register_commands(&mut host, &mut reg_event);
            assert_eq!(cmds.len(), 3);

            let info = run_command(&mut host, &cmd(&["mcwholidays", "info"], vec![]))
                .expect("info handled");
            assert!(info.contains("334 blocks"));
            assert!(info.contains("335 items"));
            assert!(info.contains("327 recipes"));

            let ghost = run_command(
                &mut host,
                &cmd(
                    &["mcwholidays", "lookup"],
                    vec![CommandArgument::new(
                        "id".to_string(),
                        CommandArgumentValue::String("mcwholidays:ghost".into()),
                    )],
                ),
            )
            .expect("lookup handled");
            assert!(ghost.contains("toggle->mcwholidays:happy_ghost"));
            assert!(ghost.contains("tooltip(toggle.desc)"));

            let garland = lookup_description("garland");
            assert!(garland.contains("garland(auto-shape)"));

            let lights = lookup_description("blue_string_lights");
            assert!(lights.contains("string_lights(twinkle)"));

            let cane = lookup_description("candy_cane");
            assert!(cane.contains("nutrition=2"));

            let foreign = run_command(&mut host, &cmd(&["say"], vec![]));
            assert!(foreign.is_none());
        });
    }

    struct DummyLevel;
    impl LevelHost for DummyLevel {}
    impl LevelTicksHost for DummyLevel {}
    impl LevelWriteHost for DummyLevel {}
    impl LevelRandomHost for DummyLevel {}

    fn test_state() -> BlockState {
        let key = mod_api::__private::parts_installation::block_key(0);
        BlockStateRecord::new(key, 0).into()
    }

    #[test]
    fn unmeltable_snow_cancels_random_tick() {
        let entries = vec![ModEntry::new("mcwholidays", Box::new(Mcwholidays::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = DummyLevel;
            let mut event = RandomTickEvent {
                dimension: LevelDimension::Overworld,
                pos: BlockPos::new(0, 64, 0),
                state: test_state(),
            };
            assert_eq!(
                UnmeltableSnowPart.random_tick(&mut host, &mut event),
                Flow::Cancel
            );
        });
    }

    #[test]
    fn flammable_leaves_and_carpets_return_exact_fire_odds() {
        let host = DummyLevel;
        let mut event = FireOddsEvent {
            dimension: LevelDimension::Overworld,
            state: test_state(),
            pos: BlockPos::new(0, 64, 0),
            face: Direction::Up,
        };
        assert_eq!(
            FlammableLeavesPart.fire_odds(&host, &mut event),
            Some((60, 30))
        );
        assert_eq!(
            FaceAttachedPart { flammable: true }.fire_odds(&host, &mut event),
            Some((60, 30))
        );
        assert_eq!(
            FaceAttachedPart { flammable: false }.fire_odds(&host, &mut event),
            None
        );
    }

    #[test]
    fn six_directional_web_queues_cobweb_slowdown() {
        let mut host = DummyLevel;
        let mut writes = Vec::new();
        let mut effects = InsideEffects::default();
        let mut event = EntityInsideEvent {
            dimension: "minecraft:overworld",
            entity: 1,
            kind: "minecraft:player",
            state: test_state(),
            pos: BlockPos::new(0, 64, 0),
            precise: true,
            writes: &mut writes,
            effects: &mut effects,
        };
        SixDirectionalWebPart.entity_inside(&mut host, &mut event);
        let planned = effects.take_planned();
        assert_eq!(planned.len(), 1);
        assert_eq!(
            planned[0],
            PlannedInside::Write(EntityWrite::StuckIn(rules::COBWEB_SLOWDOWN))
        );
    }

    #[test]
    fn toggle_info_tooltip_adds_gray_translatable_line() {
        let entries = vec![ModEntry::new("mcwholidays", Box::new(Mcwholidays::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            let stack = ItemStack::of(mod_api::__private::parts_installation::item_key(0));
            let mut lines = Vec::new();
            let mut event = TooltipEvent {
                stack: &stack,
                lines: &mut lines,
            };
            ToggleInfoItemPart.tooltip(&host, &mut event);
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].1, rules::TOGGLE_DESC_COLOR);
        });
    }

    #[test]
    fn toggle_command_rejects_bad_args_and_unknown_coords() {
        let entries = vec![ModEntry::new("mcwholidays", Box::new(Mcwholidays::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let bad_argc = run_command(
                &mut host,
                &cmd(
                    &["mcwholidays", "toggle"],
                    vec![
                        CommandArgument::new("x".to_string(), CommandArgumentValue::Integer(1)),
                        CommandArgument::new("y".to_string(), CommandArgumentValue::Integer(2)),
                    ],
                ),
            )
            .unwrap();
            assert!(bad_argc.contains("usage:"));
            let empty = game::toggle_at(&mut host, "minecraft:overworld", [0, 64, 0]);
            assert!(empty.is_none());
        });
    }

    #[test]
    fn placement_math_uses_exact_upstream_rules() {
        let (a, f) = rules::compute_placement(PlacementOrient::Clockwise, 0.0, rules::ClickedFace::Up);
        assert_eq!(a, None);
        assert_eq!(f, rules::Facing::West); // yaw 0=South, clockwise=West

        let (a, f) = rules::compute_placement(PlacementOrient::Horizontal, 0.0, rules::ClickedFace::Up);
        assert_eq!(a, None);
        assert_eq!(f, rules::Facing::South);

        let (a, f) = rules::compute_placement(PlacementOrient::Opposite, 0.0, rules::ClickedFace::Up);
        assert_eq!(a, None);
        assert_eq!(f, rules::Facing::North);

        let (a, f) = rules::compute_placement(PlacementOrient::FaceAttached, 0.0, rules::ClickedFace::East);
        assert_eq!(a, Some(rules::AttachFace::Wall));
        assert_eq!(f, rules::Facing::East);
    }

    #[test]
    fn commands_handle_id_argument_and_unknown_subcommand() {
        let entries = vec![ModEntry::new("mcwholidays", Box::new(Mcwholidays::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let id_val = Identifier::parse("mcwholidays:bat_sleeping").expect("valid id");
            let bat = run_command(
                &mut host,
                &cmd(
                    &["mcwholidays", "lookup"],
                    vec![CommandArgument::new(
                        "id".to_string(),
                        CommandArgumentValue::Id(id_val),
                    )],
                ),
            )
            .expect("lookup handled");
            assert!(bat.contains("toggle->mcwholidays:bat_awake"));
            assert!(bat.contains("tooltip(toggle.desc)"));

            let unknown = run_command(&mut host, &cmd(&["mcwholidays", "nope"], vec![]))
                .expect("fallback handled");
            assert!(unknown.contains("usage:"));

            let missing_id = run_command(&mut host, &cmd(&["mcwholidays", "lookup"], vec![]))
                .expect("missing arg handled");
            assert!(missing_id.contains("usage:"));
        });
    }

    #[test]
    fn lookup_covers_all_special_families_and_decorative_default() {
        for id in catalog::TOGGLE_SWAP_BLOCKS {
            let desc = lookup_description(id);
            assert!(desc.contains("toggle->"), "{desc}");
            assert!(desc.contains("tooltip(toggle.desc)"), "{desc}");
        }
        for id in catalog::STRING_LIGHTS {
            assert!(lookup_description(id).contains("string_lights(twinkle)"));
        }
        for id in catalog::GARLANDS {
            assert!(lookup_description(id).contains("garland(auto-shape)"));
        }
        for id in catalog::SLIM_CANES {
            assert!(lookup_description(id).contains("slim_cane(vertical-part)"));
        }
        for id in catalog::FLAMMABLE_LEAVES_FULL
            .iter()
            .chain(catalog::FLAMMABLE_LEAVES_CARPETS.iter())
        {
            assert!(lookup_description(id).contains("flammable_leaves(ignite=60,burn=30)"));
        }
        assert!(lookup_description(catalog::SIX_DIRECTIONAL_WEB).contains("slowdown"));
        assert!(lookup_description(catalog::UNMELTABLE_SNOW).contains("no-melt"));
        assert!(lookup_description("mcwholidays:big_red_present").ends_with(": decorative"));
    }

    #[test]
    fn toggle_info_tooltip_uses_upstream_english_fallback() {
        let entries = vec![ModEntry::new("mcwholidays", Box::new(Mcwholidays::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            let stack = ItemStack::of(mod_api::__private::parts_installation::item_key(0));
            let mut lines = Vec::new();
            let mut event = TooltipEvent {
                stack: &stack,
                lines: &mut lines,
            };
            ToggleInfoItemPart.tooltip(&host, &mut event);
            let rendered = format!("{:?}", lines[0].0);
            assert!(rendered.contains("mcwholidays.toggle.desc"));
            assert!(rendered.contains("Use the block to cycle decorative variants"));
        });
    }
}
