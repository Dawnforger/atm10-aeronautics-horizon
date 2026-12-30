#[cfg(test)]
mod tests {
    use hardenedarmadillos::{BrushActionPart, Hardenedarmadillos, game, rules};
    use mod_api::prelude::ItemsHost;
    use mod_api::serde_json::json;
    use mod_api::testing::{self, FakeHost};
    use mod_api::*;

    #[test]
    fn registers_cleanly_on_fake_host_and_attaches_brush_part() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Hardenedarmadillos::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let brush_id = Identifier::parse(rules::BRUSH_ITEM).expect("brush id");
            let scute_id = Identifier::parse(rules::ARMADILLO_SCUTE_ITEM).expect("scute id");
            host.registries
                .resolve_items([brush_id.clone(), scute_id])
                .expect("resolve items");
            let brush_key = host.item_key(&brush_id).expect("brush key");
            let stack = ItemStack::new(brush_key, 1).expect("brush stack");
            let mut event = CanPerformActionEvent {
                stack: &stack,
                ability: rules::BRUSH_ABILITY,
                can_perform: true,
            };
            BrushActionPart.can_perform_action(&host, &mut event);
            assert!(!event.can_perform, "brush_brush must be denied");

            let mut other = CanPerformActionEvent {
                stack: &stack,
                ability: "shears_harvest",
                can_perform: true,
            };
            BrushActionPart.can_perform_action(&host, &mut other);
            assert!(other.can_perform, "unrelated abilities must stay unchanged");
        });
    }

    #[test]
    fn loot_table_mutation_clears_shed_and_brush_preserving_random_sequence() {
        let mut shed = json!({
            "type": "minecraft:gift",
            "random_sequence": "minecraft:gameplay/armadillo_shed",
            "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": "minecraft:armadillo_scute"}]}]
        });
        game::mutate_loot_table(rules::SHED_LOOT_TABLE, &mut shed);
        assert_eq!(shed["pools"], json!([]));
        assert_eq!(shed["type"], "minecraft:gift");
        assert_eq!(shed["random_sequence"], "minecraft:gameplay/armadillo_shed");

        let mut brush = json!({
            "type": "minecraft:entity_interact",
            "random_sequence": "minecraft:brush/armadillo",
            "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": "minecraft:armadillo_scute"}]}]
        });
        game::mutate_loot_table(rules::BRUSH_LOOT_TABLE, &mut brush);
        assert_eq!(brush["pools"], json!([]));
        assert_eq!(brush["random_sequence"], "minecraft:brush/armadillo");
    }

    #[test]
    fn loot_table_mutation_adds_pool_to_vanilla_armadillo_without_pools_key() {
        // Exact vanilla 26.4.1 minecraft:entities/armadillo JSON has no `pools` field.
        let mut vanilla_death = json!({
            "type": "minecraft:entity",
            "random_sequence": "minecraft:entities/armadillo"
        });
        game::mutate_loot_table(rules::DEATH_LOOT_TABLE, &mut vanilla_death);
        game::mutate_loot_table(rules::DEATH_LOOT_TABLE, &mut vanilla_death);

        let pools = vanilla_death["pools"].as_array().expect("pools array");
        assert_eq!(pools.len(), 1, "pool append must be idempotent");
        assert_eq!(pools[0]["rolls"], 1);
        assert_eq!(pools[0]["entries"][0]["name"], "minecraft:armadillo_scute");
        assert_eq!(
            pools[0]["entries"][0]["functions"][0]["count"],
            json!({"type": "minecraft:uniform", "min": 1, "max": 3})
        );
        assert_eq!(vanilla_death["type"], "minecraft:entity");
        assert_eq!(vanilla_death["random_sequence"], "minecraft:entities/armadillo");
    }

    #[test]
    fn loot_table_mutation_appends_death_pool_preserving_existing_pools() {
        let mut death = json!({
            "type": "minecraft:entity",
            "random_sequence": "minecraft:entities/armadillo",
            "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": "minecraft:bone"}]}]
        });
        game::mutate_loot_table(rules::DEATH_LOOT_TABLE, &mut death);
        game::mutate_loot_table(rules::DEATH_LOOT_TABLE, &mut death);

        let pools = death["pools"].as_array().expect("pools array");
        assert_eq!(pools.len(), 2, "must preserve existing pool and avoid duplicates");
        assert_eq!(pools[0]["entries"][0]["name"], "minecraft:bone");
        let added = &pools[1];
        assert_eq!(added["rolls"], 1);
        assert_eq!(added["entries"][0]["name"], "minecraft:armadillo_scute");
        assert_eq!(
            added["entries"][0]["functions"][0]["function"],
            "minecraft:set_count"
        );
        assert_eq!(
            added["entries"][0]["functions"][0]["count"]["type"],
            "minecraft:uniform"
        );
        assert_eq!(added["entries"][0]["functions"][0]["count"]["min"], 1);
        assert_eq!(added["entries"][0]["functions"][0]["count"]["max"], 3);
        assert_eq!(death["random_sequence"], "minecraft:entities/armadillo");
    }

    #[test]
    fn loot_table_mutation_leaves_unrelated_tables_unchanged() {
        let original = json!({
            "type": "minecraft:entity",
            "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": "minecraft:leather"}]}]
        });
        let mut cow = original.clone();
        game::mutate_loot_table("minecraft:entities/cow", &mut cow);
        assert_eq!(cow, original);
    }

    #[test]
    fn scute_tooltip_uses_hex_text_style_and_sentinel_color() {
        let mut lines = Vec::new();
        game::apply_scute_tooltip(&mut lines);
        assert_eq!(lines.len(), 1);
        let (text, line_color) = &lines[0];
        assert_eq!(text.plain(), rules::SCUTE_TOOLTIP_TEXT);
        assert_eq!(text.style.color.as_deref(), Some(rules::SCUTE_TOOLTIP_HEX));
        assert_eq!(*line_color, u32::MAX);
    }

    #[test]
    fn commands_register_and_dispatch_feedback_on_fake_host() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Hardenedarmadillos::default()),
        )];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mod_impl = Hardenedarmadillos::default();

            let mut cmds = Vec::new();
            let mut reg_ev = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            mod_impl.register_commands(&mut host, &mut reg_ev);
            assert_eq!(cmds.len(), 2);

            let source = CommandSource::Console {
                permission: PermissionLevel::All,
            };
            let dim = DimensionKey::OVERWORLD;

            let cmd_root = CommandInvocation::new(
                vec!["hardenedarmadillos".to_owned()],
                Vec::new(),
                dim.clone(),
                [0.0, 0.0, 0.0],
            );
            let mut ev_root = RunModCommandEvent {
                source: &source,
                command: &cmd_root,
                cancelled: false,
            };
            assert!(matches!(
                mod_impl.run_mod_command(&mut host, &mut ev_root),
                Flow::Cancel
            ));
            assert_eq!(host.commands.feedback.len(), 1);
            assert_eq!(
                host.commands.feedback[0].plain(),
                rules::COMMAND_STATUS_MESSAGE
            );

            let cmd_info = CommandInvocation::new(
                vec!["hardenedarmadillos".to_owned(), "info".to_owned()],
                Vec::new(),
                dim.clone(),
                [0.0, 0.0, 0.0],
            );
            let mut ev_info = RunModCommandEvent {
                source: &source,
                command: &cmd_info,
                cancelled: false,
            };
            assert!(matches!(
                mod_impl.run_mod_command(&mut host, &mut ev_info),
                Flow::Cancel
            ));
            assert_eq!(host.commands.feedback.len(), 2);

            let cmd_other = CommandInvocation::new(
                vec!["other".to_owned()],
                Vec::new(),
                dim,
                [0.0, 0.0, 0.0],
            );
            let mut ev_other = RunModCommandEvent {
                source: &source,
                command: &cmd_other,
                cancelled: false,
            };
            assert!(matches!(
                mod_impl.run_mod_command(&mut host, &mut ev_other),
                Flow::Continue
            ));
            assert_eq!(host.commands.feedback.len(), 2);
        });
    }

    #[test]
    fn facing_offsets_match_unit_directions() {
        assert_eq!(game::facing_offset(Direction::Down), [0, -1, 0]);
        assert_eq!(game::facing_offset(Direction::Up), [0, 1, 0]);
        assert_eq!(game::facing_offset(Direction::North), [0, 0, -1]);
        assert_eq!(game::facing_offset(Direction::South), [0, 0, 1]);
        assert_eq!(game::facing_offset(Direction::West), [-1, 0, 0]);
        assert_eq!(game::facing_offset(Direction::East), [1, 0, 0]);
    }
}
