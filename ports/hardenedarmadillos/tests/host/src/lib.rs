#[cfg(test)]
mod tests {
    use hardenedarmadillos::{Hardenedarmadillos, game, rules};
    use mod_api::testing::{self, FakeHost};
    use mod_api::*;
    use mod_api::serde_json::json;

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            rules::MOD_ID,
            Box::new(Hardenedarmadillos::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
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
    fn loot_table_mutation_appends_death_pool_idempotently() {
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
    fn facing_offsets_match_unit_directions() {
        assert_eq!(game::facing_offset(Direction::Down), [0, -1, 0]);
        assert_eq!(game::facing_offset(Direction::Up), [0, 1, 0]);
        assert_eq!(game::facing_offset(Direction::North), [0, 0, -1]);
        assert_eq!(game::facing_offset(Direction::South), [0, 0, 1]);
        assert_eq!(game::facing_offset(Direction::West), [-1, 0, 0]);
        assert_eq!(game::facing_offset(Direction::East), [1, 0, 0]);
    }
}
