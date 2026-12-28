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
            let source = CommandSource::Console {
                permission: PermissionLevel::from_level(4),
            };

            // Parse valid expression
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

            // Cache clear should work from console
            let clear_inv = CommandInvocation::new(
                vec!["ftbfiltersystem".into(), "cache".into(), "clear".into()],
                vec![],
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let flow = game::run_command(&mut host, &source, &clear_inv);
            assert_eq!(flow, Flow::Cancel);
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
}
