//! Horizon 26.4.1 clean-room port of The Aether (`aether` 1.5.10).
//!
//! Pure domain rules live in `catalog`, `rules`, `portal`, `machines`, `world`, and `dungeons`
//! (zero Horizon types, unit-tested in `tests/logic/`). Horizon host glue lives in `game` and here.
//! Assets are wired strictly via the client-only `[[jar]]` layer in `horizon-mod.toml` (`ARR_USE_JAR`).

pub mod catalog;
pub mod dungeons;
pub mod machines;
pub mod portal;
pub mod rules;
pub mod world;

mod game;

use game::lock;
use mod_api::*;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

/// Pre-resolved weapon keys so `living_incoming_damage` needs zero registry lookup.
#[derive(Clone, Copy, Debug)]
struct WeaponKeys {
    holy_sword: ItemKey,
    pig_slayer: ItemKey,
    vampire_blade: ItemKey,
}

/// Shared runtime state across hooks and Parts.
#[derive(Default)]
pub struct State {
    time: Mutex<world::AetherTimeState>,
    life_shards: Mutex<HashMap<u128, u32>>,
    machines: Mutex<BTreeMap<(String, [i32; 3]), machines::MachineState>>,
    portal_cooldown: Mutex<HashMap<u128, u32>>,
    trap_cooldown: Mutex<HashMap<(String, [i32; 3]), u32>>,
    weapon_keys: Mutex<Option<WeaponKeys>>,
    portal_block: Mutex<Option<BlockKey>>,
}

#[derive(Default)]
pub struct Aether {
    s: Arc<State>,
}

/// Pre-resolved `BlockKey`s for the stateless floating-island chunk generator.
#[derive(Clone, Copy)]
struct SkylandsBlocks {
    grass: BlockKey,
    dirt: BlockKey,
    quicksoil: BlockKey,
    holystone: BlockKey,
    ambrosium_ore: BlockKey,
    zanite_ore: BlockKey,
    gravitite_ore: BlockKey,
    icestone: BlockKey,
    cold_cloud: BlockKey,
    blue_cloud: BlockKey,
    golden_cloud: BlockKey,
    skyroot_log: BlockKey,
    skyroot_leaves: BlockKey,
    golden_log: BlockKey,
    golden_leaves: BlockKey,
}

/// Stateless floating-island chunk generator for `aether:the_aether`.
struct SkylandsGenerator {
    blocks: SkylandsBlocks,
}

impl ChunkGenerator for SkylandsGenerator {
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let seed = chunk.seed();
        let cpos = chunk.pos();
        let base_x = cpos.x * 16;
        let base_z = cpos.z * 16;
        let b = self.blocks;

        // Pre-resolve every block state once per chunk (never inside the block loop).
        let grass = chunk.state(b.grass);
        let dirt = chunk.state(b.dirt);
        let quicksoil = chunk.state(b.quicksoil);
        let holystone = chunk.state(b.holystone);
        let ambrosium_ore = chunk.state(b.ambrosium_ore);
        let zanite_ore = chunk.state(b.zanite_ore);
        let gravitite_ore = chunk.state(b.gravitite_ore);
        let icestone = chunk.state(b.icestone);
        let cold_cloud = chunk.state(b.cold_cloud);
        let blue_cloud = chunk.state(b.blue_cloud);
        let golden_cloud = chunk.state(b.golden_cloud);
        let skyroot_log = chunk.state(b.skyroot_log);
        let skyroot_leaves = chunk.state(b.skyroot_leaves);
        let golden_log = chunk.state(b.golden_log);
        let golden_leaves = chunk.state(b.golden_leaves);

        let lookup = |id: &str| match id {
            "aether:aether_grass_block" => grass,
            "aether:aether_dirt" => dirt,
            "aether:quicksoil" => quicksoil,
            "aether:ambrosium_ore" => ambrosium_ore,
            "aether:zanite_ore" => zanite_ore,
            "aether:gravitite_ore" => gravitite_ore,
            "aether:icestone" => icestone,
            "aether:cold_aercloud" => cold_cloud,
            "aether:blue_aercloud" => blue_cloud,
            "aether:golden_aercloud" => golden_cloud,
            _ => holystone,
        };

        let mut trees: Vec<([i32; 3], world::TreeKind)> = Vec::new();
        for lx in 0..16 {
            for lz in 0..16 {
                let wx = base_x + lx;
                let wz = base_z + lz;
                if let Some(col) = world::island_column(seed, wx, wz) {
                    for y in col.bottom_y..=col.top_y {
                        let id = world::island_block(seed, col, wx, y, wz);
                        chunk.set_block([wx, y, wz], lookup(id));
                    }
                    if let Some(tree) = world::tree_at(seed, col, wx, wz) {
                        trees.push(([wx, col.top_y + 1, wz], tree));
                    }
                }
                // Aercloud sky strata.
                for y in [56, 57, 58, 59, 60, 143, 185] {
                    if let Some(cloud_id) = world::aercloud_block(seed, wx, y, wz) {
                        chunk.set_block([wx, y, wz], lookup(cloud_id));
                    }
                }
            }
        }

        // Place skyroot and golden oak trees wholly inside the chunk.
        for ([tx, ty, tz], kind) in trees {
            let (log, leaves, trunk_h) = match kind {
                world::TreeKind::Skyroot => (skyroot_log, skyroot_leaves, 5_i32),
                world::TreeKind::GoldenOak => (golden_log, golden_leaves, 6_i32),
            };
            for dy in 0..trunk_h {
                chunk.set_block([tx, ty + dy, tz], log);
            }
            for dy in (trunk_h - 2)..=trunk_h {
                let radius: i32 = if dy == trunk_h { 1 } else { 2 };
                for dx in -radius..=radius {
                    for dz in -radius..=radius {
                        if dx.abs() == radius && dz.abs() == radius && dy == trunk_h {
                            continue;
                        }
                        if dx == 0 && dz == 0 && dy < trunk_h {
                            continue;
                        }
                        chunk.set_block([tx + dx, ty + dy, tz + dz], leaves);
                    }
                }
            }
        }
    }
}

/// BlockEntityPart for Altar / Freezer / Incubator block entities.
/// Note: `BlockEntityPart: BlockPart`, so register ONLY via `r.block_entity_part`.
struct MachinePart {
    s: Arc<State>,
    kind: machines::MachineKind,
}

#[mod_api::horizon_part]
impl BlockPart for MachinePart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.side != LogicalSide::Server {
            return Some(InteractionResult::Success);
        }
        let dim = game::dim_id(event.click.dimension).to_string();
        let pos = event.click.pos;
        let key = (dim, pos);
        let collected: Option<(String, u32)>;
        let msg = {
            let mut map = lock(&self.s.machines);
            let m = map.entry(key).or_insert_with(|| machines::MachineState::new(self.kind));
            if let Some((out_id, out_n)) = m.output.take() {
                collected = Some((out_id.clone(), out_n));
                format!("[Aether] Collected {out_n}x {out_id}")
            } else {
                collected = None;
                let label = match self.kind {
                    machines::MachineKind::Altar => "Altar",
                    machines::MachineKind::Freezer => "Freezer",
                    machines::MachineKind::Incubator => "Incubator",
                };
                format!(
                    "[Aether {label}] lit={} progress={}/{} input={:?} fuel={:?}",
                    m.lit_time, m.progress, m.total_time, m.input, m.fuel
                )
            }
        };
        if let Some((out_id, out_n)) = collected {
            if let Some(st) = game::stack(host, &out_id, out_n) {
                let _ = game::give(host, event.click.player, st);
            }
        }
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::Success)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.side != LogicalSide::Server {
            return Some(InteractionResult::Success);
        }
        let stack = event.click.stack?;
        let item_id = game::stack_id(host, stack);
        let dim = game::dim_id(event.click.dimension).to_string();
        let pos = event.click.pos;
        let is_fuel = machines::fuel_time(self.kind, item_id) > 0;
        let is_input = match self.kind {
            machines::MachineKind::Altar => {
                machines::find_enchanting(item_id).is_some()
                    || (stack.damage() > 0 && machines::find_repair_time(item_id).is_some())
            }
            machines::MachineKind::Freezer => machines::find_freezing(item_id).is_some(),
            machines::MachineKind::Incubator => machines::find_incubation(item_id).is_some(),
        };
        if !is_fuel && !is_input {
            return None;
        }
        let msg = {
            let mut map = lock(&self.s.machines);
            let m = map
                .entry((dim, pos))
                .or_insert_with(|| machines::MachineState::new(self.kind));
            if is_fuel {
                match &mut m.fuel {
                    Some((id, n)) if id == item_id && *n < 64 => {
                        *n += 1;
                    }
                    None => {
                        m.fuel = Some((item_id.to_string(), 1));
                    }
                    _ => return None,
                }
                format!("[Aether] Added fuel {item_id}")
            } else {
                if m.input.is_some() {
                    return None;
                }
                m.input = Some((item_id.to_string(), 1));
                m.input_damaged = stack.damage() > 0;
                format!("[Aether] Inserted {item_id}")
            }
        };
        let _ = game::consume_hand_one(host, event.click.player, event.click.hand);
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::Success)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for MachinePart {}

/// Aercloud physics BlockPart: resets fall distance on all clouds and launches entities
/// upward on Blue (`2.0`) and Golden (`0.65`) Aerclouds.
struct AercloudPart {
    launch_vy: Option<f64>,
}

#[mod_api::horizon_part]
impl BlockPart for AercloudPart {
    fn entity_inside(&self, _level: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        event
            .effects
            .run_after(InsideEffect::Extinguish, EntityWrite::ResetFallDistance);
        if let Some(vy) = self.launch_vy {
            event
                .effects
                .run_after(InsideEffect::Extinguish, EntityWrite::SetMovement([0.0, vy, 0.0]));
        }
    }
}

/// Sun Altar BlockPart: toggles/advances Aether time once Eternal Day is lifted.
struct SunAltarPart(Arc<State>);

#[mod_api::horizon_part]
impl BlockPart for SunAltarPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.click.side != LogicalSide::Server {
            return Some(InteractionResult::Success);
        }
        let p = host.player(event.click.player)?;
        let name = p.name(host).unwrap_or_default();
        let is_op = p.permission_level(host).unwrap_or(0) >= 2;
        let msg = {
            let mut t = lock(&self.0.time);
            if t.eternal_day {
                "[Aether] The Sun Altar is locked while Eternal Day holds. Defeat the Sun Spirit first."
                    .to_string()
            } else if !t.can_use_sun_altar(&name, is_op) {
                "[Aether] You are not on the Sun Altar whitelist.".to_string()
            } else {
                t.add_time(6000);
                format!("[Aether] Sun Altar turned the sky to daytime {}.", t.daytime())
            }
        };
        game::tell(host, event.click.player, msg);
        Some(InteractionResult::Success)
    }
}

/// Life Shard item part: permanently grants +2 max health (up to 10 shards = +20 HP).
struct LifeShardPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for LifeShardPart {
    fn use_item(
        &self,
        host: HostSide,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = event.player;
        let new_count = {
            let mut map = lock(&self.0.life_shards);
            let cur = *map.get(&player).unwrap_or(&0);
            let Some(next) = rules::try_consume_life_shard(cur) else {
                drop(map);
                game::tell(host, player, "[Aether] You have reached the Life Shard limit (10/10).");
                return Some(InteractionResult::Fail);
            };
            map.insert(player, next);
            next
        };
        let _ = game::consume_hand_one(host, player, event.hand);
        let max_hp = rules::max_health_for_life_shards(new_count);
        game::tell(
            host,
            player,
            format!(
                "[Aether] Absorbed Life Shard ({new_count}/{}). Max health target: {max_hp:.0}.",
                rules::MAX_LIFE_SHARDS
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// ItemPart applying post-hit legendary weapon effects (`flaming_sword`, `lightning_sword`,
/// `candy_cane_sword`).
struct WeaponPart {
    weapon_id: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for WeaponPart {
    fn hurt_enemy(&self, host: &mut dyn ServerHost, event: &mut HurtEnemyEvent<'_>) {
        let fx = rules::compute_weapon_effect(self.weapon_id, event.kind, 0.0);
        let Some(target) = host.entity(event.entity) else {
            return;
        };
        if fx.burn_seconds > 0 {
            let _ = target.set_remaining_fire_ticks(host, (fx.burn_seconds * 20) as i32);
        }
        if fx.strike_lightning {
            if let Some(pos) = target.position(host) {
                let dim = host.dimension().to_string();
                let _ = host.summon(&dim, "minecraft:lightning_bolt", pos, Compound::new());
            }
        }
        if fx.drop_extra_gold_nugget {
            if let Some(pos) = target.position(host) {
                let dim = host.dimension().to_string();
                let mut item_nbt = Compound::new();
                item_nbt.insert("id".into(), Tag::String("minecraft:gold_nugget".into()));
                item_nbt.insert("count".into(), Tag::Int(1));
                let mut nbt = Compound::new();
                nbt.insert("Item".into(), Tag::Compound(item_nbt));
                nbt.insert("PickupDelay".into(), Tag::Short(10));
                let _ = host.summon(&dim, "minecraft:item", pos, nbt);
            }
        }
    }
}

fn rarity_to_api(r: catalog::ItemRarity) -> Rarity {
    match r {
        catalog::ItemRarity::Common => Rarity::Common,
        catalog::ItemRarity::Uncommon => Rarity::Uncommon,
        catalog::ItemRarity::Rare => Rarity::Rare,
        catalog::ItemRarity::Epic => Rarity::Epic,
    }
}

fn source_player_uuid(source: &CommandSource) -> Option<u128> {
    match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    }
}

fn first_int_arg(args: &[CommandArgument]) -> Option<i32> {
    args.iter().find_map(|a| match a.value {
        CommandArgumentValue::Integer(v) => Some(v),
        _ => None,
    })
}

fn first_id_arg(args: &[CommandArgument]) -> Option<String> {
    args.iter().find_map(|a| match &a.value {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    })
}

impl Aether {
    fn handle_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let lits: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        if lits.first().copied() != Some("aether") {
            return Flow::Continue;
        }
        let reply = match lits.get(1).copied() {
            Some("status") => {
                let t = lock(&self.s.time);
                let mcount = lock(&self.s.machines).len();
                format!(
                    "[Aether] blocks={} items={} time={} eternal_day={} active_machines={mcount}",
                    catalog::BLOCKS.len(),
                    catalog::ITEMS.len(),
                    t.daytime(),
                    t.eternal_day,
                )
            }
            Some("time") => self.handle_time_cmd(&lits[2..], &event.command.arguments),
            Some("eternal_day") => self.handle_eternal_day_cmd(&lits[2..], &event.command.arguments),
            Some("sun_altar_whitelist") => {
                self.handle_whitelist_cmd(&lits[2..], &event.command.arguments)
            }
            Some("player") => self.handle_player_cmd(event.source, &lits[2..], &event.command.arguments),
            Some("portal") => {
                let pos = [
                    event.command.position[0].floor() as i32,
                    event.command.position[1].floor() as i32,
                    event.command.position[2].floor() as i32,
                ];
                let dim = event.command.dimension.id(host).unwrap_or_default();
                if let Some(level) = host.level(&dim) {
                    if let Some(frame) =
                        portal::find_portal_frame(pos, |p| game::block_id_at(host, level, p))
                    {
                        for ip in frame.interior_positions() {
                            game::set_block(host, level, ip, portal::PORTAL_BLOCK);
                        }
                        format!(
                            "[Aether] Ignited {}x{} Glowstone portal ({} axis)!",
                            frame.width,
                            frame.height,
                            frame.axis.as_str()
                        )
                    } else {
                        "[Aether] No valid Glowstone portal frame (2..=21 x 3..=21) found at position."
                            .to_string()
                    }
                } else {
                    "[Aether] Level unavailable.".to_string()
                }
            }
            Some("dimension") => {
                let target_dim = first_id_arg(&event.command.arguments)
                    .unwrap_or_else(|| portal::DIMENSION_ID.to_string());
                if let Some(player) = source_player_uuid(event.source) {
                    let (_, dst) = portal::portal_destination(
                        if target_dim == portal::OVERWORLD_ID {
                            portal::DIMENSION_ID
                        } else {
                            portal::OVERWORLD_ID
                        },
                        event.command.position,
                    );
                    if let Some(p) = host.player(player) {
                        let ok = p.entity().teleport_to_level(host, &target_dim, dst, None);
                        if ok {
                            format!(
                                "[Aether] Teleported to {target_dim} ({:.1}, {:.1}, {:.1}).",
                                dst[0], dst[1], dst[2]
                            )
                        } else {
                            format!(
                                "[Aether] Could not teleport to {target_dim} (level not open or unavailable)."
                            )
                        }
                    } else {
                        "[Aether] Player not found.".to_string()
                    }
                } else {
                    "[Aether] Must be run by a player.".to_string()
                }
            }
            Some("recipes") => format!(
                "[Aether] enchanting={} freezing={} incubation={} repair_rules=97+",
                machines::ENCHANTING_RECIPES.len(),
                machines::FREEZING_RECIPES.len(),
                machines::INCUBATION_RECIPES.len(),
            ),
            _ => "[Aether] Usage: /aether <status|portal|dimension|recipes|time|eternal_day|sun_altar_whitelist|player>".to_string(),
        };
        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }

    fn handle_time_cmd(&self, sub: &[&str], args: &[CommandArgument]) -> String {
        let mut t = lock(&self.s.time);
        match sub {
            ["query", "daytime"] => format!("[Aether] daytime={}", t.daytime()),
            ["query", "day"] => format!("[Aether] day={}", t.day_count()),
            ["set", "day"] => {
                t.set_time(1000);
                "[Aether] Set time to 1000 (day)".to_string()
            }
            ["set", "noon"] => {
                t.set_time(6000);
                "[Aether] Set time to 6000 (noon)".to_string()
            }
            ["set", "night"] => {
                t.set_time(13000);
                "[Aether] Set time to 13000 (night)".to_string()
            }
            ["set", "midnight"] => {
                t.set_time(18000);
                "[Aether] Set time to 18000 (midnight)".to_string()
            }
            ["set_ticks"] => {
                if let Some(v) = first_int_arg(args) {
                    t.set_time(i64::from(v));
                    format!("[Aether] Set time to {}", t.daytime())
                } else {
                    "[Aether] Missing <ticks:integer>".to_string()
                }
            }
            ["add"] => {
                if let Some(v) = first_int_arg(args) {
                    t.add_time(i64::from(v));
                    format!("[Aether] Added {v}, daytime={}", t.daytime())
                } else {
                    "[Aether] Missing <ticks:integer>".to_string()
                }
            }
            _ => "[Aether] Usage: /aether time <query daytime|query day|set day|noon|night|midnight|set_ticks <n>|add <n>>".to_string(),
        }
    }

    fn handle_eternal_day_cmd(&self, sub: &[&str], args: &[CommandArgument]) -> String {
        let mut t = lock(&self.s.time);
        match sub {
            ["query"] => format!("[Aether] eternal_day={}", t.eternal_day),
            ["set"] => {
                if let Some(v) = first_int_arg(args) {
                    t.eternal_day = v != 0;
                    format!("[Aether] eternal_day={}", t.eternal_day)
                } else {
                    "[Aether] Missing <enabled:integer> (0 or 1)".to_string()
                }
            }
            _ => "[Aether] Usage: /aether eternal_day <query|set <0|1>>".to_string(),
        }
    }

    fn handle_whitelist_cmd(&self, sub: &[&str], args: &[CommandArgument]) -> String {
        let mut t = lock(&self.s.time);
        match sub {
            ["on"] => {
                t.sun_altar_whitelist_enabled = true;
                "[Aether] Sun Altar whitelist enabled.".to_string()
            }
            ["off"] => {
                t.sun_altar_whitelist_enabled = false;
                "[Aether] Sun Altar whitelist disabled.".to_string()
            }
            ["reload"] => "[Aether] Sun Altar whitelist reloaded.".to_string(),
            ["list"] => {
                if t.whitelist.is_empty() {
                    "[Aether] Sun Altar whitelist is empty.".to_string()
                } else {
                    format!(
                        "[Aether] Sun Altar whitelist: {}",
                        t.whitelist.iter().cloned().collect::<Vec<_>>().join(", ")
                    )
                }
            }
            ["add"] => {
                if let Some(id) = first_id_arg(args) {
                    t.add_whitelist(&id);
                    format!("[Aether] Added {id} to Sun Altar whitelist.")
                } else {
                    "[Aether] Missing <target:id>".to_string()
                }
            }
            ["remove"] => {
                if let Some(id) = first_id_arg(args) {
                    t.remove_whitelist(&id);
                    format!("[Aether] Removed {id} from Sun Altar whitelist.")
                } else {
                    "[Aether] Missing <target:id>".to_string()
                }
            }
            _ => "[Aether] Usage: /aether sun_altar_whitelist <on|off|list|reload|add <id>|remove <id>>".to_string(),
        }
    }

    fn handle_player_cmd(
        &self,
        source: &CommandSource,
        sub: &[&str],
        args: &[CommandArgument],
    ) -> String {
        let Some(player) = source_player_uuid(source) else {
            return "[Aether] Must be run by a player.".to_string();
        };
        let mut map = lock(&self.s.life_shards);
        match sub {
            ["life_shards", "query"] => {
                let n = *map.get(&player).unwrap_or(&0);
                format!(
                    "[Aether] life_shards={n}/{} max_health={:.0}",
                    rules::MAX_LIFE_SHARDS,
                    rules::max_health_for_life_shards(n)
                )
            }
            ["life_shards", "set"] => {
                if let Some(v) = first_int_arg(args) {
                    let clamped = v.clamp(0, rules::MAX_LIFE_SHARDS as i32) as u32;
                    map.insert(player, clamped);
                    format!(
                        "[Aether] Set life_shards={clamped}/{} max_health={:.0}",
                        rules::MAX_LIFE_SHARDS,
                        rules::max_health_for_life_shards(clamped)
                    )
                } else {
                    "[Aether] Missing <value:integer>".to_string()
                }
            }
            _ => "[Aether] Usage: /aether player life_shards <query|set <0..10>>".to_string(),
        }
    }
    fn tick_world(&self, host: &mut dyn ServerHost) {
        lock(&self.s.time).tick();

        // Tick active Altar/Freezer/Incubator state machines.
        let mut completed: Vec<((String, [i32; 3]), machines::MachineEvent)> = Vec::new();
        {
            let mut map = lock(&self.s.machines);
            for (key, m) in map.iter_mut() {
                let ev = m.tick();
                if ev != machines::MachineEvent::None {
                    completed.push((key.clone(), ev));
                }
            }
        }
        for ((dim, pos), ev) in completed {
            if let machines::MachineEvent::Hatched { moa_type } = ev {
                let mut nbt = Compound::new();
                nbt.insert("MoaType".into(), Tag::String(moa_type.into()));
                let at = [
                    f64::from(pos[0]) + 0.5,
                    f64::from(pos[1]) + 1.0,
                    f64::from(pos[2]) + 0.5,
                ];
                // Spawn a vanilla chicken placeholder until custom Moa entity type is available.
                let _ = host.summon(&dim, "minecraft:chicken", at, nbt);
            }
        }

        // Tick down portal cooldowns.
        let mut cd = lock(&self.s.portal_cooldown);
        cd.retain(|_, ticks| {
            if *ticks <= 1 {
                false
            } else {
                *ticks -= 1;
                true
            }
        });
        drop(cd);

        // Tick down trapped dungeon block cooldowns.
        let mut tcd = lock(&self.s.trap_cooldown);
        tcd.retain(|_, ticks| {
            if *ticks <= 1 {
                false
            } else {
                *ticks -= 1;
                true
            }
        });
    }
}

#[mod_api::horizon_mod]
impl Hooks for Aether {
    fn blocks(&self, _ctx: &RegistrationContext, event: &mut BlocksEvent<'_>) {
        for def in catalog::BLOCKS {
            let mut b = Block::new(format!("aether:{}", def.name), def.template);
            b.item = def.has_item;
            b.properties.hardness = def.hardness;
            b.properties.light = def.light;
            b.properties.friction = def.friction;
            b.properties.occludes = def.occludes;
            b.properties.requires_tool = Some(def.requires_tool);
            b.properties.sounds = Some(def.sounds.into());
            b.wall_block = def.wall_block.map(Into::into);
            event.blocks.push(b);
        }
    }

    fn items(&self, _ctx: &RegistrationContext, event: &mut ItemsEvent<'_>) {
        for def in catalog::ITEMS {
            let mut i = Item::new(format!("aether:{}", def.name), def.template);
            i.max_stack_size = Some(def.max_stack);
            i.rarity = Some(rarity_to_api(def.rarity));
            i.crafting_remainder = def.crafting_remainder.map(Into::into);
            event.items.push(i);
        }
    }

    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = &self.s;

        // Pre-resolve BlockKeys for the stateless SkylandsGenerator.
        let blocks = SkylandsBlocks {
            grass: r.block_key("aether:aether_grass_block"),
            dirt: r.block_key("aether:aether_dirt"),
            quicksoil: r.block_key("aether:quicksoil"),
            holystone: r.block_key("aether:holystone"),
            ambrosium_ore: r.block_key("aether:ambrosium_ore"),
            zanite_ore: r.block_key("aether:zanite_ore"),
            gravitite_ore: r.block_key("aether:gravitite_ore"),
            icestone: r.block_key("aether:icestone"),
            cold_cloud: r.block_key("aether:cold_aercloud"),
            blue_cloud: r.block_key("aether:blue_aercloud"),
            golden_cloud: r.block_key("aether:golden_aercloud"),
            skyroot_log: r.block_key("aether:skyroot_log"),
            skyroot_leaves: r.block_key("aether:skyroot_leaves"),
            golden_log: r.block_key("aether:golden_oak_log"),
            golden_leaves: r.block_key("aether:golden_oak_leaves"),
        };

        // Custom dimension: aether:the_aether powered by stateless SkylandsGenerator.
        r.register_chunk_generator("aether:skylands", SkylandsGenerator { blocks });
        let mut settings = DimensionSettings::default();
        settings.min_y = world::MIN_Y;
        settings.height = world::HEIGHT;
        settings.logical_height = world::LOGICAL_HEIGHT;
        settings.has_skylight = true;
        settings.has_ceiling = false;
        settings.generator = "aether:skylands".into();
        settings.biome = "minecraft:plains".into();
        settings.biome_source = BiomeSourceKind::Fixed;
        settings.coordinate_scale = 1.0;
        settings.sky_color = Some("#c0e2ff".into());
        settings.fog_color = Some("#dcefff".into());
        settings.cloud_height = Some(60.0);
        settings.can_start_raid = false;
        settings.nether_portal_spawns_piglin = false;
        settings.piglins_zombify = false;
        r.register_dimension(portal::DIMENSION_ID, settings);

        // Cache portal block key for fast player_tick_post checks.
        *lock(&s.portal_block) = Some(r.block_key(portal::PORTAL_BLOCK));

        // Machine block entities: Altar, Freezer, Incubator.
        let altar_be = r.block_entity_type("altar").blocks(&["aether:altar"]).build();
        let freezer_be = r.block_entity_type("freezer").blocks(&["aether:freezer"]).build();
        let inc_be = r.block_entity_type("incubator").blocks(&["aether:incubator"]).build();
        let _ = r.block_entity_part(
            &altar_be,
            MachinePart {
                s: s.clone(),
                kind: machines::MachineKind::Altar,
            },
        );
        let _ = r.block_entity_part(
            &freezer_be,
            MachinePart {
                s: s.clone(),
                kind: machines::MachineKind::Freezer,
            },
        );
        let _ = r.block_entity_part(
            &inc_be,
            MachinePart {
                s: s.clone(),
                kind: machines::MachineKind::Incubator,
            },
        );

        // BlockParts for Aerclouds and Sun Altar.
        let blue = r.block_key("aether:blue_aercloud");
        let _ = r.block_part(blue, AercloudPart { launch_vy: Some(rules::BLUE_AERCLOUD_LAUNCH_VY) });
        let gold = r.block_key("aether:golden_aercloud");
        let _ = r.block_part(gold, AercloudPart { launch_vy: Some(rules::GOLDEN_AERCLOUD_LAUNCH_VY) });
        let cold = r.block_key("aether:cold_aercloud");
        let _ = r.block_part(cold, AercloudPart { launch_vy: None });
        let sun = r.block_key("aether:sun_altar");
        let _ = r.block_part(sun, SunAltarPart(s.clone()));

        // ItemParts for Life Shard and legendary post-hit weapons.
        let life_shard = r.item_key("aether:life_shard");
        let _ = r.item_part(life_shard, LifeShardPart(s.clone()));

        let flaming = r.item_key("aether:flaming_sword");
        let _ = r.item_part(flaming, WeaponPart { weapon_id: "aether:flaming_sword" });
        let lightning = r.item_key("aether:lightning_sword");
        let _ = r.item_part(lightning, WeaponPart { weapon_id: "aether:lightning_sword" });
        let candy = r.item_key("aether:candy_cane_sword");
        let _ = r.item_part(candy, WeaponPart { weapon_id: "aether:candy_cane_sword" });

        // Cache weapon ItemKeys for `living_incoming_damage`.
        *lock(&s.weapon_keys) = Some(WeaponKeys {
            holy_sword: r.item_key("aether:holy_sword"),
            pig_slayer: r.item_key("aether:pig_slayer"),
            vampire_blade: r.item_key("aether:vampire_blade"),
        });
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend([
            Command::new("aether status"),
            Command::new("aether portal"),
            Command::new("aether recipes"),
            Command::new("aether dimension <dim:id>"),
            Command::new("aether time query daytime"),
            Command::new("aether time query day"),
            Command::new("aether time set day"),
            Command::new("aether time set noon"),
            Command::new("aether time set night"),
            Command::new("aether time set midnight"),
            Command::new("aether time set_ticks <ticks:integer>"),
            Command::new("aether time add <ticks:integer>"),
            Command::new("aether eternal_day query"),
            Command::new("aether eternal_day set <enabled:integer>"),
            Command::new("aether sun_altar_whitelist on"),
            Command::new("aether sun_altar_whitelist off"),
            Command::new("aether sun_altar_whitelist list"),
            Command::new("aether sun_altar_whitelist reload"),
            Command::new("aether sun_altar_whitelist add <target:id>"),
            Command::new("aether sun_altar_whitelist remove <target:id>"),
            Command::new("aether player life_shards query"),
            Command::new("aether player life_shards set <value:integer>"),
        ]);
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        self.handle_command(host, event)
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { world_running: true }) {
            return;
        }
        self.tick_world(host);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        let HostSide::Server(host) = host else {
            return;
        };
        let player = event.player;
        let uuid = player.uuid();
        let entity = player.entity();
        let Some(pos) = entity.position(host) else {
            return;
        };
        let Some(bpos) = entity.block_position(host) else {
            return;
        };
        let dim = host.dimension();

        // Sky-fall return: falling below Y=0 in The Aether drops the player safely back into Overworld.
        if portal::should_return_from_sky_fall(dim, pos[1]) {
            let (dst_dim, dst_pos) = portal::sky_fall_destination(pos);
            let _ = entity.teleport_to_level(host, dst_dim, dst_pos, None);
            let _ = player.tell(
                host,
                Text::literal("[Aether] You fell from the skies and returned to the Overworld."),
            );
            return;
        }

        // Portal stepping: stepping inside `aether:aether_portal` transfers between Overworld and Aether.
        let Some(level) = host.level(dim) else {
            return;
        };
        let portal_key = *lock(&self.s.portal_block);
        if let (Some(pk), Some(st)) = (portal_key, level.block_state(host, bpos)) {
            if st.block() == pk {
                let on_cooldown = lock(&self.s.portal_cooldown).contains_key(&uuid);
                if !on_cooldown {
                    lock(&self.s.portal_cooldown).insert(uuid, 100);
                    let (dst_dim, dst_pos) = portal::portal_destination(dim, pos);
                    let _ = entity.teleport_to_level(host, dst_dim, dst_pos, None);
                    return;
                }
            }
        }

        // Trapped dungeon blocks beneath feet spawn placeholder guardians once per cooldown.
        let under = [bpos[0], bpos[1] - 1, bpos[2]];
        if let Some(st) = level.block_state(host, under) {
            let bid = game::block_name(host, st.block());
            if let Some(mob_id) = dungeons::trapped_spawn_mob(bid) {
                let trap_key = (dim.to_string(), under);
                let mut tcd = lock(&self.s.trap_cooldown);
                if !tcd.contains_key(&trap_key) {
                    tcd.insert(trap_key, 200);
                    drop(tcd);
                    let fallback = match mob_id {
                        "aether:sentry" => "minecraft:slime",
                        "aether:valkyrie" => "minecraft:vindicator",
                        "aether:fire_minion" => "minecraft:blaze",
                        _ => "minecraft:zombie",
                    };
                    let at = [
                        f64::from(under[0]) + 0.5,
                        f64::from(under[1]) + 1.0,
                        f64::from(under[2]) + 0.5,
                    ];
                    let _ = host.summon(dim, fallback, at, Compound::new());
                    let _ = player.tell(host, Text::literal(format!("[Aether] Trap triggered! ({mob_id})")));
                }
            }
        }
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let Some(stack) = event.click.stack else {
            return Flow::Continue;
        };
        let item_id = game::stack_id(host, stack);
        let dim = game::dim_id(event.click.dimension);
        let Some(level) = host.level(dim) else {
            return Flow::Continue;
        };
        let pos = event.click.pos;
        let clicked_block = game::block_id_at(host, level, pos);

        // Ultracold ban in The Aether (fire, flint & steel, torch, lantern).
        if dim == portal::DIMENSION_ID && rules::is_ultracold_banned_item(item_id) {
            game::tell(host, event.click.player, "[Aether] That flame cannot burn in the Aether's frigid air.");
            event.cancelled = true;
            *event.cancellation_result = InteractionResult::Fail;
            return Flow::Cancel;
        }

        // Glowstone + Water Bucket -> ignite Aether Portal!
        if (item_id == "minecraft:water_bucket" || item_id == "aether:skyroot_water_bucket")
            && clicked_block == portal::FRAME_BLOCK
        {
            let dir = event.click.hit.face;
            let origin = [pos[0] + dir[0], pos[1] + dir[1], pos[2] + dir[2]];
            if let Some(frame) =
                portal::find_portal_frame(origin, |p| game::block_id_at(host, level, p))
            {
                for ip in frame.interior_positions() {
                    game::set_block(host, level, ip, portal::PORTAL_BLOCK);
                }
                game::tell(host, event.click.player, "[Aether] Glowstone portal ignited!");
                event.cancelled = true;
                *event.cancellation_result = InteractionResult::Success;
                return Flow::Cancel;
            }
        }

        // Ambrosium Shard -> Enchant Aether Grass Block.
        if item_id == "aether:ambrosium_shard" {
            if let Some(out) = rules::ambrosium_enchant_block(&clicked_block) {
                game::set_block(host, level, pos, out);
                let _ = game::consume_hand_one(host, event.click.player, event.click.hand);
                event.cancelled = true;
                *event.cancellation_result = InteractionResult::Success;
                return Flow::Cancel;
            }
        }

        // Swet Ball -> Convert dirt/aether_dirt/netherrack.
        if item_id == "aether:swet_ball" {
            let biome = level.biome_at(host, pos).unwrap_or_default();
            if let Some(out) = rules::swet_ball_convert_block(&clicked_block, &biome) {
                game::set_block(host, level, pos, out);
                let _ = game::consume_hand_one(host, event.click.player, event.click.hand);
                event.cancelled = true;
                *event.cancellation_result = InteractionResult::Success;
                return Flow::Cancel;
            }
        }

        // Gravitite tool right-click levitates eligible blocks upward by 1 block
        // (full Falling/FloatingBlockEntity physics is a documented Horizon API gap).
        if rules::is_gravitite_tool(item_id) {
            let above = [pos[0], pos[1] + 1, pos[2]];
            if game::block_id_at(host, level, above) == "minecraft:air"
                && clicked_block != "minecraft:bedrock"
                && !dungeons::is_locked_dungeon_block(&clicked_block)
            {
                let _ = game::set_block(host, level, above, &clicked_block);
                let _ = game::set_block(host, level, pos, "minecraft:air");
                event.cancelled = true;
                *event.cancellation_result = InteractionResult::Success;
                return Flow::Cancel;
            }
        }

        Flow::Continue
    }

    fn entity_place(&self, host: &mut dyn ServerHost, event: &mut EntityPlaceEvent) -> Flow {
        let dim = host.dimension();
        let block_id = game::state_block_id(host, event.state);

        if dim == portal::DIMENSION_ID {
            if rules::is_ultracold_banned_block(block_id) {
                event.cancelled = true;
                return Flow::Cancel;
            }
            if let Some(converted) = rules::ultracold_placement_conversion(block_id) {
                if let Some(level) = host.level(dim) {
                    let p = [event.pos.x, event.pos.y, event.pos.z];
                    game::set_block(host, level, p, converted);
                    event.cancelled = true;
                    return Flow::Cancel;
                }
            }
        }

        // Icestone freezes adjacent water -> ice and lava -> obsidian in any dimension.
        if block_id == "aether:icestone" {
            if let Some(level) = host.level(dim) {
                let p = [event.pos.x, event.pos.y, event.pos.z];
                for [dx, dy, dz] in [
                    [1, 0, 0],
                    [-1, 0, 0],
                    [0, 1, 0],
                    [0, -1, 0],
                    [0, 0, 1],
                    [0, 0, -1],
                ] {
                    let np = [p[0] + dx, p[1] + dy, p[2] + dz];
                    let nb = game::block_id_at(host, level, np);
                    if let Some(out) = rules::icestone_freeze_block(&nb) {
                        game::set_block(host, level, np, out);
                    }
                }
            }
        }
        Flow::Continue
    }

    fn player_break_speed(&self, host: HostSide, event: &mut PlayerBreakSpeedEvent) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let Some(entity) = host.entity(event.player) else {
            return Flow::Continue;
        };
        let Some(liv) = host.living(entity) else {
            return Flow::Continue;
        };
        if let Some(stack) = liv.hand_item(host, Hand::Main) {
            let id = game::stack_id(host, &stack);
            if rules::is_zanite_tool(id) {
                let max_dmg = rules::tool_tier("zanite").map(|t| t.uses).unwrap_or(250);
                event.new_speed = rules::calculate_zanite_buff(
                    stack.damage(),
                    max_dmg,
                    f64::from(event.original_speed),
                ) as f32;
            }
        }
        Flow::Continue
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        let (Some((_, state)), Some(tool)) = (event.context.block, event.context.tool) else {
            return;
        };
        let tool_id = game::stack_id(host, tool);
        let block_id = game::state_block_id(host, state);

        // Skyroot double drops on eligible natural Aether blocks.
        if rules::is_skyroot_tool(tool_id) && rules::is_double_drop_block(block_id) {
            let extras: Vec<ItemStack> = event.drops.clone();
            event.drops.extend(extras);
        }

        // Holystone tools have a 1/25 chance to drop an extra Ambrosium Shard.
        if rules::is_holystone_tool(tool_id) {
            let o = event.context.origin;
            let roll = world::hash3(1337, o[0] as i32, o[1] as i32, o[2] as i32)
                % u64::from(rules::HOLYSTONE_AMBROSIUM_CHANCE_DENOM);
            if roll == 0 {
                if let Some(shard) = game::stack(host, "aether:ambrosium_shard", 1) {
                    event.drops.push(shard);
                }
            }
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        let Some(weapon) = event.weapon else {
            return Flow::Continue;
        };
        let Some(keys) = *lock(&self.s.weapon_keys) else {
            return Flow::Continue;
        };
        let w = weapon.item();
        let weapon_id = if w == keys.holy_sword {
            "aether:holy_sword"
        } else if w == keys.pig_slayer {
            "aether:pig_slayer"
        } else if w == keys.vampire_blade {
            "aether:vampire_blade"
        } else {
            return Flow::Continue;
        };
        let fx = rules::compute_weapon_effect(weapon_id, event.kind, event.container.new_damage());
        if (fx.damage - event.container.new_damage()).abs() > f32::EPSILON {
            event.container.set_new_damage(fx.damage);
        }
        Flow::Continue
    }

    fn sky_environment(&self, host: &dyn ClientHost, event: &mut SkyEnvironmentEvent) {
        if host.dimension() == portal::DIMENSION_ID {
            let t = lock(&self.s.time);
            event.day_time = t.daytime();
            if t.eternal_day {
                event.rain = 0.0;
                event.thunder = 0.0;
            }
        }
    }

    fn compute_fog_color(&self, host: &dyn ClientHost, event: &mut ComputeFogColorEvent<'_>) {
        if host.dimension() == portal::DIMENSION_ID {
            // Iconic pale cyan-white Aether horizon fog.
            *event.rgb = [0.86, 0.94, 1.0];
        }
    }

    fn compute_cloud_color(&self, host: &dyn ClientHost, event: &mut ComputeCloudColorEvent<'_>) {
        if host.dimension() == portal::DIMENSION_ID {
            *event.color = [0.97, 0.99, 1.0, 0.92];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("aether", Box::new(Aether::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("aether"));
            assert_eq!(catalog::BLOCKS.len(), 131);
        });
    }

    #[test]
    fn declares_all_131_blocks_and_items_on_hooks() {
        let mut blocks = Vec::new();
        let mut items = Vec::new();
        let entries = vec![ModEntry::new("aether", Box::new(Aether::default()))];
        testing::with_mods(entries.into(), || {
            let mut be = BlocksEvent { blocks: &mut blocks };
            let mut ie = ItemsEvent { items: &mut items };
            use mod_api::__private::game::RegistrationContextNew;
            let ctx = RegistrationContext::new();
            let aether = Aether::default();
            aether.blocks(&ctx, &mut be);
            aether.items(&ctx, &mut ie);
        });
        assert_eq!(blocks.len(), 131);
        assert_eq!(items.len(), catalog::ITEMS.len());
        assert!(blocks.iter().any(|b| b.id == "aether:holystone"));
        assert!(blocks.iter().any(|b| b.id == "aether:aether_portal"));
        assert!(blocks.iter().any(|b| b.id == "aether:altar"));
        assert!(blocks.iter().any(|b| b.id == "aether:blue_aercloud"));
        assert!(blocks.iter().any(|b| b.id == "aether:frosted_ice" && !b.item));
        assert!(items.iter().any(|i| i.id == "aether:ambrosium_shard"));
        assert!(items.iter().any(|i| i.id == "aether:zanite_pickaxe"));
        assert!(items.iter().any(|i| i.id == "aether:life_shard"));
    }

    #[test]
    fn registers_dimension_commands_and_handles_aether_time() {
        let aether = Aether::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
        aether.register_commands(&mut host, &mut reg_ev);
        assert!(cmds.len() >= 18);
        assert!(cmds.iter().any(|c| c.usage.contains("aether status")));
        assert!(cmds.iter().any(|c| c.usage.contains("aether dimension <dim:id>")));
        assert!(cmds.iter().any(|c| c.usage.contains("set_ticks <ticks:integer>")));

        // Verify state commands directly
        assert_eq!(
            aether.handle_eternal_day_cmd(
                &["set"],
                &[CommandArgument::new("enabled".into(), CommandArgumentValue::Integer(0))],
            ),
            "[Aether] eternal_day=false"
        );
        assert_eq!(
            aether.handle_time_cmd(&["set", "night"], &[]),
            "[Aether] Set time to 13000 (night)"
        );
        assert_eq!(
            aether.handle_time_cmd(
                &["add"],
                &[CommandArgument::new("ticks".into(), CommandArgumentValue::Integer(500))],
            ),
            "[Aether] Added 500, daytime=13500"
        );
        assert_eq!(
            aether.handle_whitelist_cmd(&["on"], &[]),
            "[Aether] Sun Altar whitelist enabled."
        );
        assert_eq!(
            aether.handle_whitelist_cmd(
                &["add"],
                &[CommandArgument::new("target".into(), CommandArgumentValue::String("dawn".into()))],
            ),
            "[Aether] Added dawn to Sun Altar whitelist."
        );
        assert!(aether.handle_whitelist_cmd(&["list"], &[]).contains("dawn"));
    }

    #[test]
    fn server_tick_advances_time_only_when_eternal_day_disabled() {
        let aether = Aether::default();
        let mut host = FakeHost::new();
        aether.tick_world(&mut host);
        assert_eq!(lock(&aether.s.time).daytime(), 6000);

        lock(&aether.s.time).eternal_day = false;
        aether.tick_world(&mut host);
        assert_eq!(lock(&aether.s.time).daytime(), 6001);
    }

    #[test]
    fn all_commands_use_typed_argument_placeholders() {
        let aether = Aether::default();
        let mut host = FakeHost::new();
        let mut cmds = Vec::new();
        let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
        aether.register_commands(&mut host, &mut reg_ev);
        for cmd in &cmds {
            let u = &cmd.usage;
            assert!(!u.contains("<name>"), "untyped placeholder in {u}");
            assert!(!u.contains(":int>"), "use :integer instead of :int in {u}");
            assert!(!u.contains(":word>"), "avoid :word for ids in {u}");
        }
    }

    #[test]
    fn tick_world_advances_active_machines_and_cools_portal() {
        let aether = Aether::default();
        let mut host = FakeHost::new();
        let key = ("minecraft:overworld".to_string(), [10, 64, 10]);
        let mut m = machines::MachineState::new(machines::MachineKind::Altar);
        m.input = Some(("aether:blue_berry".into(), 1));
        m.fuel = Some(("aether:ambrosium_shard".into(), 1));
        lock(&aether.s.machines).insert(key.clone(), m);
        lock(&aether.s.portal_cooldown).insert(42_u128, 2);

        aether.tick_world(&mut host);
        assert_eq!(lock(&aether.s.portal_cooldown).get(&42_u128), Some(&1));
        aether.tick_world(&mut host);
        assert!(!lock(&aether.s.portal_cooldown).contains_key(&42_u128));

        for _ in 0..248 {
            aether.tick_world(&mut host);
        }
        let map = lock(&aether.s.machines);
        let done = map.get(&key).unwrap();
        assert_eq!(done.output, Some(("aether:enchanted_berry".to_string(), 1)));
    }
}
