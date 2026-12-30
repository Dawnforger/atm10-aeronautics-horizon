#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use std::collections::BTreeSet;

    const P1: u128 = 0x1111_2222_3333_4444_5555_6666_7777_8888;
    const P2: u128 = 0xaaaa_bbbb_cccc_dddd_eeee_ffff_0000_1111;

    fn overworld(x: i32, y: i32, z: i32) -> GlobalPos {
        GlobalPos::new("minecraft:overworld", [x, y, z])
    }

    fn nether(x: i32, y: i32, z: i32) -> GlobalPos {
        GlobalPos::new("minecraft:the_nether", [x, y, z])
    }

    #[test]
    fn catalog_counts_match_upstream_jar() {
        assert_eq!(WAYSTONE_BLOCKS.len(), 10);
        assert_eq!(SHARESTONE_BLOCKS.len(), 15);
        assert_eq!(PORTSTONE_BLOCKS.len(), 16);
        assert_eq!(STANDALONE_ITEMS.len(), 13);
        assert!(!SHARESTONE_BLOCKS.contains(&"white_sharestone"));
        assert!(PORTSTONE_BLOCKS.contains(&"white_portstone"));
        assert_eq!(WaystoneKind::from_block_id("waystones:waystone"), Some(WaystoneKind::Waystone));
        assert_eq!(
            WaystoneKind::from_block_id("waystones:red_sharestone"),
            Some(WaystoneKind::Sharestone(DyeColor::Red))
        );
        assert_eq!(WaystoneKind::from_block_id("waystones:white_sharestone"), None);
        assert_eq!(
            WaystoneKind::from_block_id("waystones:white_portstone"),
            Some(WaystoneKind::Portstone(DyeColor::White))
        );
        assert_eq!(WaystoneKind::from_block_id("waystones:warp_plate"), Some(WaystoneKind::WarpPlate));
        assert_eq!(WaystoneKind::from_block_id("waystones:warp_portal"), Some(WaystoneKind::WarpPortal));
        assert_eq!(
            WaystoneKind::from_block_id("waystones:fleeting_memorial"),
            Some(WaystoneKind::FleetingMemorial)
        );
    }

    #[test]
    fn config_constants_match_waystones_21_1_46() {
        assert_eq!(WARP_STONE_USE_TIME, 32);
        assert_eq!(WARP_PLATE_USE_TIME, 15);
        assert_eq!(WARP_PLATE_COOLDOWN_TIME, 20);
        assert_eq!(SCROLL_USE_TIME, 32);
        assert_eq!(WARP_STONE_DURABILITY, 128);
        assert_eq!(CRUMBLING_SHARD_MAX_USES, 4);
        assert_eq!(INVENTORY_BUTTON_COOLDOWN_SECS, 300);
        assert_eq!(INTERDIMENSIONAL_XP_COST, 27);
        assert_eq!(MAX_XP_COST, 27);
        assert_eq!(MIN_XP_COST, 0);
        assert_eq!(WAYSTONE_HARDNESS, 5.0);
        assert_eq!(WAYSTONE_RESISTANCE, 2000.0);
        assert_eq!(MEMORIAL_HARDNESS, 2.0);
        assert_eq!(MEMORIAL_RESISTANCE, 6.0);
    }

    #[test]
    fn teleport_cost_same_dimension_and_clamp() {
        let cfg = WarpConfig::default();
        let mut reg = WaystoneRegistry::new();
        let id = reg
            .register_waystone(
                "waystones:waystone",
                overworld(500, 64, 0),
                Some("East".into()),
                Some(P1),
                WaystoneOrigin::Player,
                WaystoneVisibility::Activation,
            )
            .unwrap();
        let target = reg.get_by_id(id).unwrap();

        let near = compute_teleport_cost(
            &cfg,
            &TeleportContext {
                source: TeleportSource::Waystone,
                source_pos: &overworld(0, 64, 0),
                target,
                is_creative: false,
            },
        );
        assert_eq!(near.xp_levels, 5); // 500 * 0.01 = 5
        assert_eq!(near.cooldown_id, None);

        let far = compute_teleport_cost(
            &cfg,
            &TeleportContext {
                source: TeleportSource::WarpStone,
                source_pos: &overworld(10_000, 64, 0),
                target,
                is_creative: false,
            },
        );
        assert_eq!(far.xp_levels, 27); // clamped to max_xp_cost(27)

        let creative = compute_teleport_cost(
            &cfg,
            &TeleportContext {
                source: TeleportSource::WarpStone,
                source_pos: &overworld(10_000, 64, 0),
                target,
                is_creative: true,
            },
        );
        assert_eq!(creative.xp_levels, 0);
    }

    #[test]
    fn teleport_cost_interdimensional_and_free_rules() {
        let cfg = WarpConfig::default();
        let mut reg = WaystoneRegistry::new();
        let id = reg
            .register_waystone(
                "waystones:blackstone_waystone",
                nether(0, 64, 0),
                Some("Nether Hub".into()),
                Some(P1),
                WaystoneOrigin::Player,
                WaystoneVisibility::Activation,
            )
            .unwrap();
        let target = reg.get_by_id(id).unwrap();

        let cross = compute_teleport_cost(
            &cfg,
            &TeleportContext {
                source: TeleportSource::Waystone,
                source_pos: &overworld(0, 64, 0),
                target,
                is_creative: false,
            },
        );
        assert_eq!(cross.xp_levels, 27);

        let scroll = compute_teleport_cost(
            &cfg,
            &TeleportContext {
                source: TeleportSource::Scroll,
                source_pos: &overworld(0, 64, 0),
                target,
                is_creative: false,
            },
        );
        assert_eq!(scroll.xp_levels, 0);

        let plate = compute_teleport_cost(
            &cfg,
            &TeleportContext {
                source: TeleportSource::WarpPlate,
                source_pos: &overworld(0, 64, 0),
                target,
                is_creative: false,
            },
        );
        assert_eq!(plate.xp_levels, 0);

        let inv_btn = compute_teleport_cost(
            &cfg,
            &TeleportContext {
                source: TeleportSource::InventoryButton,
                source_pos: &overworld(0, 64, 0),
                target,
                is_creative: false,
            },
        );
        assert_eq!(inv_btn.cooldown_id, Some(COOLDOWN_INVENTORY_BUTTON));
        assert_eq!(inv_btn.cooldown_secs, 300);

        // Global waystones are free even cross-dimensionally
        reg.get_by_id_mut(id).unwrap().visibility = WaystoneVisibility::Global;
        let global_cross = compute_teleport_cost(
            &cfg,
            &TeleportContext {
                source: TeleportSource::Waystone,
                source_pos: &overworld(0, 64, 0),
                target: reg.get_by_id(id).unwrap(),
                is_creative: false,
            },
        );
        assert_eq!(global_cross.xp_levels, 0);
    }

    #[test]
    fn activation_global_and_validate_teleport() {
        let mut reg = WaystoneRegistry::new();
        let w1 = reg
            .register_waystone(
                "waystones:waystone",
                overworld(0, 64, 0),
                Some("Alpha".into()),
                Some(P1),
                WaystoneOrigin::Player,
                WaystoneVisibility::Activation,
            )
            .unwrap();
        let w2 = reg
            .register_waystone(
                "waystones:waystone",
                overworld(300, 64, 0),
                Some("Beta".into()),
                Some(P1),
                WaystoneOrigin::Player,
                WaystoneVisibility::Activation,
            )
            .unwrap();

        // P2 has not activated w2
        assert_eq!(
            reg.validate_teleport(P2, TeleportSource::Waystone, &overworld(0, 64, 0), w2, false, 10, 100),
            Err(WaystoneError::NotActivated)
        );
        // Same position rejected
        assert_eq!(
            reg.validate_teleport(P1, TeleportSource::Waystone, &overworld(0, 64, 0), w1, false, 10, 100),
            Err(WaystoneError::SamePosition)
        );
        // Insufficient XP rejected (needs 3 levels)
        assert_eq!(
            reg.validate_teleport(P1, TeleportSource::Waystone, &overworld(0, 64, 0), w2, false, 2, 100),
            Err(WaystoneError::InsufficientXp { needed: 3, have: 2 })
        );
        // Enough XP succeeds
        let cost = reg
            .validate_teleport(P1, TeleportSource::Waystone, &overworld(0, 64, 0), w2, false, 3, 100)
            .unwrap();
        assert_eq!(cost.xp_levels, 3);

        // Global waystone visible and free to P2 without activating
        reg.cycle_visibility(P1, false, w2).unwrap();
        assert_eq!(reg.get_by_id(w2).unwrap().visibility, WaystoneVisibility::Global);
        assert!(reg.known_waystones(P2).iter().any(|w| w.id == w2));
        let free = reg
            .validate_teleport(P2, TeleportSource::Waystone, &overworld(0, 64, 0), w2, false, 0, 100)
            .unwrap();
        assert_eq!(free.xp_levels, 0);

        // Non-owner cannot toggle visibility
        assert_eq!(reg.cycle_visibility(P2, false, w2), Err(WaystoneError::PermissionDenied));
        // Op can toggle visibility
        assert_eq!(reg.cycle_visibility(P2, true, w2), Ok(WaystoneVisibility::Shared));
    }

    #[test]
    fn sharestone_colors_and_portstone_one_way() {
        let mut reg = WaystoneRegistry::new();
        let red_a = reg
            .register_waystone("waystones:red_sharestone", overworld(0, 64, 0), None, Some(P1), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();
        let red_b = reg
            .register_waystone("waystones:red_sharestone", overworld(100, 64, 0), None, Some(P1), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();
        let blue = reg
            .register_waystone("waystones:blue_sharestone", overworld(200, 64, 0), None, Some(P1), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();
        let port = reg
            .register_waystone("waystones:white_portstone", overworld(10, 64, 0), None, Some(P1), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();

        let red_targets = reg.sharestone_targets(DyeColor::Red, red_a);
        assert_eq!(red_targets.len(), 1);
        assert_eq!(red_targets[0].id, red_b);

        // Wrong color sharestone rejected
        assert_eq!(
            reg.validate_teleport(P2, TeleportSource::Sharestone, &overworld(0, 64, 0), blue, false, 10, 0),
            Err(WaystoneError::DifferentSharestoneColor)
        );
        // Same color sharestone is free even for P2 who didn't activate it
        let cost = reg
            .validate_teleport(P2, TeleportSource::Sharestone, &overworld(0, 64, 0), red_b, false, 0, 0)
            .unwrap();
        assert_eq!(cost.xp_levels, 0);

        // Cannot teleport TO a portstone
        assert_eq!(
            reg.validate_teleport(P1, TeleportSource::Waystone, &overworld(0, 64, 0), port, false, 30, 0),
            Err(WaystoneError::CannotTeleportToPortstone)
        );
        assert!(!reg.known_waystones(P1).iter().any(|w| w.id == port));
    }

    #[test]
    fn fleeting_memorial_spawn_return_scroll_and_single_use_consume() {
        let mut reg = WaystoneRegistry::new();
        let home = reg
            .register_waystone("waystones:waystone", overworld(0, 64, 0), Some("Home".into()), Some(P1), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();
        assert_eq!(reg.return_scroll_target(P1).unwrap().id, home);

        let mem_pos = overworld(120, 70, -40);
        let mem = reg
            .register_waystone(
                "waystones:fleeting_memorial",
                mem_pos.clone(),
                Some("Fleeting Memorial".into()),
                Some(P1),
                WaystoneOrigin::Player,
                WaystoneVisibility::Activation,
            )
            .unwrap();

        // Return scroll prioritizes player's fleeting memorial
        assert_eq!(reg.return_scroll_target(P1).unwrap().id, mem);
        // Other player cannot use P1's memorial
        assert_eq!(
            reg.validate_teleport(P2, TeleportSource::Scroll, &overworld(0, 64, 0), mem, false, 0, 0),
            Err(WaystoneError::NotActivated)
        );
        // P1 teleports to memorial for 0 XP
        let cost = reg
            .validate_teleport(P1, TeleportSource::Scroll, &overworld(0, 64, 0), mem, false, 0, 0)
            .unwrap();
        assert_eq!(cost.xp_levels, 0);
        // Finishing teleport removes memorial and returns its block position
        let removed = reg.finish_teleport(P1, mem, &cost, 0);
        assert_eq!(removed, Some(mem_pos));
        assert!(reg.get_by_id(mem).is_none());
        // Return scroll falls back to home
        assert_eq!(reg.return_scroll_target(P1).unwrap().id, home);
    }

    #[test]
    fn memorial_placement_finder_and_warp_plate_dwell() {
        let blocked = [0, 64, 0];
        let found = find_memorial_placement(blocked, |p| p == [1, 64, 0] || p == [3, 66, 3]);
        assert_eq!(found, Some([1, 64, 0])); // picks nearest open position

        let mut tracker = WarpPlateTracker::default();
        let plate = overworld(10, 64, 10);
        for _ in 0..(WARP_PLATE_USE_TIME - 1) {
            assert_eq!(tracker.tick_player(P1, Some(plate.clone())), None);
        }
        assert_eq!(tracker.tick_player(P1, Some(plate.clone())), Some(plate.clone()));
        // Cooldown blocks immediate re-trigger
        for _ in 0..(WARP_PLATE_COOLDOWN_TIME - 1) {
            assert_eq!(tracker.tick_player(P1, Some(plate.clone())), None);
        }
        // Standing again starts fresh dwell
        assert_eq!(tracker.tick_player(P1, Some(plate)), None);
    }

    #[test]
    fn cooldown_portal_expiry_crumbling_shard_and_twinbound() {
        let mut reg = WaystoneRegistry::new();
        let w = reg
            .register_waystone("waystones:waystone", overworld(100, 64, 0), Some("Tower".into()), Some(P1), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();
        let inv_cost = TeleportCost {
            xp_levels: 0,
            cooldown_id: Some(COOLDOWN_INVENTORY_BUTTON),
            cooldown_secs: 300,
        };
        reg.finish_teleport(P1, w, &inv_cost, 1000);
        assert_eq!(
            reg.validate_teleport(P1, TeleportSource::InventoryButton, &overworld(0, 64, 0), w, false, 10, 1100),
            Err(WaystoneError::OnCooldown { remaining_secs: 200 })
        );
        assert!(
            reg.validate_teleport(P1, TeleportSource::InventoryButton, &overworld(0, 64, 0), w, false, 10, 1300)
                .is_ok()
        );

        // Portal expiry
        let ppos = overworld(5, 64, 5);
        reg.spawn_portal(ppos.clone(), w);
        assert_eq!(reg.portal_target(&ppos), Some(w));
        for _ in 0..(WARP_PORTAL_LIFETIME_TICKS - 1) {
            assert!(reg.tick_portals().is_empty());
        }
        assert_eq!(reg.tick_portals(), vec![ppos]);

        // Crumbling shard lasts exactly 4 uses
        let u1 = consume_crumbling_shard(CRUMBLING_SHARD_MAX_USES);
        assert_eq!(u1, Some(3));
        let u2 = consume_crumbling_shard(u1.unwrap());
        assert_eq!(u2, Some(2));
        let u3 = consume_crumbling_shard(u2.unwrap());
        assert_eq!(u3, Some(1));
        assert_eq!(consume_crumbling_shard(u3.unwrap()), None);

        // Twinbound linking
        assert_eq!(reg.link_twinbound(P1, P1), Err(WaystoneError::SelfLink));
        reg.link_twinbound(P1, P2).unwrap();
        assert_eq!(reg.players[&P1].twinbound_partner, Some(P2));
        assert_eq!(reg.players[&P2].twinbound_partner, Some(P1));
    }

    #[test]
    fn name_generation_roman_disambiguation_and_save_roundtrip() {
        assert_eq!(to_roman(4), "IV");
        assert_eq!(to_roman(9), "IX");
        assert_eq!(to_roman(14), "XIV");

        let mut taken = BTreeSet::new();
        let n1 = generate_unique_name("minecraft:overworld", [10, 64, 20], 1, &taken);
        taken.insert(n1.as_str());
        let n2 = generate_unique_name("minecraft:overworld", [10, 64, 20], 1, &taken);
        assert_eq!(n2, format!("{n1} II"));

        let mut reg = WaystoneRegistry::new();
        let w1 = reg
            .register_waystone("waystones:waystone", overworld(10, 64, 20), Some("Town\tSquare".into()), Some(P1), WaystoneOrigin::Village, WaystoneVisibility::Global)
            .unwrap();
        let p1 = reg
            .register_waystone("waystones:warp_plate", overworld(30, 64, 40), None, Some(P2), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();
        reg.link_warp_plate(&overworld(30, 64, 40), w1).unwrap();
        reg.link_twinbound(P1, P2).unwrap();
        reg.players.get_mut(&P1).unwrap().set_cooldown(COOLDOWN_INVENTORY_BUTTON, 9999);

        let saved = reg.to_save_string();
        let loaded = WaystoneRegistry::from_save_string(&saved);
        assert_eq!(loaded.waystones.len(), 2);
        assert_eq!(loaded.get_by_id(w1).unwrap().name, "Town\tSquare");
        assert_eq!(loaded.get_by_id(w1).unwrap().visibility, WaystoneVisibility::Global);
        assert_eq!(loaded.get_by_id(p1).unwrap().linked_target, Some(w1));
        assert_eq!(loaded.players[&P1].twinbound_partner, Some(P2));
        assert_eq!(loaded.players[&P1].cooldowns.get(COOLDOWN_INVENTORY_BUTTON), Some(&9999));
        assert_eq!(format_distance(&overworld(0, 64, 0), &overworld(3, 64, 4)), "5m");
        assert_eq!(format_distance(&overworld(0, 64, 0), &nether(0, 64, 0)), "in The Nether");
    }

    #[test]
    fn two_block_portal_placement_plates_and_extended_save() {
        // Two-block classification
        assert!(is_two_block("waystones:waystone"));
        assert!(is_two_block("waystones:blackstone_waystone"));
        assert!(is_two_block("waystones:red_sharestone"));
        assert!(is_two_block("waystones:white_portstone"));
        assert!(is_two_block("waystones:warp_portal"));
        assert!(!is_two_block("waystones:warp_plate"));
        assert!(!is_two_block("waystones:fleeting_memorial"));

        // Portal placement requires both lower and upper air blocks
        let placed = find_portal_placement([0, 64, 0], |p| {
            // Block [1,65,0] (upper of first offset) and [-1,64,0] (lower of second offset)
            p != [1, 65, 0] && p != [-1, 64, 0]
        });
        assert_eq!(placed, Some([0, 64, 1]));
        let none = find_portal_placement([0, 64, 0], |_| false);
        assert_eq!(none, None);

        // Linked plates tracking & removal cleanup
        let mut reg = WaystoneRegistry::new();
        let w = reg
            .register_waystone("waystones:waystone", overworld(0, 64, 0), Some("Hub".into()), Some(P1), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();
        let p_pos = overworld(2, 64, 0);
        let _plate = reg
            .register_waystone("waystones:warp_plate", p_pos.clone(), None, Some(P1), WaystoneOrigin::Player, WaystoneVisibility::Activation)
            .unwrap();
        reg.link_warp_plate(&p_pos, w).unwrap();
        assert_eq!(reg.linked_plates_targeting(w), vec![p_pos.clone()]);

        // Extended save persists bound_scroll_target, attuned_shard_target, and groups
        let pd = reg.players.entry(P1).or_default();
        pd.bound_scroll_target = Some(w);
        pd.attuned_shard_target = Some((w, Some(3)));
        pd.add_to_group("Bases", w);
        let saved = reg.to_save_string();
        let loaded = WaystoneRegistry::from_save_string(&saved);
        assert_eq!(loaded.players[&P1].bound_scroll_target, Some(w));
        assert_eq!(loaded.players[&P1].attuned_shard_target, Some((w, Some(3))));
        assert_eq!(loaded.players[&P1].groups.get("Bases"), Some(&vec![w]));

        // Legacy save (without B/G lines) loads cleanly
        let legacy = format!(
            "NEXT_ID\t2\nW\t1\tLegacy\twaystone\twaystone\tplayer\tactivation\tminecraft:overworld\t0\t64\t0\t{P1:032x}\t-\nP\t{P1:032x}\t1\t1\t-\t\n"
        );
        let loaded_legacy = WaystoneRegistry::from_save_string(&legacy);
        assert_eq!(loaded_legacy.waystones.len(), 1);
        assert_eq!(loaded_legacy.players[&P1].bound_scroll_target, None);

        // Removing target clears warp plate link
        reg.remove_at(&overworld(0, 64, 0)).unwrap();
        assert!(reg.get_by_pos(&p_pos).unwrap().linked_target.is_none());
    }
}
