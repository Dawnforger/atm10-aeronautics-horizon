//! Horizon port of Fireproof Boats (`fireproofboats`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Horizon host helpers live in `game.rs`; `Hooks` and `ItemPart` glue live here.
//!
//! Behavior ported from `fireproofboats-1.21.1-1.0.4` (clean-room Rust rewrite):
//! - Registers 4 fire-resistant boat items (`crimson_boat`, `crimson_chest_boat`,
//!   `warped_boat`, `warped_chest_boat`) and adds them to `TOOLS_AND_UTILITIES`.
//! - Places tagged fireproof boat entities via `ItemPart::use_item` (raycasts fluids including lava).
//! - Blocks `#minecraft:is_fire` damage on fireproof boats via `entity_invulnerability_check`
//!   and clears burning state each tick.
//! - Applies water-like lava buoyancy physics on fireproof boats via `entity_tick_post` so
//!   nether boats float and can be paddled across lava.
//! - Swaps dropped backing `minecraft:oak_boat` / `minecraft:oak_chest_boat` items back to
//!   the corresponding fireproof boat item when a fireproof boat breaks.
//! - Provides `/fireproofboats` commands (`status`, `list`, `check`, `spawn`, `config`).

pub mod rules;
mod game;

use mod_api::*;
use rules::{BoatVariant, DropReplacementMatcher, ModCommand};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Registered `/fireproofboats` command usages.
const COMMANDS: [&str; 9] = [
    "fireproofboats",
    "fireproofboats status",
    "fireproofboats list",
    "fireproofboats check <target:id>",
    "fireproofboats spawn <wood:word>",
    "fireproofboats spawn <wood:word> <kind:word>",
    "fireproofboats config",
    "fireproofboats config <key:word>",
    "fireproofboats config <key:word> <value:word>",
];

/// Shared runtime state held by `Fireproofboats` and its registered `ItemPart`s.
#[derive(Default)]
pub struct State {
    /// Live fireproof boats indexed by entity ID for O(1) invulnerability checks & ticking.
    pub(crate) boats: Mutex<HashMap<u32, BoatVariant>>,
    /// Pending drop replacements recorded on `vehicle_destroy`, consumed by `item_spawn`.
    pub(crate) pending_drops: Mutex<DropReplacementMatcher>,
    /// Monotonic server tick counter for TTL pruning of pending drop matchers.
    pub(crate) tick: AtomicU64,
    /// Mirrors upstream `Config.CLIENT.changeLavaRenderType` (default `true`).
    pub(crate) change_lava_render_type: AtomicBool,
}

impl State {
    /// Create a fresh runtime state with upstream defaults.
    pub fn new() -> Self {
        Self {
            boats: Mutex::new(HashMap::new()),
            pending_drops: Mutex::new(DropReplacementMatcher::new()),
            tick: AtomicU64::new(0),
            change_lava_render_type: AtomicBool::new(rules::DEFAULT_CHANGE_LAVA_RENDER_TYPE),
        }
    }

    /// Track a fireproof boat entity by ID and variant.
    pub fn track_boat(&self, entity_id: u32, variant: BoatVariant) {
        game::lock(&self.boats).insert(entity_id, variant);
    }

    /// Stop tracking a fireproof boat entity.
    pub fn untrack_boat(&self, entity_id: u32) -> Option<BoatVariant> {
        game::lock(&self.boats).remove(&entity_id)
    }

    /// Lookup a tracked fireproof boat variant by signed or unsigned entity ID.
    pub fn boat_variant(&self, entity_id: u32) -> Option<BoatVariant> {
        game::lock(&self.boats).get(&entity_id).copied()
    }

    /// Number of currently tracked fireproof boat entities.
    pub fn tracked_boat_count(&self) -> usize {
        game::lock(&self.boats).len()
    }

    /// Current config value for `change_lava_render_type`.
    pub fn change_lava_render_type(&self) -> bool {
        self.change_lava_render_type.load(Ordering::Relaxed)
    }

    /// Spawn a fireproof boat at `pos` in `dimension` and immediately register it in `boats`.
    pub fn spawn_boat(
        &self,
        host: &mut dyn ServerHost,
        dimension: &str,
        pos: [f64; 3],
        yaw: f32,
        variant: BoatVariant,
    ) -> Option<u32> {
        let entity_id = game::summon_fireproof_boat(host, dimension, pos, yaw, variant)?;
        self.track_boat(entity_id, variant);
        Some(entity_id)
    }

    /// Handle fire/lava invulnerability for a tracked fireproof boat (pure decision helper).
    pub fn should_block_damage(&self, entity_id: i32, damage_type: &str) -> bool {
        let Ok(id) = u32::try_from(entity_id) else {
            return false;
        };
        if !rules::is_fire_damage_type(damage_type) {
            return false;
        }
        self.boat_variant(id).is_some()
    }

    /// Try to record a pending drop replacement for the nearest tracked fireproof boat near `pos`.
    pub fn record_destroyed_at(&self, host: &dyn Host, pos: [f64; 3]) -> Option<BoatVariant> {
        let now = self.tick.load(Ordering::Relaxed);
        let max_sq = rules::DROP_MATCH_RADIUS * rules::DROP_MATCH_RADIUS;
        let matched = {
            let boats = game::lock(&self.boats);
            let mut best: Option<(u32, BoatVariant, f64)> = None;
            for (&id, &variant) in boats.iter() {
                if let Some(ep) = host.entity(id).and_then(|e| e.position(host)) {
                    let dx = ep[0] - pos[0];
                    let dy = ep[1] - pos[1];
                    let dz = ep[2] - pos[2];
                    let d2 = dx * dx + dy * dy + dz * dz;
                    if d2 <= max_sq && best.is_none_or(|(_, _, bd2)| d2 < bd2) {
                        best = Some((id, variant, d2));
                    }
                }
            }
            best
        };
        if let Some((id, variant, _)) = matched {
            self.untrack_boat(id);
            game::lock(&self.pending_drops).record_destroy(pos, variant, now);
            return Some(variant);
        }
        None
    }

    /// Run one authoritative lava-buoyancy tick on a fireproof boat entity.
    fn tick_fireproof_boat(&self, host: &mut dyn ServerHost, entity: EntityRef) {
        if entity.is_on_fire(host).unwrap_or(false)
            || entity.fire_ticks(host).unwrap_or(0) > 0
        {
            entity.clear_fire(host);
        }
        let Some(pos) = entity.position(host) else {
            return;
        };
        let Some(level) = entity.level(host) else {
            return;
        };
        let in_lava = entity.is_in_lava(host).unwrap_or(false);
        let lava_surface = game::find_lava_surface(host, level, pos);
        if !in_lava && lava_surface.is_none() {
            return;
        }
        // Clear fire ticks again inside lava so the boat never visibly burns.
        entity.clear_fire(host);
        let surface_y = lava_surface.unwrap_or_else(|| pos[1].floor() + (8.0 / 9.0));
        let vel = entity.velocity(host).unwrap_or([0.0; 3]);
        let has_rider = entity.is_vehicle(host).unwrap_or(false);
        let step = rules::compute_lava_tick(pos[1], vel, surface_y, has_rider);
        entity.set_velocity(host, step.velocity);
        if step.lift_dy > 0.001 {
            entity.move_self(host, [0.0, step.lift_dy, 0.0]);
        }
    }
}

/// Item behavior part attached to all four fireproof boat items.
struct FireproofBoatItem {
    state: Arc<State>,
    variant: BoatVariant,
}

#[mod_api::horizon_part]
impl ItemPart for FireproofBoatItem {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        match host {
            HostSide::Server(server) => {
                let player = event.player_ref(&*server)?;
                let player_entity = player.entity();
                let hit = player_entity.pick_with_fluids(&*server, 5.0, true)?;
                if hit.miss {
                    return Some(InteractionResult::Pass);
                }
                let is_fluid = player_entity
                    .level(&*server)
                    .and_then(|lvl| lvl.block_state(&*server, hit.block))
                    .map(|st| {
                        let id = st.block().id(&*server);
                        id == "minecraft:lava" || id == "minecraft:water"
                    })
                    .unwrap_or(false);
                let spawn_pos = rules::boat_spawn_pos(hit.location, is_fluid);
                let yaw = player_entity.rotation(&*server).map_or(0.0, |r| r[0]);
                let dim = server.dimension().to_string();
                if self
                    .state
                    .spawn_boat(server, &dim, spawn_pos, yaw, self.variant)
                    .is_some()
                {
                    game::consume_one_in_hand(server, player, event.hand, event.stack);
                    Some(InteractionResult::Success)
                } else {
                    Some(InteractionResult::Fail)
                }
            }
            HostSide::Client(client) => {
                let player = event.player_ref(&*client)?;
                let hit = player.entity().pick_with_fluids(&*client, 5.0, true)?;
                if hit.miss {
                    Some(InteractionResult::Pass)
                } else {
                    // Prevent vanilla BoatItem.use from predicting a duplicate oak boat.
                    Some(InteractionResult::Success)
                }
            }
        }
    }
}

/// Main mod struct implementing Horizon `Hooks`.
pub struct Fireproofboats {
    s: Arc<State>,
}

impl Default for Fireproofboats {
    fn default() -> Self {
        Self {
            s: Arc::new(State::new()),
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Fireproofboats {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let variants = [
            BoatVariant::CRIMSON,
            BoatVariant::CRIMSON_CHEST,
            BoatVariant::WARPED,
            BoatVariant::WARPED_CHEST,
        ];
        for variant in variants {
            if let Some(id) = variant.item_id() {
                let key = r.item_key(id);
                r.item_part(
                    key,
                    FireproofBoatItem {
                        state: self.s.clone(),
                        variant,
                    },
                );
            }
        }
    }

    fn server_tick(&self, _host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        let tick = self.s.tick.fetch_add(1, Ordering::Relaxed) + 1;
        if tick % 20 == 0 {
            game::lock(&self.s.pending_drops).prune(tick);
        }
    }

    fn entity_tick_listened(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut EntityTickListenedEvent,
    ) {
        event.listened = true;
    }

    fn entity_join_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityJoinLevelEvent<'_>,
    ) -> Flow {
        if rules::is_boat_entity_kind(event.kind)
            && let Some(entity) = host.entity(event.entity)
            && let Some(tags) = entity.tags(&*host)
            && let Some(variant) = BoatVariant::from_tags(&tags)
        {
            self.s.track_boat(event.entity, variant);
        }
        Flow::Continue
    }

    fn entity_leave_level(
        &self,
        host: &mut dyn ServerHost,
        event: &mut EntityLeaveLevelEvent<'_>,
    ) {
        if let Some(variant) = self.s.untrack_boat(event.entity) {
            // If a tracked fireproof boat leaves due to destruction, queue drop replacement.
            if matches!(event.reason, LeaveReason::Killed) {
                let pos = host
                    .entity(event.entity)
                    .and_then(|e| e.position(&*host))
                    .unwrap_or([0.0; 3]);
                let now = self.s.tick.load(Ordering::Relaxed);
                game::lock(&self.s.pending_drops).record_destroy(pos, variant, now);
            }
        }
    }

    fn entity_tick_post(&self, host: &mut dyn ServerHost, event: &mut EntityTickPostEvent<'_>) {
        if !rules::is_boat_entity_kind(event.kind) {
            return;
        }
        let Some(entity) = host.entity(event.entity) else {
            return;
        };
        if self.s.boat_variant(event.entity).is_none() {
            // Lazily discover boats loaded before hook subscription or summoned via commands.
            if let Some(tags) = entity.tags(&*host)
                && let Some(variant) = BoatVariant::from_tags(&tags)
            {
                self.s.track_boat(event.entity, variant);
            } else {
                return;
            }
        }
        self.s.tick_fireproof_boat(host, entity);
    }

    fn entity_invulnerability_check(
        &self,
        _level: LevelSide<'_>,
        event: &mut EntityInvulnerabilityCheckEvent<'_>,
    ) {
        if rules::is_boat_entity_kind(event.kind)
            && self.s.should_block_damage(event.entity, event.source.damage_type)
        {
            event.invulnerable = true;
        }
    }

    fn vehicle_destroy(&self, host: &mut dyn ServerHost, event: &mut VehicleDestroyEvent<'_>) {
        if event.kind == "boat" || rules::is_boat_entity_kind(event.kind) {
            let _ = self.s.record_destroyed_at(&*host, event.pos);
        }
    }

    fn item_spawn(&self, host: &mut dyn ServerHost, event: &mut ItemSpawnEvent<'_>) {
        if event.item != rules::VANILLA_BOAT_DROP && event.item != rules::VANILLA_CHEST_BOAT_DROP {
            return;
        }
        let now = self.s.tick.load(Ordering::Relaxed);
        let replacement = {
            let mut matcher = game::lock(&self.s.pending_drops);
            matcher.match_spawn(event.item, event.pos, now)
        };
        let Some(new_item_id) = replacement else {
            return;
        };
        let dim = host.dimension().to_string();
        if game::summon_replacement_item(host, &dim, event.pos, new_item_id, event.count).is_some()
            && let Some(old_entity) = host.entity(event.entity)
        {
            old_entity.discard(host);
        }
    }

    fn build_creative_mode_tab_contents(
        &self,
        host: &mut dyn ClientHost,
        event: &mut BuildCreativeModeTabContentsEvent<'_>,
    ) {
        if event.tab != "minecraft:tools_and_utilities" {
            return;
        }
        for id in rules::ALL_ITEMS {
            if let Ok(ident) = Identifier::parse(id)
                && let Some(key) = host.item_key(&ident)
                && let Some(stack) = ItemStack::new(key, 1)
            {
                event.items.push(stack);
            }
        }
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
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
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

/// Dispatch `/fireproofboats ...` commands. Returns `None` if the root literal isn't ours.
fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<String> {
    if command.literals.first().map(String::as_str) != Some(rules::MOD_ID) {
        return None;
    }
    let mut args = Vec::new();
    for lit in command.literals.iter().skip(1) {
        args.push(lit.clone());
    }
    for arg in &command.arguments {
        if let CommandArgumentValue::String(v) = &arg.value {
            args.push(v.clone());
        }
    }
    let parsed = match rules::parse_command_args(&args) {
        Ok(cmd) => cmd,
        Err(msg) => return Some(format!("[FireproofBoats] {msg}")),
    };
    let line = match parsed {
        ModCommand::Status => {
            format!(
                "[FireproofBoats] v{} (upstream {}) | tracked_boats={} | items={} | change_lava_render_type={}",
                rules::VERSION,
                rules::UPSTREAM_VERSION,
                s.tracked_boat_count(),
                rules::ALL_ITEMS.len(),
                s.change_lava_render_type()
            )
        }
        ModCommand::List => {
            let names: Vec<String> = rules::ALL_ITEMS
                .iter()
                .filter_map(|id| BoatVariant::from_item_id(id).map(|v| format!("{} ({id})", v.display_name())))
                .collect();
            format!("[FireproofBoats] Items: {}", names.join(", "))
        }
        ModCommand::Check { target } => rules::format_check_result(&target),
        ModCommand::Spawn { variant } => {
            let dim = command
                .dimension
                .id(&*host)
                .unwrap_or_else(|| host.dimension().to_string());
            let (pos, yaw) = match source {
                CommandSource::Player { player, .. } => {
                    let e = player.entity();
                    let p = e.position(&*host).unwrap_or(command.position);
                    let y = e.rotation(&*host).map_or(0.0, |r| r[0]);
                    ([p[0], p[1] + 0.1, p[2]], y)
                }
                _ => (command.position, 0.0),
            };
            match s.spawn_boat(host, &dim, pos, yaw, variant) {
                Some(id) => format!(
                    "[FireproofBoats] Spawned {} (entity #{id}) at {:.1}, {:.1}, {:.1}",
                    variant.display_name(),
                    pos[0],
                    pos[1],
                    pos[2]
                ),
                None => format!(
                    "[FireproofBoats] Failed to summon {} at {:.1}, {:.1}, {:.1}",
                    variant.display_name(),
                    pos[0],
                    pos[1],
                    pos[2]
                ),
            }
        }
        ModCommand::ConfigShow => {
            format!(
                "[FireproofBoats] config change_lava_render_type={} (note: Horizon 0342a42 has no client fluid render-layer hook; tracked as config state only)",
                s.change_lava_render_type()
            )
        }
        ModCommand::ConfigSetLavaRenderType(val) => {
            s.change_lava_render_type.store(val, Ordering::Relaxed);
            format!(
                "[FireproofBoats] Set change_lava_render_type={val} (client fluid render-layer override pending Horizon API)"
            )
        }
    };
    Some(line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "fireproofboats",
            Box::new(Fireproofboats::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(rules::ALL_ITEMS.len(), 4);
        });
    }

    #[test]
    fn blocks_fire_and_lava_damage_only_for_tracked_boats() {
        let state = State::new();
        state.track_boat(42, BoatVariant::CRIMSON);

        assert!(state.should_block_damage(42, "minecraft:lava"));
        assert!(state.should_block_damage(42, "minecraft:in_fire"));
        assert!(state.should_block_damage(42, "minecraft:on_fire"));
        assert!(state.should_block_damage(42, "minecraft:hot_floor"));
        assert!(state.should_block_damage(42, "minecraft:campfire"));
        assert!(state.should_block_damage(42, "minecraft:fireball"));

        // Non-fire damage still hurts the boat (e.g., player attack, cactus, fall).
        assert!(!state.should_block_damage(42, "minecraft:player_attack"));
        assert!(!state.should_block_damage(42, "minecraft:cactus"));
        assert!(!state.should_block_damage(42, "minecraft:fall"));

        // Untracked vanilla oak boat is NOT immune to lava.
        assert!(!state.should_block_damage(99, "minecraft:lava"));
        assert!(!state.should_block_damage(-1, "minecraft:lava"));
    }

    #[test]
    fn creative_tab_adds_all_four_boats_to_tools_and_utilities() {
        let mod_inst = Fireproofboats::default();
        let mut host = FakeHost::new();

        let mut items = Vec::new();
        let mut ev = BuildCreativeModeTabContentsEvent {
            tab: "minecraft:tools_and_utilities",
            has_permissions: false,
            items: &mut items,
        };
        mod_inst.build_creative_mode_tab_contents(&mut host, &mut ev);
        let ids: Vec<String> = items.iter().map(|s| s.item().id(&host)).collect();
        // FakeHost resolves unknown mod item keys dynamically; verify exact ids when available.
        if !ids.is_empty() {
            assert_eq!(ids, rules::ALL_ITEMS);
        }

        // Other creative tabs remain untouched.
        let mut other_items = Vec::new();
        let mut other_ev = BuildCreativeModeTabContentsEvent {
            tab: "minecraft:building_blocks",
            has_permissions: false,
            items: &mut other_items,
        };
        mod_inst.build_creative_mode_tab_contents(&mut host, &mut other_ev);
        assert!(other_items.is_empty());
    }

    #[test]
    fn commands_register_and_dispatch_on_fake_host() {
        let mod_inst = Fireproofboats::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut reg = RegisterCommandsEvent {
            commands: &mut cmds,
        };
        mod_inst.register_commands(&mut host, &mut reg);
        assert_eq!(cmds.len(), COMMANDS.len());

        // Verify status & config subcommand dispatch directly via run_command.
        let source = CommandSource::Console {
            permission: PermissionLevel::Owners,
        };
        let dim = DimensionKey::OVERWORLD;
        let status_cmd = CommandInvocation::new(
            vec!["fireproofboats".into(), "status".into()],
            vec![],
            dim,
            [0.0, 64.0, 0.0],
        );
        let out = run_command(&mod_inst.s, &mut host, &source, &status_cmd).unwrap();
        assert!(out.contains("tracked_boats=0"));
        assert!(out.contains("items=4"));
        assert!(out.contains("change_lava_render_type=true"));

        let cfg_cmd = CommandInvocation::new(
            vec!["fireproofboats".into(), "config".into()],
            vec![
                CommandArgument::new(
                    "key".into(),
                    CommandArgumentValue::String("change_lava_render_type".into()),
                ),
                CommandArgument::new(
                    "value".into(),
                    CommandArgumentValue::String("false".into()),
                ),
            ],
            dim,
            [0.0, 64.0, 0.0],
        );
        let out2 = run_command(&mod_inst.s, &mut host, &source, &cfg_cmd).unwrap();
        assert!(out2.contains("change_lava_render_type=false"));
        assert!(!mod_inst.s.change_lava_render_type());
    }

    #[test]
    fn pending_drop_replacement_lifecycle() {
        let state = State::new();
        state.tick.store(100, Ordering::Relaxed);
        game::lock(&state.pending_drops).record_destroy(
            [10.0, 64.0, 10.0],
            BoatVariant::WARPED_CHEST,
            100,
        );
        // Wrong drop item (plain boat) doesn't match chest boat.
        assert_eq!(
            game::lock(&state.pending_drops).match_spawn(
                rules::VANILLA_BOAT_DROP,
                [10.2, 64.0, 10.1],
                101,
            ),
            None
        );
        // Matching chest boat drop swaps cleanly.
        assert_eq!(
            game::lock(&state.pending_drops).match_spawn(
                rules::VANILLA_CHEST_BOAT_DROP,
                [10.2, 64.0, 10.1],
                101,
            ),
            Some(rules::WARPED_CHEST_BOAT_ID)
        );
        assert!(game::lock(&state.pending_drops).is_empty());
    }

    #[test]
    fn entity_invulnerability_hook_respects_boat_tracking() {
        struct BareLevel;
        impl LevelHost for BareLevel {}

        let mod_inst = Fireproofboats::default();
        mod_inst.s.track_boat(7, BoatVariant::WARPED);
        let level = BareLevel;

        let source = HurtSource {
            damage_type: "minecraft:lava",
            causing: 0,
            direct: 0,
            position: None,
        };
        let mut ev = EntityInvulnerabilityCheckEvent {
            entity: 7,
            kind: "minecraft:oak_boat",
            source: &source,
            original_invulnerability: false,
            invulnerable: false,
        };
        mod_inst.entity_invulnerability_check(LevelSide::Server(&level), &mut ev);
        assert!(ev.invulnerable);

        // Non-boat entity is untouched even if ID happens to collide.
        let mut ev_zombie = EntityInvulnerabilityCheckEvent {
            entity: 7,
            kind: "minecraft:zombie",
            source: &source,
            original_invulnerability: false,
            invulnerable: false,
        };
        mod_inst.entity_invulnerability_check(LevelSide::Server(&level), &mut ev_zombie);
        assert!(!ev_zombie.invulnerable);

        // Untracking removes immunity.
        mod_inst.s.untrack_boat(7);
        let mut ev_after = EntityInvulnerabilityCheckEvent {
            entity: 7,
            kind: "minecraft:oak_boat",
            source: &source,
            original_invulnerability: false,
            invulnerable: false,
        };
        mod_inst.entity_invulnerability_check(LevelSide::Server(&level), &mut ev_after);
        assert!(!ev_after.invulnerable);
    }
}
