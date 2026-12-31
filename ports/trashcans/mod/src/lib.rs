//! Horizon port of Trash Cans (`trashcans`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); thin host glue lives in `game.rs`;
//! Horizon `Hooks`, `Parts`, capability providers, and commands live here.
//!
//! Asset policy: `CLEAN_ROOM_ORIGINAL`. All textures, models, and lang files are original clean-room assets.
//! Clean-room data declarations live in `data/`, and the player's local jar is wired as a
//! Standalone `.hmod` with zero `[[jar]]` dependencies.

pub mod rules;
mod game;

use mod_api::*;
use rules::{MAX_DELETED_ITEMS, TrashCanKind, TrashCanState};

/// Commands registered by this mod.
/// Note: `<pos:block_pos>`, `<slot:integer>`, `<limit:integer>`, `<index:integer>`, and `<item:id>`/`<fluid:id>`
/// follow Horizon's command parser rules.
const COMMANDS: [&str; 14] = [
    "trashcans status",
    "trashcans info <pos:block_pos>",
    "trashcans void <pos:block_pos>",
    "trashcans filter_item <pos:block_pos> <slot:integer> <item:id>",
    "trashcans filter_item_clear <pos:block_pos> <slot:integer>",
    "trashcans filter_item_mode <pos:block_pos>",
    "trashcans filter_fluid <pos:block_pos> <slot:integer> <fluid:id>",
    "trashcans filter_fluid_clear <pos:block_pos> <slot:integer>",
    "trashcans filter_fluid_mode <pos:block_pos>",
    "trashcans energy_limit <pos:block_pos> <limit:integer>",
    "trashcans energy_step <pos:block_pos> <delta:integer>",
    "trashcans energy_toggle <pos:block_pos>",
    "trashcans deleted <pos:block_pos>",
    "trashcans restore <pos:block_pos> <index:integer>",
];

#[derive(Default)]
pub struct Trashcans;

/// Shared `BlockEntityPart` attached to all four trash can block entity types.
/// Note: `BlockEntityPart: BlockPart`, so we attach it ONLY via `r.block_entity_part`.
pub struct TrashCanPart(pub TrashCanKind);

#[mod_api::horizon_part]
impl BlockPart for TrashCanPart {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        // For Fluid and Ultimate trash cans, allow right-clicking with any fluid container
        // (water/lava/modded buckets) to immediately drain it into the void handler.
        if self.0.handles_fluids() {
            let side = Direction::ALL
                .into_iter()
                .find(|d| d.normal() == click.hit.face);
            if fluid_util::interact_with_fluid_handler(host, player, click.hand, level, click.pos, side) {
                return Some(InteractionResult::SuccessServer);
            }
        }
        Some(InteractionResult::TryWithEmptyHand)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let entity = host.block_entity(level, click.pos)?;
        let state = game::load_entity_state(&*host, entity, self.0);
        game::tell(
            host,
            click.player,
            format!(
                "{} | Use /trashcans info {} {} {} (filter_item, filter_fluid, energy_limit, deleted, restore)",
                state.format_status(click.pos),
                click.pos[0],
                click.pos[1],
                click.pos[2]
            ),
        );
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for TrashCanPart {
    fn block_entity_ticks(&self, _host: &dyn Host, _event: &mut BlockEntityTicksEvent<'_>) {
        // Held fluid/energy container GUI slots are not backed by a vanilla screen in this port
        // (API gap documented in STATUS.json); leave server ticking disabled to avoid no-op ticks.
    }

    fn block_entity_tick(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut BlockEntityTickEvent<'_>,
    ) {
        // Held fluid/energy container GUI slots are not backed by a vanilla screen in this port
        // (API gap documented in STATUS.json); pipes and right-click fluid buckets void directly.
        *event.reply = BlockEntityTickReply::Unchanged;
    }
}

/// Voiding `ITEMS` capability handler for Item and Ultimate trash cans.
struct TrashCanItemVoidHandler {
    at: BlockSide,
    kind: TrashCanKind,
}

impl ResourceHandler<ItemResource> for TrashCanItemVoidHandler {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, _host: &mut dyn ServerHost, _index: usize) -> Option<ItemResource> {
        None
    }

    fn amount(&self, _host: &mut dyn ServerHost, _index: usize) -> u32 {
        0
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        if index != 0 || !self.is_valid(host, index, resource) {
            return 0;
        }
        i32::MAX as u32
    }

    fn is_valid(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> bool {
        if index != 0 {
            return false;
        }
        let Some(entity) = host.block_entity(self.at.level, self.at.pos) else {
            return false;
        };
        let state = game::load_entity_state(&*host, entity, self.kind);
        let id = game::item_resource_id(&*host, resource);
        state.can_accept_item(&id)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &ItemResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || amount == 0 {
            return 0;
        }
        let Some(entity) = host.block_entity(self.at.level, self.at.pos) else {
            return 0;
        };
        let mut state = game::load_entity_state(&*host, entity, self.kind);
        let id = game::item_resource_id(&*host, resource);
        let stack = resource.as_stack();
        let max_stack = game::max_stack_of(&*host, stack);
        let comp_key = game::components_key(stack);
        let voided = state.void_item(&id, amount, max_stack, &comp_key);
        if voided > 0 {
            game::save_entity_state(host, entity, &state);
        }
        voided
    }

    fn extract(
        &self,
        _host: &mut dyn ServerHost,
        _tx: &Transaction,
        _index: usize,
        _resource: &ItemResource,
        _amount: u32,
    ) -> u32 {
        0
    }
}

/// Voiding `FLUIDS` capability handler for Fluid and Ultimate trash cans.
struct TrashCanFluidVoidHandler {
    at: BlockSide,
    kind: TrashCanKind,
}

impl ResourceHandler<FluidResource> for TrashCanFluidVoidHandler {
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        1
    }

    fn resource(&self, _host: &mut dyn ServerHost, _index: usize) -> Option<FluidResource> {
        None
    }

    fn amount(&self, _host: &mut dyn ServerHost, _index: usize) -> u32 {
        0
    }

    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &FluidResource) -> u32 {
        if index != 0 || !self.is_valid(host, index, resource) {
            return 0;
        }
        i32::MAX as u32
    }

    fn is_valid(&self, host: &mut dyn ServerHost, index: usize, resource: &FluidResource) -> bool {
        if index != 0 {
            return false;
        }
        let Some(entity) = host.block_entity(self.at.level, self.at.pos) else {
            return false;
        };
        let Some(fluid_id) = game::fluid_resource_id(&*host, resource) else {
            return false;
        };
        let state = game::load_entity_state(&*host, entity, self.kind);
        state.can_accept_fluid(&fluid_id)
    }

    fn insert(
        &self,
        host: &mut dyn ServerHost,
        _tx: &Transaction,
        index: usize,
        resource: &FluidResource,
        amount: u32,
    ) -> u32 {
        if index != 0 || amount == 0 {
            return 0;
        }
        let Some(entity) = host.block_entity(self.at.level, self.at.pos) else {
            return 0;
        };
        let Some(fluid_id) = game::fluid_resource_id(&*host, resource) else {
            return 0;
        };
        let mut state = game::load_entity_state(&*host, entity, self.kind);
        let voided = state.void_fluid(&fluid_id, amount);
        if voided > 0 {
            game::save_entity_state(host, entity, &state);
        }
        voided
    }

    fn extract(
        &self,
        _host: &mut dyn ServerHost,
        _tx: &Transaction,
        _index: usize,
        _resource: &FluidResource,
        _amount: u32,
    ) -> u32 {
        0
    }
}

/// Voiding `ENERGY` capability handler for Energy and Ultimate trash cans.
struct TrashCanEnergyVoidHandler {
    at: BlockSide,
    kind: TrashCanKind,
}

impl EnergyHandler for TrashCanEnergyVoidHandler {
    fn amount(&self, _host: &mut dyn ServerHost) -> u32 {
        0
    }

    fn capacity(&self, _host: &mut dyn ServerHost) -> u32 {
        i32::MAX as u32
    }

    fn insert(&self, host: &mut dyn ServerHost, _tx: &Transaction, amount: u32) -> u32 {
        if amount == 0 {
            return 0;
        }
        let Some(entity) = host.block_entity(self.at.level, self.at.pos) else {
            return 0;
        };
        let mut state = game::load_entity_state(&*host, entity, self.kind);
        let accepted = state.void_energy(amount);
        if accepted > 0 {
            game::save_entity_state(host, entity, &state);
        }
        accepted
    }

    fn extract(&self, _host: &mut dyn ServerHost, _tx: &Transaction, _amount: u32) -> u32 {
        0
    }
}

#[mod_api::horizon_mod]
impl Hooks for Trashcans {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for kind in TrashCanKind::ALL {
            let be_key = r
                .block_entity_type(kind.short_id())
                .blocks(&[kind.id()])
                .build();
            let _ = r.block_entity_part(&be_key, TrashCanPart(kind));

            if kind.handles_items() {
                r.block_entity_capability_offer_before_game(&ITEMS, &be_key, move |_, _, _, offer| {
                    offer.offer(move |_, at| {
                        Box::new(TrashCanItemVoidHandler { at, kind })
                    });
                });
            }
            if kind.handles_fluids() {
                r.block_entity_capability_offer_before_game(&FLUIDS, &be_key, move |_, _, _, offer| {
                    offer.offer(move |_, at| {
                        Box::new(TrashCanFluidVoidHandler { at, kind })
                    });
                });
            }
            if kind.handles_energy() {
                r.block_entity_capability_offer_before_game(&ENERGY, &be_key, move |_, _, _, offer| {
                    offer.offer(move |_, at| {
                        Box::new(TrashCanEnergyVoidHandler { at, kind })
                    });
                });
            }
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match run_command(host, event.source, event.command) {
            None => Flow::Continue,
            Some(msg) => {
                game::feedback(host, msg);
                Flow::Cancel
            }
        }
    }
}

fn resolve_trash_can(
    host: &dyn Host,
    command: &CommandInvocation,
) -> Result<(LevelRef, [i32; 3], BlockEntityRef, TrashCanKind, TrashCanState), String> {
    let Some(CommandArgumentValue::BlockPos(pos)) = command.argument("pos") else {
        return Err("Missing block position.".to_owned());
    };
    let Some(dim_id) = game::dimension_id_of(host, command.dimension) else {
        return Err("Unknown command dimension.".to_owned());
    };
    let Some(level) = host.level(&dim_id) else {
        return Err(format!("Level {dim_id} is not loaded."));
    };
    let Some(entity) = host.block_entity(level, *pos) else {
        return Err(format!("No block entity at [{}, {}, {}].", pos[0], pos[1], pos[2]));
    };
    let Some(kind) = game::kind_of_entity(host, entity) else {
        return Err(format!("Block at [{}, {}, {}] is not a Trash Can.", pos[0], pos[1], pos[2]));
    };
    let state = game::load_entity_state(host, entity, kind);
    Ok((level, *pos, entity, kind, state))
}

fn arg_int(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name) {
        Some(CommandArgumentValue::Integer(v)) => Some(*v),
        _ => None,
    }
}

fn arg_id(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name) {
        Some(CommandArgumentValue::String(s)) => Some(s.clone()),
        Some(CommandArgumentValue::Id(id)) => Some(id.to_string()),
        _ => None,
    }
}

fn run_command(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"trashcans") {
        return None;
    }

    let reply = match words.as_slice() {
        ["trashcans", "status"] => {
            format!(
                "Trash Cans v0.1.0-alpha.1 | {} blocks (item, liquid, energy, ultimate) | filter slots: {} | max history: {} | energy limit range: {}..={} FE/t (default {})",
                rules::ALL_BLOCKS.len(),
                rules::FILTER_SLOTS,
                MAX_DELETED_ITEMS,
                rules::MIN_ENERGY_LIMIT,
                rules::MAX_ENERGY_LIMIT,
                rules::DEFAULT_ENERGY_LIMIT
            )
        }
        ["trashcans", "info"] => match resolve_trash_can(&*host, command) {
            Ok((_, pos, _, _, state)) => state.format_status(pos),
            Err(e) => e,
        },
        ["trashcans", "void"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("Only a player can void their held item.".to_owned());
            };
            let uuid = player.uuid();
            let (_level, pos, entity, _kind, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_items() {
                return Some(format!("{} cannot void items.", state.kind.display_name()));
            }
            let place = ItemPlace::PlayerHand {
                player: uuid,
                hand: Hand::Main,
            };
            let Some(held) = place.stack(host) else {
                return Some("Hold an item in your main hand to void it.".to_owned());
            };
            let item_id = held.item().id(&*host);
            let count = held.count();
            let max_stack = game::max_stack_of(&*host, &held);
            let comp_key = game::components_key(&held);
            if !state.can_accept_item(&item_id) {
                return Some(format!("{} rejected by filter.", item_id));
            }
            let resource = ItemResource::of(&held);
            let taken = host
                .transaction(|host, tx| {
                    let removed = place.extract(host, tx, &resource, count);
                    if removed == 0 {
                        return Err(());
                    }
                    let voided = state.void_item(&item_id, removed, max_stack, &comp_key);
                    if voided == 0 || !game::save_entity_state(host, entity, &state) {
                        return Err(());
                    }
                    Ok(voided)
                })
                .unwrap_or(0);
            if taken > 0 {
                format!(
                    "Voided {}x {} into {} at [{}, {}, {}].",
                    taken, item_id, state.kind.display_name(), pos[0], pos[1], pos[2]
                )
            } else {
                "Failed to void held item.".to_owned()
            }
        }
        ["trashcans", "filter_item"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_items() {
                return Some(format!("{} has no item filter.", state.kind.display_name()));
            }
            let Some(slot) = arg_int(command, "slot").and_then(|s| usize::try_from(s).ok()) else {
                return Some("Slot must be an integer 0..=8.".to_owned());
            };
            let Some(item_id) = arg_id(command, "item") else {
                return Some("Missing item id.".to_owned());
            };
            if let Err(err) = state.item_filter.set_slot(slot, Some(item_id.clone())) {
                return Some(err.to_owned());
            }
            game::save_entity_state(host, entity, &state);
            format!(
                "Set item filter slot {} to {} ({}).",
                slot,
                item_id,
                state.item_filter.mode_label()
            )
        }
        ["trashcans", "filter_item_clear"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_items() {
                return Some(format!("{} has no item filter.", state.kind.display_name()));
            }
            let Some(slot) = arg_int(command, "slot").and_then(|s| usize::try_from(s).ok()) else {
                return Some("Slot must be an integer 0..=8.".to_owned());
            };
            if let Err(err) = state.item_filter.clear_slot(slot) {
                return Some(err.to_owned());
            }
            game::save_entity_state(host, entity, &state);
            format!("Cleared item filter slot {}.", slot)
        }
        ["trashcans", "filter_item_mode"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_items() {
                return Some(format!("{} has no item filter.", state.kind.display_name()));
            }
            state.item_filter.toggle_whitelist();
            game::save_entity_state(host, entity, &state);
            format!("Item filter mode: {}.", state.item_filter.mode_label())
        }
        ["trashcans", "filter_fluid"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_fluids() {
                return Some(format!("{} has no fluid filter.", state.kind.display_name()));
            }
            let Some(slot) = arg_int(command, "slot").and_then(|s| usize::try_from(s).ok()) else {
                return Some("Slot must be an integer 0..=8.".to_owned());
            };
            let Some(fluid_id) = arg_id(command, "fluid") else {
                return Some("Missing fluid id.".to_owned());
            };
            if let Err(err) = state.fluid_filter.set_slot(slot, Some(fluid_id.clone())) {
                return Some(err.to_owned());
            }
            game::save_entity_state(host, entity, &state);
            format!(
                "Set fluid filter slot {} to {} ({}).",
                slot,
                fluid_id,
                state.fluid_filter.mode_label()
            )
        }
        ["trashcans", "filter_fluid_clear"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_fluids() {
                return Some(format!("{} has no fluid filter.", state.kind.display_name()));
            }
            let Some(slot) = arg_int(command, "slot").and_then(|s| usize::try_from(s).ok()) else {
                return Some("Slot must be an integer 0..=8.".to_owned());
            };
            if let Err(err) = state.fluid_filter.clear_slot(slot) {
                return Some(err.to_owned());
            }
            game::save_entity_state(host, entity, &state);
            format!("Cleared fluid filter slot {}.", slot)
        }
        ["trashcans", "filter_fluid_mode"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_fluids() {
                return Some(format!("{} has no fluid filter.", state.kind.display_name()));
            }
            state.fluid_filter.toggle_whitelist();
            game::save_entity_state(host, entity, &state);
            format!("Fluid filter mode: {}.", state.fluid_filter.mode_label())
        }
        ["trashcans", "energy_limit"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_energy() {
                return Some(format!("{} does not handle energy.", state.kind.display_name()));
            }
            let Some(limit) = arg_int(command, "limit") else {
                return Some("Missing limit integer.".to_owned());
            };
            let clamped = state.energy.set_limit(i64::from(limit));
            state.energy.limited = true;
            game::save_entity_state(host, entity, &state);
            format!("Energy transfer limit set to Max {} FE/t (Limited).", clamped)
        }
        ["trashcans", "energy_step"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_energy() {
                return Some(format!("{} does not handle energy.", state.kind.display_name()));
            }
            let Some(delta) = arg_int(command, "delta") else {
                return Some("Missing delta integer.".to_owned());
            };
            let next = match state.energy.adjust_limit(delta) {
                Ok(v) => v,
                Err(err) => return Some(err.to_owned()),
            };
            game::save_entity_state(host, entity, &state);
            let mode = if state.energy.limited { "Limited" } else { "Unlimited" };
            format!("Energy transfer limit adjusted to Max {} FE/t ({}).", next, mode)
        }
        ["trashcans", "energy_toggle"] => {
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            if !state.kind.handles_energy() {
                return Some(format!("{} does not handle energy.", state.kind.display_name()));
            }
            let limited = state.energy.toggle_limited();
            game::save_entity_state(host, entity, &state);
            if limited {
                format!("Energy transfer limit: Limited (Max {} FE/t).", state.energy.limit)
            } else {
                "Energy transfer limit: Unlimited.".to_owned()
            }
        }
        ["trashcans", "deleted"] => match resolve_trash_can(&*host, command) {
            Ok((_, _, _, _, state)) => state.format_deleted_list(),
            Err(e) => e,
        },
        ["trashcans", "restore"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("Only a player can restore deleted items.".to_owned());
            };
            let uuid = player.uuid();
            let (_, _, entity, _, mut state) = match resolve_trash_can(&*host, command) {
                Ok(ok) => ok,
                Err(e) => return Some(e),
            };
            let Some(index) = arg_int(command, "index").and_then(|i| usize::try_from(i).ok()) else {
                return Some("Index must be a non-negative integer.".to_owned());
            };
            let entry = match state.restore_deleted(index) {
                Ok(e) => e,
                Err(err) => return Some(err.to_owned()),
            };
            let given = game::give_item(host, uuid, &entry.item_id, entry.count);
            if given < entry.count {
                // Put the un-given remainder back at its original index so ordering is preserved.
                let mut remainder = entry.clone();
                remainder.count -= given;
                let insert_at = index.min(state.deleted_items.len());
                state.deleted_items.insert(insert_at, remainder);
                state.deleted_items.truncate(MAX_DELETED_ITEMS);
            }
            game::save_entity_state(host, entity, &state);
            if given == 0 {
                "Inventory full — could not restore item.".to_owned()
            } else if given < entry.count {
                format!("Restored {}x {} ({} remained in history).", given, entry.item_id, entry.count - given)
            } else {
                format!("Restored {}x {}.", given, entry.item_id)
            }
        }
        _ => return None,
    };

    Some(reply)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn with_trashcans<R>(f: impl FnOnce(&mut FakeHost) -> R) -> R {
        let entries = vec![ModEntry::new("trashcans_horizon", Box::new(Trashcans))];
        testing::with_mods(entries.into(), || {
            let install_entries = vec![ModEntry::new("trashcans_horizon", Box::new(Trashcans))];
            mod_api::__private::part_tests::install_parts_fixture(&install_entries).unwrap();
            let be_types: Vec<&str> = rules::ALL_BLOCKS.to_vec();
            mod_api::__private::resolve_block_entity_types(
                be_types.iter().copied(),
                |id| be_types.iter().position(|name| *name == id),
            )
            .unwrap();
            mod_api::__private::mark_game_thread();
            let mut host = FakeHost::new();
            host.registries
                .resolve_items(
                    [
                        "minecraft:cobblestone",
                        "minecraft:diamond_block",
                        "minecraft:dirt",
                        "minecraft:stone",
                        rules::BLOCK_ITEM,
                        rules::BLOCK_LIQUID,
                        rules::BLOCK_ENERGY,
                        rules::BLOCK_ULTIMATE,
                    ]
                    .into_iter()
                    .map(|id| Identifier::parse(id).unwrap()),
                )
                .unwrap();
            host.registries
                .resolve_fluids(["minecraft:water", "minecraft:lava", "mekanism:nuclear_waste"])
                .unwrap();
            f(&mut host)
        })
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        with_trashcans(|_host| {
            assert!(rules::is_valid_id(rules::MOD_ID));
            assert_eq!(TrashCanKind::ALL.len(), 4);
        });
    }

    #[test]
    fn item_trash_can_voids_and_records_deleted_history() {
        with_trashcans(|host| {
            let pos = [1, 64, 1];
            host.level.block_entity(pos).of_type(rules::BLOCK_ITEM);
            let h: &mut dyn ServerHost = host;
            let level = h.level("minecraft:overworld").unwrap();
            let cap = level.capability(h, &ITEMS, pos, None).expect("ITEMS cap missing");
            let cobble = ItemResource::of(&ItemStack::new(h.item_key(&Identifier::parse("minecraft:cobblestone").unwrap()).unwrap(), 1).unwrap());
            let inserted = h
                .transaction(|h, tx| Ok::<u32, ()>(cap.insert(h, tx, 0, &cobble, 16)))
                .unwrap();
            assert_eq!(inserted, 16);
            assert_eq!(cap.amount(h, 0), 0);

            let entity = h.block_entity(level, pos).unwrap();
            let state = game::load_entity_state(&*h, entity, TrashCanKind::Item);
            assert_eq!(state.items_voided, 16);
            assert_eq!(state.deleted_items.len(), 1);
            assert_eq!(state.deleted_items[0].item_id, "minecraft:cobblestone");
            assert_eq!(state.deleted_items[0].count, 16);
        });
    }

    #[test]
    fn item_trash_can_respects_whitelist_and_blacklist() {
        with_trashcans(|host| {
            let pos = [2, 64, 1];
            host.level.block_entity(pos).of_type(rules::BLOCK_ITEM);
            let h: &mut dyn ServerHost = host;
            let level = h.level("minecraft:overworld").unwrap();
            let entity = h.block_entity(level, pos).unwrap();
            let mut state = TrashCanState::new(TrashCanKind::Item);
            state.item_filter.set_slot(0, Some("minecraft:diamond_block".to_owned())).unwrap();
            game::save_entity_state(h, entity, &state);

            let cap = level.capability(h, &ITEMS, pos, None).unwrap();
            let diamond = ItemResource::of(&ItemStack::new(h.item_key(&Identifier::parse("minecraft:diamond_block").unwrap()).unwrap(), 1).unwrap());
            let dirt = ItemResource::of(&ItemStack::new(h.item_key(&Identifier::parse("minecraft:dirt").unwrap()).unwrap(), 1).unwrap());

            // Blacklist mode: diamond rejected, dirt accepted.
            assert!(!cap.is_valid(h, 0, &diamond));
            assert!(cap.is_valid(h, 0, &dirt));

            // Switch to whitelist mode: diamond accepted, dirt rejected.
            state.item_filter.toggle_whitelist();
            game::save_entity_state(h, entity, &state);
            assert!(cap.is_valid(h, 0, &diamond));
            assert!(!cap.is_valid(h, 0, &dirt));
        });
    }

    #[test]
    fn fluid_trash_can_voids_matching_fluids_and_blocks_filtered() {
        with_trashcans(|host| {
            let pos = [3, 64, 1];
            host.level.block_entity(pos).of_type(rules::BLOCK_LIQUID);
            let h: &mut dyn ServerHost = host;
            let level = h.level("minecraft:overworld").unwrap();
            let cap = level.capability(h, &FLUIDS, pos, None).expect("FLUIDS cap missing");
            let water = FluidResource::of(&FluidStack::new(h.fluid_key("minecraft:water").unwrap(), 1000));
            let lava = FluidResource::of(&FluidStack::new(h.fluid_key("minecraft:lava").unwrap(), 1000));

            let voided = h
                .transaction(|h, tx| Ok::<u32, ()>(cap.insert(h, tx, 0, &water, 2500)))
                .unwrap();
            assert_eq!(voided, 2500);
            assert_eq!(cap.amount(h, 0), 0);

            let entity = h.block_entity(level, pos).unwrap();
            let mut state = game::load_entity_state(&*h, entity, TrashCanKind::Liquid);
            assert_eq!(state.fluids_voided_mb, 2500);
            state.fluid_filter.set_slot(0, Some("minecraft:lava".to_owned())).unwrap();
            game::save_entity_state(h, entity, &state);

            assert!(!cap.is_valid(h, 0, &lava));
            assert!(cap.is_valid(h, 0, &water));
        });
    }

    #[test]
    fn energy_trash_can_respects_unlimited_and_limited_caps() {
        with_trashcans(|host| {
            let pos = [4, 64, 1];
            host.level.block_entity(pos).of_type(rules::BLOCK_ENERGY);
            let h: &mut dyn ServerHost = host;
            let level = h.level("minecraft:overworld").unwrap();
            let cap = level.capability(h, &ENERGY, pos, None).expect("ENERGY cap missing");

            // Unlimited by default.
            let accepted = h
                .transaction(|h, tx| Ok::<u32, ()>(cap.insert(h, tx, 50_000)))
                .unwrap();
            assert_eq!(accepted, 50_000);
            assert_eq!(cap.amount(h), 0);

            // Enable limit at 1_200 FE/t.
            let entity = h.block_entity(level, pos).unwrap();
            let mut state = game::load_entity_state(&*h, entity, TrashCanKind::Energy);
            state.energy.set_limit(1_200);
            state.energy.limited = true;
            game::save_entity_state(h, entity, &state);

            let capped = h
                .transaction(|h, tx| Ok::<u32, ()>(cap.insert(h, tx, 50_000)))
                .unwrap();
            assert_eq!(capped, 1_200);

            let updated = game::load_entity_state(&*h, entity, TrashCanKind::Energy);
            assert_eq!(updated.energy_voided_fe, 51_200);
        });
    }

    #[test]
    fn ultimate_trash_can_exposes_all_three_capabilities() {
        with_trashcans(|host| {
            let pos = [5, 64, 1];
            host.level.block_entity(pos).of_type(rules::BLOCK_ULTIMATE);
            let h: &mut dyn ServerHost = host;
            let level = h.level("minecraft:overworld").unwrap();
            assert!(level.capability(h, &ITEMS, pos, None).is_some());
            assert!(level.capability(h, &FLUIDS, pos, None).is_some());
            assert!(level.capability(h, &ENERGY, pos, None).is_some());
        });
    }

    #[test]
    fn item_trash_can_does_not_expose_fluid_or_energy_capabilities() {
        with_trashcans(|host| {
            let pos = [6, 64, 1];
            host.level.block_entity(pos).of_type(rules::BLOCK_ITEM);
            let h: &mut dyn ServerHost = host;
            let level = h.level("minecraft:overworld").unwrap();
            let items = level.capability(h, &ITEMS, pos, None).expect("ITEMS cap missing");
            assert_eq!(items.owner(), "trashcans");
            assert_eq!(items.size(h), 1);
            // FakeHost's default FLUIDS mock reports Some(0 tanks) for every block entity;
            // verify our voiding provider is NOT attached on Item Trash Can.
            if let Some(fluids) = level.capability(h, &FLUIDS, pos, None) {
                assert_ne!(fluids.owner(), "trashcans");
                assert_eq!(fluids.size(h), 0);
            }
            assert!(level.capability(h, &ENERGY, pos, None).is_none());
        });
    }

    #[test]
    fn nbt_round_trip_preserves_filters_history_and_energy_settings() {
        let mut state = TrashCanState::new(TrashCanKind::Ultimate);
        state.item_filter.set_slot(0, Some("minecraft:cobblestone".to_owned())).unwrap();
        state.item_filter.set_slot(8, Some("minecraft:gravel".to_owned())).unwrap();
        state.item_filter.whitelist = true;
        state.fluid_filter.set_slot(3, Some("minecraft:water".to_owned())).unwrap();
        state.void_item("minecraft:cobblestone", 12, 64, "d=0;c=test\tkey\nline");
        state.void_fluid("minecraft:lava", 500);
        state.energy.set_limit(42_000);
        state.energy.limited = true;
        state.void_energy(10_000);

        let tag = game::write_state(&state);
        let decoded = game::read_state(TrashCanKind::Ultimate, &tag);
        assert_eq!(decoded, state);
    }

    #[test]
    fn command_status_and_energy_limit_work_on_fake_host() {
        with_trashcans(|host| {
            let pos = [10, 64, 10];
            host.level.block_entity(pos).of_type(rules::BLOCK_ENERGY);
            let h: &mut dyn ServerHost = host;
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let status_inv = CommandInvocation::new(
                vec!["trashcans".into(), "status".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let msg = run_command(h, &source, &status_inv).unwrap();
            assert!(msg.contains("Trash Cans"));

            let limit_inv = CommandInvocation::new(
                vec!["trashcans".into(), "energy_limit".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(pos)),
                    CommandArgument::new("limit".into(), CommandArgumentValue::Integer(2500)),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let limit_msg = run_command(h, &source, &limit_inv).unwrap();
            assert!(limit_msg.contains("2500 FE/t"));

            let level = h.level("minecraft:overworld").unwrap();
            let entity = h.block_entity(level, pos).unwrap();
            let saved = game::load_entity_state(&*h, entity, TrashCanKind::Energy);
            assert!(saved.energy.limited);
            assert_eq!(saved.energy.limit, 2500);
        });
    }

    #[test]
    fn filter_item_commands_persist_toggle_clear_and_validate() {
        with_trashcans(|host| {
            let item_pos = [11, 100, 10];
            let energy_pos = [12, 100, 10];
            host.level.block_entity(item_pos).of_type(rules::BLOCK_ITEM);
            host.level.block_entity(energy_pos).of_type(rules::BLOCK_ENERGY);
            let h: &mut dyn ServerHost = host;
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let set_inv = CommandInvocation::new(
                vec!["trashcans".into(), "filter_item".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(item_pos)),
                    CommandArgument::new("slot".into(), CommandArgumentValue::Integer(2)),
                    CommandArgument::new("item".into(), CommandArgumentValue::Id(Identifier::parse("minecraft:diamond_block").unwrap())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &set_inv).unwrap().contains("minecraft:diamond_block"));

            let mode_inv = CommandInvocation::new(
                vec!["trashcans".into(), "filter_item_mode".into()],
                vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(item_pos))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &mode_inv).unwrap().contains("Whitelist"));

            let clear_inv = CommandInvocation::new(
                vec!["trashcans".into(), "filter_item_clear".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(item_pos)),
                    CommandArgument::new("slot".into(), CommandArgumentValue::Integer(2)),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &clear_inv).unwrap().contains("Cleared item filter slot 2"));

            // Reject item filter command on energy trash can.
            let bad_kind = CommandInvocation::new(
                vec!["trashcans".into(), "filter_item_mode".into()],
                vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(energy_pos))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &bad_kind).unwrap().contains("no item filter"));

            let level = h.level("minecraft:overworld").unwrap();
            let entity = h.block_entity(level, item_pos).unwrap();
            let saved = game::load_entity_state(&*h, entity, TrashCanKind::Item);
            assert!(saved.item_filter.whitelist);
            assert_eq!(saved.item_filter.get_slot(2), None);
        });
    }

    #[test]
    fn liquid_filter_commands_and_radioactive_fluid_guard() {
        with_trashcans(|host| {
            let pos = [13, 100, 10];
            host.level.block_entity(pos).of_type(rules::BLOCK_LIQUID);
            let h: &mut dyn ServerHost = host;
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let set_inv = CommandInvocation::new(
                vec!["trashcans".into(), "filter_fluid".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(pos)),
                    CommandArgument::new("slot".into(), CommandArgumentValue::Integer(0)),
                    CommandArgument::new("fluid".into(), CommandArgumentValue::Id(Identifier::parse("minecraft:lava").unwrap())),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &set_inv).unwrap().contains("minecraft:lava"));

            let mode_inv = CommandInvocation::new(
                vec!["trashcans".into(), "filter_fluid_mode".into()],
                vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(pos))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &mode_inv).unwrap().contains("Whitelist"));

            let clear_inv = CommandInvocation::new(
                vec!["trashcans".into(), "filter_fluid_clear".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(pos)),
                    CommandArgument::new("slot".into(), CommandArgumentValue::Integer(0)),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &clear_inv).unwrap().contains("Cleared fluid filter slot 0"));

            // Even if allowed by filter, radioactive waste is blocked by default config.
            let level = h.level("minecraft:overworld").unwrap();
            let cap = level.capability(h, &FLUIDS, pos, None).unwrap();
            let waste = FluidResource::of(&FluidStack::new(h.fluid_key("mekanism:nuclear_waste").unwrap(), 1000));
            assert!(!cap.is_valid(h, 0, &waste));
        });
    }

    #[test]
    fn energy_step_and_toggle_commands_work_and_validate() {
        with_trashcans(|host| {
            let pos = [14, 100, 10];
            host.level.block_entity(pos).of_type(rules::BLOCK_ENERGY);
            let h: &mut dyn ServerHost = host;
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let step_inv = CommandInvocation::new(
                vec!["trashcans".into(), "energy_step".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(pos)),
                    CommandArgument::new("delta".into(), CommandArgumentValue::Integer(500)),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &step_inv).unwrap().contains("10500 FE/t"));

            let bad_step = CommandInvocation::new(
                vec!["trashcans".into(), "energy_step".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(pos)),
                    CommandArgument::new("delta".into(), CommandArgumentValue::Integer(0)),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &bad_step).unwrap().contains("1..=100000"));

            let toggle_inv = CommandInvocation::new(
                vec!["trashcans".into(), "energy_toggle".into()],
                vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(pos))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &toggle_inv).unwrap().contains("Limited"));
            assert!(run_command(h, &source, &toggle_inv).unwrap().contains("Unlimited"));

            let level = h.level("minecraft:overworld").unwrap();
            let entity = h.block_entity(level, pos).unwrap();
            let saved = game::load_entity_state(&*h, entity, TrashCanKind::Energy);
            assert!(!saved.energy.limited);
            assert_eq!(saved.energy.limit, 10_500);
        });
    }

    #[test]
    fn ultimate_trash_can_voids_all_three_with_independent_filters() {
        with_trashcans(|host| {
            let pos = [15, 100, 10];
            host.level.block_entity(pos).of_type(rules::BLOCK_ULTIMATE);
            let h: &mut dyn ServerHost = host;
            let level = h.level("minecraft:overworld").unwrap();
            let entity = h.block_entity(level, pos).unwrap();
            let mut state = TrashCanState::new(TrashCanKind::Ultimate);
            state.item_filter.set_slot(0, Some("minecraft:diamond_block".to_owned())).unwrap();
            state.fluid_filter.set_slot(0, Some("minecraft:lava".to_owned())).unwrap();
            state.energy.set_limit(800);
            state.energy.limited = true;
            game::save_entity_state(h, entity, &state);

            let items = level.capability(h, &ITEMS, pos, None).unwrap();
            let fluids = level.capability(h, &FLUIDS, pos, None).unwrap();
            let energy = level.capability(h, &ENERGY, pos, None).unwrap();

            let cobble = ItemResource::of(&ItemStack::of(h.item_key(&Identifier::parse("minecraft:cobblestone").unwrap()).unwrap()));
            let diamond = ItemResource::of(&ItemStack::of(h.item_key(&Identifier::parse("minecraft:diamond_block").unwrap()).unwrap()));
            let water = FluidResource::of(&FluidStack::new(h.fluid_key("minecraft:water").unwrap(), 1000));
            let lava = FluidResource::of(&FluidStack::new(h.fluid_key("minecraft:lava").unwrap(), 1000));

            let (i_ok, i_bad, f_ok, f_bad, e_ok) = h
                .transaction(|h, tx| {
                    Ok::<_, ()>((
                        items.insert(h, tx, 0, &cobble, 10),
                        items.insert(h, tx, 0, &diamond, 5),
                        fluids.insert(h, tx, 0, &water, 1500),
                        fluids.insert(h, tx, 0, &lava, 500),
                        energy.insert(h, tx, 5000),
                    ))
                })
                .unwrap();

            assert_eq!((i_ok, i_bad, f_ok, f_bad, e_ok), (10, 0, 1500, 0, 800));
            let updated = game::load_entity_state(&*h, entity, TrashCanKind::Ultimate);
            assert_eq!(updated.items_voided, 10);
            assert_eq!(updated.fluids_voided_mb, 1500);
            assert_eq!(updated.energy_voided_fe, 800);
        });
    }

    #[test]
    fn deleted_and_restore_commands_handle_empty_and_non_item_cans() {
        with_trashcans(|host| {
            let item_pos = [16, 100, 10];
            let energy_pos = [17, 100, 10];
            host.level.block_entity(item_pos).of_type(rules::BLOCK_ITEM);
            host.level.block_entity(energy_pos).of_type(rules::BLOCK_ENERGY);
            let h: &mut dyn ServerHost = host;
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };

            let empty_deleted = CommandInvocation::new(
                vec!["trashcans".into(), "deleted".into()],
                vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(item_pos))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &empty_deleted).unwrap().contains("(empty)"));

            let energy_deleted = CommandInvocation::new(
                vec!["trashcans".into(), "deleted".into()],
                vec![CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(energy_pos))],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &energy_deleted).unwrap().contains("does not handle items"));

            let restore_console = CommandInvocation::new(
                vec!["trashcans".into(), "restore".into()],
                vec![
                    CommandArgument::new("pos".into(), CommandArgumentValue::BlockPos(item_pos)),
                    CommandArgument::new("index".into(), CommandArgumentValue::Integer(0)),
                ],
                DimensionKey::OVERWORLD,
                [0.0, 100.0, 0.0],
            );
            assert!(run_command(h, &source, &restore_console).unwrap().contains("Only a player"));
        });
    }
}
