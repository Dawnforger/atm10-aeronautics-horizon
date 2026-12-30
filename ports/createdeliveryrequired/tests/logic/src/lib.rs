#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn ids_and_registry_lists_are_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("UpperCase"));
        assert_eq!(BLOCK_NAMES.len(), 5);
        assert_eq!(STANDALONE_ITEM_NAMES.len(), 2);
        assert_eq!(DEFAULT_POTION_IDS.len(), 7);
        assert_eq!(DEFAULT_CONTRACT_PRICES.len(), 38);
        assert_eq!(DEFAULT_MARKET_PRICES.len(), 38);
        assert_eq!(VANILLA_PRICED_ITEMS.len(), 33);
        for full in [
            BLOCK_CONTRACTOR,
            BLOCK_MARKET,
            BLOCK_P2P_TERMINAL,
            BLOCK_P2P_LINK,
            BLOCK_ADMIN_MARKET,
            ITEM_DELIVERY_MARKER,
            ITEM_NUMISMATICS_MONOCLE,
        ] {
            assert!(is_valid_id(full));
            assert!(full.starts_with("createdeliveryrequired:"));
        }
        for name in BLOCK_NAMES {
            assert!(is_valid_id(name));
        }
        for name in STANDALONE_ITEM_NAMES {
            assert!(is_valid_id(name));
        }
    }

    #[test]
    fn coin_breakdown_matches_numismatics_spurs() {
        assert_eq!(break_down_spurs(0), vec![]);
        assert_eq!(format_spurs(0), "0sp");

        let s = break_down_spurs(4096 + 512 + 64 + 16 + 8 + 1);
        assert_eq!(s.len(), 6);
        assert_eq!(total_spurs(&s), 4697);
        assert_eq!(s[0].path, "sun");
        assert_eq!(s[5].path, "spur");

        let txt = format_spurs(577);
        assert_eq!(txt, "577sp (1 crown, 1 cog, 1 spur)");

        for amt in [1, 7, 8, 15, 16, 63, 64, 511, 512, 4095, 4096, 123_456] {
            assert_eq!(total_spurs(&break_down_spurs(amt)), u64::from(amt));
        }
    }

    #[test]
    fn config_defaults_and_range_validation() {
        let mut cfg = DeliveryConfig::default();
        assert_eq!(DeliveryConfig::KEYS.len(), 35);
        assert_eq!(cfg.contractor_offer_refresh_minutes, 30);
        assert_eq!(cfg.generated_contract_offer_count, 10);
        assert_eq!(cfg.generated_market_offer_count, 6);
        assert_eq!(cfg.market_max_payload, 103_680);
        assert_eq!(cfg.p2p_request_zone_radius, 4);
        assert!((cfg.market_price_multiplier - 3.0).abs() < 1e-9);
        assert!((cfg.contract_price_multiplier - 1.0).abs() < 1e-9);
        assert!((cfg.rank_xp_per_delivered_item - 1.0).abs() < 1e-9);

        assert_eq!(cfg.set("p2pRequestZoneRadius", "12").unwrap(), "12");
        assert!(cfg.set("p2pRequestZoneRadius", "0").is_err());
        assert!(cfg.set("p2pRequestZoneRadius", "65").is_err());
        assert!(cfg.set("unknownKey", "1").is_err());
        assert_eq!(cfg.set("contractPriceMultiplier", "2.5").unwrap(), "2.50");
        assert!(cfg.set("contractPriceMultiplier", "-1").is_err());
    }

    #[test]
    fn star_weights_and_rank_formulas_match_upstream() {
        assert_eq!(STAR_WEIGHTS.iter().sum::<i32>(), 100);
        assert_eq!(weighted_rating(0), 1);
        assert_eq!(weighted_rating(14), 1);
        assert_eq!(weighted_rating(15), 2);
        assert_eq!(weighted_rating(39), 2);
        assert_eq!(weighted_rating(40), 3);
        assert_eq!(weighted_rating(69), 3);
        assert_eq!(weighted_rating(70), 4);
        assert_eq!(weighted_rating(89), 4);
        assert_eq!(weighted_rating(90), 5);
        assert_eq!(weighted_rating(99), 5);

        let cfg = DeliveryConfig::default();
        assert_eq!(contract_time_limit_minutes(0, 1, &cfg), 60);
        assert_eq!(contract_time_limit_minutes(6, 5, &cfg), 120);
        assert!((star_reward_bonus_multiplier(1, &cfg) - 1.0).abs() < 1e-9);
        assert!((star_reward_bonus_multiplier(5, &cfg) - 1.10).abs() < 1e-9);
        assert!((rank_reward_bonus_multiplier(0, &cfg) - 1.0).abs() < 1e-9);
        assert!((rank_reward_bonus_multiplier(6, &cfg) - 1.10).abs() < 1e-9);
        assert!((star_distance_multiplier(1, &cfg) - 1.0).abs() < 1e-9);
        assert!((star_distance_multiplier(5, &cfg) - 2.0).abs() < 1e-9);
        assert!((market_discount_multiplier(1, 100, &cfg) - 1.0).abs() < 1e-9);
        assert!((market_discount_multiplier(100, 100, &cfg) - 0.90).abs() < 1e-9);

        assert_eq!(contract_rating(8, 100, 15, 50), 1);
        assert_eq!(contract_rating(32, 1000, 30, 500), 5);

        // 3*20 + (500/100)*10 + (600/60)*2 + 32*1 = 162
        assert_eq!(completion_xp(3, 500, 600, 32, &cfg), 162);
    }

    #[test]
    fn rank_progression_handles_multi_level_set_and_cap() {
        let cfg = DeliveryConfig::default();
        let mut r = RankProgress::default();
        assert_eq!(r.display_rank(), 1);
        // 100 + 250 = 350 needed to hit rank 3
        let gained = r.add_xp(370, &cfg);
        assert_eq!(gained, 2);
        assert_eq!(r.display_rank(), 3);
        assert_eq!(r.xp, 20);

        // Manual rank override clamps cleanly to 1..=7
        r.set_display_rank(5);
        assert_eq!(r.display_rank(), 5);
        assert_eq!(r.xp, 0);
        r.set_display_rank(99);
        assert_eq!(r.display_rank(), 7);
        r.set_display_rank(0);
        assert_eq!(r.display_rank(), 1);

        // Massive XP caps cleanly at Rank 7
        r.add_xp(100_000, &cfg);
        assert_eq!(r.display_rank(), 7);
        assert!(is_max_rank(r.rank_index));
        assert_eq!(r.xp, cfg.rank_7_xp);

        r.reset();
        assert_eq!(r.display_rank(), 1);
        assert_eq!(r.xp, 0);
    }

    #[test]
    fn pricing_table_and_multipliers() {
        let cfg = DeliveryConfig::default();
        let mut p = PriceTable::with_defaults();
        assert_eq!(p.contract_unit_price("minecraft:diamond", &cfg), Some(100));
        assert_eq!(p.market_unit_price("minecraft:diamond", &cfg), Some(300)); // 100 * 3.0
        assert_eq!(p.base_contract_price("fluid:minecraft:lava"), Some(1));
        assert_eq!(p.base_market_price("fluid:minecraft:lava"), Some(4));
        assert_eq!(p.demand_quantity("minecraft:diamond", &cfg), Some(10_000));

        // 10 diamonds at 5★ rank 1 = 1000 * 1.10 * 1.0 = 1100
        assert_eq!(p.compute_contract_reward("minecraft:diamond", 10, 5, 0, &cfg), 1100);
        // 100 diamonds at max payload 100 = 300 * 100 * 0.90 = 27000
        assert_eq!(p.compute_market_cost("minecraft:diamond", 100, 100, &cfg), 27_000);

        p.set_price("minecraft:diamond", Some(250), Some(500));
        assert_eq!(p.base_contract_price("minecraft:diamond"), Some(250));
        p.reset_defaults();
        assert_eq!(p.base_contract_price("minecraft:diamond"), Some(100));
    }

    #[test]
    fn contract_delivery_payout_cancel_and_market_purchase_flow() {
        let mut w = DeliveryWorldState::new(42);
        let p1 = 0x1111u128;
        assert_eq!(w.contract_offers.len(), 10);
        assert_eq!(w.market_offers.len(), 6);

        let offer_id = w.contract_offers[0].id;
        let accepted = w
            .accept_offer(offer_id, p1, "minecraft:overworld", [0, 64, 0])
            .expect("accept should succeed");
        assert!(w.active_contract_for(p1).is_some());
        assert!(!accepted.is_expired(0));
        assert!(accepted.is_expired(accepted.expires_tick));

        let half = accepted.amount / 2;
        let (acc1, done1) = w.deliver_items(p1, &accepted.item_id, half).unwrap();
        assert_eq!(acc1, half);
        assert!(done1.is_none());

        let rem = accepted.amount - half;
        let (acc2, done2) = w.deliver_items(p1, &accepted.item_id, rem + 10).unwrap();
        assert_eq!(acc2, rem);
        let done = done2.expect("should complete contract");
        assert_eq!(done.new_balance, accepted.reward_spurs as u32);
        assert!(done.xp_gained > 0);
        assert!(w.active_contract_for(p1).is_none());

        // Accept and cancel a second contract
        let offer_id_2 = w.contract_offers[0].id;
        let c2 = w
            .accept_offer(offer_id_2, p1, "minecraft:overworld", [0, 64, 0])
            .unwrap();
        let cancelled = w.cancel_contract_for(p1).unwrap();
        assert_eq!(cancelled.id, c2.id);
        assert!(w.cancel_contract_for(p1).is_none());

        // Deposit enough spurs and purchase from market offer
        w.deposit(p1, 500_000);
        let m_id = w.market_offers[0].id;
        let pickup = w
            .buy_market_offer(m_id, p1, "minecraft:overworld", 4, [0, 64, 0])
            .expect("buy should succeed");
        assert_eq!(pickup.amount, 4);
        assert_eq!(w.pickups.len(), 1);
    }

    #[test]
    fn zones_p2p_expiry_tick_refresh_and_clear_all() {
        let mut w = DeliveryWorldState::new(7);
        let p1 = 1u128;
        let p2 = 2u128;

        let z = w.create_zone(p1, "minecraft:overworld", [10, 64, 10], 4, "Base");
        assert!(z.contains_xz([14, 70, 6]));
        assert!(!z.contains_xz([15, 64, 10]));

        let z2 = w.create_zone(p1, "minecraft:overworld", [50, 64, 50], 4, "Temp");
        assert!(w.delete_zone(z2.id));
        assert!(!w.delete_zone(z2.id));

        // P2P requires owning a link in the dimension
        assert!(w
            .create_p2p_request(p1, "minecraft:overworld", "minecraft:iron_ingot", 16, 10)
            .is_err());
        w.register_p2p_link(p1, "minecraft:overworld", [5, 64, 5], "Alice's Link");
        let req = w
            .create_p2p_request(p1, "minecraft:overworld", "minecraft:iron_ingot", 16, 10)
            .unwrap();
        assert_eq!(req.total_reward_spurs, 160);
        let listing = w
            .create_p2p_listing(p1, "minecraft:overworld", "minecraft:gold_ingot", 8, 25)
            .unwrap();
        assert!(!w.close_p2p(listing.id, p2, false));
        assert!(w.close_p2p(listing.id, p1, false));

        // Advancing past refresh interval triggers offer refresh + expiry sweep
        let first_offer_id = w.contract_offers[0].id;
        let removed = w.tick(30 * TICKS_PER_MINUTE);
        assert_eq!(removed, 1);
        assert_ne!(w.contract_offers[0].id, first_offer_id);

        let cleared = w.clear_all();
        assert_eq!(cleared.zones, 1);
        assert_eq!(cleared.offers, 10);
        assert!(w.zones.is_empty());

        // Breaking a P2P link cancels requests/listings referencing it.
        let p3 = 3u128;
        w.register_p2p_link(p3, "minecraft:overworld", [2, 64, 2], "Depot");
        assert_eq!(w.p2p_link_at("minecraft:overworld", [2, 64, 2]).unwrap().owner, p3);
        w.create_p2p_request(p3, "minecraft:overworld", "minecraft:diamond", 4, 100)
            .unwrap();
        w.create_p2p_listing(p3, "minecraft:overworld", "minecraft:emerald", 2, 80)
            .unwrap();
        assert_eq!(w.remove_p2p_link_at("minecraft:overworld", [2, 64, 2]), (true, 1, 1));
        assert!(w.p2p_link_at("minecraft:overworld", [2, 64, 2]).is_none());
        assert!(w.p2p_requests.is_empty());
        assert!(w.p2p_listings.is_empty());
        w.register_p2p_terminal(p3, "minecraft:overworld", [3, 64, 2]);
        assert_eq!(w.p2p_terminal_owner("minecraft:overworld", [3, 64, 2]), Some(p3));
        assert!(w.remove_p2p_terminal_at("minecraft:overworld", [3, 64, 2]));
    }

    #[test]
    fn facing_toward_yaw_matches_horizontal_opposite() {
        assert_eq!(facing_toward_yaw(0.0), "north");
        assert_eq!(facing_toward_yaw(90.0), "east");
        assert_eq!(facing_toward_yaw(180.0), "south");
        assert_eq!(facing_toward_yaw(270.0), "west");
        assert_eq!(facing_toward_yaw(-90.0), "west");
        assert_eq!(facing_toward_yaw(359.0), "north");
    }
}
