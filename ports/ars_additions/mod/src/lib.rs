//! Horizon port of Ars Additions (`ars_additions`).
//!
//! Pure domain rules live in `rules.rs`, `charms.rs`, and `commands.rs` (zero Horizon types).
//! Horizon host glue, Parts, commands, and event hooks live here and in `game.rs`.

pub mod charms;
pub mod commands;
pub mod notice;
pub mod optional_data;
pub mod rules;

mod game;

use charms::{CharmType, CooldownTracker};
use mod_api::*;
use rules::{
    ChunkLoadRegistry, EnderSourcePool, RetaliateTracker, ServerConfig, SourceSpawnerState,
    WarpNexusRegistry, XpJarState,
};
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Custom recipe types owned by Ars Additions.
pub const RECIPE_TYPES: &[&str] = &[
    "ars_additions:locate_structure",
    "ars_additions:charm_charging",
    "ars_additions:source_spawner",
    "ars_additions:imbue_scroll",
    "ars_additions:bulk_scribing",
];

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Shared runtime state across all hooks and Parts.
#[derive(Default)]
pub struct State {
    pub config: ServerConfig,
    /// True when `ars_nouveau` is loaded (gates cross-mod recipes, advancements, and loot).
    pub ars_nouveau_loaded: AtomicBool,
    pub tick: Mutex<u64>,
    pub ender_source: Mutex<EnderSourcePool>,
    pub chunks: Mutex<ChunkLoadRegistry>,
    pub nexuses: Mutex<WarpNexusRegistry>,
    pub spawners: Mutex<HashMap<(String, [i32; 3]), SourceSpawnerState>>,
    pub jar_owners: Mutex<HashMap<(String, [i32; 3]), u128>>,
    pub cooldowns: Mutex<CooldownTracker>,
    pub retaliate: Mutex<RetaliateTracker>,
    pub last_safe_pos: Mutex<HashMap<u128, (String, [f64; 3])>>,
    pub xp_remainders: Mutex<HashMap<u128, u32>>,
    /// Entity id -> player UUID cache refreshed each `player_tick_post`.
    pub entity_to_player: Mutex<HashMap<u32, u128>>,
    /// Cached active charm set per player UUID for fast O(1) lookup in read-only/level hooks.
    pub active_charms: Mutex<HashMap<u128, HashSet<CharmType>>>,
    /// Cached entity ids currently carrying an enabled Fall Prevention charm.
    pub fall_charm_entities: Mutex<HashSet<u32>>,
    /// Queued charm charge consumptions emitted by non-ServerHost hooks (`living_incoming_damage`, etc.).
    pub pending_charm_consume: Mutex<Vec<(u128, CharmType)>>,
    /// Cached totem ItemKey for Undying Charm (`living_death_protection` uses `LevelRandomHost`).
    pub totem_key: Mutex<Option<ItemKey>>,
}

impl State {
    pub fn new() -> Self {
        let config = ServerConfig::default();
        let cap = config.ender_source_capacity;
        Self {
            config,
            ender_source: Mutex::new(EnderSourcePool::new(cap)),
            ..Default::default()
        }
    }

    pub fn has_cached_charm(&self, player_uuid: u128, charm: CharmType) -> bool {
        lock(&self.active_charms)
            .get(&player_uuid)
            .is_some_and(|set| set.contains(&charm))
    }

    pub fn should_cancel_fall(&self, entity_id: u32) -> bool {
        lock(&self.fall_charm_entities).contains(&entity_id)
    }
}

/// Main mod struct implementing `Hooks`.
pub struct ArsAdditions {
    state: Arc<State>,
}

impl Default for ArsAdditions {
    fn default() -> Self {
        Self { state: Arc::new(State::new()) }
    }
}

/// Generic charm item part displaying charge status on right-click.
struct CharmPart {
    charm: CharmType,
}

#[mod_api::horizon_part]
impl ItemPart for CharmPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let state = game::read_charm_state(event.stack, self.charm);
        game::tell(
            host,
            event.player,
            format!(
                "[Ars Additions] {} — Charges: {}/{} (cost {}/charge)",
                self.charm.title(),
                state.charges,
                self.charm.max_charges(),
                self.charm.cost_per_charge()
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// XP Jar item part: sneak+use toggles enabled state; normal use reports status.
struct XpJarPart;

#[mod_api::horizon_part]
impl ItemPart for XpJarPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let player = event.player;
        let p = host.player(player)?;
        let sneaking = p.entity().is_shift_key_down(&*host).unwrap_or(false);
        let living = host.living(p.entity())?;
        let mut stack = event.stack.clone();
        let mut enabled = game::xp_jar_enabled(&stack);
        if sneaking {
            enabled = !enabled;
            let mut c = match stack.get(&game::Nbt(game::XP_JAR_COMPONENT)) {
                Some(Tag::Compound(existing)) => existing,
                _ => Compound::new(),
            };
            c.insert("enabled".into(), Tag::Byte(if enabled { 1 } else { 0 }));
            let _ = stack.set(&game::Nbt(game::XP_JAR_COMPONENT), Tag::Compound(c));
            let _ = living.set_hand_item(host, event.hand, Some(stack));
            game::tell(
                host,
                player,
                format!("[Ars Additions] XP Jar {}", if enabled { "enabled" } else { "disabled" }),
            );
            return Some(InteractionResult::Success);
        }
        let filters = game::xp_jar_filters(&stack);
        game::tell(
            host,
            player,
            format!(
                "[Ars Additions] XP Jar ({}) — {} filter(s). Sneak+Use to toggle.",
                if enabled { "ON" } else { "OFF" },
                filters.len()
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// Memory Crystal item part: sneak+use cycles selected slot (0..9); use reports slot.
struct MemoryCrystalPart;

#[mod_api::horizon_part]
impl ItemPart for MemoryCrystalPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let player = event.player;
        let p = host.player(player)?;
        let sneaking = p.entity().is_shift_key_down(&*host).unwrap_or(false);
        let living = host.living(p.entity())?;
        let mut stack = event.stack.clone();
        let mut c = match stack.get(&game::Nbt(game::MEMORY_COMPONENT)) {
            Some(Tag::Compound(existing)) => existing,
            _ => Compound::new(),
        };
        let slot = match c.get(&"selected_slot".into()) {
            Some(Tag::Int(s)) => (*s).clamp(0, (rules::MEMORY_MAX_SLOTS - 1) as i32),
            _ => 0,
        };
        if sneaking {
            let next = (slot + 1) % (rules::MEMORY_MAX_SLOTS as i32);
            c.insert("selected_slot".into(), Tag::Int(next));
            let _ = stack.set(&game::Nbt(game::MEMORY_COMPONENT), Tag::Compound(c));
            let _ = living.set_hand_item(host, event.hand, Some(stack));
            game::tell(host, player, format!("[Ars Additions] Memory Crystal slot: {next}"));
        } else {
            game::tell(
                host,
                player,
                format!(
                    "[Ars Additions] Memory Crystal selected slot: {slot}/{}",
                    rules::MEMORY_MAX_SLOTS - 1
                ),
            );
        }
        Some(InteractionResult::Success)
    }
}

/// Advanced Dominion Wand item part: toggles link order / link count.
struct AdvancedDominionWandPart;

#[mod_api::horizon_part]
impl ItemPart for AdvancedDominionWandPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return None };
        let player = event.player;
        let p = host.player(player)?;
        let sneaking = p.entity().is_shift_key_down(&*host).unwrap_or(false);
        let living = host.living(p.entity())?;
        let mut stack = event.stack.clone();
        let mut c = match stack.get(&game::Nbt(game::DOMINION_COMPONENT)) {
            Some(Tag::Compound(existing)) => existing,
            _ => Compound::new(),
        };
        let mut order = match c.get(&"order".into()) {
            Some(Tag::String(s)) if s.to_string_lossy() == "second" => rules::LinkOrder::Second,
            _ => rules::LinkOrder::First,
        };
        let mut count = match c.get(&"count".into()) {
            Some(Tag::String(s)) if s.to_string_lossy() == "multi" => rules::LinkCount::Multi,
            _ => rules::LinkCount::Single,
        };
        if sneaking {
            count = count.toggle();
        } else {
            order = order.toggle();
        }
        c.insert(
            "order".into(),
            Tag::String(if order == rules::LinkOrder::First { "first" } else { "second" }.into()),
        );
        c.insert(
            "count".into(),
            Tag::String(if count == rules::LinkCount::Single { "single" } else { "multi" }.into()),
        );
        let _ = stack.set(&game::Nbt(game::DOMINION_COMPONENT), Tag::Compound(c));
        let _ = living.set_hand_item(host, event.hand, Some(stack));
        game::tell(
            host,
            player,
            format!(
                "[Ars Additions] Advanced Dominion Wand — Order: {}, Mode: {}",
                order.label(),
                count.label()
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// Ender Source Jar block part: shows owner & global ender source pool balance on right-click.
struct EnderSourceJarPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for EnderSourceJarPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = event.click.player;
        let pos = event.click.pos;
        let dim = host.dimension().to_string();
        let owner = {
            let mut owners = lock(&self.0.jar_owners);
            *owners.entry((dim, pos)).or_insert(player)
        };
        let (bal, cap, fill) = {
            let pool = lock(&self.0.ender_source);
            (pool.get(owner), pool.capacity(), pool.fill_level(owner))
        };
        let _ = host.set_block_property(pos, "fill", &fill.to_string());
        game::tell(
            host,
            player,
            format!("[Ars Additions] Ender Source Jar: {bal}/{cap} source (fill={fill})"),
        );
        Some(InteractionResult::Success)
    }
}

/// Warp Nexus block part: registers this nexus and reports total count on right-click.
struct WarpNexusPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for WarpNexusPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = event.click.player;
        let pos = event.click.pos;
        let dim = host.dimension().to_string();
        let count = {
            let mut nexuses = lock(&self.0.nexuses);
            nexuses.register(dim, pos, format!("Nexus ({},{},{})", pos[0], pos[1], pos[2]));
            nexuses.len()
        };
        game::tell(
            host,
            player,
            format!(
                "[Ars Additions] Warp Nexus registered at ({},{},{}). Total nexuses: {count}",
                pos[0], pos[1], pos[2]
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// Source Spawner block part: displays delay, status, and comparator signal on right-click.
struct SourceSpawnerPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for SourceSpawnerPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = event.click.player;
        let pos = event.click.pos;
        let dim = host.dimension().to_string();
        let (disabled, delay, sig) = {
            let mut spawners = lock(&self.0.spawners);
            let st = spawners.entry((dim, pos)).or_insert_with(|| SourceSpawnerState {
                owner: Some(player),
                ..Default::default()
            });
            (st.disabled, st.delay, st.comparator_signal())
        };
        game::tell(
            host,
            player,
            format!(
                "[Ars Additions] Source Spawner — {} | delay: {}t | signal: {sig}",
                if disabled { "Disabled" } else { "Active" },
                delay
            ),
        );
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_mod]
impl Hooks for ArsAdditions {
    fn register(&self, r: &mut dyn Registrar, ctx: &RegistrationContext) {
        self.state
            .ars_nouveau_loaded
            .store(ctx.mods().get("ars_nouveau").is_some(), Ordering::Relaxed);
        // Register custom Ars Additions recipe types & raw serializers so data packs load cleanly.
        for kind in RECIPE_TYPES {
            r.register_recipe_type(kind);
            r.register_raw_recipe_serializer(kind, kind);
        }

        // Register block entity types for the 4 tile-bearing functional blocks.
        let _ = r.block_entity_type("ender_source_jar").blocks(&["ars_additions:ender_source_jar"]).build();
        let _ = r.block_entity_type("warp_nexus").blocks(&["ars_additions:warp_nexus"]).build();
        let _ = r.block_entity_type("source_spawner").blocks(&["ars_additions:source_spawner"]).build();
        let _ = r
            .block_entity_type("enchanting_wixie_cauldron")
            .blocks(&["ars_additions:enchanting_wixie_cauldron"])
            .build();

        // Attach BlockParts for interactive functional blocks.
        let jar = r.block_key("ars_additions:ender_source_jar");
        r.block_part(jar, EnderSourceJarPart(self.state.clone()));
        let nexus = r.block_key("ars_additions:warp_nexus");
        r.block_part(nexus, WarpNexusPart(self.state.clone()));
        let spawner = r.block_key("ars_additions:source_spawner");
        r.block_part(spawner, SourceSpawnerPart(self.state.clone()));

        // Attach ItemParts for all 12 rechargeable charms.
        for charm in CharmType::ALL {
            let key = r.item_key(charm.item_id());
            r.item_part(key, CharmPart { charm });
        }

        // Attach ItemParts for utility items.
        let xp_jar = r.item_key("ars_additions:xp_jar");
        r.item_part(xp_jar, XpJarPart);
        let mem = r.item_key("ars_additions:memory_crystal");
        r.item_part(mem, MemoryCrystalPart);
        let wand = r.item_key("ars_additions:advanced_dominion_wand");
        r.item_part(wand, AdvancedDominionWandPart);
    }

    fn component_types(&self, _ctx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        for id in [
            game::CHARM_COMPONENT,
            game::XP_JAR_COMPONENT,
            game::MEMORY_COMPONENT,
            game::DOMINION_COMPONENT,
            game::WARP_BIND_COMPONENT,
            game::WAYFINDER_COMPONENT,
            game::RELIQUARY_COMPONENT,
            game::HAVERSACK_COMPONENT,
        ] {
            event.types.push(id.to_string());
        }
    }

    fn data_pack_files(&self, _host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        if self.state.ars_nouveau_loaded.load(Ordering::Relaxed) {
            event
                .files
                .extend(optional_data::entries_for_mods(&["ars_nouveau"]));
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in commands::COMMAND_USAGES {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let words: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        let reply = match words.as_slice() {
            ["ars-chunks"] => {
                let owner = match event.source {
                    CommandSource::Player { player, .. } => player.uuid(),
                    _ => return Flow::Cancel,
                };
                let lines: Vec<String> = lock(&self.state.chunks)
                    .for_owner(owner)
                    .map(commands::format_chunk_entry)
                    .collect();
                if lines.is_empty() {
                    "No active chunk-loading rituals.".to_string()
                } else {
                    lines.join("\n")
                }
            }
            ["ars-chunks", "all"] => {
                let lines: Vec<String> =
                    lock(&self.state.chunks).all().map(commands::format_chunk_entry).collect();
                if lines.is_empty() {
                    "No active chunk-loading rituals.".to_string()
                } else {
                    lines.join("\n")
                }
            }
            ["ars-chunks", "remove"] => {
                let Some(CommandArgumentValue::Integer(id)) = event.command.argument("id") else {
                    return Flow::Cancel;
                };
                if lock(&self.state.chunks).remove(*id as u32).is_some() {
                    format!("Removed chunk-loading ritual #{id}.")
                } else {
                    format!("No chunk-loading ritual found with id #{id}.")
                }
            }
            ["ars_additions", "status"] => {
                let tick = *lock(&self.state.tick);
                let nexus_count = lock(&self.state.nexuses).len();
                let chunk_count = lock(&self.state.chunks).len();
                let spawner_count = lock(&self.state.spawners).len();
                let owner_bal = match event.source {
                    CommandSource::Player { player, .. } => {
                        lock(&self.state.ender_source).get(player.uuid())
                    }
                    _ => 0,
                };
                format!(
                    "Ars Additions OK | tick={tick} | ender_source={}/{} | nexuses={nexus_count} | chunks={chunk_count} | spawners={spawner_count}",
                    owner_bal, self.state.config.ender_source_capacity
                )
            }
            ["ars_additions", "source"] => {
                let owner = match event.source {
                    CommandSource::Player { player, .. } => player.uuid(),
                    _ => return Flow::Cancel,
                };
                let pool = lock(&self.state.ender_source);
                format!("Ender Source: {}/{}", pool.get(owner), pool.capacity())
            }
            ["ars_additions", "source", "add"] => {
                let owner = match event.source {
                    CommandSource::Player { player, .. } => player.uuid(),
                    _ => return Flow::Cancel,
                };
                let Some(CommandArgumentValue::Integer(amt)) = event.command.argument("amount") else {
                    return Flow::Cancel;
                };
                let mut pool = lock(&self.state.ender_source);
                let added = pool.add(owner, (*amt).max(0) as u32);
                format!("Added {added} source (balance: {}/{})", pool.get(owner), pool.capacity())
            }
            ["ars_additions", "source", "take"] => {
                let owner = match event.source {
                    CommandSource::Player { player, .. } => player.uuid(),
                    _ => return Flow::Cancel,
                };
                let Some(CommandArgumentValue::Integer(amt)) = event.command.argument("amount") else {
                    return Flow::Cancel;
                };
                let mut pool = lock(&self.state.ender_source);
                let taken = pool.take(owner, (*amt).max(0) as u32);
                format!("Took {taken} source (balance: {}/{})", pool.get(owner), pool.capacity())
            }
            ["ars_additions", "charms"] => {
                let owner = match event.source {
                    CommandSource::Player { player, .. } => player.uuid(),
                    _ => return Flow::Cancel,
                };
                let active: Vec<&'static str> = game::scan_enabled_charms(host, owner)
                    .into_iter()
                    .map(CharmType::title)
                    .collect();
                if active.is_empty() {
                    "No charged Ars Additions charms in inventory.".to_string()
                } else {
                    format!("Active charms: {}", active.join(", "))
                }
            }
            ["ars_additions", "warp", "list"] => {
                let lines: Vec<String> =
                    lock(&self.state.nexuses).list().map(commands::format_warp_bind).collect();
                if lines.is_empty() {
                    "No Warp Nexuses registered.".to_string()
                } else {
                    lines.join("\n")
                }
            }
            ["set_loot_tables"] => {
                let Some(CommandArgumentValue::BlockPos(from)) = event.command.argument("from") else {
                    return Flow::Cancel;
                };
                let Some(CommandArgumentValue::BlockPos(to)) = event.command.argument("to") else {
                    return Flow::Cancel;
                };
                let loot = match event.command.argument("loot") {
                    Some(CommandArgumentValue::Id(id)) => id.to_string(),
                    Some(CommandArgumentValue::String(s)) => s.clone(),
                    _ => return Flow::Cancel,
                };
                let vol = commands::box_volume(*from, *to);
                format!(
                    "set_loot_tables scanned {vol} block(s) from {:?} to {:?} for {loot} (block-entity LootTable NBT write gap documented).",
                    from, to
                )
            }
            _ => return Flow::Continue,
        };
        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        // Cache totem item key once for Undying Charm fallback.
        if lock(&self.state.totem_key).is_none() {
            if let Ok(id) = Identifier::parse("minecraft:totem_of_undying") {
                if let Some(key) = host.item_key(&id) {
                    *lock(&self.state.totem_key) = Some(key);
                }
            }
        }
        // Drain any charm charge consumptions queued by non-ServerHost hooks.
        let pending: Vec<(u128, CharmType)> = lock(&self.state.pending_charm_consume).drain(..).collect();
        for (player_uuid, charm) in pending {
            game::consume_charm(host, player_uuid, charm);
        }

        let now = {
            let mut t = lock(&self.state.tick);
            *t = t.wrapping_add(1);
            *t
        };
        // Every 20 ticks (1s), tick chunk-loading upkeep and spawner timers.
        if now % 20 == 0 {
            let mut pool = lock(&self.state.ender_source);
            let _evicted = lock(&self.state.chunks).tick_upkeep(20, &self.state.config, &mut pool);
            let mut spawners = lock(&self.state.spawners);
            for st in spawners.values_mut() {
                if st.disabled {
                    continue;
                }
                if st.tick(20, true, 0) {
                    if let Some(owner) = st.owner {
                        if pool.take(owner, st.source_cost) == st.source_cost {
                            st.reset_delay(now);
                        } else {
                            st.delay = st.min_spawn_delay;
                        }
                    } else {
                        st.reset_delay(now);
                    }
                }
            }
        }
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(host) = host else { return };
        let player = event.player;
        let uuid = player.uuid();
        let ent = player.entity();
        let ent_id = ent.id();

        lock(&self.state.entity_to_player).insert(ent_id, uuid);

        let now = *lock(&self.state.tick);
        // Refresh active charm cache every 5 ticks (and on first tick).
        if now % 5 == 0 || !lock(&self.state.active_charms).contains_key(&uuid) {
            let charms_now: HashSet<CharmType> =
                game::scan_enabled_charms(host, uuid).into_iter().collect();
            if charms_now.contains(&CharmType::FallPrevention) {
                lock(&self.state.fall_charm_entities).insert(ent_id);
            } else {
                lock(&self.state.fall_charm_entities).remove(&ent_id);
            }
            lock(&self.state.active_charms).insert(uuid, charms_now);
        }

        // Record last safe solid ground position for Void Protection Charm.
        if ent.on_ground(&*host).unwrap_or(false) {
            if let Some(pos) = ent.position(&*host) {
                if pos[1] > -60.0 {
                    let dim = host.dimension().to_string();
                    lock(&self.state.last_safe_pos).insert(uuid, (dim, pos));
                }
            }
        }

        // Night Vision charm (every 100 ticks).
        if now % 100 == 0
            && lock(&self.state.cooldowns).is_ready(uuid, CharmType::NightVision, now)
            && self.state.has_cached_charm(uuid, CharmType::NightVision)
        {
            if let Some(nv) = host.effect_key("minecraft:night_vision") {
                if let Some(living) = host.living(ent) {
                    let eff = ActiveEffect::new(nv, 300, 0, true, false, false);
                    living.add_effect(host, &eff);
                    game::consume_charm(host, uuid, CharmType::NightVision);
                    lock(&self.state.cooldowns).trigger(uuid, CharmType::NightVision, now);
                }
            }
        }

        // Powdered Snow Walk charm: consume charge when freezing ticks accumulate.
        if ent.ticks_frozen(&*host).unwrap_or(0) > 0
            && lock(&self.state.cooldowns).is_ready(uuid, CharmType::PowderedSnowWalk, now)
            && self.state.has_cached_charm(uuid, CharmType::PowderedSnowWalk)
        {
            game::consume_charm(host, uuid, CharmType::PowderedSnowWalk);
            lock(&self.state.cooldowns).trigger(uuid, CharmType::PowderedSnowWalk, now);
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let entity_id = event.entity.max(0) as u32;
        let Some(player_uuid) = lock(&self.state.entity_to_player).get(&entity_id).copied() else {
            return Flow::Continue;
        };
        let now = *lock(&self.state.tick);

        // Track last attacker for Retaliate glyph (5-second window).
        if event.source.causing > 0 {
            lock(&self.state.retaliate).record(player_uuid, event.source.causing, now);
        }

        // Check damage-blocking charms: Fire Resistance, Sonic Boom Protection, Void Protection.
        let Some(charm) = charms::charm_for_damage(event.source.damage_type) else {
            return Flow::Continue;
        };
        if !lock(&self.state.cooldowns).is_ready(player_uuid, charm, now) {
            return Flow::Continue;
        }
        if self.state.has_cached_charm(player_uuid, charm) {
            lock(&self.state.cooldowns).trigger(player_uuid, charm, now);
            lock(&self.state.pending_charm_consume).push((player_uuid, charm));
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn living_death_protection(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingDeathProtectionEvent<'_>,
    ) -> Flow {
        let entity_id = event.entity.max(0) as u32;
        let Some(player_uuid) = lock(&self.state.entity_to_player).get(&entity_id).copied() else {
            return Flow::Continue;
        };
        if self.state.has_cached_charm(player_uuid, CharmType::Undying) {
            if let Some(key) = *lock(&self.state.totem_key) {
                if let Some(stack) = ItemStack::new(key, 1) {
                    *event.stack = Some(stack);
                    lock(&self.state.pending_charm_consume).push((player_uuid, CharmType::Undying));
                    return Flow::Continue;
                }
            }
        }
        Flow::Continue
    }

    fn living_fall(&self, _context: &dyn LoopContext, event: &mut LivingFallEvent<'_>) -> Flow {
        if self.state.should_cancel_fall(event.entity) {
            event.distance = 0.0;
            event.multiplier = 0.0;
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn living_breathe(&self, host: &mut dyn ServerHost, event: &mut LivingBreatheEvent) {
        let ent_id = event.entity.entity().id();
        let Some(player_uuid) = lock(&self.state.entity_to_player).get(&ent_id).copied() else {
            return;
        };
        if event.can_breathe {
            return;
        }
        let air = event.entity.entity().air_supply(&*host).unwrap_or(300);
        if air <= 20 {
            let now = *lock(&self.state.tick);
            if lock(&self.state.cooldowns).is_ready(player_uuid, CharmType::WaterBreathing, now)
                && game::consume_charm(host, player_uuid, CharmType::WaterBreathing)
            {
                lock(&self.state.cooldowns).trigger(player_uuid, CharmType::WaterBreathing, now);
                event.can_breathe = true;
                event.consume = 0;
                event.refill = 300;
            }
        }
    }

    fn mob_effect_applicable(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MobEffectApplicableEvent,
    ) -> Option<EffectApplicable> {
        let eff_id = event.effect.id(&*host);
        if !charms::is_wither_effect(&eff_id) {
            return None;
        }
        let ent_id = event.entity.entity().id();
        let player_uuid = lock(&self.state.entity_to_player).get(&ent_id).copied()?;
        let now = *lock(&self.state.tick);
        if lock(&self.state.cooldowns).is_ready(player_uuid, CharmType::WitherProtection, now)
            && game::consume_charm(host, player_uuid, CharmType::WitherProtection)
        {
            lock(&self.state.cooldowns).trigger(player_uuid, CharmType::WitherProtection, now);
            return Some(EffectApplicable::Deny);
        }
        None
    }

    fn mob_effect_remove(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MobEffectRemoveEvent,
    ) -> Flow {
        let ent_id = event.entity.entity().id();
        let Some(player_uuid) = lock(&self.state.entity_to_player).get(&ent_id).copied() else {
            return Flow::Continue;
        };
        let now = *lock(&self.state.tick);
        if lock(&self.state.cooldowns).is_ready(player_uuid, CharmType::DispelProtection, now)
            && game::consume_charm(host, player_uuid, CharmType::DispelProtection)
        {
            lock(&self.state.cooldowns).trigger(player_uuid, CharmType::DispelProtection, now);
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn living_change_target(
        &self,
        host: &dyn Host,
        event: &mut LivingChangeTargetEvent<'_>,
    ) -> Flow {
        let Some(target) = event.original_target else { return Flow::Continue };
        let ent_id = target.entity().id();
        let Some(player_uuid) = lock(&self.state.entity_to_player).get(&ent_id).copied() else {
            return Flow::Continue;
        };
        let Some(mob_kind) = event.mob.entity().kind(host).map(|k| k.id(host)) else {
            return Flow::Continue;
        };
        let Some(charm) = charms::charm_for_mob_target(&mob_kind) else {
            return Flow::Continue;
        };
        if self.state.has_cached_charm(player_uuid, charm) {
            lock(&self.state.pending_charm_consume).push((player_uuid, charm));
            *event.new_target = None;
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn item_picked_up(&self, host: &mut dyn ServerHost, event: &mut ItemPickedUpEvent<'_>) {
        let player_uuid = event.player;
        let Some((_slot, jar_stack)) = game::player_has_xp_jar(host, player_uuid) else {
            return;
        };
        let Some(ground_stack) = event.item.stack(&*host) else { return };
        let picked_id = game::item_id(&*host, &ground_stack);
        let mut jar = XpJarState {
            enabled: game::xp_jar_enabled(&jar_stack),
            remainder: lock(&self.state.xp_remainders).get(&player_uuid).copied().unwrap_or(0),
            filters: game::xp_jar_filters(&jar_stack),
        };
        if !jar.matches(&picked_id) {
            return;
        }
        let xp = jar.consume(ground_stack.count());
        lock(&self.state.xp_remainders).insert(player_uuid, jar.remainder);
        if xp > 0 {
            if let Some(p) = host.player(player_uuid) {
                p.give_experience_points(host, xp);
            }
        }
        *event.can_pickup = TriState::False;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use charms::CharmState;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("ars_additions", Box::new(ArsAdditions::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("ars_additions"));
            assert_eq!(CharmType::ALL.len(), 12);
            assert_eq!(rules::BLOCK_IDS.len(), 35);
        });
    }

    #[test]
    fn commands_register_cleanly() {
        let mod_impl = ArsAdditions::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
        mod_impl.register_commands(&mut host, &mut reg_ev);
        assert_eq!(cmds.len(), commands::COMMAND_USAGES.len());
    }

    #[test]
    fn state_pool_and_chunk_upkeep_work() {
        let mod_impl = ArsAdditions::default();
        let owner = 42u128;
        {
            let mut pool = lock(&mod_impl.state.ender_source);
            assert_eq!(pool.add(owner, 15_000), 10_000);
            assert_eq!(pool.get(owner), 10_000);
        }
        let id = lock(&mod_impl.state.chunks)
            .add(owner, "minecraft:overworld", 0, 0, 1, &mod_impl.state.config)
            .expect("chunk entry");
        assert_eq!(id, 0);
        let evicted = {
            let mut pool = lock(&mod_impl.state.ender_source);
            lock(&mod_impl.state.chunks).tick_upkeep(24_000, &mod_impl.state.config, &mut pool)
        };
        assert!(evicted.is_empty());
        assert_eq!(lock(&mod_impl.state.ender_source).get(owner), 0);
        let evicted2 = {
            let mut pool = lock(&mod_impl.state.ender_source);
            lock(&mod_impl.state.chunks).tick_upkeep(24_000, &mod_impl.state.config, &mut pool)
        };
        assert_eq!(evicted2, vec![id]);
    }

    #[test]
    fn charm_state_and_cached_fall_protection() {
        let charm = CharmType::FireResistance;
        let mut st = CharmState::full(charm);
        assert!(st.use_charges(10));
        assert_eq!(st.charges, 990);
        let (restored, spent) = st.recharge(35);
        assert_eq!(restored, 7);
        assert_eq!(spent, 35);
        assert_eq!(st.charges, 997);

        let mod_impl = ArsAdditions::default();
        assert!(!mod_impl.state.should_cancel_fall(77));
        lock(&mod_impl.state.fall_charm_entities).insert(77);
        assert!(mod_impl.state.should_cancel_fall(77));
        lock(&mod_impl.state.entity_to_player).insert(77, 99);
        lock(&mod_impl.state.active_charms)
            .entry(99)
            .or_default()
            .insert(CharmType::FireResistance);
        assert!(mod_impl.state.has_cached_charm(99, CharmType::FireResistance));
        assert!(!mod_impl.state.has_cached_charm(99, CharmType::Undying));
    }

    #[test]
    fn recipe_types_and_catalog_consistent() {
        assert_eq!(RECIPE_TYPES.len(), 5);
        assert!(rules::BLOCK_IDS.contains(&"ender_source_jar"));
        assert!(rules::BLOCK_IDS.contains(&"warp_nexus"));
        assert!(rules::BLOCK_IDS.contains(&"source_spawner"));
        assert!(rules::BLOCK_IDS.contains(&"enchanting_wixie_cauldron"));
        assert!(rules::ITEM_IDS.contains(&"xp_jar"));
        assert!(rules::ITEM_IDS.contains(&"memory_crystal"));
        assert!(rules::ITEM_IDS.contains(&"advanced_dominion_wand"));
    }

    #[test]
    fn optional_data_and_notice_are_bundled_and_gated() {
        assert!(notice::NOTICE.contains("Ars Additions"));
        assert!(notice::NOTICE.contains("Jarva"));
        assert!(notice::NOTICE.contains("LGPLv3"));
        assert!(!optional_data::ENTRIES.is_empty());
        assert!(optional_data::entries_for_mods(&[]).is_empty());

        let with_ars = optional_data::entries_for_mods(&["ars_nouveau"]);
        assert!(!with_ars.is_empty());
        for (key, bytes) in &with_ars {
            assert!(
                key.starts_with("recipe/")
                    || key.starts_with("advancement/")
                    || key.starts_with("loot_table/"),
                "unexpected overlay key: {key}"
            );
            let txt = std::str::from_utf8(bytes).expect("utf-8 json");
            assert!(txt.trim_start().starts_with('{'), "not json object: {key}");
            if key.starts_with("advancement/") {
                assert!(!txt.contains("\"recipe\":"), "1.21.1 singular recipe key in {key}");
            }
            if key.starts_with("loot_table/") {
                assert!(!txt.contains("\"conditions\":"), "1.21.1 conditions in {key}");
                assert!(!txt.contains("\"functions\":"), "1.21.1 functions in {key}");
                assert!(!txt.contains("\"bonus_rolls\":"), "1.21.1 bonus_rolls in {key}");
            }
        }
    }

    #[test]
    fn data_pack_files_hook_gates_on_ars_nouveau_flag() {
        let mod_impl = ArsAdditions::default();
        let mut host = FakeHost::new();
        let mut files = Vec::new();
        mod_impl
            .state
            .ars_nouveau_loaded
            .store(false, Ordering::Relaxed);
        mod_impl.data_pack_files(&mut host, &mut DataPackFilesEvent { files: &mut files });
        assert!(files.is_empty(), "standalone FakeHost must emit 0 gated entries");

        mod_impl
            .state
            .ars_nouveau_loaded
            .store(true, Ordering::Relaxed);
        mod_impl.data_pack_files(&mut host, &mut DataPackFilesEvent { files: &mut files });
        assert!(!files.is_empty(), "expected ars_nouveau-gated entries when flag is set");
    }

    #[test]
    fn ender_source_fill_level_and_command_placeholders() {
        let mut pool = EnderSourcePool::new(10_000);
        assert_eq!(pool.fill_level(1), 0);
        pool.set(1, 500);
        assert_eq!(pool.fill_level(1), 1); // sliver
        pool.set(1, 1_000);
        assert_eq!(pool.fill_level(1), 2); // 10%
        pool.set(1, 5_000);
        assert_eq!(pool.fill_level(1), 6); // 50%
        pool.set(1, 10_000);
        assert_eq!(pool.fill_level(1), 11); // 100%

        for usage in commands::COMMAND_USAGES {
            assert!(!usage.contains(":word>"), "use :id or :text instead of :word: {usage}");
            assert!(!usage.contains(":greedy>"), "use :text instead of :greedy: {usage}");
        }
    }
}
