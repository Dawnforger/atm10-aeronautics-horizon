#[cfg(test)]
// Re-includes the pure rules module shared with the Horizon mod crate; some constants are only used by game.rs/lib.rs.
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{self, BlueFlameState, CommandAction, FirePacket};

    #[test]
    fn id_validation_and_normalization() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::SOUL_FLAME_SOURCE_TAG));
        assert!(rules::is_valid_id(rules::FIRE_PACKET_CHANNEL));
        assert!(rules::is_valid_id(rules::SOUL_FIRE_SPRITE_1));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("BlueFlame"));
        assert_eq!(rules::normalize_id("soul_fire"), "minecraft:soul_fire");
        assert_eq!(
            rules::normalize_id("allthemodium:soul_lava"),
            "allthemodium:soul_lava"
        );
    }

    #[test]
    fn soul_fire_and_lava_matchers() {
        assert!(rules::is_soul_fire_block("minecraft:soul_fire"));
        assert!(rules::is_soul_fire_block("soul_fire"));
        assert!(!rules::is_soul_fire_block("minecraft:fire"));
        assert!(rules::is_lava_damage("minecraft:lava"));
        assert!(rules::is_lava_damage("lava"));
        assert!(!rules::is_lava_damage("minecraft:in_fire"));
    }

    #[test]
    fn fluid_matchers_honor_defaults_and_tag() {
        assert!(rules::is_default_soul_flame_fluid("allthemodium:soul_lava"));
        assert!(rules::is_default_soul_flame_fluid(
            "allthemodium:flowing_soul_lava"
        ));
        assert!(!rules::is_default_soul_flame_fluid("minecraft:lava"));
        assert!(rules::is_soul_flame_fluid("allthemodium:soul_lava", false));
        assert!(rules::is_soul_flame_fluid("custom:blue_magma", true));
        assert!(!rules::is_soul_flame_fluid("minecraft:lava", false));
    }

    #[test]
    fn entity_family_matchers() {
        for z in [
            "minecraft:zombie",
            "zombie",
            "minecraft:husk",
            "minecraft:drowned",
            "minecraft:zombified_piglin",
            "minecraft:zombie_villager",
        ] {
            assert!(rules::is_zombie_type(z), "expected zombie family: {z}");
        }
        assert!(!rules::is_zombie_type("minecraft:skeleton"));
        assert!(!rules::is_zombie_type("minecraft:player"));

        assert!(rules::is_arrow_type("minecraft:arrow"));
        assert!(rules::is_arrow_type("arrow"));
        assert!(rules::is_arrow_type("minecraft:spectral_arrow"));
        assert!(rules::is_arrow_type("minecraft:trident"));
        assert!(!rules::is_arrow_type("minecraft:snowball"));
        assert!(rules::is_mob_attack_damage("minecraft:mob_attack"));
        assert!(rules::is_mob_attack_damage("mob_attack_no_knockback"));
        assert!(!rules::is_mob_attack_damage("minecraft:thorns"));
    }

    #[test]
    fn deflated_aabb_blocks_matches_java_exact_bounds() {
        // Box sitting exactly on [0, 1] x [64, 66] x [0, 1] should only touch (0,64,0) and (0,65,0)
        // after 0.001 deflation (must NOT leak into x=-1 or x=1!).
        let blocks = rules::deflated_aabb_blocks([0.0, 64.0, 0.0], [1.0, 66.0, 1.0], 0.001);
        assert_eq!(blocks, vec![[0, 64, 0], [0, 65, 0]]);

        // Box crossing block boundary x=1.0 touches both x=0 and x=1.
        let cross = rules::deflated_aabb_blocks([0.7, 10.0, 0.2], [1.3, 10.8, 0.8], 0.001);
        assert_eq!(cross, vec![[0, 10, 0], [1, 10, 0]]);

        // Box barely grazing by 0.0005 disappears after 0.001 deflation.
        let thin = rules::deflated_aabb_blocks([0.0, 0.0, 0.0], [0.001, 1.0, 1.0], 0.001);
        assert!(thin.is_empty());

        // Non-finite, negative deflate, and giant boxes return empty safely.
        assert!(rules::deflated_aabb_blocks([f64::NAN, 0.0, 0.0], [1.0, 1.0, 1.0], 0.001).is_empty());
        assert!(rules::deflated_aabb_blocks([0.0, 0.0, 0.0], [1.0, 1.0, 1.0], -0.1).is_empty());
        assert!(rules::deflated_aabb_blocks([0.0, 0.0, 0.0], [100.0, 100.0, 100.0], 0.001).is_empty());
    }

    #[test]
    fn fire_packet_roundtrip_and_rejection() {
        for pkt in [
            FirePacket {
                entity_id: 0,
                is_on_fire: false,
            },
            FirePacket {
                entity_id: 42,
                is_on_fire: true,
            },
            FirePacket {
                entity_id: u32::MAX,
                is_on_fire: true,
            },
        ] {
            let bytes = pkt.encode();
            assert_eq!(bytes.len(), FirePacket::WIRE_LEN);
            assert_eq!(FirePacket::decode(&bytes), Some(pkt));
        }
        assert_eq!(FirePacket::decode(&[]), None);
        assert_eq!(FirePacket::decode(&[1, 0, 0, 0]), None);
        assert_eq!(FirePacket::decode(&[1, 0, 0, 0, 2]), None);
        assert_eq!(FirePacket::decode(&[1, 0, 0, 0, 1, 0]), None);
    }

    #[test]
    fn state_transitions_and_sync_queue() {
        let mut s = BlueFlameState::new();
        assert!(!s.is_on_fire(5));
        assert!(s.set_on_fire(5));
        // Duplicate set does not emit redundant packet.
        assert!(!s.set_on_fire(5));
        assert!(s.is_on_fire(5));
        assert!(s.set_on_fire(2));
        assert_eq!(s.active_entities(), vec![2, 5]);
        assert_eq!(
            s.drain_pending(),
            vec![
                FirePacket {
                    entity_id: 5,
                    is_on_fire: true
                },
                FirePacket {
                    entity_id: 2,
                    is_on_fire: true
                },
            ]
        );
        assert!(s.drain_pending().is_empty());

        // Extinguish emits packet once.
        assert!(s.unset_on_fire(5));
        assert!(!s.unset_on_fire(5));
        assert_eq!(
            s.drain_pending(),
            vec![FirePacket {
                entity_id: 5,
                is_on_fire: false
            }]
        );

        // Client sync does not enqueue outbound packets.
        s.apply_sync(FirePacket {
            entity_id: 99,
            is_on_fire: true,
        });
        assert!(s.is_on_fire(99));
        assert!(s.drain_pending().is_empty());

        // Remove drops entity and pending lava/zombie checks, and queues a false packet
        // only if the entity was actively blue-burning (prevents reused ID leaks on clients).
        s.queue_lava_check(77);
        s.queue_lava_check(99); // already burning -> skipped
        assert_eq!(s.drain_lava_checks(), vec![77]);
        s.queue_zombie_check(88);
        s.queue_zombie_check(99); // already burning -> skipped
        assert_eq!(s.drain_zombie_checks(), vec![88]);
        s.queue_zombie_check(91);
        assert!(!s.remove(91));
        assert!(s.drain_zombie_checks().is_empty());
        assert!(s.drain_pending().is_empty());
        assert!(s.remove(99));
        assert!(!s.is_on_fire(99));
        assert_eq!(
            s.drain_pending(),
            vec![FirePacket {
                entity_id: 99,
                is_on_fire: false,
            }]
        );
        // Deferred persistence queue preserves FIFO order.
        s.queue_persist(12, true);
        s.queue_persist(12, false);
        assert_eq!(s.drain_persist_updates(), vec![(12, true), (12, false)]);
        assert!(s.drain_persist_updates().is_empty());
        // Pin protects manual set-on flags until unpinned, unset, or removed.
        assert!(s.set_on_fire(120));
        s.pin(120);
        assert!(s.is_pinned(120));
        s.unpin(120);
        assert!(!s.is_pinned(120));
        s.pin(120);
        assert!(s.unset_on_fire(120));
        assert!(!s.is_pinned(120));
        assert_eq!(s.count(), 1);
        s.clear();
        assert_eq!(s.count(), 0);
        assert!(s.drain_pending().is_empty());
        assert!(s.drain_persist_updates().is_empty());
    }

    #[test]
    fn transfer_and_extinguish_rules() {
        assert!(rules::should_zombie_transfer("minecraft:zombie", true, true));
        assert!(rules::should_zombie_transfer("minecraft:husk", true, true));
        assert!(!rules::should_zombie_transfer("minecraft:zombie", false, true));
        assert!(!rules::should_zombie_transfer("minecraft:zombie", true, false));
        assert!(!rules::should_zombie_transfer("minecraft:skeleton", true, true));

        assert!(rules::should_arrow_transfer("minecraft:arrow", true, true));
        assert!(rules::should_arrow_transfer("minecraft:spectral_arrow", true, true));
        assert!(rules::should_arrow_transfer("minecraft:trident", true, true));
        assert!(!rules::should_arrow_transfer("minecraft:arrow", false, true));
        assert!(!rules::should_arrow_transfer("minecraft:arrow", true, false));
        assert!(!rules::should_arrow_transfer("minecraft:snowball", true, true));

        assert!(rules::should_extinguish(Some(0), Some(true)));
        assert!(rules::should_extinguish(Some(-5), Some(true)));
        assert!(!rules::should_extinguish(Some(20), Some(false)));
        assert!(rules::should_extinguish(None, Some(false)));
        assert!(!rules::should_extinguish(None, Some(true)));
        assert!(!rules::should_extinguish(None, None));
    }

    #[test]
    fn screen_fire_quads_are_finite_and_in_front_of_camera() {
        let quads = rules::screen_fire_quads();
        for (corners, uvs) in quads {
            for c in corners {
                assert!(c[0].is_finite() && c[1].is_finite() && c[2].is_finite());
                assert!(c[2] < 0.0, "quad must lie in front of camera (-z)");
            }
            for uv in uvs {
                assert!((0.0..=1.0).contains(&uv[0]));
                assert!((0.0..=1.0).contains(&uv[1]));
            }
        }
    }

    #[test]
    fn particle_cue_is_rate_limited_and_bounded() {
        let mut emitted = 0;
        let bmin = [10.0, 64.0, 20.0];
        let bmax = [10.6, 65.8, 20.6];
        let pos = [10.3, 64.0, 20.3];
        for tick in 0..20 {
            if let Some(p) = rules::cue_particle_position(3, tick, pos, bmin, bmax) {
                emitted += 1;
                assert!(p[0] >= 9.9 && p[0] <= 10.7);
                assert!(p[1] >= 64.0 && p[1] <= 65.8);
                assert!(p[2] >= 19.9 && p[2] <= 20.7);
            }
        }
        assert_eq!(emitted, 5);
    }

    #[test]
    fn command_parser() {
        assert_eq!(rules::parse_command(&["blueflame"]), Some(CommandAction::Status));
        assert_eq!(
            rules::parse_command(&["blueflame", "status"]),
            Some(CommandAction::Status)
        );
        assert_eq!(
            rules::parse_command(&["blueflame", "check"]),
            Some(CommandAction::Check)
        );
        assert_eq!(
            rules::parse_command(&["blueflame", "set", "on"]),
            Some(CommandAction::Set(true))
        );
        assert_eq!(
            rules::parse_command(&["blueflame", "set", "blue"]),
            Some(CommandAction::Set(true))
        );
        assert_eq!(
            rules::parse_command(&["blueflame", "set", "off"]),
            Some(CommandAction::Set(false))
        );
        assert_eq!(
            rules::parse_command(&["blueflame", "set", "normal"]),
            Some(CommandAction::Set(false))
        );
        assert_eq!(rules::parse_command(&["blueflame", "bogus"]), None);
        assert_eq!(rules::parse_command(&["other"]), None);
    }
}
