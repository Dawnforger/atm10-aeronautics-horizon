#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/catalog.rs"]
mod catalog;

#[cfg(test)]
mod tests {
    use super::catalog::{self, BlockKind};
    use super::rules::{
        self, BlindsState, ConnectionStatus, ExtendablePart, Facing, GaragePart, ParapetFlower,
        ShutterHinge, TiedEnum, WindowPart, WindowState,
    };

    #[test]
    fn a_block_takes_its_own_clicks_and_leaves_the_rest_to_the_item() {
        fn takes(block: &str, held: Option<&str>, locked: bool) -> bool {
            rules::block_takes_click(catalog::block_kind(block).unwrap(), block, held, locked)
        }
        for block in ["oak_four_window", "oak_pane_window", "oak_shutter", "oak_blinds", "white_curtain", "stone_brick_gothic"] {
            let block = format!("mcwwindows:{block}");
            assert!(takes(&block, None, false), "{block} by hand");
            assert!(takes(&block, Some("minecraft:bread"), false), "{block} with bread in hand");
            assert!(!takes(&block, Some(&block), false), "{block} on {block} is placed");
        }
        // A locked window opens for the key only.
        assert!(!takes("mcwwindows:oak_four_window", None, true));
        assert!(takes("mcwwindows:oak_four_window", Some(rules::KEY_ITEM), true));
        // The connected one is switched by tools, and one can eat in front of it.
        assert!(takes("mcwwindows:oak_window", Some(rules::HAMMER_ITEM), false));
        assert!(!takes("mcwwindows:oak_window", Some("minecraft:bread"), false));
        assert!(!takes("mcwwindows:oak_plank_parapet", None, false));
    }

    #[test]
    fn mod_id_and_sounds_valid() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad ID"));
        for snd in [
            rules::SOUND_WINDOW_OPEN,
            rules::SOUND_WINDOW_CLOSE,
            rules::SOUND_BLINDS_OPEN,
            rules::SOUND_BLINDS_CLOSE,
            rules::SOUND_BARS_OPEN,
            rules::SOUND_BARS_CLOSE,
            rules::SOUND_LOCK_TOGGLE,
        ] {
            assert!(rules::is_valid_id(snd), "invalid sound id: {snd}");
            assert!(snd.contains(':'));
        }
    }

    #[test]
    fn interaction_pitch_range() {
        assert!((rules::interaction_pitch(0.0) - 0.8).abs() < 1e-6);
        assert!((rules::interaction_pitch(1.0) - 0.9).abs() < 1e-6);
        assert!((rules::interaction_pitch(-5.0) - 0.8).abs() < 1e-6);
        assert!((rules::interaction_pitch(5.0) - 0.9).abs() < 1e-6);
    }

    #[test]
    fn facing_yaw_and_rotations() {
        assert_eq!(Facing::from_yaw(0.0), Facing::South);
        assert_eq!(Facing::from_yaw(90.0), Facing::West);
        assert_eq!(Facing::from_yaw(180.0), Facing::North);
        assert_eq!(Facing::from_yaw(270.0), Facing::East);
        assert_eq!(Facing::from_yaw(-90.0), Facing::East);
        assert_eq!(Facing::from_yaw(360.0), Facing::South);

        assert_eq!(Facing::North.clockwise(), Facing::East);
        assert_eq!(Facing::East.clockwise(), Facing::South);
        assert_eq!(Facing::South.clockwise(), Facing::West);
        assert_eq!(Facing::West.clockwise(), Facing::North);
        assert_eq!(Facing::North.counter_clockwise(), Facing::West);
        assert_eq!(Facing::East.counter_clockwise(), Facing::North);

        assert_eq!(Facing::South.clamp_connected(), Facing::North);
        assert_eq!(Facing::North.clamp_connected(), Facing::North);
        assert_eq!(Facing::West.clamp_connected(), Facing::East);
        assert_eq!(Facing::East.clamp_connected(), Facing::East);
    }

    #[test]
    fn vertical_part_rules_match_bytecode() {
        assert_eq!(WindowPart::compute(false, false), WindowPart::Base);
        assert_eq!(WindowPart::compute(false, true), WindowPart::Top);
        assert_eq!(WindowPart::compute(true, true), WindowPart::Middle);
        assert_eq!(WindowPart::compute(true, false), WindowPart::Bottom);

        assert_eq!(WindowPart::Base.cycle(), WindowPart::Top);
        assert_eq!(WindowPart::Top.cycle(), WindowPart::Middle);
        assert_eq!(WindowPart::Middle.cycle(), WindowPart::Bottom);
        assert_eq!(WindowPart::Bottom.cycle(), WindowPart::Base);

        assert_eq!(ExtendablePart::compute(false, false), ExtendablePart::Base);
        assert_eq!(ExtendablePart::compute(false, true), ExtendablePart::Above);
        assert_eq!(ExtendablePart::compute(true, true), ExtendablePart::Middle);
        assert_eq!(ExtendablePart::compute(true, false), ExtendablePart::Below);
    }

    #[test]
    fn window_state_hinge_and_lock() {
        // Facing North (sz = -1): dx > 0.5 => OpenLeft, dx <= 0.5 => OpenRight
        assert_eq!(
            WindowState::hinge_from_click(Facing::North, 0.8, 0.5),
            WindowState::OpenLeft
        );
        assert_eq!(
            WindowState::hinge_from_click(Facing::North, 0.2, 0.5),
            WindowState::OpenRight
        );
        // Facing South (sz = +1): dx < 0.5 => OpenLeft, dx >= 0.5 => OpenRight
        assert_eq!(
            WindowState::hinge_from_click(Facing::South, 0.2, 0.5),
            WindowState::OpenLeft
        );
        assert_eq!(
            WindowState::hinge_from_click(Facing::South, 0.8, 0.5),
            WindowState::OpenRight
        );
        // Facing East (sx = +1): dz > 0.5 => OpenLeft
        assert_eq!(
            WindowState::hinge_from_click(Facing::East, 0.5, 0.8),
            WindowState::OpenLeft
        );
        // Facing West (sx = -1): dz < 0.5 => OpenLeft
        assert_eq!(
            WindowState::hinge_from_click(Facing::West, 0.5, 0.2),
            WindowState::OpenLeft
        );

        assert_eq!(WindowState::Closed.toggle_lock(), WindowState::Locked);
        assert_eq!(WindowState::OpenLeft.toggle_lock(), WindowState::Locked);
        assert_eq!(WindowState::Locked.toggle_lock(), WindowState::Closed);

        assert_eq!(WindowState::Locked.toggle_open(Facing::North, 0.2, 0.5), None);
        assert_eq!(
            WindowState::Closed.toggle_open(Facing::North, 0.2, 0.5),
            Some((WindowState::OpenRight, true))
        );
        assert_eq!(
            WindowState::OpenLeft.toggle_open(Facing::North, 0.2, 0.5),
            Some((WindowState::Closed, false))
        );
        assert_eq!(
            WindowState::OpenRight.toggle_open(Facing::North, 0.2, 0.5),
            Some((WindowState::Closed, false))
        );
    }

    #[test]
    fn connected_window_all_16_states_and_cycle() {
        // North facing: west=left, east=right
        assert_eq!(
            ConnectionStatus::compute(Facing::North, false, true, false, true, false, true),
            ConnectionStatus::TopM
        );
        assert_eq!(
            ConnectionStatus::compute(Facing::North, false, true, false, false, false, true),
            ConnectionStatus::TopL
        );
        assert_eq!(
            ConnectionStatus::compute(Facing::North, false, true, false, true, false, false),
            ConnectionStatus::TopR
        );
        assert_eq!(
            ConnectionStatus::compute(Facing::North, false, true, false, false, false, false),
            ConnectionStatus::Top
        );
        assert_eq!(
            ConnectionStatus::compute(Facing::North, true, true, false, true, false, true),
            ConnectionStatus::MidM
        );
        assert_eq!(
            ConnectionStatus::compute(Facing::North, true, false, false, false, false, true),
            ConnectionStatus::BotL
        );
        assert_eq!(
            ConnectionStatus::compute(Facing::North, false, false, false, true, false, true),
            ConnectionStatus::SingleM
        );
        assert_eq!(
            ConnectionStatus::compute(Facing::North, false, false, false, false, false, false),
            ConnectionStatus::Base
        );

        // East facing: north=left, south=right
        assert_eq!(
            ConnectionStatus::compute(Facing::East, false, true, true, false, false, false),
            ConnectionStatus::TopL
        );
        assert_eq!(
            ConnectionStatus::compute(Facing::East, false, true, false, false, true, false),
            ConnectionStatus::TopR
        );

        // Cycle wraps through all 16 states back to Base
        let mut s = ConnectionStatus::Base;
        for _ in 0..16 {
            s = s.cycle();
        }
        assert_eq!(s, ConnectionStatus::Base);
    }

    #[test]
    fn placement_facing_rules_match_bytecode() {
        for look in [Facing::North, Facing::East, Facing::South, Facing::West] {
            assert_eq!(rules::window_placement_facing(look), look);
            assert_eq!(rules::one_way_pane_placement_facing(look), look);
            assert_eq!(rules::blinds_placement_facing(look), look.opposite());
            assert_eq!(rules::curtain_rod_placement_facing(look), look.opposite());
            assert_eq!(rules::gothic_placement_facing(look), look.opposite());
            assert_eq!(rules::shutter_placement_facing(look), look.clockwise());
            assert_eq!(rules::curtain_placement_facing(look), look.clockwise());
            assert_eq!(rules::parapet_placement_facing(look), look.clockwise());
            assert_eq!(rules::arrow_slit_placement_facing(look), look.counter_clockwise());
            assert_eq!(rules::one_way_glass_placement_facing(look), look.counter_clockwise());
        }
    }

    #[test]
    fn blinds_shutter_curtain_parapet_rules() {
        assert_eq!(BlindsState::Closed.cycle(), BlindsState::Open);
        assert_eq!(BlindsState::Open.cycle(), BlindsState::Raised);
        assert_eq!(BlindsState::Raised.cycle(), BlindsState::Closed);
        assert_eq!(BlindsState::Closed.light_block(), 15);
        assert_eq!(BlindsState::Open.light_block(), 0);
        assert_eq!(BlindsState::Raised.light_block(), 0);

        assert_eq!(GaragePart::compute(true), GaragePart::Bottom);
        assert_eq!(GaragePart::compute(false), GaragePart::Top);

        // Shutter.getHinge() checks player look direction + click (dx, dz) only
        assert_eq!(ShutterHinge::compute(Facing::North, 0.8, 0.5), ShutterHinge::Right);
        assert_eq!(ShutterHinge::compute(Facing::North, 0.2, 0.5), ShutterHinge::Left);
        assert_eq!(ShutterHinge::compute(Facing::South, 0.2, 0.5), ShutterHinge::Right);
        assert_eq!(ShutterHinge::compute(Facing::South, 0.8, 0.5), ShutterHinge::Left);
        assert_eq!(ShutterHinge::compute(Facing::East, 0.5, 0.8), ShutterHinge::Right);
        assert_eq!(ShutterHinge::compute(Facing::East, 0.5, 0.2), ShutterHinge::Left);
        assert_eq!(ShutterHinge::compute(Facing::West, 0.5, 0.2), ShutterHinge::Right);
        assert_eq!(ShutterHinge::compute(Facing::West, 0.5, 0.8), ShutterHinge::Left);

        // Curtain cycles forward standing, backward crouching, wrapping mod 13
        assert_eq!(TiedEnum::None.cycle(false), TiedEnum::Left);
        assert_eq!(TiedEnum::None.cycle(true), TiedEnum::BaseHalfWave);
        assert_eq!(TiedEnum::BaseHalfWave.cycle(false), TiedEnum::None);
        let mut c = TiedEnum::None;
        for _ in 0..13 {
            assert_eq!(c.cycle(false).cycle(true), c);
            c = c.cycle(false);
        }
        assert_eq!(c, TiedEnum::None);

        assert_eq!(ParapetFlower::from_flower_pot(true), ParapetFlower::Flower);
        assert_eq!(ParapetFlower::from_flower_pot(false), ParapetFlower::Empty);
    }

    #[test]
    fn neighbor_propagation_shapes() {
        let p = [10, 64, -5];
        assert_eq!(rules::window_toggle_neighbors(p), [[10, 65, -5], [10, 63, -5]]);
        let lock_n = rules::window_lock_neighbors(p, Facing::North);
        assert!(lock_n.contains(&[11, 64, -5]) && lock_n.contains(&[9, 64, -5]));
        let lock_e = rules::window_lock_neighbors(p, Facing::East);
        assert!(lock_e.contains(&[10, 64, -4]) && lock_e.contains(&[10, 64, -6]));
        assert_eq!(rules::blinds_toggle_neighbors(p).len(), 6);
        let sh = rules::shutter_toggle_neighbors(p);
        assert_eq!(sh.len(), 7);
        assert!(sh.contains(&[10, 62, -5])); // includes y - 2
    }

    #[test]
    fn catalog_counts_and_kinds_match_jar() {
        assert_eq!(catalog::BLOCK_COUNT, 310);
        assert_eq!(catalog::ITEM_COUNT, 315);
        assert_eq!(catalog::FUEL_BLOCK_COUNT, 170);
        assert_eq!(catalog::STANDALONE_ITEMS.len(), 5);
        assert_eq!(rules::WOODEN_BURN_TICKS, 300);

        let count_kind = |k: BlockKind| {
            catalog::BLOCKS
                .iter()
                .filter(|(_, bk, _)| *bk == k)
                .count()
        };
        assert_eq!(count_kind(BlockKind::ArrowSill), 8);
        assert_eq!(count_kind(BlockKind::Blinds), 10);
        assert_eq!(count_kind(BlockKind::ConnectedWindow), 43);
        assert_eq!(count_kind(BlockKind::Curtain), 16);
        assert_eq!(count_kind(BlockKind::CurtainRod), 12);
        assert_eq!(count_kind(BlockKind::GothicWindow), 7);
        assert_eq!(count_kind(BlockKind::MosaicBlock), 16);
        assert_eq!(count_kind(BlockKind::OneWayGlass), 1);
        assert_eq!(count_kind(BlockKind::OneWayPane), 1);
        assert_eq!(count_kind(BlockKind::Parapet), 26);
        assert_eq!(count_kind(BlockKind::Shutter), 25);
        assert_eq!(count_kind(BlockKind::StainedGlassPane), 16);
        assert_eq!(count_kind(BlockKind::WindowPane), 43);
        assert_eq!(count_kind(BlockKind::WindowBarred), 86);

        // All IDs unique, namespaced with mcwwindows:, and valid
        let mut seen = std::collections::BTreeSet::new();
        for &(id, _, _) in catalog::BLOCKS {
            assert!(id.starts_with("mcwwindows:"), "bad prefix: {id}");
            assert!(rules::is_valid_id(id), "invalid block id: {id}");
            assert!(seen.insert(id), "duplicate block id: {id}");
        }
        for &(id, _) in catalog::STANDALONE_ITEMS {
            assert!(id.starts_with("mcwwindows:"), "bad prefix: {id}");
            assert!(rules::is_valid_id(id), "invalid item id: {id}");
            assert!(seen.insert(id), "duplicate item id: {id}");
        }
        assert_eq!(seen.len(), 315);

        // Exhaustive ConnectedWindow 16-state bijection
        let mut parts = std::collections::BTreeSet::new();
        for up in [false, true] {
            for down in [false, true] {
                for left in [false, true] {
                    for right in [false, true] {
                        let st = ConnectionStatus::compute(Facing::North, up, down, false, right, false, left);
                        assert_eq!(ConnectionStatus::parse(st.as_str()), Some(st));
                        parts.insert(st.as_str());
                    }
                }
            }
        }
        assert_eq!(parts.len(), 16);
    }
}
