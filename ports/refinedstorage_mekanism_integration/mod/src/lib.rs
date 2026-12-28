//! Horizon port of Refined Storage - Mekanism Integration (`refinedstorage_mekanism_integration`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//!
//! Ported features:
//! - All 5 chemical storage blocks (64B, 256B, 1024B, 8192B, Creative) with exact capacities
//!   and FE/t energy usage from `Config$ChemicalStorageBlockEntry`.
//! - All 5 chemical storage disks and 4 chemical storage parts (stack 1 + fire resistant on
//!   disks/blocks, stack 64 on parts).
//! - Right-click disassembly on empty storage disks and storage blocks (matching
//!   `ChemicalStorageDiskItem` and `ChemicalStorageBlockBlockItem`, refusing when non-empty).
//! - Persistent chemical storage state across break/place via custom NBT component
//!   `refinedstorage_mekanism_integration:chemical_storage` and `loot_drops` preservation.
//! - Upgrade crafting preservation via `prepare_item_craft_result` (lower tier + target part
//!   keeps stored chemicals).
//! - `/rs_mek` command suite (`info`, `tier`, `inspect`, `insert`, `extract`, `clear`, `status`,
//!   `quota`).

mod game;
pub mod rules;

use mod_api::*;
use rules::{
    ChemicalStorage, ChemicalStorageVariant, EnergyConfig, STORAGE_COMPONENT_ID, StorageKind,
    TransferAction,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// Key identifying a placed chemical storage block in the world.
type BlockCoord = (String, [i32; 3]);

/// Shared mod state across global hooks and registered block/item parts.
#[derive(Default)]
pub struct State {
    energy: EnergyConfig,
    /// Active chemical storage blocks tracked by `(dimension_id, [x, y, z])`.
    blocks: Mutex<BTreeMap<BlockCoord, ChemicalStorage>>,
}

impl State {
    fn lock_blocks(&self) -> MutexGuard<'_, BTreeMap<BlockCoord, ChemicalStorage>> {
        self.blocks.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Reads the stored chemical tank for a placed block, returning an empty tank of `variant` if untracked.
    pub fn block_storage(
        &self,
        dimension: &str,
        pos: [i32; 3],
        variant: ChemicalStorageVariant,
    ) -> ChemicalStorage {
        self.lock_blocks()
            .get(&(dimension.to_owned(), pos))
            .cloned()
            .unwrap_or_else(|| ChemicalStorage::new(variant))
    }

    /// Stores/replaces the chemical tank for a placed block.
    pub fn set_block_storage(&self, dimension: &str, pos: [i32; 3], storage: ChemicalStorage) {
        self.lock_blocks()
            .insert((dimension.to_owned(), pos), storage);
    }

    /// Removes and returns the chemical tank for a broken block.
    pub fn take_block_storage(&self, dimension: &str, pos: [i32; 3]) -> Option<ChemicalStorage> {
        self.lock_blocks().remove(&(dimension.to_owned(), pos))
    }

    /// Count of tracked chemical storage blocks.
    pub fn tracked_block_count(&self) -> usize {
        self.lock_blocks().len()
    }

    /// Total millibuckets stored across all tracked chemical storage blocks.
    pub fn total_tracked_mb(&self) -> u64 {
        self.lock_blocks()
            .values()
            .map(ChemicalStorage::stored_total)
            .fold(0u64, u64::saturating_add)
    }
}

/// Primary mod entry point.
#[derive(Default)]
pub struct RefinedstorageMekanismIntegration {
    s: Arc<State>,
}

/// Item part attached to all 5 chemical storage disks and 5 chemical storage block items.
struct StorageContainerItemPart {
    s: Arc<State>,
    variant: ChemicalStorageVariant,
    kind: StorageKind,
}

#[mod_api::horizon_part]
impl ItemPart for StorageContainerItemPart {
    fn use_item(&self, host: HostSide<'_>, event: &mut UseItemEvent<'_>) -> Option<InteractionResult> {
        // Right-clicking a storage container item disassembles it when empty, matching
        // AbstractStorageContainerItem.use -> StorageContainerItemHelper.tryDisassembly.
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let storage = game::read_storage(event.stack, self.variant);
        match storage.try_disassemble(self.kind) {
            Err(_) => {
                game::tell(
                    host,
                    event.player,
                    format!(
                        "Cannot disassemble non-empty {}.",
                        self.variant.display_name(self.kind)
                    ),
                );
                game::tell(host, event.player, storage.summary(self.kind));
                Some(InteractionResult::SuccessServer)
            }
            Ok((primary_id, secondary_id)) => {
                // Only consume the container if we can actually hand back the byproducts.
                // When parent mod `refinedstorage` is absent, primary_id (storage_housing /
                // machine_casing) does not exist in the registry; do NOT delete the item silently.
                let has_primary = game::find_item(&*host, primary_id).is_some();
                let has_secondary = secondary_id
                    .map(|id| game::find_item(&*host, id).is_some())
                    .unwrap_or(true);
                if !has_primary || !has_secondary {
                    let missing = if !has_primary {
                        primary_id
                    } else {
                        secondary_id.unwrap_or(primary_id)
                    };
                    game::tell(
                        host,
                        event.player,
                        format!(
                            "Disassembly requires `{missing}` (from parent mod refinedstorage), which is not registered."
                        ),
                    );
                    return Some(InteractionResult::SuccessServer);
                }

                let count = event.stack.count().max(1);
                if let Some(living) = game::living(&*host, event.player) {
                    let _ = living.set_hand_item(host, event.hand, None);
                }
                let _ = game::give_item_by_id(host, event.player, primary_id, count);
                if let Some(sec) = secondary_id {
                    let _ = game::give_item_by_id(host, event.player, sec, count);
                }
                let sec_label = secondary_id.unwrap_or("none");
                game::tell(
                    host,
                    event.player,
                    format!(
                        "Disassembled {}x {} -> {} + {}.",
                        count,
                        self.variant.display_name(self.kind),
                        primary_id,
                        sec_label
                    ),
                );
                Some(InteractionResult::SuccessServer)
            }
        }
    }

    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        // When a storage block item is placed, remember its carried chemical data for the adjacent pos.
        if self.kind != StorageKind::Block {
            return None;
        }
        let HostSide::Server(host) = host else {
            return None;
        };
        let storage = game::read_storage(event.stack, self.variant);
        if !storage.is_empty() {
            let dim = host.dimension();
            let place_pos = offset_pos(event.pos, event.face);
            self.s.set_block_storage(dim, place_pos, storage);
        }
        None
    }
}

/// Block part attached to all 5 chemical storage blocks.
struct StorageBlockPart {
    s: Arc<State>,
    variant: ChemicalStorageVariant,
}

impl StorageBlockPart {
    fn inspect(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> InteractionResult {
        let dim = click.dimension.key().to_string();
        let storage = self.s.block_storage(&dim, click.pos, self.variant);
        game::tell(host, click.player, storage.summary(StorageKind::Block));
        InteractionResult::SuccessServer
    }
}

#[mod_api::horizon_part]
impl BlockPart for StorageBlockPart {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Some(self.inspect(host, event.click))
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        Some(self.inspect(host, event.click))
    }
}

/// Commands exposed by the mod (using `<name:id>` and `<name:integer>` per Horizon syntax).
const COMMANDS: [&str; 8] = [
    "rs_mek info",
    "rs_mek status",
    "rs_mek inspect",
    "rs_mek clear",
    "rs_mek tier <variant:id>",
    "rs_mek quota <available:integer>",
    "rs_mek insert <chemical:id> <amount:integer>",
    "rs_mek extract <chemical:id> <amount:integer>",
];

fn offset_pos(pos: [i32; 3], face: [i32; 3]) -> [i32; 3] {
    [pos[0] + face[0], pos[1] + face[1], pos[2] + face[2]]
}

fn arg_id(command: &CommandInvocation, name: &str) -> Option<String> {
    match command.argument(name) {
        Some(CommandArgumentValue::Id(id)) => Some(id.to_string()),
        Some(CommandArgumentValue::String(s)) => Some(s.clone()),
        _ => None,
    }
}

fn arg_int(command: &CommandInvocation, name: &str) -> Option<i32> {
    match command.argument(name) {
        Some(CommandArgumentValue::Integer(n)) => Some(*n),
        _ => None,
    }
}

fn held_container(
    host: &dyn ServerHost,
    player: u128,
) -> Option<(ItemStack, ChemicalStorageVariant, StorageKind)> {
    let living = game::living(host, player)?;
    let stack = living.hand_item(host, Hand::Main)?;
    let id = game::item_id(host, &stack);
    let (variant, kind) = ChemicalStorageVariant::from_container_id(&id)?;
    Some((stack, variant, kind))
}

fn run_command(
    s: &State,
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"rs_mek") {
        return None;
    }

    match words.as_slice() {
        ["rs_mek", "info"] => Some(rules::format_all_tiers(s.energy)),
        ["rs_mek", "tier"] => {
            let raw = arg_id(command, "variant")?;
            match ChemicalStorageVariant::parse(&raw) {
                Some(v) => Some(rules::format_tier_info(v, s.energy)),
                None => Some(format!(
                    "Unknown tier `{raw}`. Valid tiers: 64b, 256b, 1024b, 8192b, creative."
                )),
            }
        }
        ["rs_mek", "status"] => Some(format!(
            "Tracked chemical storage blocks: {} (total stored: {} mB).",
            s.tracked_block_count(),
            s.total_tracked_mb()
        )),
        ["rs_mek", "quota"] => {
            let available = arg_int(command, "available")?.max(0) as u64;
            let def_q = rules::transfer_quota(false, available);
            let stack_q = rules::transfer_quota(true, available);
            Some(format!(
                "Transfer quota for {available} mB available: {def_q} mB (default), {stack_q} mB (with Stack Upgrade)."
            ))
        }
        ["rs_mek", "inspect"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("Player required to inspect held chemical storage.".to_owned());
            };
            let Some((stack, variant, kind)) = held_container(&*host, player.uuid()) else {
                return Some("Hold a Chemical Storage Disk or Block in your main hand.".to_owned());
            };
            let storage = game::read_storage(&stack, variant);
            Some(storage.summary(kind))
        }
        ["rs_mek", "clear"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("Player required to clear held chemical storage.".to_owned());
            };
            let uuid = player.uuid();
            let Some((mut stack, variant, kind)) = held_container(&*host, uuid) else {
                return Some("Hold a Chemical Storage Disk or Block in your main hand.".to_owned());
            };
            let mut storage = game::read_storage(&stack, variant);
            let cleared = storage.clear();
            game::write_storage(&mut stack, &storage);
            if let Some(living) = game::living(&*host, uuid) {
                let _ = living.set_hand_item(host, Hand::Main, Some(stack));
            }
            Some(format!(
                "Cleared {cleared} mB from {}.",
                variant.display_name(kind)
            ))
        }
        ["rs_mek", "insert"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("Player required to insert into held chemical storage.".to_owned());
            };
            let chem = arg_id(command, "chemical")?;
            let amount = arg_int(command, "amount")?;
            if amount <= 0 {
                return Some("Amount must be a positive integer (mB).".to_owned());
            }
            let uuid = player.uuid();
            let Some((mut stack, variant, kind)) = held_container(&*host, uuid) else {
                return Some("Hold a Chemical Storage Disk or Block in your main hand.".to_owned());
            };
            let mut storage = game::read_storage(&stack, variant);
            let inserted = storage.insert(&chem, amount as u64, TransferAction::Execute);
            game::write_storage(&mut stack, &storage);
            if let Some(living) = game::living(&*host, uuid) {
                let _ = living.set_hand_item(host, Hand::Main, Some(stack));
            }
            Some(format!(
                "Inserted {inserted} mB of {chem} into {}. {}",
                variant.display_name(kind),
                storage.summary(kind)
            ))
        }
        ["rs_mek", "extract"] => {
            let CommandSource::Player { player, .. } = source else {
                return Some("Player required to extract from held chemical storage.".to_owned());
            };
            let chem = arg_id(command, "chemical")?;
            let amount = arg_int(command, "amount")?;
            if amount <= 0 {
                return Some("Amount must be a positive integer (mB).".to_owned());
            }
            let uuid = player.uuid();
            let Some((mut stack, variant, kind)) = held_container(&*host, uuid) else {
                return Some("Hold a Chemical Storage Disk or Block in your main hand.".to_owned());
            };
            let mut storage = game::read_storage(&stack, variant);
            let extracted = storage.extract(&chem, amount as u64, TransferAction::Execute);
            game::write_storage(&mut stack, &storage);
            if let Some(living) = game::living(&*host, uuid) {
                let _ = living.set_hand_item(host, Hand::Main, Some(stack));
            }
            Some(format!(
                "Extracted {extracted} mB of {chem} from {}. {}",
                variant.display_name(kind),
                storage.summary(kind)
            ))
        }
        _ => None,
    }
}

#[mod_api::horizon_mod]
impl Hooks for RefinedstorageMekanismIntegration {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for variant in ChemicalStorageVariant::ALL {
            let block_key = r.block_key(variant.block_id());
            r.block_part(
                block_key,
                StorageBlockPart {
                    s: self.s.clone(),
                    variant,
                },
            );

            let disk_item_key = r.item_key(variant.disk_id());
            r.item_part(
                disk_item_key,
                StorageContainerItemPart {
                    s: self.s.clone(),
                    variant,
                    kind: StorageKind::Disk,
                },
            );

            let block_item_key = r.item_key(variant.block_id());
            r.item_part(
                block_item_key,
                StorageContainerItemPart {
                    s: self.s.clone(),
                    variant,
                    kind: StorageKind::Block,
                },
            );
        }
    }

    fn component_types(&self, _ctx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(STORAGE_COMPONENT_ID.to_owned());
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
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }

    fn loot_drops(&self, host: &mut dyn ServerHost, event: &mut LootDropsEvent<'_>) {
        let Some((pos, _)) = event.context.block else {
            return;
        };
        let dim = event.context.dimension.to_string();
        let Some(stored) = self.s.take_block_storage(&dim, pos) else {
            return;
        };
        for drop in event.drops.iter_mut() {
            let id = game::item_id(&*host, drop);
            if let Some((_, StorageKind::Block)) = ChemicalStorageVariant::from_container_id(&id) {
                game::write_storage(drop, &stored);
            }
        }
    }

    fn prepare_item_craft_result(
        &self,
        host: &mut dyn ServerHost,
        event: &mut PrepareItemCraftResultEvent<'_>,
    ) {
        // When upgrading a chemical storage disk or block with a higher-tier part, copy
        // all stored chemicals from the source container onto the upgraded result stack.
        let owned: Vec<(String, Option<ChemicalStorage>)> = event
            .inputs
            .iter()
            .filter_map(|slot| {
                let stack = slot.as_ref()?;
                let id = game::item_id(&*host, stack);
                let stored = ChemicalStorageVariant::from_container_id(&id)
                    .map(|(v, _)| game::read_storage(stack, v));
                Some((id, stored))
            })
            .collect();
        let refs: Vec<(&str, Option<&ChemicalStorage>)> = owned
            .iter()
            .map(|(id, st)| (id.as_str(), st.as_ref()))
            .collect();
        let Some(matched) = rules::match_upgrade_craft(&refs) else {
            return;
        };
        let target_id = match matched.kind {
            StorageKind::Disk => matched.to.disk_id(),
            StorageKind::Block => matched.to.block_id(),
        };
        if let Some(key) = game::find_item(&*host, target_id)
            && let Some(mut out) = ItemStack::new(key, 1)
        {
            game::write_storage(&mut out, &matched.upgraded);
            // Note: PrepareItemCraftResultEvent::result is &mut Option<ItemStack>.
            *event.result = Some(out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(RefinedstorageMekanismIntegration::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut cmd_event = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            RefinedstorageMekanismIntegration::default()
                .register_commands(&mut host, &mut cmd_event);
            assert_eq!(cmds.len(), COMMANDS.len());
            assert_eq!(
                STORAGE_COMPONENT_ID,
                "refinedstorage_mekanism_integration:chemical_storage"
            );
        });
    }

    #[test]
    fn state_tracks_and_removes_block_storage() {
        let state = State::default();
        assert_eq!(state.tracked_block_count(), 0);

        let mut tank = ChemicalStorage::new(ChemicalStorageVariant::TwoHundredFiftySixB);
        assert_eq!(
            tank.insert("mekanism:oxygen", 12_000, TransferAction::Execute),
            12_000
        );
        state.set_block_storage("minecraft:overworld", [10, 64, -5], tank.clone());
        assert_eq!(state.tracked_block_count(), 1);
        assert_eq!(state.total_tracked_mb(), 12_000);

        let loaded = state.block_storage(
            "minecraft:overworld",
            [10, 64, -5],
            ChemicalStorageVariant::TwoHundredFiftySixB,
        );
        assert_eq!(loaded, tank);

        let taken = state.take_block_storage("minecraft:overworld", [10, 64, -5]);
        assert_eq!(taken, Some(tank));
        assert_eq!(state.tracked_block_count(), 0);
        assert_eq!(state.total_tracked_mb(), 0);
    }

    #[test]
    fn info_and_status_commands_respond() {
        let mod_inst = RefinedstorageMekanismIntegration::default();
        let entries = vec![ModEntry::new(rules::MOD_ID, Box::new(mod_inst))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let inst = RefinedstorageMekanismIntegration::default();
            let console = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let info = run_command(
                &inst.s,
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["rs_mek".into(), "info".into()],
                    vec![],
                    DimensionKey::OVERWORLD,
                    [0.0, 0.0, 0.0],
                ),
            );
            let text = info.expect("info command handled");
            assert!(text.contains("64b | 64B (64000 mB) | 2 FE/t"));
            assert!(text.contains("8192b | 8192B (8192000 mB) | 8 FE/t"));
            assert!(text.contains("creative | Infinite | 16 FE/t"));

            let status = run_command(
                &inst.s,
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["rs_mek".into(), "status".into()],
                    vec![],
                    DimensionKey::OVERWORLD,
                    [0.0, 0.0, 0.0],
                ),
            );
            assert!(
                status
                    .expect("status handled")
                    .contains("Tracked chemical storage blocks: 0")
            );
        });
    }

    #[test]
    fn tier_and_quota_commands_handle_arguments() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(RefinedstorageMekanismIntegration::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let inst = RefinedstorageMekanismIntegration::default();
            let console = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let variant_id =
                Identifier::parse("refinedstorage_mekanism_integration:1024b").expect("valid id");
            let resp = run_command(
                &inst.s,
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["rs_mek".into(), "tier".into()],
                    vec![CommandArgument::new(
                        "variant".to_string(),
                        CommandArgumentValue::Id(variant_id),
                    )],
                    DimensionKey::OVERWORLD,
                    [0.0, 0.0, 0.0],
                ),
            )
            .expect("tier handled");
            assert!(resp.contains("1024B (1024000 mB)"));
            assert!(resp.contains("energy=6 FE/t"));

            let qresp = run_command(
                &inst.s,
                &mut host,
                &console,
                &CommandInvocation::new(
                    vec!["rs_mek".into(), "quota".into()],
                    vec![CommandArgument::new(
                        "available".to_string(),
                        CommandArgumentValue::Integer(5_000),
                    )],
                    DimensionKey::OVERWORLD,
                    [0.0, 0.0, 0.0],
                ),
            )
            .expect("quota handled");
            assert!(qresp.contains("1000 mB (default)"));
            assert!(qresp.contains("5000 mB (with Stack Upgrade)"));
        });
    }
}
