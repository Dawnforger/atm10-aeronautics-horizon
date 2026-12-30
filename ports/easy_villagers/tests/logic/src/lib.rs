#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn mod_id_and_block_kinds() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(VILLAGER_ITEM_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad ID"));
        assert_eq!(BlockKind::ALL.len(), 8);
        let craftable = BlockKind::ALL.iter().filter(|k| k.is_craftable()).count();
        assert_eq!(craftable, 7);
        for k in BlockKind::ALL {
            assert_eq!(BlockKind::from_id(k.id()), Some(k));
            assert_eq!(BlockKind::from_id(k.short_id()), Some(k));
        }
    }

    #[test]
    fn config_defaults_and_clamping() {
        let cfg = Config::default();
        assert_eq!(cfg.breeding_time, 1200);
        assert_eq!(cfg.converting_time, 6000);
        assert_eq!(cfg.farm_speed, 10);
        assert_eq!(cfg.golem_spawn_time, 4800);
        assert_eq!(cfg.iron_farm_spawn_phase(), 4600);
        assert_eq!(cfg.iron_farm_kill_phase(), 4800);
        assert_eq!(cfg.converter_zombify_time(), 60);
        assert_eq!(cfg.converter_cure_time(), 120);
        assert_eq!(cfg.converter_convert_time(), 6120);
        assert_eq!(cfg.converter_finalize_time(), 6180);
        assert_eq!(cfg.incubator_speed, 2);

        let bad = Config {
            breeding_time: 1,
            converting_time: 0,
            farm_speed: 0,
            golem_spawn_time: 10,
            trader_min_restock_time: 0,
            trader_max_restock_time: 0,
            auto_trader_min_restock_time: 0,
            auto_trader_max_restock_time: 0,
            auto_trader_cooldown: 0,
            incubator_speed: 9999,
            trade_cycling: true,
            universal_reputation: true,
        }
        .clamped();
        assert_eq!(bad.breeding_time, 20);
        assert_eq!(bad.converting_time, 20);
        assert_eq!(bad.farm_speed, 1);
        assert_eq!(bad.golem_spawn_time, 201);
        assert!(bad.trader_max_restock_time > bad.trader_min_restock_time);
        assert_eq!(bad.incubator_speed, 1024);
    }

    #[test]
    fn villager_compact_encoding_roundtrip() {
        let v = VillagerInfo {
            profession: "minecraft:librarian".into(),
            villager_type: "minecraft:snow".into(),
            level: 3,
            xp: 45,
            age: 0,
            cured_count: 2,
            trade_seed: 99,
            custom_name: Some("Merlin".into()),
        };
        let encoded = v.encode_compact();
        let decoded = VillagerInfo::decode_compact(&encoded).unwrap();
        assert_eq!(decoded, v);
        assert!(decoded.is_locked_profession());
        assert!(!decoded.is_baby());
        assert!(decoded.label().contains("Merlin"));
        assert!(decoded.label().contains("cured x2"));
    }

    #[test]
    fn food_points_and_consumption() {
        assert_eq!(food_points("minecraft:bread"), 4);
        assert_eq!(food_points("minecraft:carrot"), 1);
        assert_eq!(food_points("minecraft:potato"), 1);
        assert_eq!(food_points("minecraft:beetroot"), 1);
        assert_eq!(food_points("minecraft:apple"), 0);

        let mut inv = vec![SimpleStack::new("minecraft:bread", 6)];
        assert_eq!(total_food_points(&inv), 24);
        assert!(consume_food_points(&mut inv, 24));
        assert!(inv.is_empty());

        let mut short = vec![SimpleStack::new("minecraft:carrot", 10)];
        assert!(!consume_food_points(&mut short, 24));
        assert_eq!(total_food_points(&short), 10);
    }

    #[test]
    fn breeder_produces_baby_after_1200_ticks() {
        let cfg = Config::default();
        let mut b = BreederState::default();
        assert!(b.insert_villager(VillagerInfo::adult("farmer")).is_none());
        assert!(b.insert_villager(VillagerInfo::adult("cleric")).is_none());
        assert!(b.insert_villager(VillagerInfo::adult("mason")).is_some());
        assert!(!b.can_breed());

        insert_stack(&mut b.food, "minecraft:bread", 6, BreederState::MAX_FOOD_SLOTS);
        assert!(b.can_breed());

        for _ in 0..(cfg.breeding_time - 1) {
            assert_eq!(b.tick(&cfg), ChamberEvent::Changed);
        }
        assert_eq!(b.tick(&cfg), ChamberEvent::ProducedBaby);
        assert_eq!(b.output_babies.len(), 1);
        assert!(b.output_babies[0].is_baby());
        assert_eq!(b.output_babies[0].age, BABY_VILLAGER_AGE);
        assert_eq!(total_food_points(&b.food), 0);
    }

    #[test]
    fn breeder_rejects_baby_parents() {
        let cfg = Config::default();
        let mut b = BreederState::default();
        b.insert_villager(VillagerInfo::adult("farmer"));
        b.insert_villager(VillagerInfo::baby());
        insert_stack(&mut b.food, "minecraft:bread", 6, BreederState::MAX_FOOD_SLOTS);
        assert!(!b.can_breed());
        assert_eq!(b.tick(&cfg), ChamberEvent::None);
        assert_eq!(b.timer, 0);
        assert_eq!(b.villager2.as_ref().unwrap().age, BABY_VILLAGER_AGE + 1);
        assert!(b.remove_villager().is_some());
    }

    #[test]
    fn crop_ids_and_catalysts() {
        assert_eq!(CropKind::from_item("minecraft:wheat_seeds"), Some(CropKind::Wheat));
        assert_eq!(CropKind::from_item("minecraft:carrot"), Some(CropKind::Carrot));
        assert_eq!(CropKind::from_item("minecraft:potato"), Some(CropKind::Potato));
        assert_eq!(CropKind::from_item("minecraft:beetroot_seeds"), Some(CropKind::Beetroot));
        assert_eq!(CropKind::from_item("minecraft:stone"), None);
        assert_eq!(CropKind::Beetroot.id(), "beetroot");
        assert!(is_weakness_item("minecraft:splash_potion"));
        assert!(!is_weakness_item("minecraft:apple"));
        assert_eq!(BlockKind::Breeder.display_name(), "Breeder");
        assert_eq!(ConverterPhase::Idle.label(), "idle");
        assert_eq!(IronFarmPhase::Idle.label(), "idle");
        assert!(is_valid_id(VILLAGER_COMPONENT.replace(':', "_").as_str()));
        assert!(!CHAMBER_NBT_KEY.is_empty());
    }

    #[test]
    fn converter_waits_for_cure_then_converts_and_increments_cured_count() {
        let cfg = Config::default();
        let mut c = ConverterState::default();
        c.villager = Some(VillagerInfo::adult("librarian"));
        assert_eq!(c.phase(&cfg), ConverterPhase::Zombifying);

        // Run up to cure gate without golden apple / weakness potion.
        for _ in 0..200 {
            let _ = c.tick(&cfg);
        }
        assert_eq!(c.phase(&cfg), ConverterPhase::WaitingForCure);
        assert_eq!(c.timer, cfg.converter_cure_time() - 1);

        // Supply catalysts and finish conversion.
        c.has_golden_apple = true;
        c.has_weakness_potion = true;
        let mut converted = false;
        for _ in 0..(cfg.converting_time + CONVERTER_FINALIZE_GAP + 10) {
            if c.tick(&cfg) == ChamberEvent::Converted {
                converted = true;
                break;
            }
        }
        assert!(converted);
        assert_eq!(c.phase(&cfg), ConverterPhase::Done);
        let out = c.output.unwrap();
        assert_eq!(out.cured_count, 1);
        assert!(!c.has_golden_apple);
        assert!(!c.has_weakness_potion);
    }

    #[test]
    fn farmer_grows_and_harvests_crop() {
        let cfg = Config { farm_speed: 1, ..Config::default() };
        let mut f = FarmerState::default();
        f.villager = Some(VillagerInfo::adult("farmer"));
        f.set_crop(CropKind::Wheat);
        let mut rng = Rng::new(123);

        let mut harvested = 0u32;
        for step in 1..=10 {
            let ev = f.tick(step * 20, &cfg, &mut rng);
            if let ChamberEvent::Harvested { count } = ev {
                harvested += count;
            }
        }
        assert!(harvested >= 1);
        assert!(count_item(&f.output, "minecraft:wheat") >= 1);
    }

    #[test]
    fn iron_farm_phases_and_loot_bounds() {
        let cfg = Config::default();
        let mut farm = IronFarmState::default();
        let mut rng = Rng::new(777);
        assert_eq!(farm.phase(&cfg), IronFarmPhase::Idle);

        farm.villager = Some(VillagerInfo::adult("none"));
        assert_eq!(farm.phase(&cfg), IronFarmPhase::Waiting);

        let mut spawned = false;
        for _ in 0..cfg.iron_farm_kill_phase() {
            if farm.phase(&cfg) == IronFarmPhase::Spawning {
                spawned = true;
            }
            if let ChamberEvent::GolemDrops { iron, poppy } = farm.tick(&cfg, &mut rng) {
                assert!((3..=5).contains(&iron));
                assert!(poppy <= 2);
                assert_eq!(count_item(&farm.output, "minecraft:iron_ingot"), iron);
                assert_eq!(count_item(&farm.output, "minecraft:poppy"), poppy);
            }
        }
        assert!(spawned);
        assert_eq!(farm.timer, 0);
    }

    #[test]
    fn incubator_matures_baby_at_configured_speed() {
        let cfg = Config { incubator_speed: 4, ..Config::default() };
        let mut inc = IncubatorState::default();
        assert!(inc.insert_villager(VillagerInfo::baby()).is_none());

        let mut matured = false;
        // -24000 / (20 * 4) = 300 second-steps
        for sec in 1..=310 {
            if inc.tick(sec * 20, &cfg) == ChamberEvent::Matured {
                matured = true;
                break;
            }
        }
        assert!(matured);
        assert_eq!(inc.output.len(), 1);
        assert!(!inc.output[0].is_baby());
        assert_eq!(inc.output[0].age, 0);
    }

    #[test]
    fn trader_workstation_cycling_and_auto_trader() {
        let cfg = Config::default();
        let mut auto = AutoTraderState::default();
        assert!(auto.trader.set_workstation("minecraft:lectern"));
        assert!(auto.trader.insert_villager(VillagerInfo::adult("none")).is_none());
        assert_eq!(
            auto.trader.villager.as_ref().unwrap().profession,
            "minecraft:librarian"
        );
        assert_eq!(auto.trader.offers.len(), 2);

        let seed_before = auto.trader.villager.as_ref().unwrap().trade_seed;
        assert!(auto.trader.cycle_trades(&cfg));
        assert_ne!(auto.trader.villager.as_ref().unwrap().trade_seed, seed_before);

        auto.next_trade();
        assert_eq!(auto.trade_index, 1);
        auto.prev_trade();
        assert_eq!(auto.trade_index, 0);

        // Execute first trade: 24 paper -> 1 emerald.
        insert_stack(&mut auto.input, "minecraft:paper", 24, AutoTraderState::MAX_INPUT_SLOTS);
        let mut rng = Rng::new(9);
        assert_eq!(
            auto.tick(20, &cfg, &mut rng),
            ChamberEvent::Traded { sold: "minecraft:emerald".into(), count: 1 }
        );
        assert_eq!(count_item(&auto.output, "minecraft:emerald"), 1);
        assert!(auto.trader.villager.as_ref().unwrap().is_locked_profession());
        // Cannot cycle trades after earning XP.
        assert!(!auto.trader.cycle_trades(&cfg));
    }

    #[test]
    fn cured_discount_reduces_trade_cost_with_floor_of_one() {
        let offer = TradeOffer::new("minecraft:paper", 24, "minecraft:emerald", 1, 16, 2);
        assert_eq!(offer.effective_buy_count(0), 24);
        assert_eq!(offer.effective_buy_count(1), 19);
        assert_eq!(offer.effective_buy_count(3), 9);
        assert_eq!(offer.effective_buy_count(5), 1);
        assert_eq!(offer.effective_buy_count(9), 1);
    }

    #[test]
    fn inventory_viewer_counts_slots() {
        let mut iv = InventoryViewerState::default();
        iv.villager = Some(VillagerInfo::adult("farmer"));
        iv.inventory[0] = Some(SimpleStack::new("minecraft:wheat_seeds", 16));
        iv.armor[0] = Some(SimpleStack::new("minecraft:leather_helmet", 1));
        assert_eq!(iv.used_slots(), 1);
        assert_eq!(iv.used_armor_slots(), 1);
    }

    #[test]
    fn all_professions_trade_in_emeralds_never_emerald_blocks() {
        let profs = [
            "minecraft:farmer",
            "minecraft:librarian",
            "minecraft:fletcher",
            "minecraft:armorer",
            "minecraft:toolsmith",
            "minecraft:weaponsmith",
            "minecraft:cleric",
            "minecraft:butcher",
            "minecraft:fisherman",
            "minecraft:cartographer",
            "minecraft:leatherworker",
            "minecraft:mason",
            "minecraft:shepherd",
        ];
        for prof in profs {
            let offers = trades_for(prof, 42);
            assert_eq!(offers.len(), 2, "expected 2 offers for {prof}");
            for o in offers {
                assert_ne!(o.buy_item, "minecraft:emerald_block", "{prof} buy used emerald_block");
                assert_ne!(o.sell_item, "minecraft:emerald_block", "{prof} sell used emerald_block");
                assert!(
                    o.buy_item == "minecraft:emerald" || o.sell_item == "minecraft:emerald",
                    "{prof} offer missing emerald currency: {o:?}"
                );
            }
        }
        assert!(trades_for("minecraft:none", 1).is_empty());
        assert!(trades_for("minecraft:nitwit", 1).is_empty());
    }

    #[test]
    fn all_vanilla_workstations_map_to_professions() {
        let expected = [
            ("minecraft:lectern", "minecraft:librarian"),
            ("minecraft:blast_furnace", "minecraft:armorer"),
            ("minecraft:smoker", "minecraft:butcher"),
            ("minecraft:cartography_table", "minecraft:cartographer"),
            ("minecraft:brewing_stand", "minecraft:cleric"),
            ("minecraft:composter", "minecraft:farmer"),
            ("minecraft:barrel", "minecraft:fisherman"),
            ("minecraft:fletching_table", "minecraft:fletcher"),
            ("minecraft:cauldron", "minecraft:leatherworker"),
            ("minecraft:water_cauldron", "minecraft:leatherworker"),
            ("minecraft:stonecutter", "minecraft:mason"),
            ("minecraft:loom", "minecraft:shepherd"),
            ("minecraft:smithing_table", "minecraft:toolsmith"),
            ("minecraft:grindstone", "minecraft:weaponsmith"),
        ];
        for (ws, prof) in expected {
            assert_eq!(workstation_profession(ws), Some(prof), "mismatch for {ws}");
        }
        assert_eq!(workstation_profession("minecraft:cobblestone"), None);
    }

    #[test]
    fn auto_trader_exhausts_and_restocks() {
        let cfg = Config {
            auto_trader_min_restock_time: 20,
            auto_trader_max_restock_time: 22,
            auto_trader_cooldown: 1,
            ..Config::default()
        };
        let mut auto = AutoTraderState::default();
        assert!(auto.trader.set_workstation("minecraft:fletching_table"));
        assert!(auto.trader.insert_villager(VillagerInfo::adult("none")).is_none());
        let max_uses = auto.trader.offers[0].max_uses;
        let mut rng = Rng::new(7);
        for t in 1..=max_uses as u64 {
            assert_eq!(
                insert_stack(&mut auto.input, "minecraft:stick", 32, AutoTraderState::MAX_INPUT_SLOTS),
                0
            );
            assert_eq!(
                auto.tick(t, &cfg, &mut rng),
                ChamberEvent::Traded { sold: "minecraft:emerald".into(), count: 1 }
            );
        }
        assert!(auto.trader.offers[0].is_exhausted());
        let mut restocked = false;
        for t in (max_uses as u64 + 1)..=(max_uses as u64 + 30) {
            if auto.tick(t, &cfg, &mut rng) == ChamberEvent::Restocked {
                restocked = true;
                break;
            }
        }
        assert!(restocked);
        assert!(!auto.trader.offers[0].is_exhausted());
    }

    #[test]
    fn stack_helpers_respect_capacity_and_consume_atomically() {
        let mut slots = Vec::new();
        assert_eq!(insert_stack(&mut slots, "minecraft:bread", 64, 2), 0);
        assert_eq!(insert_stack(&mut slots, "minecraft:bread", 80, 2), 16);
        assert_eq!(count_item(&slots, "minecraft:bread"), 128);
        assert!(!can_fit(&slots, "minecraft:bread", 1, 2));
        assert!(!consume_item(&mut slots, "minecraft:bread", 200));
        assert_eq!(count_item(&slots, "minecraft:bread"), 128);
        assert!(consume_item(&mut slots, "minecraft:bread", 64));
        assert_eq!(count_item(&slots, "minecraft:bread"), 64);
        assert!(can_fit(&slots, "minecraft:bread", 64, 2));
    }

    #[test]
    fn farmer_supports_all_four_crops_and_breeder_caps_output() {
        let cfg = Config { farm_speed: 1, ..Config::default() };
        let mut rng = Rng::new(99);
        for (item, expected_crop) in [
            ("minecraft:carrot", "minecraft:carrot"),
            ("minecraft:potato", "minecraft:potato"),
            ("minecraft:beetroot_seeds", "minecraft:beetroot"),
        ] {
            let mut f = FarmerState::default();
            f.villager = Some(VillagerInfo::adult("farmer"));
            f.set_crop(CropKind::from_item(item).unwrap());
            for step in 1..=12 {
                let _ = f.tick(step * 20, &cfg, &mut rng);
            }
            assert!(count_item(&f.output, expected_crop) >= 1, "expected {expected_crop}");
        }

        let mut b = BreederState::default();
        b.insert_villager(VillagerInfo::adult("farmer"));
        b.insert_villager(VillagerInfo::adult("cleric"));
        for _ in 0..BreederState::MAX_OUTPUT_BABIES {
            b.output_babies.push(VillagerInfo::baby());
        }
        insert_stack(&mut b.food, "minecraft:bread", 24, BreederState::MAX_FOOD_SLOTS);
        assert!(!b.can_breed());
    }
}
