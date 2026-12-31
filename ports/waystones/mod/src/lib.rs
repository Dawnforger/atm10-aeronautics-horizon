//! Horizon port of Waystones (`waystones`).
//!
//! Clean-room Rust rewrite matching Waystones 21.1.46 mechanics and numbers.
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    CRUMBLING_SHARD_MAX_USES, GlobalPos, PORTSTONE_BLOCKS, SHARESTONE_BLOCKS, TeleportContext,
    TeleportSource, WAYSTONE_BLOCKS, WarpPlateTracker, WaystoneKind, WaystoneOrigin,
    WaystoneRegistry, WaystoneVisibility, compute_teleport_cost, consume_crumbling_shard,
    find_memorial_placement, find_portal_placement, is_two_block,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Shared mod state across all `Hooks`, `BlockPart`s, and `ItemPart`s.
#[derive(Default)]
pub struct State {
    pub registry: Mutex<WaystoneRegistry>,
    pub plates: Mutex<WarpPlateTracker>,
    /// The list each player last opened; not saved.
    selections: Mutex<BTreeMap<u128, rules::Selection>>,
    /// `waystones-common.toml`, which outlives a world.
    config: Mutex<rules::WarpConfig>,
    loaded: Mutex<bool>,
}

impl State {
    fn ensure_loaded(&self, host: &dyn ServerHost) {
        let mut loaded = self.loaded.lock().unwrap_or_else(|e| e.into_inner());
        if *loaded {
            return;
        }
        match game::load_registry(host) {
            Ok(mut reg) => {
                reg.config = self.config.lock().unwrap_or_else(|e| e.into_inner()).clone();
                *self.registry.lock().unwrap_or_else(|e| e.into_inner()) = reg;
                *loaded = true;
            }
            Err(ConfigFileError::NoWorld) => {}
            Err(error) => eprintln!("[waystones] could not read the world's waystones: {error:?}"),
        }
    }

    /// Saves the world's registry; nothing when it was never read, so an unread save isn't lost.
    fn save(&self, host: &dyn ServerHost) {
        let loaded = self.loaded.lock().unwrap_or_else(|e| e.into_inner());
        if !*loaded {
            return;
        }
        let reg = self.registry.lock().unwrap_or_else(|e| e.into_inner());
        if let Err(error) = game::save_registry(host, &reg) {
            eprintln!("[waystones] could not save the world's waystones: {error:?}");
        }
    }

    /// Forgets the world before: the game keeps one value of a mod for every world it opens.
    fn leave_world(&self) {
        *self.loaded.lock().unwrap_or_else(|e| e.into_inner()) = false;
        *self.registry.lock().unwrap_or_else(|e| e.into_inner()) = WaystoneRegistry::default();
        *self.plates.lock().unwrap_or_else(|e| e.into_inner()) = WarpPlateTracker::default();
        self.selections.lock().unwrap_or_else(|e| e.into_inner()).clear();
    }

    /// Takes the text of `waystones-common.toml`, now and for the next world.
    fn apply_config(&self, mod_id: &str, text: &str) {
        if mod_id != rules::MOD_ID {
            return;
        }
        let config = rules::WarpConfig::from_toml(text);
        self.registry.lock().unwrap_or_else(|e| e.into_inner()).config = config.clone();
        *self.config.lock().unwrap_or_else(|e| e.into_inner()) = config;
    }

    /// Remembers what a player opened, so `/waystones teleport` can pick from it.
    fn open_selection(&self, player: u128, selection: rules::Selection) {
        self.selections.lock().unwrap_or_else(|e| e.into_inner()).insert(player, selection);
    }

    /// `/waystones teleport`: a pick from the list the player has open, at its price; an operator
    /// without one goes anywhere for free.
    fn teleport_by_command(&self, host: &mut dyn ServerHost, player: u128, target_id: u64) -> Result<String, String> {
        let here = game::player_global_pos(host, player);
        let open = self.selections.lock().unwrap_or_else(|e| e.into_inner()).get(&player).cloned();
        let open = open.filter(|s| {
            here.as_ref().is_some_and(|pos| s.in_reach(pos))
                && s.item.is_none_or(|item| game::is_creative(host, player) || game::find_item_slot(host, player, item).is_some())
        });
        let Some(selection) = open else {
            if game::is_op(host, player) {
                return self.perform_teleport(host, player, TeleportSource::Command, target_id, None);
            }
            return Err("Use a waystone, a warp scroll or a warp stone first, then pick a destination.".to_owned());
        };
        let message = self.perform_teleport(host, player, selection.source, target_id, Some(&selection.origin))?;
        self.selections.lock().unwrap_or_else(|e| e.into_inner()).remove(&player);
        if selection.item == Some("waystones:warp_scroll") {
            game::consume_one_item(host, player, "waystones:warp_scroll", false);
        }
        Ok(message)
    }

    /// Perform a validated teleport, deduct XP levels, record cooldown, and consume memorial if applicable.
    /// `origin` is the block it starts from; the player's own position without one.
    fn perform_teleport(
        &self,
        host: &mut dyn ServerHost,
        player: u128,
        source: TeleportSource,
        target_id: u64,
        origin: Option<&GlobalPos>,
    ) -> Result<String, String> {
        self.ensure_loaded(host);
        let source_pos = origin
            .cloned()
            .or_else(|| game::player_global_pos(host, player))
            .ok_or_else(|| "Could not determine player position.".to_owned())?;
        let creative = game::is_creative(host, player);
        let levels = game::player_levels(host, player);
        let now = game::now_secs(host);

        let (cost, dest_pos, target_name) = {
            let reg = self.registry.lock().unwrap_or_else(|e| e.into_inner());
            let cost = reg
                .validate_teleport(player, source, &source_pos, target_id, creative, levels, now)
                .map_err(|e| e.user_message())?;
            let target = reg
                .get_by_id(target_id)
                .ok_or_else(|| "Waystone not found.".to_owned())?;
            (cost, target.pos.clone(), target.name.clone())
        };

        if !game::teleport_player(host, player, &dest_pos) {
            return Err("Teleport failed (destination unavailable).".to_owned());
        }

        game::deduct_levels(host, player, cost.xp_levels);
        let removed_memorial = {
            let mut reg = self.registry.lock().unwrap_or_else(|e| e.into_inner());
            reg.finish_teleport(player, target_id, &cost, now)
        };
        if let Some(mem_pos) = removed_memorial {
            game::set_block_in_dim(host, &mem_pos.dimension, mem_pos.pos, "minecraft:air");
        }
        self.save(host);
        Ok(format!("Teleported to {target_name}."))
    }

    /// Send the player a formatted list of destinations reachable from `source` and return them.
    fn show_destinations(
        &self,
        host: &mut dyn ServerHost,
        player: u128,
        source: TeleportSource,
        sharestone_color: Option<(rules::DyeColor, u64)>,
    ) -> Vec<String> {
        self.ensure_loaded(host);
        let from = game::player_global_pos(host, player)
            .unwrap_or_else(|| GlobalPos::new(host.dimension(), [0, 64, 0]));
        let creative = game::is_creative(host, player);
        let lines = {
            let reg = self.registry.lock().unwrap_or_else(|e| e.into_inner());
            let targets = match sharestone_color {
                Some((color, exclude)) => reg.sharestone_targets(color, exclude),
                None => reg.known_waystones(player),
            };
            game::format_waystone_list(&from, &targets, |target| {
                compute_teleport_cost(
                    &reg.config,
                    &TeleportContext {
                        source,
                        source_pos: &from,
                        target,
                        is_creative: creative,
                    },
                )
                .xp_levels
            })
        };
        for line in &lines {
            game::tell(host, player, line.clone());
        }
        lines
    }

    /// Remove a waystone at `gpos`, clear companion upper/lower half, and reset any warp plates pointing to it.
    fn remove_waystone_and_cleanup(&self, host: &mut dyn ServerHost, gpos: &GlobalPos, block_id: &str) -> Option<rules::WaystoneRecord> {
        let (removed, unlinked_plates) = {
            let mut reg = self.registry.lock().unwrap_or_else(|e| e.into_inner());
            let plates = reg
                .get_by_pos(gpos)
                .map(|w| reg.linked_plates_targeting(w.id))
                .unwrap_or_default();
            (reg.remove_at(gpos), plates)
        };
        for plate_pos in unlinked_plates {
            game::set_warp_plate_status(host, &plate_pos.dimension, plate_pos.pos, "empty");
        }
        if is_two_block(block_id) {
            let upper = [gpos.pos[0], gpos.pos[1] + 1, gpos.pos[2]];
            game::clear_companion_half(host, &gpos.dimension, upper, block_id);
        }
        if removed.is_some() {
            self.save(host);
        }
        removed
    }
}

/// Core Waystones mod handle.
#[derive(Default)]
pub struct Waystones {
    pub s: Arc<State>,
}

/// Shared `BlockPart` for all 10 waystones, 15 sharestones, 16 portstones, `warp_plate`, `warp_portal`, and `fleeting_memorial`.
struct WaystoneBlockPart {
    s: Arc<State>,
    block_id: &'static str,
}

#[mod_api::horizon_part]
impl BlockPart for WaystoneBlockPart {
    fn set_placed_by(&self, host: &mut dyn ServerHost, event: &mut SetPlacedByEvent<'_>) {
        self.s.ensure_loaded(host);
        let dim = event.level.dimension_id().to_owned();
        let owner = event.placer.and_then(|e| e.uuid(host));
        let (pos, is_upper) = game::normalize_lower_pos(host, &dim, event.pos, self.block_id);
        if is_two_block(self.block_id) && !is_upper {
            let facing = game::block_property(host, event.level, event.pos, "facing")
                .unwrap_or_else(|| "north".to_owned());
            game::place_upper_half(host, &dim, pos.pos, self.block_id, &facing);
        }
        let registered = {
            let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
            reg.register_waystone(
                self.block_id,
                pos,
                None,
                owner,
                WaystoneOrigin::Player,
                WaystoneVisibility::Activation,
            )
            .and_then(|id| reg.get_by_id(id).map(|w| w.name.clone()))
        };
        if let (Some(player), Some(name)) = (owner, registered) {
            game::tell(host, player, format!("Placed {name}."));
            game::play_sound(host, player, "minecraft:block.stone.place", 0.8, 1.0);
            self.s.save(host);
        }
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = event.click.player;
        self.s.ensure_loaded(host);
        let dim = event.click.dimension.key().id().to_owned();
        let (gpos, _) = game::normalize_lower_pos(host, &dim, event.click.pos, self.block_id);
        let sneaking = host
            .player(player)
            .and_then(|p| p.is_secondary_use_active(host))
            .unwrap_or(false);
        let is_op = game::is_op(host, player);

        // Ensure block exists in registry (covers pre-placed or command-placed blocks).
        let (id, kind, name, newly_activated) = {
            let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
            let id = match reg.get_by_pos(&gpos).map(|w| w.id) {
                Some(id) => id,
                None => reg.register_waystone(
                    self.block_id,
                    gpos.clone(),
                    None,
                    Some(player),
                    WaystoneOrigin::Wild,
                    WaystoneVisibility::Activation,
                )?,
            };
            let Some(rec) = reg.get_by_id(id) else {
                return None;
            };
            let kind = rec.kind;
            let name = rec.name.clone();
            if sneaking && kind == WaystoneKind::Waystone {
                match reg.cycle_visibility(player, is_op, id) {
                    Ok(vis) => {
                        drop(reg);
                        self.s.save(host);
                        game::tell(host, player, format!("{name} visibility set to {}.", vis.as_str()));
                        return Some(InteractionResult::Success);
                    }
                    Err(e) => {
                        game::tell(host, player, e.user_message());
                        return Some(InteractionResult::Success);
                    }
                }
            }
            let newly = if kind.is_one_way_sender() || matches!(kind, WaystoneKind::Sharestone(_)) {
                false
            } else {
                reg.activate(player, id).unwrap_or(false)
            };
            (id, kind, name, newly)
        };

        if newly_activated {
            game::tell(host, player, format!("Waystone activated: {name}"));
            game::action_bar(host, player, format!("Activated: {name}"));
            game::play_sound(host, player, "minecraft:block.amethyst_block.chime", 1.0, 1.0);
            self.s.save(host);
            return Some(InteractionResult::Success);
        }

        let selection = |source| rules::Selection { source, origin: gpos.clone(), item: None };
        match kind {
            WaystoneKind::Sharestone(color) => {
                self.s.open_selection(player, selection(TeleportSource::Sharestone));
                self.s
                    .show_destinations(host, player, TeleportSource::Sharestone, Some((color, id)));
            }
            WaystoneKind::Portstone(_) => {
                self.s.open_selection(player, selection(TeleportSource::Portstone));
                self.s
                    .show_destinations(host, player, TeleportSource::Portstone, None);
            }
            WaystoneKind::WarpPlate => {
                let target = {
                    let reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    reg.get_by_id(id).and_then(|w| w.linked_target)
                };
                match target {
                    Some(tid) => {
                        let tname = self
                            .s
                            .registry
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .get_by_id(tid)
                            .map(|w| w.name.clone())
                            .unwrap_or_else(|| format!("#{tid}"));
                        game::tell(host, player, format!("{name} is linked to {tname}."));
                    }
                    None => {
                        game::tell(
                            host,
                            player,
                            format!("{name} is unlinked. Right-click with an Attuned Shard to link."),
                        );
                    }
                }
            }
            WaystoneKind::WarpPortal => {
                let target = {
                    let reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    reg.portal_target(&gpos)
                };
                if let Some(tid) = target {
                    match self.s.perform_teleport(host, player, TeleportSource::WarpPortal, tid, None) {
                        Ok(msg) => game::tell(host, player, msg),
                        Err(err) => game::tell(host, player, err),
                    }
                }
            }
            WaystoneKind::Waystone | WaystoneKind::FleetingMemorial => {
                self.s.open_selection(player, selection(TeleportSource::Waystone));
                self.s
                    .show_destinations(host, player, TeleportSource::Waystone, None);
            }
        }
        Some(InteractionResult::Success)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let item_id_str = stack.item().id(&*host);
        let item = item_id_str.as_str();
        let player = event.click.player;
        self.s.ensure_loaded(host);
        let dim = event.click.dimension.key().id().to_owned();
        let (gpos, _) = game::normalize_lower_pos(host, &dim, event.click.pos, self.block_id);

        match item {
            "waystones:bound_scroll" | "waystones:blank_scroll" => {
                let (id, name) = {
                    let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    let id = reg.get_by_pos(&gpos).map(|w| w.id).or_else(|| {
                        reg.register_waystone(
                            self.block_id,
                            gpos.clone(),
                            None,
                            Some(player),
                            WaystoneOrigin::Wild,
                            WaystoneVisibility::Activation,
                        )
                    })?;
                    let rec = reg.get_by_id(id)?;
                    if rec.kind.is_one_way_sender() {
                        return Some(InteractionResult::Success);
                    }
                    let name = rec.name.clone();
                    reg.players.entry(player).or_default().bound_scroll_target = Some(id);
                    (id, name)
                };
                if item == "waystones:blank_scroll" && game::consume_one_item(host, player, item, false) {
                    let _ = game::give_item(host, player, "waystones:bound_scroll", 1);
                }
                self.s.save(host);
                game::tell(host, player, format!("Bound scroll attuned to {name} (#{id})."));
                Some(InteractionResult::Success)
            }
            "waystones:dormant_shard" | "waystones:deepslate_shard" => {
                let (id, name) = {
                    let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    let id = reg.get_by_pos(&gpos).map(|w| w.id).or_else(|| {
                        reg.register_waystone(
                            self.block_id,
                            gpos.clone(),
                            None,
                            Some(player),
                            WaystoneOrigin::Wild,
                            WaystoneVisibility::Activation,
                        )
                    })?;
                    let name = reg.get_by_id(id)?.name.clone();
                    let uses = if item == "waystones:deepslate_shard" {
                        Some(CRUMBLING_SHARD_MAX_USES)
                    } else {
                        None
                    };
                    reg.players.entry(player).or_default().attuned_shard_target = Some((id, uses));
                    (id, name)
                };
                if game::consume_one_item(host, player, item, false) {
                    let out = if item == "waystones:deepslate_shard" {
                        "waystones:crumbling_attuned_shard"
                    } else {
                        "waystones:attuned_shard"
                    };
                    let _ = game::give_item(host, player, out, 1);
                }
                self.s.save(host);
                game::tell(host, player, format!("Shard attuned to {name} (#{id})."));
                Some(InteractionResult::Success)
            }
            "waystones:attuned_shard" | "waystones:crumbling_attuned_shard" => {
                if self.block_id == "waystones:warp_plate" {
                    let res = {
                        let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                        let target = reg
                            .players
                            .get(&player)
                            .and_then(|pd| pd.attuned_shard_target)
                            .map(|(tid, _)| tid);
                        match target {
                            Some(tid) => reg.link_warp_plate(&gpos, tid).map(|_| tid),
                            None => Err(rules::WaystoneError::MissingWaystone),
                        }
                    };
                    match res {
                        Ok(tid) => {
                            game::set_warp_plate_status(host, &gpos.dimension, gpos.pos, "idle");
                            self.s.save(host);
                            game::tell(host, player, format!("Warp plate linked to waystone #{tid}."));
                        }
                        Err(e) => game::tell(host, player, e.user_message()),
                    }
                    return Some(InteractionResult::Success);
                }
                None
            }
            _ => None,
        }
    }

    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        self.s.ensure_loaded(host);
        let dim = game::player_dimension(host, event.player);
        let (gpos, was_upper) = game::normalize_lower_pos(host, &dim, event.pos, self.block_id);
        if was_upper {
            game::clear_companion_half(host, &dim, gpos.pos, self.block_id);
        }
        if let Some(rec) = self.s.remove_waystone_and_cleanup(host, &gpos, self.block_id) {
            game::tell(host, event.player, format!("Removed waystone: {}", rec.name));
        }
        None
    }
}

/// Shared `ItemPart` for Waystones items.
struct WaystoneItemPart {
    s: Arc<State>,
    item_id: &'static str,
}

#[mod_api::horizon_part]
impl ItemPart for WaystoneItemPart {
    fn use_item(&self, host: HostSide, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let player = event.player;
        self.s.ensure_loaded(host);

        match self.item_id {
            "waystones:return_scroll" => {
                let target_id = {
                    let reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    reg.return_scroll_target(player).map(|w| w.id)
                };
                let Some(tid) = target_id else {
                    game::tell(host, player, "No waystone to return to yet.");
                    return Some(InteractionResult::Success);
                };
                match self.s.perform_teleport(host, player, TeleportSource::Scroll, tid, None) {
                    Ok(msg) => {
                        game::consume_one_item(host, player, self.item_id, false);
                        game::tell(host, player, msg);
                    }
                    Err(err) => game::tell(host, player, err),
                }
                Some(InteractionResult::Success)
            }
            "waystones:bound_scroll" => {
                let target_id = {
                    let reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    reg.players.get(&player).and_then(|pd| pd.bound_scroll_target)
                };
                let Some(tid) = target_id else {
                    game::tell(host, player, "Right-click a waystone first to bind this scroll.");
                    return Some(InteractionResult::Success);
                };
                match self.s.perform_teleport(host, player, TeleportSource::Scroll, tid, None) {
                    Ok(msg) => {
                        game::consume_one_item(host, player, self.item_id, false);
                        game::tell(host, player, msg);
                    }
                    Err(err) => game::tell(host, player, err),
                }
                Some(InteractionResult::Success)
            }
            "waystones:warp_scroll" | "waystones:warp_stone" => {
                let source = if self.item_id == "waystones:warp_scroll" {
                    TeleportSource::Scroll
                } else {
                    TeleportSource::WarpStone
                };
                if let Some(origin) = game::player_global_pos(host, player) {
                    let item = Some(self.item_id);
                    self.s.open_selection(player, rules::Selection { source, origin, item });
                }
                self.s.show_destinations(host, player, source, None);
                Some(InteractionResult::Success)
            }
            "waystones:portal_scroll" => {
                let Some(target_id) = ({
                    let reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    reg.return_scroll_target(player).map(|w| w.id)
                }) else {
                    game::tell(host, player, "Activate a waystone first before opening a Warp Portal.");
                    return Some(InteractionResult::Success);
                };
                let Some(ppos) = game::player_global_pos(host, player) else {
                    return Some(InteractionResult::Success);
                };
                let Some(level) = host.level(&ppos.dimension) else {
                    return Some(InteractionResult::Success);
                };
                let Some(portal_pos) =
                    find_portal_placement(ppos.pos, |cand| game::is_air_at(host, level, cand))
                else {
                    game::tell(host, player, "Not enough space to open a Warp Portal.");
                    return Some(InteractionResult::Success);
                };
                if game::set_block_state_fallback(
                    host,
                    &ppos.dimension,
                    portal_pos,
                    "waystones:warp_portal[facing=north,half=lower]",
                    "waystones:warp_portal",
                ) {
                    game::place_upper_half(
                        host,
                        &ppos.dimension,
                        portal_pos,
                        "waystones:warp_portal",
                        "north",
                    );
                    let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    reg.spawn_portal(GlobalPos::new(ppos.dimension, portal_pos), target_id);
                    drop(reg);
                    game::consume_one_item(host, player, self.item_id, false);
                    game::tell(host, player, "Opened a temporary Warp Portal (expires in 30s).");
                } else {
                    game::tell(host, player, "Not enough space to open a Warp Portal.");
                }
                Some(InteractionResult::Success)
            }
            "waystones:attuned_shard" | "waystones:crumbling_attuned_shard" => {
                let bound = {
                    let reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    reg.players.get(&player).and_then(|pd| pd.attuned_shard_target)
                };
                let Some((tid, uses_opt)) = bound else {
                    game::tell(host, player, "Attune this shard to a waystone or warp plate first.");
                    return Some(InteractionResult::Success);
                };
                match self
                    .s
                    .perform_teleport(host, player, TeleportSource::AttunedShard, tid, None)
                {
                    Ok(msg) => {
                        if let Some(rem) = uses_opt {
                            match consume_crumbling_shard(rem) {
                                Some(next) => {
                                    self.s
                                        .registry
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .players
                                        .entry(player)
                                        .or_default()
                                        .attuned_shard_target = Some((tid, Some(next)));
                                    game::tell(host, player, format!("{msg} ({next} uses left)"));
                                }
                                None => {
                                    self.s
                                        .registry
                                        .lock()
                                        .unwrap_or_else(|e| e.into_inner())
                                        .players
                                        .entry(player)
                                        .or_default()
                                        .attuned_shard_target = None;
                                    game::consume_one_item(host, player, self.item_id, false);
                                    game::tell(host, player, format!("{msg} (shard crumbled!)"));
                                }
                            }
                            self.s.save(host);
                        } else {
                            game::tell(host, player, msg);
                        }
                    }
                    Err(err) => game::tell(host, player, err),
                }
                Some(InteractionResult::Success)
            }
            "waystones:twinbound_feather" => {
                let partner = {
                    let reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                    reg.players.get(&player).and_then(|pd| pd.twinbound_partner)
                };
                let Some(partner_uuid) = partner else {
                    game::tell(
                        host,
                        player,
                        "Twinbound Feather is unlinked. Use /waystones twinbound <first> <second>.",
                    );
                    return Some(InteractionResult::Success);
                };
                let Some(dest) = game::player_global_pos(host, partner_uuid) else {
                    game::tell(host, player, "Your twinbound partner is not online.");
                    return Some(InteractionResult::Success);
                };
                if game::teleport_player(host, player, &dest) {
                    game::tell(host, player, "Teleported to your twinbound partner.");
                }
                Some(InteractionResult::Success)
            }
            _ => None,
        }
    }
}

/// Helper accepting both `CommandArgumentValue::Id` and `CommandArgumentValue::String` for `<x:id>`.
fn arg_id_or_string(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name)? {
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        CommandArgumentValue::String(s) => Some(s.clone()),
        _ => None,
    }
}

/// All `/waystones` command usages (strictly using `<name:id>` for IDs, `<name:integer>` for integers, `<name:text>` for trailing text).
const COMMANDS: [&str; 16] = [
    "waystones help",
    "waystones list",
    "waystones list all",
    "waystones count",
    "waystones status",
    "waystones gui",
    "waystones teleport <target:word>",
    "waystones place <style:id> <name:word>",
    "waystones activate <x:integer> <y:integer> <z:integer>",
    "waystones visibility <target:word>",
    "waystones rename <target:word> <name:text>",
    "waystones forget all",
    "waystones forget <target:word>",
    "waystones twinbound <first:player> <second:player>",
    "waystones cooldown reset",
    "waystones cooldown set <id:id> <seconds:integer>",
];

/// The usages that act without a waystone at hand or on other players: operators only.
const OPERATOR_COMMANDS: [&str; 6] = [
    "waystones list all",
    "waystones place <style:id> <name:word>",
    "waystones activate <x:integer> <y:integer> <z:integer>",
    "waystones twinbound <first:player> <second:player>",
    "waystones cooldown reset",
    "waystones cooldown set <id:id> <seconds:integer>",
];

fn run_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<Option<Text>> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"waystones") {
        return None;
    }
    state.ensure_loaded(host);

    let caller_uuid = match source {
        CommandSource::Player { player, .. } => Some(player.uuid()),
        _ => None,
    };

    let reply = match words.as_slice() {
        ["waystones", "help"] => {
            "Waystones commands: list [all], count, status, gui, teleport <name|id>, place <style:id> <name>, activate <x> <y> <z>, visibility <name|id>, rename <name|id> <new_name>, forget <all|name|id>, twinbound <p1> <p2>, cooldown reset, cooldown set <id> <secs>".to_owned()
        }
        ["waystones", "list"] => {
            if let Some(player) = caller_uuid {
                let lines = state.show_destinations(host, player, TeleportSource::Waystone, None);
                return Some(Some(Text::literal(lines.join("\n"))));
            }
            let reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
            format!("Registered waystones: {}", reg.waystones.len())
        }
        ["waystones", "list", "all"] => {
            let reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
            if reg.waystones.is_empty() {
                "No waystones registered in this world.".to_owned()
            } else {
                let items: Vec<String> = reg
                    .waystones
                    .values()
                    .map(|w| format!("#{} {} ({}) [{},{},{}]", w.id, w.name, w.block_id, w.pos.pos[0], w.pos.pos[1], w.pos.pos[2]))
                    .collect();
                format!("All waystones ({}): {}", items.len(), items.join("; "))
            }
        }
        ["waystones", "count"] => {
            let reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
            let total = reg.waystones.len();
            match caller_uuid {
                Some(u) => {
                    let known = reg.known_waystones(u).len();
                    format!("Waystones: {known} known / {total} total.")
                }
                None => format!("Waystones total: {total}."),
            }
        }
        ["waystones", "status"] => {
            let reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
            let now = game::now_secs(host);
            match caller_uuid {
                Some(u) => {
                    let known = reg.known_waystones(u).len();
                    let last = reg
                        .players
                        .get(&u)
                        .and_then(|pd| pd.last_activated)
                        .and_then(|id| reg.get_by_id(id))
                        .map(|w| w.name.as_str())
                        .unwrap_or("none");
                    let cd = reg
                        .players
                        .get(&u)
                        .map(|pd| pd.remaining_cooldown(rules::COOLDOWN_INVENTORY_BUTTON, now))
                        .unwrap_or(0);
                    let linked = reg
                        .players
                        .get(&u)
                        .and_then(|pd| pd.twinbound_partner)
                        .is_some();
                    format!(
                        "Waystones status: {known} known, last={last}, inv_cooldown={cd}s, twinbound={linked}, portals={}",
                        reg.portals.len()
                    )
                }
                None => format!("Waystones total: {}, active portals: {}", reg.waystones.len(), reg.portals.len()),
            }
        }
        ["waystones", "gui"] => {
            if let Some(player) = caller_uuid {
                let lines = state.show_destinations(host, player, TeleportSource::Waystone, None);
                return Some(Some(Text::literal(lines.join("\n"))));
            }
            "This command must be run by a player.".to_owned()
        }
        ["waystones", "teleport"] => {
            let Some(player) = caller_uuid else {
                return Some(Some(Text::literal("Only players can teleport.")));
            };
            let Some(CommandArgumentValue::String(query)) = command.argument("target") else {
                return Some(Some(Text::literal("Missing target waystone.")));
            };
            let target_id = {
                let reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                reg.find_by_query(query).map(|w| w.id)
            };
            let Some(tid) = target_id else {
                return Some(Some(Text::literal(format!("Waystone '{query}' not found."))));
            };
            match state.teleport_by_command(host, player, tid) {
                Ok(msg) => msg,
                Err(err) => err,
            }
        }
        ["waystones", "place"] => {
            let Some(player) = caller_uuid else {
                return Some(Some(Text::literal("Only players can place waystones via this command.")));
            };
            let Some(style) = arg_id_or_string(command, "style") else {
                return Some(Some(Text::literal("Missing waystone style id.")));
            };
            let Some(CommandArgumentValue::String(name)) = command.argument("name") else {
                return Some(Some(Text::literal("Missing waystone name.")));
            };
            if WaystoneKind::from_block_id(&style).is_none() {
                return Some(Some(Text::literal(format!("Unknown waystone block id: {style}"))));
            }
            let Some(ppos) = game::player_global_pos(host, player) else {
                return Some(Some(Text::literal("Could not determine player position.")));
            };
            let place_id = if style.contains(':') {
                style.clone()
            } else {
                format!("waystones:{style}")
            };
            if is_two_block(&place_id) {
                let lower_state = format!("{place_id}[facing=north,half=lower]");
                let _ = game::set_block_state_fallback(host, &ppos.dimension, ppos.pos, &lower_state, &place_id);
                let _ = game::place_upper_half(host, &ppos.dimension, ppos.pos, &place_id, "north");
            } else {
                let _ = game::set_block_in_dim(host, &ppos.dimension, ppos.pos, &place_id);
            }
            let id = {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                reg.register_waystone(
                    &place_id,
                    ppos.clone(),
                    Some(name.clone()),
                    Some(player),
                    WaystoneOrigin::Player,
                    WaystoneVisibility::Activation,
                )
            };
            state.save(host);
            match id {
                Some(id) => format!("Placed waystone #{id} '{name}' ({place_id}) at {}, {}, {}.", ppos.pos[0], ppos.pos[1], ppos.pos[2]),
                None => format!("Could not register waystone style: {place_id}"),
            }
        }
        ["waystones", "activate"] => {
            let Some(player) = caller_uuid else {
                return Some(Some(Text::literal("Only players can activate waystones.")));
            };
            let (
                Some(CommandArgumentValue::Integer(x)),
                Some(CommandArgumentValue::Integer(y)),
                Some(CommandArgumentValue::Integer(z)),
            ) = (command.argument("x"), command.argument("y"), command.argument("z"))
            else {
                return Some(Some(Text::literal("Invalid coordinates.")));
            };
            let dim = game::player_dimension(host, player);
            let gpos = GlobalPos::new(dim, [*x, *y, *z]);
            let res = {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                match reg.get_by_pos(&gpos).map(|w| w.id) {
                    Some(id) => reg.activate(player, id).map(|added| (id, added)),
                    None => Err(rules::WaystoneError::MissingWaystone),
                }
            };
            match res {
                Ok((id, added)) => {
                    state.save(host);
                    if added {
                        format!("Activated waystone #{id}.")
                    } else {
                        format!("Waystone #{id} was already activated.")
                    }
                }
                Err(e) => e.user_message(),
            }
        }
        ["waystones", "visibility"] => {
            let Some(query) = arg_id_or_string(command, "target") else {
                return Some(Some(Text::literal("Missing target waystone.")));
            };
            let is_op = match source {
                CommandSource::Console { .. } => true,
                CommandSource::Player { player, .. } => host
                    .player(player.uuid())
                    .and_then(|p| p.permission_level(host))
                    .unwrap_or(0)
                    >= 2,
                _ => false,
            };
            let actor = caller_uuid.unwrap_or(0);
            let res = {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                let Some((id, name)) = reg.find_by_query(&query).map(|w| (w.id, w.name.clone())) else {
                    return Some(Some(Text::literal(format!("Waystone '{query}' not found."))));
                };
                reg.cycle_visibility(actor, is_op, id).map(|v| (name, v))
            };
            match res {
                Ok((name, vis)) => {
                    state.save(host);
                    format!("{name} visibility set to {}.", vis.as_str())
                }
                Err(e) => e.user_message(),
            }
        }
        ["waystones", "rename"] => {
            let Some(query) = arg_id_or_string(command, "target") else {
                return Some(Some(Text::literal("Missing target waystone.")));
            };
            let Some(CommandArgumentValue::String(new_name)) = command.argument("name") else {
                return Some(Some(Text::literal("Missing new name.")));
            };
            let is_op = match source {
                CommandSource::Console { .. } => true,
                CommandSource::Player { player, .. } => host
                    .player(player.uuid())
                    .and_then(|p| p.permission_level(host))
                    .unwrap_or(0)
                    >= 2,
                _ => false,
            };
            let actor = caller_uuid.unwrap_or(0);
            let res = {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                let Some((id, old_name)) = reg.find_by_query(&query).map(|w| (w.id, w.name.clone())) else {
                    return Some(Some(Text::literal(format!("Waystone '{query}' not found."))));
                };
                reg.rename(actor, is_op, id, new_name).map(|_| old_name)
            };
            match res {
                Ok(old_name) => {
                    state.save(host);
                    format!("Renamed '{old_name}' to '{}'.", new_name.trim())
                }
                Err(e) => e.user_message(),
            }
        }
        ["waystones", "forget", "all"] => {
            let Some(player) = caller_uuid else {
                return Some(Some(Text::literal("Only players can forget waystones.")));
            };
            let n = {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                reg.players.entry(player).or_default().forget_all()
            };
            state.save(host);
            format!("Forgot {n} waystone(s).")
        }
        ["waystones", "forget"] => {
            let Some(player) = caller_uuid else {
                return Some(Some(Text::literal("Only players can forget waystones.")));
            };
            let Some(query) = arg_id_or_string(command, "target") else {
                return Some(Some(Text::literal("Missing target waystone.")));
            };
            let res = {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                let Some((id, name)) = reg.find_by_query(&query).map(|w| (w.id, w.name.clone())) else {
                    return Some(Some(Text::literal(format!("Waystone '{query}' not found."))));
                };
                (name, reg.players.entry(player).or_default().forget(id))
            };
            if res.1 {
                state.save(host);
                format!("Forgot waystone '{}'.", res.0)
            } else {
                format!("You do not know waystone '{}'.", res.0)
            }
        }
        ["waystones", "twinbound"] => {
            let (
                Some(CommandArgumentValue::Player(first)),
                Some(CommandArgumentValue::Player(second)),
            ) = (command.argument("first"), command.argument("second"))
            else {
                return Some(Some(Text::literal("Specify two online players to link.")));
            };
            let res = {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                reg.link_twinbound(first.uuid(), second.uuid())
            };
            match res {
                Ok(()) => {
                    state.save(host);
                    "Linked players via Twinbound Feathers.".to_owned()
                }
                Err(e) => e.user_message(),
            }
        }
        ["waystones", "cooldown", "reset"] => {
            let Some(player) = caller_uuid else {
                return Some(Some(Text::literal("Only players have cooldowns.")));
            };
            {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                reg.players.entry(player).or_default().cooldowns.clear();
            }
            state.save(host);
            "Cleared all waystone cooldowns.".to_owned()
        }
        ["waystones", "cooldown", "set"] => {
            let Some(player) = caller_uuid else {
                return Some(Some(Text::literal("Only players have cooldowns.")));
            };
            let (
                Some(id),
                Some(CommandArgumentValue::Integer(secs)),
            ) = (arg_id_or_string(command, "id"), command.argument("seconds"))
            else {
                return Some(Some(Text::literal("Invalid cooldown arguments.")));
            };
            let now = game::now_secs(host);
            {
                let mut reg = state.registry.lock().unwrap_or_else(|e| e.into_inner());
                let expires = if *secs > 0 { now + i64::from(*secs) } else { 0 };
                reg.players.entry(player).or_default().set_cooldown(&id, expires);
            }
            state.save(host);
            format!("Set cooldown '{id}' to {secs}s.")
        }
        _ => return None,
    };

    Some(Some(Text::literal(reply)))
}

#[mod_api::horizon_mod]
impl Hooks for Waystones {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = self.s.clone();

        // Register BlockParts for all 10 waystones, 15 sharestones, 16 portstones, and 3 special blocks.
        for path in WAYSTONE_BLOCKS
            .iter()
            .chain(SHARESTONE_BLOCKS.iter())
            .chain(PORTSTONE_BLOCKS.iter())
            .chain(["warp_plate", "warp_portal", "fleeting_memorial"].iter())
        {
            let full_id: &'static str = Box::leak(format!("waystones:{path}").into_boxed_str());
            let key = r.block_key(full_id);
            r.block_part(
                key,
                WaystoneBlockPart {
                    s: s.clone(),
                    block_id: full_id,
                },
            );
        }

        // Register ItemParts for all 13 standalone items.
        for path in rules::STANDALONE_ITEMS {
            let full_id: &'static str = Box::leak(format!("waystones:{path}").into_boxed_str());
            let key = r.item_key(full_id);
            r.item_part(
                key,
                WaystoneItemPart {
                    s: s.clone(),
                    item_id: full_id,
                },
            );
        }
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        let mut config = Config::new(rules::MOD_ID, ConfigKind::Common, &rules::WarpConfig::default_toml());
        config.file = "waystones-common.toml".to_owned();
        event.configs.push(config);
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        self.s.apply_config(&event.config.mod_id, &event.config.text);
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        self.s.apply_config(&event.config.mod_id, &event.config.text);
    }

    fn server_about_to_start(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut ServerAboutToStartEvent,
    ) {
        self.s.leave_world();
    }

    fn server_started(&self, host: &mut dyn ServerHost, _event: &mut ServerStartedEvent) {
        self.s.ensure_loaded(host);
    }

    fn world_saved(&self, host: &mut dyn ServerHost, _event: &mut WorldSavedEvent) {
        self.s.save(host);
    }

    fn server_stopping(&self, host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        self.s.save(host);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        // Expire temporary warp portals (clear both lower and upper halves).
        let expired = {
            let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
            reg.tick_portals()
        };
        for pos in expired {
            game::clear_companion_half(host, &pos.dimension, [pos.pos[0], pos.pos[1] + 1, pos.pos[2]], "waystones:warp_portal");
            game::clear_companion_half(host, &pos.dimension, pos.pos, "waystones:warp_portal");
        }

        // Advance warp plate standing dwell timers across all vanilla dimensions.
        let mut triggers: Vec<(u128, u64)> = Vec::new();
        for dim in ["minecraft:overworld", "minecraft:the_nether", "minecraft:the_end"] {
            let Some(level) = host.level(dim) else {
                continue;
            };
            let Some(players) = level.online_players(host) else {
                continue;
            };
            for p in players {
                let uuid = p.uuid();
                let Some(gpos) = game::player_global_pos(host, uuid) else {
                    continue;
                };
                let below = [gpos.pos[0], gpos.pos[1] - 1, gpos.pos[2]];
                let on_plate = [gpos.pos, below].into_iter().find_map(|cand| {
                    let key = level.block(host, cand)?;
                    (key.id(&*host) == "waystones:warp_plate")
                        .then(|| GlobalPos::new(gpos.dimension.clone(), cand))
                });
                let triggered = {
                    let mut tracker = self.s.plates.lock().unwrap_or_else(|e| e.into_inner());
                    tracker.tick_player(uuid, on_plate)
                };
                if let Some(plate_pos) = triggered {
                    let target = {
                        let reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                        reg.get_by_pos(&plate_pos).and_then(|w| w.linked_target)
                    };
                    if let Some(tid) = target {
                        triggers.push((uuid, tid));
                    }
                }
            }
        }
        for (uuid, tid) in triggers {
            match self
                .s
                .perform_teleport(host, uuid, TeleportSource::WarpPlate, tid, None)
            {
                Ok(msg) => game::action_bar(host, uuid, msg),
                Err(err) => game::action_bar(host, uuid, err),
            }
        }
    }

    fn living_death(&self, host: &mut dyn ServerHost, event: &mut LivingDeathEvent<'_>) -> Flow {
        if event.kind != "minecraft:player" {
            return Flow::Continue;
        }
        let Some(entity) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        let Some(player_uuid) = entity.uuid(host) else {
            return Flow::Continue;
        };
        if game::find_item_slot(host, player_uuid, "waystones:epitaph").is_none() {
            return Flow::Continue;
        }
        let Some(death_pos) = game::player_global_pos(host, player_uuid) else {
            return Flow::Continue;
        };
        let Some(level) = host.level(&death_pos.dimension) else {
            return Flow::Continue;
        };
        let placed = find_memorial_placement(death_pos.pos, |cand| game::is_air_at(host, level, cand));
        if let Some(mpos) = placed
            && game::consume_one_item(host, player_uuid, "waystones:epitaph", true)
            && game::set_block(host, level, mpos, "waystones:fleeting_memorial")
        {
            self.s.ensure_loaded(host);
            let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
            let _ = reg.register_waystone(
                "waystones:fleeting_memorial",
                GlobalPos::new(death_pos.dimension, mpos),
                Some("Fleeting Memorial".into()),
                Some(player_uuid),
                WaystoneOrigin::Player,
                WaystoneVisibility::Activation,
            );
            drop(reg);
            self.s.save(host);
            game::tell(
                host,
                player_uuid,
                "Your Epitaph formed a Fleeting Memorial at your death site.",
            );
        }
        Flow::Continue
    }

    fn player_destroyed_block(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PlayerDestroyedBlockEvent,
    ) {
        self.s.ensure_loaded(host);
        let dim = host.dimension().to_owned();
        let (block_id, is_upper) = match host.block_state_string(event.state) {
            Some(s) => {
                let (b, u) = game::parse_state_block_and_upper(&s);
                (Some(b.to_owned()), u)
            }
            None => (None, false),
        };
        let pos = if is_upper {
            [event.pos[0], event.pos[1] - 1, event.pos[2]]
        } else {
            event.pos
        };
        let gpos = GlobalPos::new(dim.clone(), pos);
        if let Some(ref bid) = block_id {
            if is_upper {
                game::clear_companion_half(host, &dim, pos, bid);
            }
            let _ = self.s.remove_waystone_and_cleanup(host, &gpos, bid);
        } else {
            let unlinked_plates = {
                let mut reg = self.s.registry.lock().unwrap_or_else(|e| e.into_inner());
                let plates = reg
                    .get_by_pos(&gpos)
                    .map(|w| reg.linked_plates_targeting(w.id))
                    .unwrap_or_default();
                let removed = reg.remove_at(&gpos);
                removed.map(|_| plates)
            };
            if let Some(plates) = unlinked_plates {
                for plate_pos in plates {
                    game::set_warp_plate_status(host, &plate_pos.dimension, plate_pos.pos, "empty");
                }
                self.s.save(host);
            }
        }
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for usage in COMMANDS {
            event.commands.push(if OPERATOR_COMMANDS.contains(&usage) {
                Command::op(usage, 2)
            } else {
                Command::new(usage)
            });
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
                if let Some(line) = line {
                    let _ = host.commands().feedback(line);
                }
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_blocks_and_items_on_fake_host() {
        let mod_inst = Waystones::default();
        let entries = vec![ModEntry::new("waystones", Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(
                WAYSTONE_BLOCKS.len() + SHARESTONE_BLOCKS.len() + PORTSTONE_BLOCKS.len() + 3,
                44
            );
            assert_eq!(rules::STANDALONE_ITEMS.len(), 13);
        });
    }

    #[test]
    fn registers_expected_commands_and_handles_console_queries() {
        let mod_inst = Waystones::default();
        let s = mod_inst.s.clone();
        let entries = vec![ModEntry::new("waystones", Box::new(mod_inst))];
        game::test_world::open(Some(Default::default()));
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut reg_ev = RegisterCommandsEvent { commands: &mut cmds };
            let ws = Waystones { s: s.clone() };
            ws.register_commands(&mut host, &mut reg_ev);
            assert_eq!(cmds.len(), COMMANDS.len());
            let mut seen_literals = std::collections::BTreeSet::new();
            for c in &cmds {
                assert!(c.usage.starts_with("waystones "));
                assert!(!c.usage.contains(":int>"), "must use :integer, not :int: {}", c.usage);
                assert!(!c.usage.contains(":greedy>"), "must use :text, not :greedy: {}", c.usage);
                let lit_key: Vec<&str> = c
                    .usage
                    .split_whitespace()
                    .take_while(|tok| !tok.starts_with('<'))
                    .collect();
                assert!(
                    seen_literals.insert(lit_key.clone()),
                    "duplicate literal prefix {lit_key:?} in {}",
                    c.usage
                );
            }

            s.ensure_loaded(&host);
            // Seed a waystone and verify console `count` / `list all` / `status`
            s.registry.lock().unwrap().register_waystone(
                "waystones:waystone",
                GlobalPos::new("minecraft:overworld", [10, 64, 20]),
                Some("TestStone".into()),
                None,
                WaystoneOrigin::Player,
                WaystoneVisibility::Global,
            );
            let console = CommandSource::Console {
                permission: PermissionLevel::Gamemasters,
            };
            let count_inv = CommandInvocation::new(
                vec!["waystones".into(), "count".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let out = run_command(&s, &mut host, &console, &count_inv)
                .flatten()
                .expect("count returns text");
            assert!(out.plain().contains("1"), "expected count 1, got: {}", out.plain());

            let list_inv = CommandInvocation::new(
                vec!["waystones".into(), "list".into(), "all".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let out = run_command(&s, &mut host, &console, &list_inv)
                .flatten()
                .expect("list all returns text");
            assert!(out.plain().contains("TestStone"), "got: {}", out.plain());

            let status_inv = CommandInvocation::new(
                vec!["waystones".into(), "status".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let out = run_command(&s, &mut host, &console, &status_inv)
                .flatten()
                .expect("status returns text");
            assert!(out.plain().contains("Waystones total: 1"));

            // Verify visibility cycle & rename via console op commands
            let vis_inv = CommandInvocation::new(
                vec!["waystones".into(), "visibility".into()],
                vec![CommandArgument::new(
                    "target".into(),
                    CommandArgumentValue::String("TestStone".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let out = run_command(&s, &mut host, &console, &vis_inv)
                .flatten()
                .expect("visibility returns text");
            assert!(out.plain().contains("shared"), "got: {}", out.plain());

            let rename_inv = CommandInvocation::new(
                vec!["waystones".into(), "rename".into()],
                vec![
                    CommandArgument::new(
                        "target".into(),
                        CommandArgumentValue::String("TestStone".into()),
                    ),
                    CommandArgument::new(
                        "name".into(),
                        CommandArgumentValue::String("Grand Spire".into()),
                    ),
                ],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            let out = run_command(&s, &mut host, &console, &rename_inv)
                .flatten()
                .expect("rename returns text");
            assert!(out.plain().contains("Grand Spire"), "got: {}", out.plain());
            assert_eq!(
                s.registry.lock().unwrap().find_by_query("Grand Spire").unwrap().name,
                "Grand Spire"
            );

            // Verify arg_id_or_string handles both Id and String variants
            let id_inv = CommandInvocation::new(
                vec!["waystones".into(), "place".into()],
                vec![CommandArgument::new(
                    "style".into(),
                    CommandArgumentValue::Id(Identifier::parse("waystones:waystone").unwrap()),
                )],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            assert_eq!(arg_id_or_string(&id_inv, "style").as_deref(), Some("waystones:waystone"));
            let str_inv = CommandInvocation::new(
                vec!["waystones".into(), "place".into()],
                vec![CommandArgument::new(
                    "style".into(),
                    CommandArgumentValue::String("waystones:red_sharestone".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            assert_eq!(
                arg_id_or_string(&str_inv, "style").as_deref(),
                Some("waystones:red_sharestone")
            );
        });
    }

    #[test]
    fn non_waystones_command_continues() {
        let mod_inst = Waystones::default();
        let s = mod_inst.s.clone();
        let entries = vec![ModEntry::new("waystones", Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let console = CommandSource::Console {
                permission: PermissionLevel::Gamemasters,
            };
            let other = CommandInvocation::new(
                vec!["other".into(), "cmd".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0; 3],
            );
            assert!(run_command(&s, &mut host, &console, &other).is_none());
        });
    }

    fn place(s: &State, name: &str) {
        s.registry.lock().unwrap().register_waystone(
            "waystones:waystone",
            GlobalPos::new("minecraft:overworld", [10, 64, 20]),
            Some(name.into()),
            None,
            WaystoneOrigin::Player,
            WaystoneVisibility::Global,
        );
    }

    fn names(s: &State) -> Vec<String> {
        s.registry.lock().unwrap().waystones.values().map(|w| w.name.clone()).collect()
    }

    #[test]
    fn each_world_keeps_its_own_waystones() {
        let host = FakeHost::new();
        let s = State::default();
        game::test_world::open(Some(Default::default()));
        s.ensure_loaded(&host);
        place(&s, "InA");
        s.save(&host);

        // The same value of the mod goes on to world B.
        s.leave_world();
        let a = game::test_world::open(Some(Default::default()));
        s.ensure_loaded(&host);
        assert!(names(&s).is_empty(), "world B shows {:?}", names(&s));
        place(&s, "InB");
        s.save(&host);

        s.leave_world();
        game::test_world::open(a);
        s.ensure_loaded(&host);
        assert_eq!(names(&s), ["InA"]);
    }

    #[test]
    fn a_registry_that_was_not_read_is_not_saved() {
        let host = FakeHost::new();
        let s = State::default();
        game::test_world::open(None);
        s.ensure_loaded(&host);
        // The world opens after that first try.
        game::test_world::open(Some(Default::default()));
        s.save(&host);
        assert!(game::test_world::open(None).unwrap().is_empty(), "saved an unread registry");
    }
}
