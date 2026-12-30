//! Horizon port of Applied Mekanistics (`appmek`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types, tested in `tests/logic`).
//! Horizon host glue, item parts, commands, and `FakeHost` tests live here.

pub mod rules;
mod game;
mod gated_data;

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
    "appmek fill <chemical:id> <amount:long>",
    "appmek drain <chemical:id> <amount:long>",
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
        let upgrades = cell
            .spec
            .supported_upgrades()
            .iter()
            .map(|(card, max)| {
                if *max > 1 {
                    format!("{} x{max}", card.label())
                } else {
                    card.label().to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(", ");
        let _ = event.lines.push((
            Text::literal(format!("Upgrades: {upgrades}")),
            COLOR_GRAY,
        ));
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

    fn data_pack_files(&self, host: &mut dyn ServerHost, event: &mut DataPackFilesEvent<'_>) {
        let mods = host.mods();
        let has_ae2 = mods.get("ae2").is_some();
        let has_mekanism = mods.get("mekanism").is_some();
        event
            .files
            .extend(gated_data::collect_gated_files(has_ae2, has_mekanism));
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

fn chemical_arg(command: &CommandInvocation) -> Option<String> {
    let raw = match command.argument("chemical")? {
        CommandArgumentValue::Id(id) => id.to_string(),
        CommandArgumentValue::String(s) => s.clone(),
        _ => return None,
    };
    let trimmed = raw.trim();
    // Brigadier `<chemical:id>` defaults bare names (`oxygen`, `polonium`) to `minecraft:`,
    // and Horizon 0342a42 delivers it as `CommandArgumentValue::String` (or `Id`).
    if let Some((ns, path)) = trimmed.split_once(':')
        && ns.eq_ignore_ascii_case("minecraft")
    {
        return Some(format!("mekanism:{path}"));
    }
    Some(trimmed.to_string())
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
            let Some(chem) = chemical_arg(command) else {
                return ("Usage: /appmek fill <chemical> <amount>".into(), None);
            };
            let Some(CommandArgumentValue::Long(amount)) = command.argument("amount") else {
                return ("Usage: /appmek fill <chemical> <amount>".into(), None);
            };
            if *amount <= 0 {
                return ("Amount must be positive (in mB).".into(), None);
            }
            match cell.insert(&chem, *amount as u64, false, false) {
                InsertResult::Inserted(actual) => {
                    let changed = actual > 0;
                    if changed {
                        game::save_cell(&mut stack, &cell);
                    }
                    (
                        format!(
                            "Inserted {} of {} (remainder {}). {}",
                            format_amount(actual),
                            rules::normalize_chemical_id(&chem),
                            format_amount((*amount as u64).saturating_sub(actual)),
                            game::summarize_cell(&cell),
                        ),
                        if changed { Some(Some(stack)) } else { None },
                    )
                }
                InsertResult::Blacklisted => (
                    format!(
                        "Rejected {}: radioactive chemicals are blacklisted from ME chemical cells.",
                        rules::normalize_chemical_id(&chem)
                    ),
                    None,
                ),
                InsertResult::InvalidId => (format!("Invalid chemical id: '{chem}'."), None),
            }
        }
        "drain" => {
            let Some(chem) = chemical_arg(command) else {
                return ("Usage: /appmek drain <chemical> <amount>".into(), None);
            };
            let Some(CommandArgumentValue::Long(amount)) = command.argument("amount") else {
                return ("Usage: /appmek drain <chemical> <amount>".into(), None);
            };
            if *amount <= 0 {
                return ("Amount must be positive (in mB).".into(), None);
            }
            let taken = cell.extract(&chem, *amount as u64, false);
            let changed = taken > 0;
            if changed {
                game::save_cell(&mut stack, &cell);
            }
            (
                format!(
                    "Extracted {} of {}. {}",
                    format_amount(taken),
                    rules::normalize_chemical_id(&chem),
                    game::summarize_cell(&cell),
                ),
                if changed { Some(Some(stack)) } else { None },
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

    #[test]
    fn gated_data_pack_files_gate_on_ae2_and_mekanism() {
        assert!(gated_data::collect_gated_files(false, false).is_empty());
        assert!(gated_data::collect_gated_files(false, true).is_empty());

        let ae2_only = gated_data::collect_gated_files(true, false);
        assert_eq!(ae2_only.len(), 20);
        assert!(
            !ae2_only
                .iter()
                .any(|(p, _)| p.contains("chemical_cell_housing"))
        );

        let both = gated_data::collect_gated_files(true, true);
        assert_eq!(both.len(), 22);
        let recipe_count = both.iter().filter(|(p, _)| p.starts_with("recipe/")).count();
        let adv_count = both
            .iter()
            .filter(|(p, _)| p.starts_with("advancement/"))
            .count();
        assert_eq!(recipe_count, 11);
        assert_eq!(adv_count, 11);

        for (path, bytes) in &both {
            assert!(!path.ends_with(".json"), "overlay key has .json suffix: {path}");
            let body = std::str::from_utf8(bytes).expect("utf-8 json");
            assert!(
                body.starts_with('{') && body.ends_with('}'),
                "malformed json object in {path}: {body}"
            );
            assert!(
                !body.contains("neoforge:conditions"),
                "unexpected neoforge:conditions in gated file {path}"
            );
        }
    }

    #[test]
    fn noop_fill_drain_and_downgrade_do_not_mutate_hand() {
        with_test_host(|host| {
            let key = game::item_key(host, "appmek:chemical_storage_cell_4k").unwrap();
            let stack = ItemStack::new(key, 1).unwrap();
            let cell = game::load_cell(host, &stack).unwrap();

            // Draining an empty cell reports 0 and skips rewriting the hand stack.
            let (drain_msg, drain_up) = run_cell_command(
                host,
                "drain",
                &cmd(
                    &["appmek", "drain"],
                    vec![
                        ("chemical", CommandArgumentValue::String("oxygen".into())),
                        ("amount", CommandArgumentValue::Long(1_000)),
                    ],
                ),
                stack.clone(),
                cell.clone(),
            );
            assert!(drain_msg.contains("Extracted 0 mB"), "unexpected: {drain_msg}");
            assert!(drain_up.is_none());

            // Downgrading 4k -> 1k is rejected.
            let (down_msg, down_up) = run_cell_command(
                host,
                "upgrade",
                &cmd(
                    &["appmek", "upgrade"],
                    vec![("tier", CommandArgumentValue::String("1k".into()))],
                ),
                stack.clone(),
                cell.clone(),
            );
            assert!(
                down_msg.contains("target tier must be higher"),
                "unexpected: {down_msg}"
            );
            assert!(down_up.is_none());

            // Invalid chemical id is rejected cleanly.
            let (bad_msg, bad_up) = run_cell_command(
                host,
                "fill",
                &cmd(
                    &["appmek", "fill"],
                    vec![
                        ("chemical", CommandArgumentValue::String("Bad ID!".into())),
                        ("amount", CommandArgumentValue::Long(100)),
                    ],
                ),
                stack,
                cell,
            );
            assert!(bad_msg.contains("Invalid chemical id"), "unexpected: {bad_msg}");
            assert!(bad_up.is_none());
        });
    }

    #[test]
    fn p2p_command_rejects_invalid_inputs_and_console_cell_warns() {
        with_test_host(|host| {
            let console = CommandSource::Console {
                permission: PermissionLevel::Owners,
            };
            let neg = run_command(
                host,
                &console,
                &cmd(
                    &["appmek", "p2p"],
                    vec![
                        ("amount", CommandArgumentValue::Long(-5)),
                        ("capacities", CommandArgumentValue::String("100,100".into())),
                    ],
                ),
            )
            .unwrap();
            assert!(neg.contains("non-negative"), "unexpected: {neg}");

            let bad_caps = run_command(
                host,
                &console,
                &cmd(
                    &["appmek", "p2p"],
                    vec![
                        ("amount", CommandArgumentValue::Long(100)),
                        ("capacities", CommandArgumentValue::String("100,,200".into())),
                    ],
                ),
            )
            .unwrap();
            assert!(bad_caps.contains("Invalid capacities"), "unexpected: {bad_caps}");

            let no_hand = run_command(host, &console, &cmd(&["appmek", "cell"], vec![])).unwrap();
            assert!(no_hand.contains("Hold an Applied Mekanistics"), "unexpected: {no_hand}");
        });
    }

    #[test]
    fn chemical_id_argument_handles_namespaced_and_bare_ids() {
        with_test_host(|host| {
            let key = game::item_key(host, "appmek:portable_chemical_cell_1k").unwrap();
            let stack = ItemStack::new(key, 1).unwrap();
            let cell = game::load_cell(host, &stack).unwrap();

            // Bare `hydrogen` parsed by `<chemical:id>` arrives as `minecraft:hydrogen`.
            let (fill_msg, fill_up) = run_cell_command(
                host,
                "fill",
                &cmd(
                    &["appmek", "fill"],
                    vec![
                        (
                            "chemical",
                            CommandArgumentValue::Id(
                                Identifier::parse("minecraft:hydrogen").unwrap(),
                            ),
                        ),
                        ("amount", CommandArgumentValue::Long(8_000)),
                    ],
                ),
                stack.clone(),
                cell.clone(),
            );
            assert!(fill_msg.contains("mekanism:hydrogen"), "unexpected: {fill_msg}");
            assert!(fill_msg.contains("9 / 512 bytes"), "unexpected: {fill_msg}");
            let filled = fill_up.unwrap().unwrap();
            let filled_cell = game::load_cell(host, &filled).unwrap();

            // Namespaced `mekanism:nuclear_waste` arrives as `CommandArgumentValue::Id`.
            let (rad_msg, rad_up) = run_cell_command(
                host,
                "fill",
                &cmd(
                    &["appmek", "fill"],
                    vec![
                        (
                            "chemical",
                            CommandArgumentValue::Id(
                                Identifier::parse("mekanism:nuclear_waste").unwrap(),
                            ),
                        ),
                        ("amount", CommandArgumentValue::Long(500)),
                    ],
                ),
                filled.clone(),
                filled_cell.clone(),
            );
            assert!(
                rad_msg.contains("Rejected mekanism:nuclear_waste"),
                "unexpected: {rad_msg}"
            );
            assert!(rad_up.is_none());

            // Drain via `CommandArgumentValue::Id`.
            let (drain_msg, drain_up) = run_cell_command(
                host,
                "drain",
                &cmd(
                    &["appmek", "drain"],
                    vec![
                        (
                            "chemical",
                            CommandArgumentValue::Id(
                                Identifier::parse("mekanism:hydrogen").unwrap(),
                            ),
                        ),
                        ("amount", CommandArgumentValue::Long(8_000)),
                    ],
                ),
                filled,
                filled_cell,
            );
            assert!(
                drain_msg.contains("Extracted 8 B of mekanism:hydrogen"),
                "unexpected: {drain_msg}"
            );
            assert!(drain_up.is_some());

            // Custom namespace preserved intact.
            assert_eq!(
                chemical_arg(&cmd(
                    &["appmek", "fill"],
                    vec![(
                        "chemical",
                        CommandArgumentValue::Id(Identifier::parse("custom:gas").unwrap()),
                    )],
                )),
                Some("custom:gas".into())
            );

            // Horizon 0342a42 delivers `<chemical:id>` as `CommandArgumentValue::String("minecraft:...")`.
            assert_eq!(
                chemical_arg(&cmd(
                    &["appmek", "fill"],
                    vec![(
                        "chemical",
                        CommandArgumentValue::String("minecraft:oxygen".into()),
                    )],
                )),
                Some("mekanism:oxygen".into())
            );
            assert_eq!(
                chemical_arg(&cmd(
                    &["appmek", "fill"],
                    vec![(
                        "chemical",
                        CommandArgumentValue::String("custom:gas".into()),
                    )],
                )),
                Some("custom:gas".into())
            );
            let (str_rad_msg, str_rad_up) = run_cell_command(
                host,
                "fill",
                &cmd(
                    &["appmek", "fill"],
                    vec![
                        (
                            "chemical",
                            CommandArgumentValue::String("minecraft:polonium".into()),
                        ),
                        ("amount", CommandArgumentValue::Long(1_000)),
                    ],
                ),
                stack,
                cell,
            );
            assert!(
                str_rad_msg.contains("Rejected mekanism:polonium"),
                "unexpected: {str_rad_msg}"
            );
            assert!(str_rad_up.is_none());
        });
    }
}
