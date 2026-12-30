//! Horizon 26.4.1 port of FTB Filter System (`ftbfiltersystem`).
//!
//! Clean-room Rust rewrite matching ATM10 Aeronautics behavior (21.1.4):
//! - Pure domain grammar, AST, comparisons, SNBT matcher, tree dumper, and
//!   1000-entry LRU cache live in `rules.rs` (zero Horizon types).
//! - Horizon `Hooks`, `ItemPart`, `ItemSnapshot` bridge, and server commands
//!   live in `game.rs` and here.

pub mod game;
pub mod rules;

use mod_api::*;

/// Root Horizon mod struct for `ftbfiltersystem`.
#[derive(Default)]
pub struct Ftbfiltersystem;

pub use game::{
    clear_cache, parse_cached, read_filter_string, register_custom_matcher, test_filter_stack,
    test_raw_stack, write_filter_string,
};

#[mod_api::horizon_mod]
impl Hooks for Ftbfiltersystem {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let key = r.item_key(rules::SMART_FILTER_ID);
        r.item_part(key, game::SmartFilterPart);
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        for &(usage, level) in rules::COMMAND_USAGES {
            let cmd = if level == 0 {
                Command::new(usage)
            } else {
                Command::op(usage, level)
            };
            event.commands.push(cmd);
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        game::run_command(host, event.source, event.command)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::prelude::ItemsHost;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "ftbfiltersystem",
            Box::new(Ftbfiltersystem::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("ftbfiltersystem"));
            assert!(rules::is_valid_id(rules::SMART_FILTER_ID));
        });
    }

    fn setup_fake_items(host: &mut FakeHost) {
        let ids = [
            rules::SMART_FILTER_ID,
            "minecraft:paper",
            "minecraft:diamond_sword",
            "minecraft:stick",
            "minecraft:apple",
            "minecraft:stone",
        ];
        let _ = host
            .registries
            .resolve_items(ids.into_iter().map(|s| Identifier::parse(s).unwrap()));
    }

    fn fake_item(host: &mut FakeHost, id: &str) -> ItemKey {
        let ident = Identifier::parse(id).unwrap();
        if host.item_key(&ident).is_none() {
            setup_fake_items(host);
        }
        host.item_key(&ident).expect("item registered in fake host")
    }

    #[test]
    fn custom_data_filter_round_trip_preserves_other_keys() {
        let entries = vec![ModEntry::new(
            "ftbfiltersystem",
            Box::new(Ftbfiltersystem::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let key = fake_item(&mut host, "minecraft:paper");
            let mut stack = ItemStack::of(key);

            let mut existing = Compound::new();
            existing.insert("other_key".into(), Tag::Int(42));
            stack
                .set(&game::Nbt("minecraft:custom_data"), Tag::Compound(existing))
                .expect("set initial custom_data");

            let expr = "and(item(minecraft:diamond)stack_size(>=4))";
            write_filter_string(&mut stack, expr).expect("write filter string");
            assert_eq!(read_filter_string(&stack), expr);

            let Tag::Compound(data) = stack
                .get(&game::Nbt("minecraft:custom_data"))
                .expect("custom_data still present")
            else {
                panic!("expected compound");
            };
            assert_eq!(data.get(&"other_key".into()), Some(&Tag::Int(42)));
        });
    }

    #[test]
    fn reads_legacy_ftb_filter_component_fallback() {
        let entries = vec![ModEntry::new(
            "ftbfiltersystem",
            Box::new(Ftbfiltersystem::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut stack = ItemStack::of(fake_item(&mut host, "minecraft:paper"));
            stack
                .set(
                    &game::Nbt(rules::FILTER_DATA_KEY),
                    Tag::String("mod(minecraft)".into()),
                )
                .expect("set legacy component");
            assert_eq!(read_filter_string(&stack), "mod(minecraft)");
        });
    }

    #[test]
    fn nbt_to_snbt_converts_nested_structures() {
        let mut inner = Compound::new();
        inner.insert("nutrition".into(), Tag::Int(4));
        inner.insert("saturation".into(), Tag::Float(2.4f32.to_bits()));
        inner.insert("can_always_eat".into(), Tag::Byte(1));
        let snbt = game::nbt_to_snbt(&Tag::Compound(inner));
        let rules::SnbtValue::Compound(map) = snbt else {
            panic!("expected compound");
        };
        assert_eq!(map.get("nutrition"), Some(&rules::SnbtValue::Int(4)));
        assert_eq!(map.get("can_always_eat"), Some(&rules::SnbtValue::Byte(1)));
        assert_eq!(map.get("saturation"), Some(&rules::SnbtValue::Float(2.4)));
    }

    #[test]
    fn command_parse_and_cache_clear_via_fake_host() {
        let entries = vec![ModEntry::new(
            "ftbfiltersystem",
            Box::new(Ftbfiltersystem::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            setup_fake_items(&mut host);
            let source = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };

            // Parse valid expression (items exist in host registry)
            let inv = CommandInvocation::new(
                vec!["ftbfiltersystem".into(), "parse".into()],
                vec![CommandArgument::new(
                    "expr".into(),
                    CommandArgumentValue::String("or(item(stone)stack_size(>=8))".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let flow = game::run_command(&mut host, &source, &inv);
            assert_eq!(flow, Flow::Cancel);

            // Parse fails on unknown item (matches upstream ItemFilter.fromString)
            let bad_filter = rules::parse_filter("and(item(minecraft:does_not_exist))").unwrap();
            assert!(game::validate_filter_items(&host, &bad_filter).is_err());
            let nested_ok = rules::parse_filter("expression(or(item(minecraft:stone)item(ftbfiltersystem:smart_filter)))").unwrap();
            assert!(game::validate_filter_items(&host, &nested_ok).is_ok());

            // Cache clear should work from console
            let clear_inv = CommandInvocation::new(
                vec!["ftbfiltersystem".into(), "cache".into(), "clear".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let flow = game::run_command(&mut host, &source, &clear_inv);
            assert_eq!(flow, Flow::Cancel);

            // Unrelated root command continues
            let other_inv = CommandInvocation::new(
                vec!["other_mod".into(), "ping".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            assert_eq!(game::run_command(&mut host, &source, &other_inv), Flow::Continue);
        });
    }

    #[test]
    fn command_usages_follow_horizon_syntax() {
        for &(usage, level) in rules::COMMAND_USAGES {
            assert!(usage.starts_with("ftbfiltersystem "), "bad root: {usage}");
            assert!(!usage.contains("<name:int>"), "use integer not int: {usage}");
            assert!(level <= 4);
        }
        assert_eq!(rules::COMMAND_USAGES.len(), 8);
    }

    #[test]
    fn test_filter_stack_matches_on_fake_host() {
        let entries = vec![ModEntry::new(
            "ftbfiltersystem",
            Box::new(Ftbfiltersystem::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let key = fake_item(&mut host, "minecraft:diamond_sword");
            let mut stack = ItemStack::new(key, 1).unwrap();
            stack.set_damage(10);

            assert!(test_raw_stack(&host, "stack_size(=1)", &stack).unwrap());
            assert!(!test_raw_stack(&host, "stack_size(>1)", &stack).unwrap());
            assert!(test_raw_stack(&host, "not(stack_size(>1))", &stack).unwrap());

            // Component fuzzy match on custom_data
            let mut cd = Compound::new();
            cd.insert("tier".into(), Tag::Int(3));
            stack
                .set(&game::Nbt("minecraft:custom_data"), Tag::Compound(cd))
                .unwrap();
            assert!(
                test_raw_stack(
                    &host,
                    "component(fuzzy:{'minecraft:custom_data':{tier:3}})",
                    &stack
                )
                .unwrap()
            );
            assert!(
                !test_raw_stack(
                    &host,
                    "component(fuzzy:{'minecraft:custom_data':{tier:9}})",
                    &stack
                )
                .unwrap()
            );
        });
    }

    #[test]
    fn custom_matcher_callback_works() {
        let entries = vec![ModEntry::new(
            "ftbfiltersystem",
            Box::new(Ftbfiltersystem::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let stick = fake_item(&mut host, "minecraft:stick");
            register_custom_matcher("ftbfiltersystem:test_count_even", |_h, s, extra| {
                let even = s.count() % 2 == 0;
                if extra == "odd" { !even } else { even }
            });
            let s2 = ItemStack::new(stick, 2).unwrap();
            let s3 = ItemStack::new(stick, 3).unwrap();
            assert!(test_raw_stack(&host, "custom(ftbfiltersystem:test_count_even)", &s2).unwrap());
            assert!(!test_raw_stack(&host, "custom(ftbfiltersystem:test_count_even)", &s3).unwrap());
            assert!(
                test_raw_stack(&host, "custom(ftbfiltersystem:test_count_even/odd)", &s3).unwrap()
            );
        });
    }

    #[test]
    fn register_commands_emits_all_usages_and_player_cmds_reject_console() {
        let mod_inst = Ftbfiltersystem;
        let entries = vec![ModEntry::new(
            "ftbfiltersystem",
            Box::new(Ftbfiltersystem),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            setup_fake_items(&mut host);
            let mut commands = Vec::new();
            let mut event = RegisterCommandsEvent {
                commands: &mut commands,
            };
            mod_inst.register_commands(&mut host, &mut event);
            assert_eq!(commands.len(), 8);

            let console = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };
            // Parse valid shorthand component normalizes to minecraft:damage
            let comp_inv = CommandInvocation::new(
                vec!["ftbfiltersystem".into(), "parse".into()],
                vec![CommandArgument::new(
                    "expr".into(),
                    CommandArgumentValue::String("component(strict:{damage:5})".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            assert_eq!(
                game::eval_command(&mut host, &console, &comp_inv),
                Some(Ok(vec![
                    "Root".into(),
                    "┣ Component strict:{\"minecraft:damage\":5}".into(),
                ]))
            );

            // Parse unknown item rejects cleanly (matches upstream ItemFilter.fromString)
            let bad_parse_inv = CommandInvocation::new(
                vec!["ftbfiltersystem".into(), "parse".into()],
                vec![CommandArgument::new(
                    "expr".into(),
                    CommandArgumentValue::String("item(minecraft:does_not_exist)".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            assert_eq!(
                game::eval_command(&mut host, &console, &bad_parse_inv),
                Some(Err(
                    "Parse failed: Unknown item: 'minecraft:does_not_exist'".into()
                ))
            );

            // Player-only commands return explicit error from console
            for lits in [
                vec!["ftbfiltersystem", "get_filter"],
                vec!["ftbfiltersystem", "get_filter", "pretty"],
                vec!["ftbfiltersystem", "try_match"],
                vec!["ftbfiltersystem", "dump_components"],
                vec!["ftbfiltersystem", "dump_components", "all"],
            ] {
                let inv = CommandInvocation::new(
                    lits.into_iter().map(str::to_owned).collect(),
                    vec![],
                    DimensionKey::OVERWORLD,
                    [0.0, 64.0, 0.0],
                );
                assert_eq!(
                    game::eval_command(&mut host, &console, &inv),
                    Some(Err("This command must be run by a player.".into()))
                );
            }
            let set_inv = CommandInvocation::new(
                vec!["ftbfiltersystem".into(), "set_filter".into()],
                vec![CommandArgument::new(
                    "expr".into(),
                    CommandArgumentValue::String("item(minecraft:apple)".into()),
                )],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            assert_eq!(
                game::eval_command(&mut host, &console, &set_inv),
                Some(Err("This command must be run by a player.".into()))
            );
        });
    }

    #[test]
    fn shorthand_component_keys_and_overwrite_on_fake_host() {
        let entries = vec![ModEntry::new(
            "ftbfiltersystem",
            Box::new(Ftbfiltersystem),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let smart_key = fake_item(&mut host, rules::SMART_FILTER_ID);
            let mut stack = ItemStack::of(smart_key);
            assert!(game::is_smart_filter(&host, &stack));
            assert!(test_raw_stack(&host, "mod(ftbfiltersystem)", &stack).unwrap());
            assert!(test_raw_stack(&host, "item(ftbfiltersystem:smart_filter)", &stack).unwrap());

            let mut cd = Compound::new();
            cd.insert("keep".into(), Tag::Int(7));
            stack
                .set(&game::Nbt("minecraft:custom_data"), Tag::Compound(cd))
                .unwrap();
            write_filter_string(&mut stack, "item(minecraft:stone)").unwrap();
            write_filter_string(&mut stack, "item(minecraft:apple)").unwrap();
            assert_eq!(read_filter_string(&stack), "item(minecraft:apple)");

            // Shorthand component key works in both fuzzy and strict modes
            assert!(
                test_raw_stack(
                    &host,
                    "component(fuzzy:{custom_data:{keep:7,'ftbfiltersystem:filter':'item(minecraft:apple)'}})",
                    &stack
                )
                .unwrap()
            );
            assert!(
                test_raw_stack(
                    &host,
                    "component(strict:{custom_data:{keep:7,'ftbfiltersystem:filter':'item(minecraft:apple)'}})",
                    &stack
                )
                .unwrap()
            );
        });
    }

    #[test]
    fn nbt_to_snbt_covers_all_tag_variants() {
        assert_eq!(game::nbt_to_snbt(&Tag::End), rules::SnbtValue::Byte(0));
        assert_eq!(game::nbt_to_snbt(&Tag::Short(-3)), rules::SnbtValue::Short(-3));
        assert_eq!(
            game::nbt_to_snbt(&Tag::Long(1234567890123)),
            rules::SnbtValue::Long(1234567890123)
        );
        assert_eq!(
            game::nbt_to_snbt(&Tag::Double(3.25f64.to_bits())),
            rules::SnbtValue::Double(3.25)
        );
        assert_eq!(
            game::nbt_to_snbt(&Tag::ByteArray(vec![1u8, 255u8])),
            rules::SnbtValue::ByteArray(vec![1, -1])
        );
        assert_eq!(
            game::nbt_to_snbt(&Tag::IntArray(vec![10, -20])),
            rules::SnbtValue::IntArray(vec![10, -20])
        );
        assert_eq!(
            game::nbt_to_snbt(&Tag::LongArray(vec![100, -200])),
            rules::SnbtValue::LongArray(vec![100, -200])
        );
        assert_eq!(
            game::nbt_to_snbt(&Tag::List(vec![Tag::Int(1), Tag::String("hi".into())])),
            rules::SnbtValue::List(vec![
                rules::SnbtValue::Int(1),
                rules::SnbtValue::String("hi".into()),
            ])
        );
    }
}
