#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_catalog_ids_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Apotheosis"));
        assert_eq!(BLOCKS.len(), 8);
        assert_eq!(NON_BLOCK_ITEMS.len(), 42);
        for b in BLOCKS {
            assert!(is_valid_id(b), "invalid block id: {b}");
        }
        for i in NON_BLOCK_ITEMS {
            assert!(is_valid_id(i), "invalid item id: {i}");
        }
    }

    #[test]
    fn world_tier_ordering_parsing_and_progression() {
        assert_eq!(WorldTier::Haven.next(), Some(WorldTier::Frontier));
        assert_eq!(WorldTier::Frontier.next(), Some(WorldTier::Ascent));
        assert_eq!(WorldTier::Ascent.next(), Some(WorldTier::Summit));
        assert_eq!(WorldTier::Summit.next(), Some(WorldTier::Pinnacle));
        assert_eq!(WorldTier::Pinnacle.next(), None);

        for t in WorldTier::ALL {
            assert_eq!(WorldTier::parse(t.id()), Some(t));
            assert_eq!(WorldTier::parse(&format!("apotheosis:{}", t.id())), Some(t));
        }
        assert_eq!(WorldTier::parse("invalid"), None);
    }

    #[test]
    fn tier_augments_match_apotheosis_8_9_0() {
        let haven = WorldTier::Haven.augments();
        assert_eq!(haven.monster_armor, 0.0);
        assert_eq!(haven.player_max_eterna_delta, -70.0);

        let frontier = WorldTier::Frontier.augments();
        assert_eq!(frontier.monster_armor, 4.0);
        assert!((frontier.player_xp_mult_bonus - 0.35).abs() < 1e-6);
        assert!((frontier.player_luck_mult_bonus - 0.20).abs() < 1e-6);
        assert_eq!(frontier.player_max_eterna_delta, -55.0);

        let ascent = WorldTier::Ascent.augments();
        assert_eq!(ascent.monster_armor, 8.0);
        assert_eq!(ascent.monster_armor_pierce, 5.0);
        assert_eq!(ascent.player_max_eterna_delta, -40.0);

        let summit = WorldTier::Summit.augments();
        assert_eq!(summit.monster_armor, 12.0);
        assert_eq!(summit.monster_armor_toughness, 10.0);
        assert_eq!(summit.monster_armor_pierce, 15.0);
        assert_eq!(summit.monster_prot_pierce, 10.0);
        assert_eq!(summit.player_max_eterna_delta, -25.0);

        let pinnacle = WorldTier::Pinnacle.augments();
        assert_eq!(pinnacle.monster_armor, 16.0);
        assert_eq!(pinnacle.monster_armor_toughness, 20.0);
        assert_eq!(pinnacle.monster_armor_pierce, 25.0);
        assert_eq!(pinnacle.monster_prot_pierce, 20.0);
        assert!((pinnacle.player_xp_mult_bonus - 1.25).abs() < 1e-6);
        assert!((pinnacle.player_luck_mult_bonus - 1.00).abs() < 1e-6);
    }

    #[test]
    fn rarity_weights_colors_and_costs_match_data() {
        assert_eq!(Rarity::Common.color_rgb(), 0x808080);
        assert_eq!(Rarity::Uncommon.color_rgb(), 0x33FF33);
        assert_eq!(Rarity::Rare.color_rgb(), 0x5555FF);
        assert_eq!(Rarity::Epic.color_rgb(), 0xBB00BB);
        assert_eq!(Rarity::Mythic.color_rgb(), 0xED7014);

        assert_eq!(Rarity::Common.sort_index(), 300);
        assert_eq!(Rarity::Mythic.sort_index(), 700);

        assert_eq!(Rarity::Common.material_id(), "apotheosis:mysterious_scrap_metal");
        assert_eq!(Rarity::Uncommon.material_id(), "apotheosis:timeworn_fabric");
        assert_eq!(Rarity::Rare.material_id(), "apotheosis:luminous_crystal_shard");
        assert_eq!(Rarity::Epic.material_id(), "apotheosis:arcane_sands");
        assert_eq!(Rarity::Mythic.material_id(), "apotheosis:godforged_pearl");

        assert_eq!(Rarity::Mythic.weight(WorldTier::Haven).weight, 0.0);
        assert_eq!(Rarity::Mythic.weight(WorldTier::Summit).weight, 50.0);
        assert_eq!(Rarity::Mythic.weight(WorldTier::Pinnacle).weight, 250.0);
        assert_eq!(Rarity::Common.weight(WorldTier::Summit).weight, 0.0);

        let common_c = Rarity::Common.reforge_cost();
        assert_eq!((common_c.level_cost, common_c.material_cost, common_c.sigil_cost, common_c.allowed_on_simple), (2, 1, 0, true));
        let epic_c = Rarity::Epic.reforge_cost();
        assert_eq!((epic_c.level_cost, epic_c.material_cost, epic_c.sigil_cost, epic_c.allowed_on_simple), (30, 2, 4, false));
        let mythic_c = Rarity::Mythic.reforge_cost();
        assert_eq!((mythic_c.level_cost, mythic_c.material_cost, mythic_c.sigil_cost, mythic_c.allowed_on_simple), (50, 3, 5, false));
    }

    #[test]
    fn rarity_roll_respects_tier_gating() {
        let mut rng = Rng::from_seed(42);
        for _ in 0..200 {
            let r = Rarity::roll(WorldTier::Haven, 0.0, &mut rng);
            assert!(r <= Rarity::Rare, "Haven must not roll Epic/Mythic, got {r:?}");
        }
        for _ in 0..200 {
            let r = Rarity::roll(WorldTier::Pinnacle, 0.0, &mut rng);
            assert!(r >= Rarity::Rare, "Pinnacle must not roll Common/Uncommon, got {r:?}");
        }
    }

    #[test]
    fn purity_weights_and_gem_cutting_costs_exact() {
        assert_eq!(Purity::Cracked.next(), Some(Purity::Chipped));
        assert_eq!(Purity::Flawless.next(), Some(Purity::Perfect));
        assert_eq!(Purity::Perfect.next(), None);
        assert!(Purity::Perfect.upgrade_cost().is_none());

        let cracked_up = Purity::Cracked.upgrade_cost().unwrap();
        assert_eq!(cracked_up.gem_dust, 1);
        assert_eq!(cracked_up.materials, &[(Rarity::Common, 3), (Rarity::Uncommon, 1)]);

        let flawless_up = Purity::Flawless.upgrade_cost().unwrap();
        assert_eq!(flawless_up.gem_dust, 9);
        assert_eq!(
            flawless_up.materials,
            &[(Rarity::Rare, 27), (Rarity::Epic, 9), (Rarity::Mythic, 3)]
        );

        let mut rng = Rng::from_seed(77);
        for _ in 0..100 {
            let p = Purity::roll(WorldTier::Haven, Purity::Cracked, 0.0, &mut rng);
            assert!(p <= Purity::Flawed);
        }
        for _ in 0..100 {
            let p = Purity::roll(WorldTier::Pinnacle, Purity::Cracked, 0.0, &mut rng);
            assert!(p >= Purity::Flawed);
        }
    }

    #[test]
    fn loot_category_classification() {
        assert_eq!(LootCategory::classify("minecraft:diamond_sword"), Some(LootCategory::MeleeWeapon));
        assert_eq!(LootCategory::classify("minecraft:netherite_axe"), Some(LootCategory::HeavyWeapon));
        assert_eq!(LootCategory::classify("minecraft:iron_pickaxe"), Some(LootCategory::Breaker));
        assert_eq!(LootCategory::classify("minecraft:bow"), Some(LootCategory::Bow));
        assert_eq!(LootCategory::classify("minecraft:crossbow"), Some(LootCategory::Crossbow));
        assert_eq!(LootCategory::classify("minecraft:trident"), Some(LootCategory::Trident));
        assert_eq!(LootCategory::classify("minecraft:shield"), Some(LootCategory::Shield));
        assert_eq!(LootCategory::classify("minecraft:diamond_helmet"), Some(LootCategory::Helmet));
        assert_eq!(LootCategory::classify("minecraft:turtle_helmet"), Some(LootCategory::Helmet));
        assert_eq!(LootCategory::classify("minecraft:golden_chestplate"), Some(LootCategory::Chestplate));
        assert_eq!(LootCategory::classify("minecraft:leather_leggings"), Some(LootCategory::Leggings));
        assert_eq!(LootCategory::classify("minecraft:iron_boots"), Some(LootCategory::Boots));
        assert_eq!(LootCategory::classify("minecraft:shears"), Some(LootCategory::Shears));
        assert_eq!(LootCategory::classify("minecraft:dirt"), None);
    }

    #[test]
    fn roll_affix_item_is_deterministic_and_unique_affixes() {
        let mut r1 = Rng::from_seed(12345);
        let mut r2 = Rng::from_seed(12345);
        let a = roll_affix_item(LootCategory::MeleeWeapon, Rarity::Mythic, &mut r1);
        let b = roll_affix_item(LootCategory::MeleeWeapon, Rarity::Mythic, &mut r2);
        assert_eq!(a, b);
        assert_eq!(a.rarity, Rarity::Mythic);
        assert!(a.sockets >= 1 && a.sockets <= 4);
        assert!(a.durability_bonus >= 0.45 && a.durability_bonus <= 0.75);
        // No duplicate affix IDs
        let mut ids: Vec<&str> = a.affixes.iter().map(|x| x.id.as_str()).collect();
        ids.sort();
        let before = ids.len();
        ids.dedup();
        assert_eq!(before, ids.len());
    }

    #[test]
    fn gem_catalog_contains_all_23_and_unique_socketing_enforced() {
        assert_eq!(GEMS.len(), 23);
        let ballast = find_gem("core/ballast").unwrap();
        assert_eq!(ballast.value_at(Purity::Cracked), 1.0);
        assert_eq!(ballast.value_at(Purity::Perfect), 10.0);

        let endersurge = find_gem("endersurge").unwrap();
        assert!(endersurge.unique);
        assert_eq!(endersurge.min_purity, Purity::Flawless);
        assert!(endersurge.allowed_in_dimension("minecraft:the_end"));
        assert!(!endersurge.allowed_in_dimension("minecraft:overworld"));

        let mut item = AffixItemData {
            rarity: Rarity::Rare,
            name: "Test Blade".into(),
            sockets: 2,
            affixes: vec![],
            socketed_gems: vec![],
            durability_bonus: 0.0,
        };
        assert!(item.insert_gem(GemData { id: "apotheosis:core/breach".into(), purity: Purity::Normal }));
        // Unique gem rejected second time
        assert!(!item.insert_gem(GemData { id: "apotheosis:core/breach".into(), purity: Purity::Flawless }));
        // Non-unique gem allowed
        assert!(item.insert_gem(GemData { id: "apotheosis:core/ballast".into(), purity: Purity::Normal }));
        assert_eq!(item.empty_sockets(), 0);
        // Full sockets reject
        assert!(!item.insert_gem(GemData { id: "apotheosis:core/ballast".into(), purity: Purity::Cracked }));
        let withdrawn = item.withdraw_gems();
        assert_eq!(withdrawn.len(), 2);
        assert_eq!(item.empty_sockets(), 2);
    }

    #[test]
    fn sigils_supremacy_enhancement_and_salvaging() {
        let mut rng = Rng::from_seed(99);
        let mut item = roll_affix_item(LootCategory::Chestplate, Rarity::Common, &mut rng);
        assert!(apply_supremacy(&mut item, &mut rng, LootCategory::Chestplate));
        assert_eq!(item.rarity, Rarity::Uncommon);
        assert!(apply_enhancement(&mut item, 0.25));
        for a in &item.affixes {
            assert!(a.level >= 0.0 && a.level <= 1.0);
        }

        let (mat, qty) = salvage_affix_item(Rarity::Mythic, &mut rng);
        assert_eq!(mat, "apotheosis:godforged_pearl");
        assert!((1..=4).contains(&qty));

        let (dust, dqty) = salvage_gem(Purity::Perfect, &mut rng);
        assert_eq!(dust, "apotheosis:gem_dust");
        assert!((5..=10).contains(&dqty));

        assert_eq!(
            vanilla_salvage_outputs("minecraft:diamond_chestplate").unwrap()[0].item_id,
            "minecraft:diamond"
        );
        assert_eq!(
            vanilla_salvage_outputs("minecraft:netherite_sword").unwrap()[0].item_id,
            "minecraft:netherite_scrap"
        );
    }

    #[test]
    fn combat_math_and_invaders() {
        assert!((apply_damage_reduction(10.0, 0.25) - 7.5).abs() < 1e-5);
        assert!((apply_damage_reduction(10.0, 0.99) - 1.5).abs() < 1e-5); // clamped at 85%
        assert!((apply_executing(10.0, 2.0, 20.0, 0.25) - 12.5).abs() < 1e-5);
        assert!((apply_executing(10.0, 15.0, 20.0, 0.25) - 10.0).abs() < 1e-5);
        assert!(compute_armor_pierce_bonus(10.0, 20.0) > 10.0);

        let mut rng = Rng::from_seed(55);
        let inv = pick_invader(WorldTier::Pinnacle, "minecraft:the_nether", &mut rng);
        assert!(inv.bonus_health >= 84);
        assert!(is_hostile_mob("minecraft:zombie"));
        assert!(!is_hostile_mob("minecraft:cow"));
    }

    #[test]
    fn spawner_runes_and_commands_parse() {
        assert_eq!(
            SpawnerRuneKind::from_item_id("apotheosis:ignore_players_spawner_rune"),
            Some(SpawnerRuneKind::IgnorePlayers)
        );
        assert_eq!(
            SpawnerRuneKind::from_item_id("apotheosis:pinnacle_spawner_upgrade_rune"),
            Some(SpawnerRuneKind::PinnacleUpgrade)
        );

        assert_eq!(parse_command("apoth"), Some(Ok(ApothCommand::Info)));
        assert_eq!(parse_command("/apoth tier summit"), Some(Ok(ApothCommand::TierSet(WorldTier::Summit))));
        assert_eq!(parse_command("apotheosis rarity mythic"), Some(Ok(ApothCommand::RaritySet(Rarity::Mythic))));
        assert_eq!(
            parse_command("apoth gem give core/ballast flawless"),
            Some(Ok(ApothCommand::GemGive {
                id: "core/ballast".into(),
                purity: Purity::Flawless
            }))
        );
        assert_eq!(
            parse_command("apoth affix apply violent 0.9"),
            Some(Ok(ApothCommand::AffixApply {
                id: "violent".into(),
                level: 0.9
            }))
        );
        assert_eq!(parse_command("apoth socket add"), Some(Ok(ApothCommand::SocketAdd)));
        assert_eq!(parse_command("apoth salvage"), Some(Ok(ApothCommand::Salvage)));
        assert_eq!(parse_command("apoth reforge epic"), Some(Ok(ApothCommand::Reforge(Some(Rarity::Epic)))));
        assert_eq!(parse_command("apoth boss pinnacle"), Some(Ok(ApothCommand::Boss(Some(WorldTier::Pinnacle)))));
        assert!(parse_command("apoth tier nonexistent").unwrap().is_err());
        assert!(parse_command("say hello").is_none());
    }

    #[test]
    fn all_affixes_and_gems_valid_and_monotonic() {
        let mut affix_ids = Vec::new();
        for def in AFFIXES {
            assert!(!def.id.is_empty());
            affix_ids.push(def.id);
            let mut has_any = false;
            for r in Rarity::ALL {
                if let Some(v) = def.value_for(r, 1.0) {
                    assert!(v.is_finite(), "non-finite affix value for {}", def.id);
                    has_any = true;
                }
            }
            assert!(has_any, "affix {} has no rarity values", def.id);
        }
        affix_ids.sort();
        let before_a = affix_ids.len();
        affix_ids.dedup();
        assert_eq!(before_a, affix_ids.len(), "duplicate affix IDs");

        let mut gem_ids = Vec::new();
        for g in GEMS {
            assert!(g.id.starts_with("apotheosis:"), "gem id missing namespace: {}", g.id);
            gem_ids.push(g.id);
            let mut prev = f32::NEG_INFINITY;
            for p in Purity::ALL {
                let v = g.value_at(p);
                assert!(v.is_finite() && v >= prev, "gem {} not monotonic at {:?}", g.id, p);
                prev = v;
            }
        }
        gem_ids.sort();
        let before_g = gem_ids.len();
        gem_ids.dedup();
        assert_eq!(before_g, gem_ids.len(), "duplicate gem IDs");
    }

    #[test]
    fn parse_command_extended_subcommands() {
        assert_eq!(parse_command("apoth help"), Some(Ok(ApothCommand::Help)));
        assert_eq!(parse_command("apoth affix list"), Some(Ok(ApothCommand::AffixList)));
        assert_eq!(parse_command("apoth gem cut"), Some(Ok(ApothCommand::GemCut)));
        assert_eq!(
            parse_command("apoth socket insert core/ballast flawless"),
            Some(Ok(ApothCommand::SocketInsert {
                id: "core/ballast".into(),
                purity: Purity::Flawless
            }))
        );
        assert_eq!(parse_command("apoth socket withdraw"), Some(Ok(ApothCommand::SocketWithdraw)));
        assert_eq!(parse_command("apoth gem give core/breach"), Some(Ok(ApothCommand::GemGive {
            id: "core/breach".into(),
            purity: Purity::Normal
        })));
        assert!(parse_command("apoth affix apply violent notanumber").unwrap().is_err());
        assert!(parse_command("apoth socket insert").unwrap().is_err());
    }
}
