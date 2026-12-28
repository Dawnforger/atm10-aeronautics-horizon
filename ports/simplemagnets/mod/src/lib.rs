//! Horizon port of Simple Magnets (`simplemagnets`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic/`).
//! Thin NBT/host helpers live in `game.rs`; Horizon `Hooks`, `Parts`, commands,
//! keybinds, and `FakeHost` tests live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    Aabb, CoilRegistry, CoilSettings, CoilTier, Config, MagnetCommand, MagnetKind, PullQuery,
    ADVANCED_COIL_BE_ID, ADVANCED_COIL_ID, ADVANCED_MAGNET_ID, BASIC_COIL_BE_ID, BASIC_COIL_ID,
    BASIC_MAGNET_ID, FILTER_SLOTS, KEY_TOGGLE_DEFAULT, KEY_TOGGLE_ID, MOD_ID, TOGGLE_CHANNEL,
};
use std::sync::{Arc, Mutex};

/// Shared mod state held across hooks and parts.
#[derive(Default)]
pub struct State {
    pub config: Config,
    pub coils: Mutex<CoilRegistry>,
}

impl State {
    pub fn lock_coils(&self) -> std::sync::MutexGuard<'_, CoilRegistry> {
        self.coils.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Top-level mod entry struct registered via `#[mod_api::horizon_mod]`.
#[derive(Default)]
pub struct Simplemagnets {
    state: Arc<State>,
}

fn toggle_channel() -> PayloadId {
    PayloadId(TOGGLE_CHANNEL.into())
}

/// Server-bound payload handler for the `H` magnet toggle keybinding.
struct ToggleRequest(Arc<State>);

impl IPayloadHandler for ToggleRequest {
    fn handle(
        &self,
        _bytes: PayloadBytes,
        context: &mut dyn IPayloadContext,
    ) -> Result<(), PayloadHandleError> {
        let failed = |e| PayloadHandleError::Failed(format!("{e:?}"));
        let player = context.player().map_err(failed)?.uuid();
        let host = context.server_host().map_err(failed)?;
        if let Some((slot, stack, _kind)) = game::find_player_magnet(host, player) {
            game::toggle_magnet(host, player, slot, &stack, &self.0.config);
        }
        Ok(())
    }
}

/// `ItemPart` attached to `simplemagnets:basicmagnet` and `simplemagnets:advancedmagnet`.
struct MagnetPart(Arc<State>);

#[mod_api::horizon_part]
impl ItemPart for MagnetPart {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = event.player;
        let hand = event.hand;
        let stack = event.stack.clone();
        let Some(kind) = game::magnet_kind(&*host, &stack) else {
            return None;
        };

        // Shift + Right-Click on Advanced Magnet opens configuration summary (no custom GUI
        // widget gap: uses /simplemagnets commands for full range/filter/mode editing).
        if kind.can_configure() && game::is_sneaking(&*host, player) {
            let active = game::is_magnet_active(&stack);
            let settings = game::read_magnet_settings(&stack, &self.0.config);
            game::tell(
                host,
                player,
                format!(
                    "{} — Configure with /simplemagnets <range|items|xp|mode|durability|filter>",
                    rules::format_magnet_status(kind, active, &settings, &self.0.config)
                ),
            );
            return Some(InteractionResult::Success);
        }

        // Toggle active state on the used hand slot.
        let now_active = !game::is_magnet_active(&stack);
        let mut updated = stack;
        game::set_magnet_active(&mut updated, now_active);
        if let Some(p) = host.player(player)
            && let Some(living) = host.living(p.entity())
        {
            let _ = living.set_hand_item(host, hand, Some(updated));
        }
        if self.0.config.show_toggle_message {
            game::action_bar(host, player, rules::toggle_message(now_active));
        }
        game::play_toggle_sound(host, player, now_active, &self.0.config);
        Some(InteractionResult::Success)
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(player_ref) = host.players().acting_player() else {
            return;
        };
        let player = player_ref.uuid();
        let stack = event.stack;
        if !game::is_magnet_active(stack) || game::is_spectator(&*host, player) {
            return;
        }
        let Some(kind) = game::magnet_kind(&*host, stack) else {
            return;
        };
        let player_entity = player_ref.entity();
        let Some(player_pos) = player_entity.position(&*host) else {
            return;
        };
        let cfg = &self.0.config;
        let settings = game::read_magnet_settings(stack, cfg);
        let dimension = host.dimension().to_string();
        let Some(level) = host.level(&dimension) else {
            return;
        };

        // 1. Collect matching item entities inside [pos - r, pos + r].
        if kind == MagnetKind::Basic || settings.collect_items {
            let range = settings.effective_item_range(kind, cfg);
            let aabb = Aabb::magnet_cube(player_pos, range);
            if let Some(entities) = level.entities_in(&*host, aabb.min, aabb.max) {
                for entity in entities {
                    let Some(item_ref) = host.item_entity(entity) else {
                        continue;
                    };
                    let Some(item_stack) = item_ref.stack(&*host) else {
                        continue;
                    };
                    let item_empty = item_stack.count() == 0;
                    let candidate = game::filter_entry_from_stack(&*host, &item_stack);
                    let item_pos = entity.position(&*host).unwrap_or(player_pos);

                    // Respect PreventRemoteMovement tag or any loaded Demagnetization Coil.
                    let coil_blocked = self.0.lock_coils().is_demagnetized(
                        &dimension,
                        item_pos,
                        Some(&candidate),
                        cfg,
                    );
                    let prevent = coil_blocked || game::has_prevent_remote_movement(host, entity);

                    let pickup_delay = item_ref.pickup_delay(&*host).unwrap_or(0);
                    let thrown_by_player = item_ref
                        .owner(&*host)
                        .is_some_and(|owner| owner.id() == player_entity.id());

                    let q = PullQuery {
                        is_spectator: false,
                        magnet_active: true,
                        collect_items: true,
                        item_empty,
                        has_prevent_remote_movement: prevent,
                        thrown_by_player,
                        has_pickup_delay: pickup_delay > 0,
                        candidate: &candidate,
                        filter: if kind == MagnetKind::Advanced {
                            Some(&settings)
                        } else {
                            None
                        },
                    };
                    if !rules::should_pull_item(&q) {
                        continue;
                    }

                    // Pull item into player's inventory (discard entity when fully absorbed).
                    let _ = entity.teleport_to(host, player_pos, None);
                    match game::give_stack(host, player, item_stack.clone()) {
                        None => {
                            let _ = entity.discard(host);
                        }
                        Some(leftover) if leftover.count() < item_stack.count() => {
                            let _ = item_ref.set_stack(host, leftover);
                        }
                        Some(_) => {}
                    }
                }
            }
        }

        // 2. Collect XP orbs inside [pos - xp_r, pos + xp_r].
        if kind == MagnetKind::Basic || settings.collect_xp {
            let xp_range = settings.effective_xp_range(kind, cfg);
            let aabb = Aabb::magnet_cube(player_pos, xp_range);
            if let Some(entities) = level.entities_in(&*host, aabb.min, aabb.max) {
                for entity in entities {
                    let is_orb = entity
                        .kind(&*host)
                        .is_some_and(|k| k.id(&*host) == "minecraft:experience_orb");
                    if !is_orb {
                        continue;
                    }
                    let value = game::xp_orb_value(host, entity);
                    if rules::should_collect_xp(false, true, true, value)
                        && player_ref.give_experience_points(host, value as u32)
                    {
                        let _ = entity.discard(host);
                    }
                }
            }
        }
    }
}

/// `BlockPart` attached to `basic_demagnetization_coil` and `advanced_demagnetization_coil`.
struct CoilBlockPart {
    state: Arc<State>,
    tier: CoilTier,
}

#[mod_api::horizon_part]
impl BlockPart for CoilBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let clicked = format!("{:?}", event.context.face).to_ascii_lowercase();
        let facing = rules::opposite_face(&clicked);
        level
            .state_with_property(event.state, "facing", facing)
            .map(Some)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let dimension = host.dimension().to_string();
        let settings = self
            .state
            .lock_coils()
            .get(&dimension, pos)
            .cloned()
            .unwrap_or_else(|| CoilSettings::new(self.tier, &self.state.config));
        game::tell(
            host,
            event.click.player,
            format!(
                "{} — Configure with /simplemagnets coil <range|mode|durability|show_range|filter>",
                rules::format_coil_status(pos, &settings, &self.state.config)
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// `BlockEntityPart` attached to both Demagnetization Coil block entity types.
struct CoilBlockEntityPart {
    state: Arc<State>,
    tier: CoilTier,
}

#[mod_api::horizon_part]
impl BlockPart for CoilBlockEntityPart {}

#[mod_api::horizon_part]
impl BlockEntityPart for CoilBlockEntityPart {
    fn block_entity(&self, _level: LevelSide<'_>, _event: &mut BlockEntityEvent<'_>) -> Option<Compound> {
        let defaults = CoilSettings::new(self.tier, &self.state.config);
        let mut nbt = Compound::new();
        game::write_coil_settings(&defaults, &mut nbt);
        Some(nbt)
    }

    fn block_entity_on_load(&self, host: HostSide<'_>, event: &mut BlockEntityOnLoadEvent) {
        if let HostSide::Server(server) = host {
            let dim = event.level.dimension_id().to_string();
            let settings = match event.entity.data(&*server) {
                Some(nbt) => game::read_coil_settings(self.tier, &nbt, &self.state.config),
                None => CoilSettings::new(self.tier, &self.state.config),
            };
            self.state.lock_coils().insert(dim, event.pos, settings);
        }
    }

    fn block_entity_ticks(&self, _host: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let pos = event.pos;
        let dim = host.dimension().to_string();
        let settings = {
            let mut guard = self.state.lock_coils();
            let loaded = guard
                .get(&dim, pos)
                .cloned()
                .unwrap_or_else(|| game::read_coil_settings(self.tier, &event.entity.nbt, &self.state.config));
            guard.insert(dim.clone(), pos, loaded.clone());
            loaded
        };
        game::write_coil_settings(&settings, &mut event.entity.nbt);

        let area = settings.area(pos);
        let Some(level) = host.level(&dim) else {
            return;
        };
        if let Some(entities) = level.entities_in(&*host, area.min, area.max) {
            for entity in entities {
                let Some(item_ref) = host.item_entity(entity) else {
                    continue;
                };
                let candidate = item_ref
                    .stack(&*host)
                    .map(|s| game::filter_entry_from_stack(&*host, &s));
                if settings.should_effect_item(candidate.as_ref(), &self.state.config) {
                    game::mark_demagnetized(host, entity);
                }
            }
        }
    }
}

/// Command usages registered under `/simplemagnets`.
const COMMANDS: &[&str] = &[
    "simplemagnets",
    "simplemagnets status",
    "simplemagnets toggle",
    "simplemagnets range <integer>",
    "simplemagnets range items <integer>",
    "simplemagnets range xp <integer>",
    "simplemagnets items <word>",
    "simplemagnets xp <word>",
    "simplemagnets mode <word>",
    "simplemagnets durability <word>",
    "simplemagnets filter",
    "simplemagnets filter list",
    "simplemagnets filter add",
    "simplemagnets filter add <item>",
    "simplemagnets filter set <integer> <item>",
    "simplemagnets filter clear",
    "simplemagnets filter clear <integer>",
    "simplemagnets coil",
    "simplemagnets coil info",
    "simplemagnets coil range <integer> <integer> <integer>",
    "simplemagnets coil mode <word>",
    "simplemagnets coil durability <word>",
    "simplemagnets coil show_range <word>",
    "simplemagnets coil filter set <integer> <item>",
    "simplemagnets coil filter clear",
    "simplemagnets coil filter clear <integer>",
];

/// Reconstruct the flat token list from a Horizon `CommandInvocation` (`literals` + `arguments`).
fn invocation_tokens(host: &dyn Host, command: &CommandInvocation) -> Vec<String> {
    let mut out: Vec<String> = command.literals.clone();
    for arg in &command.arguments {
        let s = match &arg.value {
            CommandArgumentValue::String(v) => v.clone(),
            CommandArgumentValue::Integer(v) => v.to_string(),
            CommandArgumentValue::Long(v) => v.to_string(),
            CommandArgumentValue::Number(v) => v.to_string(),
            CommandArgumentValue::Boolean(v) => v.to_string(),
            CommandArgumentValue::Item(stack) => stack.item().id(host),
            _ => continue,
        };
        out.push(s);
    }
    out
}

fn execute_command(
    state: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    tokens: &[&str],
) -> Option<String> {
    if tokens.first().copied() != Some("simplemagnets") {
        return None;
    }
    let CommandSource::Player { player, .. } = source else {
        return Some("Run /simplemagnets as a player.".into());
    };
    let player_uuid = player.uuid();
    let cmd = match rules::parse_command(&tokens[1..]) {
        Ok(c) => c,
        Err(e) => return Some(e),
    };

    match cmd {
        MagnetCommand::Toggle => {
            let Some((slot, stack, kind)) = game::find_player_magnet(host, player_uuid) else {
                return Some("No magnet found in inventory.".into());
            };
            let now = game::toggle_magnet(host, player_uuid, slot, &stack, &state.config);
            Some(format!("{} turned {}.", kind.display_name(), if now { "ON" } else { "OFF" }))
        }
        MagnetCommand::Status => {
            let Some((_slot, stack, kind)) = game::find_player_magnet(host, player_uuid) else {
                return Some("No magnet found in inventory.".into());
            };
            let active = game::is_magnet_active(&stack);
            let settings = game::read_magnet_settings(&stack, &state.config);
            Some(rules::format_magnet_status(kind, active, &settings, &state.config))
        }
        MagnetCommand::SetItemRange(n) => {
            Some(update_advanced_magnet(state, host, player_uuid, |s, cfg| {
                let v = s.set_item_range(n, cfg);
                format!("Advanced Magnet item range set to {v}.")
            }))
        }
        MagnetCommand::SetXpRange(n) => {
            Some(update_advanced_magnet(state, host, player_uuid, |s, cfg| {
                let v = s.set_xp_range(n, cfg);
                format!("Advanced Magnet XP range set to {v}.")
            }))
        }
        MagnetCommand::SetBothRange(n) => {
            Some(update_advanced_magnet(state, host, player_uuid, |s, cfg| {
                let ir = s.set_item_range(n, cfg);
                let xr = s.set_xp_range(n, cfg);
                format!("Advanced Magnet item range set to {ir}, XP range set to {xr}.")
            }))
        }
        MagnetCommand::SetCollectItems(arg) => {
            Some(update_advanced_magnet(state, host, player_uuid, |s, _| {
                s.collect_items = arg.apply(s.collect_items);
                format!("Advanced Magnet item pickup: {}.", if s.collect_items { "ON" } else { "OFF" })
            }))
        }
        MagnetCommand::SetCollectXp(arg) => {
            Some(update_advanced_magnet(state, host, player_uuid, |s, _| {
                s.collect_xp = arg.apply(s.collect_xp);
                format!("Advanced Magnet XP pickup: {}.", if s.collect_xp { "ON" } else { "OFF" })
            }))
        }
        MagnetCommand::SetWhitelist(arg) => {
            Some(update_advanced_magnet(state, host, player_uuid, |s, _| {
                s.is_whitelist = arg.apply(s.is_whitelist);
                format!("Advanced Magnet mode: {}.", if s.is_whitelist { "whitelist" } else { "blacklist" })
            }))
        }
        MagnetCommand::SetDurability(arg) => {
            Some(update_advanced_magnet(state, host, player_uuid, |s, _| {
                s.is_filter_durability = arg.apply(s.is_filter_durability);
                format!("Advanced Magnet durability filter: {}.", if s.is_filter_durability { "ON" } else { "OFF" })
            }))
        }
        MagnetCommand::FilterList => {
            let Some((_slot, stack, MagnetKind::Advanced)) = game::find_player_magnet(host, player_uuid) else {
                return Some("Hold or carry an Advanced Magnet to inspect its filter.".into());
            };
            let s = game::read_magnet_settings(&stack, &state.config);
            let entries: Vec<String> = s
                .item_filter
                .iter()
                .enumerate()
                .filter_map(|(i, e)| e.as_ref().map(|x| format!("{i}:{}", x.encode())))
                .collect();
            if entries.is_empty() {
                Some(format!("Filter ({}): empty", if s.is_whitelist { "whitelist" } else { "blacklist" }))
            } else {
                Some(format!(
                    "Filter ({}): {}",
                    if s.is_whitelist { "whitelist" } else { "blacklist" },
                    entries.join(", ")
                ))
            }
        }
        MagnetCommand::FilterAdd { item_id, slot } => {
            let entry = if let Some(id) = item_id {
                rules::FilterEntry::simple(id)
            } else if let Some(p) = host.player(player_uuid)
                && let Some(living) = host.living(p.entity())
                && let Some(held) = living.hand_item(&*host, Hand::Main)
            {
                game::filter_entry_from_stack(&*host, &held)
            } else {
                return Some("Specify an item ID or hold an item in your main hand.".into());
            };
            Some(update_advanced_magnet(state, host, player_uuid, |s, _| match slot {
                Some(idx) => {
                    s.set_filter_slot(idx, Some(entry.clone()));
                    format!("Set filter slot {idx} to {}.", entry.encode())
                }
                None => match s.add_filter_entry(entry.clone()) {
                    Some(idx) => format!("Added {} to filter slot {idx}.", entry.encode()),
                    None => format!("Filter is full ({FILTER_SLOTS} slots)."),
                },
            }))
        }
        MagnetCommand::FilterClear { slot } => {
            Some(update_advanced_magnet(state, host, player_uuid, |s, _| match slot {
                Some(idx) => {
                    s.set_filter_slot(idx, None);
                    format!("Cleared filter slot {idx}.")
                }
                None => {
                    s.clear_filter();
                    "Cleared all magnet filter slots.".into()
                }
            }))
        }
        MagnetCommand::CoilInfo => {
            let Some((_dim, pos, s)) = find_nearby_coil(state, host, player_uuid) else {
                return Some("No Demagnetization Coil found within 16 blocks.".into());
            };
            Some(rules::format_coil_status(pos, &s, &state.config))
        }
        MagnetCommand::CoilRange { x, y, z } => {
            Some(update_nearby_coil(state, host, player_uuid, |s, cfg| {
                let rx = s.set_range_x(x, cfg);
                let ry = s.set_range_y(y, cfg);
                let rz = s.set_range_z(z, cfg);
                format!("Coil range set to ({rx},{ry},{rz}).")
            }))
        }
        MagnetCommand::CoilMode(arg) => {
            Some(update_nearby_coil(state, host, player_uuid, |s, cfg| {
                if !s.tier.has_filter(cfg) {
                    return "Basic Demagnetization Coil does not support filtering.".into();
                }
                s.filter_whitelist = arg.apply(s.filter_whitelist);
                format!("Coil mode: {}.", if s.filter_whitelist { "whitelist" } else { "blacklist" })
            }))
        }
        MagnetCommand::CoilDurability(arg) => {
            Some(update_nearby_coil(state, host, player_uuid, |s, cfg| {
                if !s.tier.has_filter(cfg) {
                    return "Basic Demagnetization Coil does not support filtering.".into();
                }
                s.filter_durability = arg.apply(s.filter_durability);
                format!("Coil durability filter: {}.", if s.filter_durability { "ON" } else { "OFF" })
            }))
        }
        MagnetCommand::CoilShowRange(arg) => {
            Some(update_nearby_coil(state, host, player_uuid, |s, _| {
                s.show_range = arg.apply(s.show_range);
                format!("Coil show_range: {}.", if s.show_range { "ON" } else { "OFF" })
            }))
        }
        MagnetCommand::CoilFilterSet { slot, item_id } => {
            Some(update_nearby_coil(state, host, player_uuid, |s, cfg| {
                if !s.tier.has_filter(cfg) {
                    return "Basic Demagnetization Coil does not support filtering.".into();
                }
                let entry = rules::FilterEntry::simple(item_id);
                s.set_filter_slot(slot, Some(entry.clone()));
                format!("Set coil filter slot {slot} to {}.", entry.encode())
            }))
        }
        MagnetCommand::CoilFilterClear { slot } => {
            Some(update_nearby_coil(state, host, player_uuid, |s, cfg| {
                if !s.tier.has_filter(cfg) {
                    return "Basic Demagnetization Coil does not support filtering.".into();
                }
                match slot {
                    Some(idx) => {
                        s.set_filter_slot(idx, None);
                        format!("Cleared coil filter slot {idx}.")
                    }
                    None => {
                        s.clear_filter();
                        "Cleared all coil filter slots.".into()
                    }
                }
            }))
        }
    }
}

fn update_advanced_magnet(
    state: &State,
    host: &mut dyn ServerHost,
    player_uuid: u128,
    edit: impl FnOnce(&mut rules::MagnetSettings, &Config) -> String,
) -> String {
    let Some((slot, stack, kind)) = game::find_player_magnet(host, player_uuid) else {
        return "No magnet found in inventory.".into();
    };
    if kind != MagnetKind::Advanced {
        return "Basic Magnet cannot be configured; craft an Advanced Magnet.".into();
    }
    let mut settings = game::read_magnet_settings(&stack, &state.config);
    let msg = edit(&mut settings, &state.config);
    let _ = game::edit_player_slot(host, player_uuid, slot, |s| {
        game::write_magnet_settings(s, &settings);
    });
    msg
}

fn find_nearby_coil(
    state: &State,
    host: &dyn ServerHost,
    player_uuid: u128,
) -> Option<(String, [i32; 3], CoilSettings)> {
    let p = host.player(player_uuid)?;
    let origin = p.entity().position(host)?;
    let dim = host.dimension().to_string();
    let guard = state.lock_coils();
    let pos = guard.nearest(&dim, origin, 16.0 * 16.0)?;
    let settings = guard.get(&dim, pos)?.clone();
    Some((dim, pos, settings))
}

fn update_nearby_coil(
    state: &State,
    host: &mut dyn ServerHost,
    player_uuid: u128,
    edit: impl FnOnce(&mut CoilSettings, &Config) -> String,
) -> String {
    let Some((dim, pos, mut settings)) = find_nearby_coil(state, host, player_uuid) else {
        return "No Demagnetization Coil found within 16 blocks.".into();
    };
    let msg = edit(&mut settings, &state.config);
    state.lock_coils().insert(dim, pos, settings);
    let _ = host.block_entity_sync(pos);
    msg
}

#[mod_api::horizon_mod]
impl Hooks for Simplemagnets {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let s = &self.state;

        // Network payload + keybind (`H`) matching SimpleMagnetsClient.
        r.payload_handlers()
            .registrar("1")
            .play_to_server(toggle_channel(), Arc::new(ToggleRequest(s.clone())));
        r.register_key_mapping(
            KeyRegistration::new(KEY_TOGGLE_ID, KEY_TOGGLE_DEFAULT)
                .label("simplemagnets.keys.toggle"),
        );

        // Magnet items.
        for id in [BASIC_MAGNET_ID, ADVANCED_MAGNET_ID] {
            let key = r.item_key(id);
            r.item_part(key, MagnetPart(s.clone()));
        }

        // Demagnetization Coil blocks and block entities.
        let basic_be = r
            .block_entity_type(BASIC_COIL_BE_ID)
            .blocks(&[BASIC_COIL_ID])
            .build();
        let adv_be = r
            .block_entity_type(ADVANCED_COIL_BE_ID)
            .blocks(&[ADVANCED_COIL_ID])
            .build();
        let _ = r.block_entity_part(
            &basic_be,
            CoilBlockEntityPart {
                state: s.clone(),
                tier: CoilTier::Basic,
            },
        );
        let _ = r.block_entity_part(
            &adv_be,
            CoilBlockEntityPart {
                state: s.clone(),
                tier: CoilTier::Advanced,
            },
        );

        let basic_block = r.block_key(BASIC_COIL_ID);
        r.block_part(
            basic_block,
            CoilBlockPart {
                state: s.clone(),
                tier: CoilTier::Basic,
            },
        );
        let adv_block = r.block_key(ADVANCED_COIL_ID);
        r.block_part(
            adv_block,
            CoilBlockPart {
                state: s.clone(),
                tier: CoilTier::Advanced,
            },
        );
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if host.consume_click(MOD_ID, KEY_TOGGLE_ID) {
            let _ = host.send_payload_to_server(&toggle_channel(), PayloadBytes(Vec::new()));
        }
    }

    fn entity_join_level(&self, host: &mut dyn ServerHost, event: &mut EntityJoinLevelEvent<'_>) -> Flow {
        if event.kind != "minecraft:item" {
            return Flow::Continue;
        }
        let Some(entity) = host.entity(event.entity) else {
            return Flow::Continue;
        };
        let Some(pos) = entity.position(&*host) else {
            return Flow::Continue;
        };
        let candidate = host
            .item_entity(entity)
            .and_then(|ie| ie.stack(&*host))
            .map(|st| game::filter_entry_from_stack(&*host, &st));
        let demag = self.state.lock_coils().is_demagnetized(
            event.dimension,
            pos,
            candidate.as_ref(),
            &self.state.config,
        );
        if demag {
            game::mark_demagnetized(host, entity);
        }
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let stack = &event.stack;
        let Some(kind) = game::magnet_kind(host, stack) else {
            return;
        };
        let active = game::is_magnet_active(stack);
        let settings = game::read_magnet_settings(stack, &self.state.config);
        let summary = rules::format_magnet_status(kind, active, &settings, &self.state.config);
        let color = if active { 0xFF55FF55 } else { 0xFFFF5555 };
        event.lines.push((Text::literal(summary), color));
        event.lines.push((
            Text::literal("Right-click or press H to toggle"),
            0xFFAAAAAA,
        ));
        if kind == MagnetKind::Advanced {
            event.lines.push((
                Text::literal("Shift+Right-click or /simplemagnets to configure"),
                0xFFAAAAAA,
            ));
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let owned = invocation_tokens(&*host, event.command);
        let refs: Vec<&str> = owned.iter().map(String::as_str).collect();
        match execute_command(&self.state, host, event.source, &refs) {
            None => Flow::Continue,
            Some(msg) => {
                let _ = host.commands().feedback(Text::literal(msg));
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_host_with_items() -> FakeHost {
        let mut host = FakeHost::new();
        let ids: Vec<Identifier> = [
            BASIC_MAGNET_ID,
            ADVANCED_MAGNET_ID,
            BASIC_COIL_ID,
            ADVANCED_COIL_ID,
            "minecraft:diamond",
            "minecraft:cobblestone",
        ]
        .into_iter()
        .map(|s| Identifier::parse(s).unwrap())
        .collect();
        let _ = host.registries.resolve_items(ids);
        host
    }

    fn item_key(host: &FakeHost, id: &str) -> ItemKey {
        let ident = Identifier::parse(id).unwrap();
        mod_api::prelude::ItemsHost::item_key(host, &ident).unwrap()
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Simplemagnets::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = make_host_with_items();
            let mut cmds = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            Simplemagnets::default().register_commands(&mut host, &mut event);
            assert!(cmds.len() >= 20);
        });
    }

    #[test]
    fn magnet_active_and_settings_round_trip_on_item_stack() {
        let host = make_host_with_items();
        let key = item_key(&host, ADVANCED_MAGNET_ID);
        let mut stack = ItemStack::new(key, 1).unwrap();
        assert!(!game::is_magnet_active(&stack));

        game::set_magnet_active(&mut stack, true);
        assert!(game::is_magnet_active(&stack));

        let cfg = Config::default();
        let mut settings = rules::MagnetSettings::with_config(&cfg);
        settings.set_item_range(11, &cfg);
        settings.set_xp_range(4, &cfg);
        settings.collect_xp = false;
        settings.is_whitelist = true;
        settings.is_filter_durability = true;
        settings.set_filter_slot(0, Some(rules::FilterEntry::simple("minecraft:diamond")));
        game::write_magnet_settings(&mut stack, &settings);

        let loaded = game::read_magnet_settings(&stack, &cfg);
        assert_eq!(loaded, settings);
    }

    #[test]
    fn coil_settings_nbt_round_trip_matches_upstream_keys() {
        let cfg = Config::default();
        let mut settings = CoilSettings::new(CoilTier::Advanced, &cfg);
        settings.set_range_x(5, &cfg);
        settings.set_range_y(2, &cfg);
        settings.set_range_z(4, &cfg);
        settings.filter_whitelist = true;
        settings.filter_durability = false;
        settings.show_range = true;
        settings.set_filter_slot(2, Some(rules::FilterEntry::simple("minecraft:cobblestone")));

        let mut nbt = Compound::new();
        game::write_coil_settings(&settings, &mut nbt);
        assert_eq!(game::nbt_int(&nbt, "rangeX"), Some(5));
        assert_eq!(game::nbt_int(&nbt, "rangeY"), Some(2));
        assert_eq!(game::nbt_int(&nbt, "rangeZ"), Some(4));
        assert_eq!(game::nbt_bool(&nbt, "filterWhitelist"), Some(true));
        assert_eq!(game::nbt_bool(&nbt, "filterDurability"), Some(false));
        assert_eq!(game::nbt_bool(&nbt, "showRange"), Some(true));

        let loaded = game::read_coil_settings(CoilTier::Advanced, &nbt, &cfg);
        assert_eq!(loaded, settings);
    }

    #[test]
    fn command_toggle_status_and_range_update_player_magnet() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Simplemagnets::default()))];
        testing::with_mods(entries.into(), || {
            let _world =
                mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = make_host_with_items();
            let adv_key = item_key(&host, ADVANCED_MAGNET_ID);
            let stack = ItemStack::new(adv_key, 1).unwrap();
            let p = host.join(1, 1);
            p.selected_slot = 0;
            p.slots.insert(0, stack);

            let mut state = State::default();
            state.config.play_toggle_sound = false; // FakeHost omits entity_position
            let player_ref = mod_api::prelude::PlayersHost::player(&host, 1).unwrap();
            let src = CommandSource::Player {
                player: player_ref,
                permission: PermissionLevel::All,
            };

            let status = execute_command(&state, &mut host, &src, &["simplemagnets", "status"]).unwrap();
            assert!(status.contains("Advanced Magnet [OFF]"));

            let toggled = execute_command(&state, &mut host, &src, &["simplemagnets", "toggle"]).unwrap();
            assert!(toggled.contains("ON"));

            let ranged = execute_command(
                &state,
                &mut host,
                &src,
                &["simplemagnets", "range", "items", "15"],
            )
            .unwrap();
            assert!(ranged.contains("11")); // clamped to max 11

            let mode = execute_command(
                &state,
                &mut host,
                &src,
                &["simplemagnets", "mode", "whitelist"],
            )
            .unwrap();
            assert!(mode.contains("whitelist"));

            let add = execute_command(
                &state,
                &mut host,
                &src,
                &["simplemagnets", "filter", "add", "minecraft:diamond"],
            )
            .unwrap();
            assert!(add.contains("minecraft:diamond"));

            let final_status =
                execute_command(&state, &mut host, &src, &["simplemagnets", "status"]).unwrap();
            assert!(final_status.contains("r=11"));
            assert!(final_status.contains("whitelist"));
            assert!(final_status.contains("filter:1/9"));
        });
    }

    #[test]
    fn basic_magnet_rejects_config_commands_and_toggles_cleanly() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Simplemagnets::default()))];
        testing::with_mods(entries.into(), || {
            let _world =
                mod_api::__private::PhaseOwner::scope(mod_api::__private::ModPhase::World);
            let mut host = make_host_with_items();
            let basic_key = item_key(&host, BASIC_MAGNET_ID);
            let stack = ItemStack::new(basic_key, 1).unwrap();
            let p = host.join(2, 2);
            p.selected_slot = 0;
            p.slots.insert(0, stack);

            let mut state = State::default();
            state.config.play_toggle_sound = false; // FakeHost omits entity_position
            let player_ref = mod_api::prelude::PlayersHost::player(&host, 2).unwrap();
            let src = CommandSource::Player {
                player: player_ref,
                permission: PermissionLevel::All,
            };

            let status = execute_command(&state, &mut host, &src, &["simplemagnets", "status"]).unwrap();
            assert!(status.contains("Basic Magnet [OFF]"));
            assert!(status.contains("range 5"));

            let reject = execute_command(&state, &mut host, &src, &["simplemagnets", "range", "8"]).unwrap();
            assert!(reject.contains("cannot be configured"));

            let toggled = execute_command(&state, &mut host, &src, &["simplemagnets", "toggle"]).unwrap();
            assert!(toggled.contains("Basic Magnet turned ON"));
        });
    }

    #[test]
    fn non_player_command_source_rejected_cleanly() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Simplemagnets::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = make_host_with_items();
            let state = State::default();
            let src = CommandSource::Console {
                permission: PermissionLevel::Admins,
            };
            let msg = execute_command(&state, &mut host, &src, &["simplemagnets", "toggle"]).unwrap();
            assert!(msg.contains("player"));
            assert!(execute_command(&state, &mut host, &src, &["other"]).is_none());
        });
    }
}
