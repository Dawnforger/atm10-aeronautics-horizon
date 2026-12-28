//! Horizon port of Applied Mekanistics (`appmek`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue, item parts, commands, and `FakeHost` tests live here.

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    ALL_ITEMS, AMOUNT_PER_BYTE, AMOUNT_PER_OPERATION, AMOUNT_PER_UNIT, CHEMICAL_CELL_HOUSING,
    CHEMICAL_P2P_TUNNEL, DisassembleError, InsertResult, KEY_TYPE_ID, P2P_ATTUNEMENTS,
    PORTABLE_CELL_TINT, Tier, UpgradeError, distribute_p2p_chemical, format_amount,
    parse_capacities, portable_charge_rate,
};

const COMMANDS: [&str; 7] = [
    "appmek info",
    "appmek cell",
    "appmek fill <chemical:word> <amount:long>",
    "appmek drain <chemical:word> <amount:long>",
    "appmek upgrade <tier:word>",
    "appmek disassemble",
    "appmek p2p <amount:long> <capacities:text>",
];

const COLOR_GRAY: u32 = 0xFFAAAAAA;
const COLOR_AQUA: u32 = 0xFF55FFFF;
const COLOR_GREEN: u32 = 0xFF55FF55;
const COLOR_GOLD: u32 = 0xFFFFAA00;

/// Root mod handle registered with Horizon.
#[derive(Default)]
pub struct Appmek;

/// `ItemPart` attached to all 5 ME Chemical Storage Cells and 5 Portable Chemical Cells.
struct ChemicalCellPart;

#[mod_api::horizon_part]
impl ItemPart for ChemicalCellPart {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let Some(cell) = game::load_cell(host, event.stack) else {
            return;
        };
        let _ = event.lines.push((
            Text::literal(format!(
                "{} / {} Bytes | {} / {} Types",
                cell.used_bytes(),
                cell.spec.total_bytes(),
                cell.used_types(),
                cell.spec.total_types()
            )),
            COLOR_AQUA,
        ));
        let _ = event.lines.push((
            Text::literal(format!(
                "Idle Drain: {:.1} AE/t | Key: {KEY_TYPE_ID}",
                cell.spec.idle_drain()
            )),
            COLOR_GRAY,
        ));
        if cell.spec.portable {
            let _ = event.lines.push((
                Text::literal(format!(
                    "Charge Rate: {:.0} AE/t | Tint: #{PORTABLE_CELL_TINT:06X}",
                    portable_charge_rate(0)
                )),
                COLOR_GRAY,
            ));
        }
        if cell.is_empty() {
            let _ = event.lines.push((Text::literal("Empty"), COLOR_GRAY));
        } else {
            for (chem, amount) in cell.entries().into_iter().take(5) {
                let _ = event.lines.push((
                    Text::literal(format!("  {chem}: {}", format_amount(amount))),
                    COLOR_GREEN,
                ));
            }
            if cell.used_types() > 5 {
                let _ = event.lines.push((
                    Text::literal(format!("  ... and {} more", cell.used_types() - 5)),
                    COLOR_GRAY,
                ));
            }
        }
        let _ = event.lines.push((
            Text::literal("Rejects radioactive chemicals"),
            COLOR_GOLD,
        ));
    }

    fn item_bar(&self, host: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        let Some(cell) = game::load_cell(host, event.stack) else {
            return;
        };
        if let Some((width, rgb)) = cell.item_bar() {
            *event.bar = Some((width, rgb));
        }
    }

    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let cell = game::load_cell(&*host, event.stack)?;
        game::tell(host, event.player, game::summarize_cell(&cell));
        Some(InteractionResult::Success)
    }
}

/// `ItemPart` attached to `appmek:chemical_p2p_tunnel`.
struct P2PTunnelPart;

#[mod_api::horizon_part]
impl ItemPart for P2PTunnelPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let _ = event.lines.push((
            Text::literal("Routes Mekanism chemicals across ME P2P tunnels"),
            COLOR_AQUA,
        ));
        let _ = event.lines.push((
            Text::literal(format!(
                "Attune with chemical tanks ({} supported)",
                P2P_ATTUNEMENTS.len()
            )),
            COLOR_GRAY,
        ));
        let _ = event.lines.push((
            Text::literal("Even split with sequential spillover remainder"),
            COLOR_GRAY,
        ));
    }

    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        game::tell(
            host,
            event.player,
            format!(
                "Chemical P2P Tunnel | Attunements: {} | Use /appmek p2p <amount> <cap1,cap2,...> to simulate distribution.",
                P2P_ATTUNEMENTS.join(", ")
            ),
        );
        Some(InteractionResult::Success)
    }
}

/// `ItemPart` attached to `appmek:chemical_cell_housing`.
struct HousingPart;

#[mod_api::horizon_part]
impl ItemPart for HousingPart {
    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let _ = event.lines.push((
            Text::literal("Housing for ME Chemical Storage Cells (1k–256k)"),
            COLOR_GRAY,
        ));
        let _ = event.lines.push((
            Text::literal("Rejects radioactive chemicals via ChemicalAttributeValidator"),
            COLOR_GOLD,
        ));
    }
}

#[mod_api::horizon_mod]
impl Hooks for Appmek {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let housing = r.item_key(CHEMICAL_CELL_HOUSING);
        r.item_part(housing, HousingPart);

        for tier in Tier::ALL {
            let storage = r.item_key(tier.storage_cell_id());
            r.item_part(storage, ChemicalCellPart);

            let portable = r.item_key(tier.portable_cell_id());
            r.item_part(portable, ChemicalCellPart);
        }

        let p2p = r.item_key(CHEMICAL_P2P_TUNNEL);
        r.item_part(p2p, P2PTunnelPart);
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let Some(reply) = run_command(host, event.source, event.command) else {
            return Flow::Continue;
        };
        let _ = host.commands().feedback(Text::literal(reply));
        Flow::Cancel
    }
}

fn run_command(
    host: &mut dyn ServerHost,
    source: &CommandSource,
    command: &CommandInvocation,
) -> Option<String> {
    let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
    if words.first() != Some(&"appmek") {
        return None;
    }
    match words.as_slice() {
        ["appmek", "info"] => Some(format!(
            "Applied Mekanistics ({}) | {} items | Key {} | op={}mB unit={}mB byte={}mB | Portable tint #{PORTABLE_CELL_TINT:06X}",
            rules::MOD_ID,
            ALL_ITEMS.len(),
            KEY_TYPE_ID,
            AMOUNT_PER_OPERATION,
            AMOUNT_PER_UNIT,
            AMOUNT_PER_BYTE,
        )),
        ["appmek", "p2p"] => {
            let Some(CommandArgumentValue::Long(amount)) = command.argument("amount") else {
                return Some("Usage: /appmek p2p <amount> <cap1,cap2,...>".into());
            };
            let Some(CommandArgumentValue::String(raw_caps)) = command.argument("capacities")
            else {
                return Some("Usage: /appmek p2p <amount> <cap1,cap2,...>".into());
            };
            if *amount < 0 {
                return Some("Amount must be non-negative.".into());
            }
            let Some(caps) = parse_capacities(raw_caps) else {
                return Some("Invalid capacities; expected comma-separated non-negative integers (e.g. 500,500).".into());
            };
            let res = distribute_p2p_chemical(*amount as u64, &caps);
            let delivered = res
                .delivered
                .iter()
                .map(|v| format_amount(*v))
                .collect::<Vec<_>>()
                .join(", ");
            Some(format!(
                "P2P split {}: [{}] | inserted={} | remainder={}",
                format_amount(*amount as u64),
                delivered,
                format_amount(res.total_inserted),
                format_amount(res.remainder),
            ))
        }
        ["appmek", "cell" | "fill" | "drain" | "upgrade" | "disassemble"] => {
            let Some((player, stack, cell)) = held_cell(host, source) else {
                return Some("Hold an Applied Mekanistics chemical cell in your main hand.".into());
            };
            let (reply, updated) = run_cell_command(&*host, words[1], command, stack, cell);
            if let Some(new_stack) = updated
                && !set_main_hand(host, player, new_stack)
            {
                return Some("Failed to update held chemical cell.".into());
            }
            Some(reply)
        }
        _ => None,
    }
}

fn run_cell_command(
    host: &dyn Host,
    sub: &str,
    command: &CommandInvocation,
    mut stack: ItemStack,
    mut cell: rules::ChemicalCellState,
) -> (String, Option<Option<ItemStack>>) {
    match sub {
        "cell" => (game::summarize_cell(&cell), None),
        "fill" => {
            let Some(CommandArgumentValue::String(chem)) = command.argument("chemical") else {
                return ("Usage: /appmek fill <chemical> <amount>".into(), None);
            };
            let Some(CommandArgumentValue::Long(amount)) = command.argument("amount") else {
                return ("Usage: /appmek fill <chemical> <amount>".into(), None);
            };
            if *amount <= 0 {
                return ("Amount must be positive (in mB).".into(), None);
            }
            match cell.insert(chem, *amount as u64, false, false) {
                InsertResult::Inserted(actual) => {
                    game::save_cell(&mut stack, &cell);
                    (
                        format!(
                            "Inserted {} of {} (remainder {}). {}",
                            format_amount(actual),
                            rules::normalize_chemical_id(chem),
                            format_amount((*amount as u64).saturating_sub(actual)),
                            game::summarize_cell(&cell),
                        ),
                        Some(Some(stack)),
                    )
                }
                InsertResult::Blacklisted => (
                    format!(
                        "Rejected {}: radioactive chemicals are blacklisted from ME chemical cells.",
                        rules::normalize_chemical_id(chem)
                    ),
                    None,
                ),
                InsertResult::InvalidId => (format!("Invalid chemical id: '{chem}'."), None),
            }
        }
        "drain" => {
            let Some(CommandArgumentValue::String(chem)) = command.argument("chemical") else {
                return ("Usage: /appmek drain <chemical> <amount>".into(), None);
            };
            let Some(CommandArgumentValue::Long(amount)) = command.argument("amount") else {
                return ("Usage: /appmek drain <chemical> <amount>".into(), None);
            };
            if *amount <= 0 {
                return ("Amount must be positive (in mB).".into(), None);
            }
            let taken = cell.extract(chem, *amount as u64, false);
            game::save_cell(&mut stack, &cell);
            (
                format!(
                    "Extracted {} of {}. {}",
                    format_amount(taken),
                    rules::normalize_chemical_id(chem),
                    game::summarize_cell(&cell),
                ),
                Some(Some(stack)),
            )
        }
        "upgrade" => {
            let Some(CommandArgumentValue::String(tier_str)) = command.argument("tier") else {
                return ("Usage: /appmek upgrade <1k|4k|16k|64k|256k>".into(), None);
            };
            let Some(target) = Tier::parse(tier_str) else {
                return (
                    format!("Unknown tier '{tier_str}'. Expected 1k, 4k, 16k, 64k, or 256k."),
                    None,
                );
            };
            let old_tier = cell.spec.tier;
            match cell.upgrade_to(target) {
                Ok(refunded) => {
                    let Some(new_key) = game::item_key(host, cell.spec.item_id()) else {
                        return (
                            format!("Target cell item {} is not registered.", cell.spec.item_id()),
                            None,
                        );
                    };
                    let Some(mut new_stack) = ItemStack::new(new_key, stack.count()) else {
                        return ("Failed to create upgraded cell stack.".into(), None);
                    };
                    game::save_cell(&mut new_stack, &cell);
                    (
                        format!(
                            "Upgraded cell from {} to {} (refunded {refunded}). {}",
                            old_tier.label(),
                            target.label(),
                            game::summarize_cell(&cell),
                        ),
                        Some(Some(new_stack)),
                    )
                }
                Err(UpgradeError::NotAnUpgrade) => (
                    format!(
                        "Cannot upgrade from {} to {}: target tier must be higher.",
                        old_tier.label(),
                        target.label()
                    ),
                    None,
                ),
            }
        }
        "disassemble" => match cell.disassemble() {
            Ok(outputs) => (
                format!(
                    "Disassembled {} into: {}",
                    cell.spec.item_id(),
                    outputs.join(", ")
                ),
                Some(None),
            ),
            Err(DisassembleError::NotEmpty) => (
                "Cannot disassemble a non-empty chemical cell; drain it first.".into(),
                None,
            ),
        },
        _ => ("Unknown cell subcommand.".into(), None),
    }
}

fn held_cell(
    host: &mut dyn ServerHost,
    source: &CommandSource,
) -> Option<(u128, ItemStack, rules::ChemicalCellState)> {
    let CommandSource::Player { player, .. } = source else {
        return None;
    };
    let uuid = player.uuid();
    let living = host.living(player.entity())?;
    let stack = living.hand_item(&*host, Hand::Main)?;
    let cell = game::load_cell(&*host, &stack)?;
    Some((uuid, stack, cell))
}

fn set_main_hand(host: &mut dyn ServerHost, player_uuid: u128, stack: Option<ItemStack>) -> bool {
    let Some(player) = host.player(player_uuid) else {
        return false;
    };
    let Some(living) = host.living(player.entity()) else {
        return false;
    };
    living.set_hand_item(host, Hand::Main, stack).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn with_test_host(f: impl FnOnce(&mut FakeHost)) {
        let entries: Mods = vec![ModEntry::new("appmek", Box::new(Appmek::default()))].into();
        testing::with_mods(entries, || {
            let mut host = FakeHost::new();
            host.registries
                .resolve_items(ALL_ITEMS.iter().filter_map(|id| Identifier::parse(id).ok()))
                .unwrap();
            f(&mut host);
        });
    }

    fn cmd(literals: &[&str], args: Vec<(&str, CommandArgumentValue)>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args.into_iter()
                .map(|(k, v)| CommandArgument::new(k.to_string(), v))
                .collect(),
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_all_twelve_items_and_commands() {
        with_test_host(|host| {
            let mut commands = Vec::new();
            Appmek::default().register_commands(
                host,
                &mut RegisterCommandsEvent {
                    commands: &mut commands,
                },
            );
            assert_eq!(commands.len(), COMMANDS.len());
            for id in ALL_ITEMS {
                assert!(
                    game::item_key(host, id).is_some(),
                    "missing registered item: {id}"
                );
            }
        });
    }

    #[test]
    fn info_and_p2p_commands_work_from_console() {
        with_test_host(|host| {
            let source = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let info = run_command(host, &source, &cmd(&["appmek", "info"], vec![]))
                .expect("info reply");
            assert!(info.contains("12 items"), "unexpected info: {info}");
            assert!(info.contains("appmek:chemical"), "unexpected info: {info}");
            assert!(info.contains("8000mB"), "unexpected info: {info}");

            let p2p = run_command(
                host,
                &source,
                &cmd(
                    &["appmek", "p2p"],
                    vec![
                        ("amount", CommandArgumentValue::Long(1_000)),
                        ("capacities", CommandArgumentValue::String("100,1000,1000".into())),
                    ],
                ),
            )
            .expect("p2p reply");
            assert!(p2p.contains("100 mB, 567 mB, 333 mB"), "unexpected p2p: {p2p}");
            assert!(p2p.contains("remainder=0 mB"), "unexpected p2p: {p2p}");
        });
    }

    #[test]
    fn held_cell_fill_blacklist_upgrade_drain_disassemble_lifecycle() {
        with_test_host(|host| {
            let key = game::item_key(host, "appmek:chemical_storage_cell_1k").unwrap();
            let stack = ItemStack::new(key, 1).unwrap();
            let cell = game::load_cell(host, &stack).unwrap();

            // Fill oxygen 16000 mB.
            let (fill, updated) = run_cell_command(
                host,
                "fill",
                &cmd(
                    &["appmek", "fill"],
                    vec![
                        ("chemical", CommandArgumentValue::String("oxygen".into())),
                        ("amount", CommandArgumentValue::Long(16_000)),
                    ],
                ),
                stack,
                cell,
            );
            assert!(fill.contains("Inserted 16 B"), "unexpected fill: {fill}");
            assert!(fill.contains("10 / 1024 bytes"), "unexpected fill: {fill}");
            let stack = updated.unwrap().unwrap();
            let cell = game::load_cell(host, &stack).unwrap();

            // Reject radioactive chemical.
            let (rad, rad_up) = run_cell_command(
                host,
                "fill",
                &cmd(
                    &["appmek", "fill"],
                    vec![
                        ("chemical", CommandArgumentValue::String("polonium".into())),
                        ("amount", CommandArgumentValue::Long(1_000)),
                    ],
                ),
                stack.clone(),
                cell.clone(),
            );
            assert!(rad.contains("Rejected"), "unexpected rad: {rad}");
            assert!(rad_up.is_none());

            // Disassemble blocked while non-empty.
            let (block, block_up) = run_cell_command(
                host,
                "disassemble",
                &cmd(&["appmek", "disassemble"], vec![]),
                stack.clone(),
                cell.clone(),
            );
            assert!(block.contains("non-empty"), "unexpected block: {block}");
            assert!(block_up.is_none());

            // Upgrade 1k -> 16k preserves oxygen.
            let (up, up_stack) = run_cell_command(
                host,
                "upgrade",
                &cmd(
                    &["appmek", "upgrade"],
                    vec![("tier", CommandArgumentValue::String("16k".into()))],
                ),
                stack,
                cell,
            );
            assert!(up.contains("from 1k to 16k"), "unexpected up: {up}");
            assert!(up.contains("mekanism:oxygen: 16 B"), "unexpected up: {up}");
            let stack = up_stack.unwrap().unwrap();
            let cell = game::load_cell(host, &stack).unwrap();
            assert_eq!(game::item_id(host, &stack), "appmek:chemical_storage_cell_16k");

            // Drain all oxygen and disassemble.
            let (drain, drain_stack) = run_cell_command(
                host,
                "drain",
                &cmd(
                    &["appmek", "drain"],
                    vec![
                        ("chemical", CommandArgumentValue::String("oxygen".into())),
                        ("amount", CommandArgumentValue::Long(16_000)),
                    ],
                ),
                stack,
                cell,
            );
            assert!(drain.contains("Extracted 16 B"), "unexpected drain: {drain}");
            assert!(drain.contains("Empty"), "unexpected drain: {drain}");
            let stack = drain_stack.unwrap().unwrap();
            let cell = game::load_cell(host, &stack).unwrap();

            let (dis, dis_stack) = run_cell_command(
                host,
                "disassemble",
                &cmd(&["appmek", "disassemble"], vec![]),
                stack,
                cell,
            );
            assert!(dis.contains("appmek:chemical_cell_housing"), "unexpected dis: {dis}");
            assert!(dis.contains("ae2:cell_component_16k"), "unexpected dis: {dis}");
            assert!(matches!(dis_stack, Some(None)));
        });
    }

    #[test]
    fn custom_data_roundtrip_and_portable_cell_item_bar() {
        with_test_host(|host| {
            let key = game::item_key(host, "appmek:portable_chemical_cell_1k").unwrap();
            let mut stack = ItemStack::new(key, 1).unwrap();
            let mut cell = game::load_cell(host, &stack).unwrap();
            assert!(cell.spec.portable);
            assert_eq!(cell.item_bar(), None);

            cell.insert("hydrogen", 160_000, false, false);
            game::save_cell(&mut stack, &cell);

            let reloaded = game::load_cell(host, &stack).unwrap();
            assert_eq!(reloaded.amount_of("mekanism:hydrogen"), 160_000);
            assert_eq!(reloaded.used_types(), 1);
            assert!(reloaded.item_bar().is_some());
        });
    }
}
