#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;

    #[test]
    fn smoke_mod_id_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Bad Id!"));
        assert!(is_valid_id("osc:plot_1-a.b"));
    }

    #[test]
    fn pose_roundtrip_translation_and_rotation() {
        let pose = Pose3d {
            position: Vec3::new(100.0, 64.0, -50.0),
            orientation: Quat::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), std::f64::consts::FRAC_PI_2),
            rotation_point: Vec3::new(10.0, 5.0, 10.0),
            scale: Vec3::new(1.0, 1.0, 1.0),
        };
        let local = Vec3::new(15.0, 8.0, 10.0);
        let world = pose.transform_position(local);
        assert!(world.approx_eq(Vec3::new(100.0, 67.0, -55.0), 1e-6));
        let back = pose.transform_position_inverse(world);
        assert!(back.approx_eq(local, 1e-6));
    }

    #[test]
    fn sound_keyframe_parse_attenuation_and_cooldown() {
        let parsed = parse_sound_keyframe("oritech:machine_hum|0.8|1.25").unwrap();
        assert_eq!(parsed.sound_id, "oritech:machine_hum");
        assert!((parsed.base_volume - 0.8).abs() < 1e-6);
        assert!((parsed.base_pitch - 1.25).abs() < 1e-6);

        let defaults = parse_sound_keyframe("oritech:click").unwrap();
        assert_eq!(defaults.base_volume, 1.0);
        assert_eq!(defaults.base_pitch, 1.0);
        assert!(parse_sound_keyframe("").is_none());

        assert_eq!(sound_attenuation(0.0), Some(1.0));
        assert_eq!(sound_attenuation(2.0), Some(1.0));
        assert_eq!(sound_attenuation(8.0), Some(0.5));
        assert_eq!(sound_attenuation(25.0), Some(0.16));
        assert_eq!(sound_attenuation(25.01), None);

        assert_eq!(clamp_sound_speed(0.01), SOUND_MIN_SPEED);
        assert_eq!(clamp_sound_speed(99.0), SOUND_MAX_SPEED);
        assert_eq!(clamp_sound_speed(1.5), 1.5);

        let params = compute_keyframe_sound_params(
            Vec3::ZERO,
            Vec3::new(1008.0, 0.0, 0.0),
            Some(Pose3d::translation(-1000.0, 0.0, 0.0)),
            2.0,
            1.0,
            1.0,
            1.0,
            0.0,
            0.0,
        )
        .unwrap();
        assert!(params.position.approx_eq(Vec3::new(8.0, 0.0, 0.0), 1e-9));
        assert!((params.attenuation - 0.5).abs() < 1e-9);
        assert!((params.volume - 0.25).abs() < 1e-6);
        assert!((params.pitch - 2.0).abs() < 1e-6);

        let mut tracker = SoundCooldownTracker::new();
        assert!(tracker.try_acquire("oritech:hum", 100));
        assert!(!tracker.try_acquire("oritech:hum", 129));
        assert!(tracker.try_acquire("oritech:hum", 130));
    }

    #[test]
    fn laser_raycast_target_and_energy_rules() {
        assert!(!valid_ray_direction(Vec3::new(0.1, 0.0, 0.0)));
        assert!(valid_ray_direction(Vec3::new(1.0, 0.0, 0.0)));
        assert!(!valid_ray_direction(Vec3::new(4.0e7, 0.0, 0.0)));

        let start = advance_laser_ray(Vec3::new(0.0, 0.0, 0.0), Vec3::new(10.0, 0.0, 0.0));
        assert!(start.approx_eq(Vec3::new(1.25, 0.0, 0.0), 1e-9));

        assert!(should_skip_laser_block(true, false, false, 0, true));
        assert!(should_skip_laser_block(false, true, false, 0, true));
        assert!(should_skip_laser_block(false, false, true, 0, true));
        assert!(should_skip_laser_block(false, false, false, 1, false));
        assert!(!should_skip_laser_block(false, false, false, 1, true));

        assert_eq!(effective_area_size(5, 4.9), 3);
        assert_eq!(effective_area_size(2, 10.0), 2);

        // Energy formula with and without fast breaking tag.
        assert_eq!(target_energy_needed(1000, 2.0, 2.0, 1.0, false), 4000);
        assert_eq!(target_energy_needed(1000, 2.0, 2.0, 1.0, true), 500);

        // Validate target acceptance and rejection cases.
        let ok = validate_laser_target(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(5.0, 0.0, 0.0),
            32,
            1.5,
            false,
            false,
            1000,
            1.0,
            1.0,
            false,
        );
        assert!(ok.accepted);
        assert_eq!(ok.energy_needed, 1500);

        let too_close = validate_laser_target(
            Vec3::ZERO,
            Vec3::new(0.5, 0.0, 0.0),
            32,
            1.5,
            false,
            false,
            1000,
            1.0,
            1.0,
            false,
        );
        assert!(!too_close.accepted);

        let unbreakable = validate_laser_target(
            Vec3::ZERO,
            Vec3::new(5.0, 0.0, 0.0),
            32,
            -1.0,
            false,
            false,
            1000,
            1.0,
            1.0,
            false,
        );
        assert!(!unbreakable.accepted);

        // Preserve upstream signed-sum quirk vs true L1 distance.
        assert_eq!(orig_signed_manhattan_dist(Vec3::ZERO, Vec3::new(3.0, -3.0, 0.0)), 0.0);
        assert_eq!(manhattan_dist_l1(Vec3::ZERO, Vec3::new(3.0, -3.0, 0.0)), 6.0);

        // Sublevel-aware clip skips passthrough blocks until solid hit.
        let mut calls = 0;
        let hit = clip_ignoring_sublevel_aware(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            |_s, _e| {
                calls += 1;
                if calls == 1 {
                    Some((BlockPos::new(2, 0, 0), Vec3::new(2.0, 0.0, 0.0)))
                } else {
                    Some((BlockPos::new(5, 0, 0), Vec3::new(5.0, 0.0, 0.0)))
                }
            },
            |pos| pos.x == 2,
        );
        assert_eq!(hit.unwrap().0, BlockPos::new(5, 0, 0));
    }

    #[test]
    fn pipe_interact_direction_in_sublevel() {
        let block_pos = BlockPos::new(10, 10, 10);
        // Center hub (last shape) + east arm (first shape).
        let shapes = [
            Aabb::new(Vec3::new(0.6, 0.3, 0.3), Vec3::new(1.0, 0.7, 0.7)),
            Aabb::new(Vec3::new(0.3, 0.3, 0.3), Vec3::new(0.7, 0.7, 0.7)),
        ];
        let pose = Pose3d::translation(100.0, 0.0, 0.0);
        // Player looking down onto the east arm in world space.
        let dir = resolve_pipe_interact_direction(
            &shapes,
            Vec3::new(110.8, 12.0, 10.5),
            Vec3::new(0.0, -1.0, 0.0),
            block_pos,
            pose,
        );
        assert_eq!(dir, Some(Direction::East));
        assert!(resolve_pipe_interact_direction(&[], Vec3::ZERO, Vec3::new(0.0, -1.0, 0.0), block_pos, pose).is_none());
    }

    #[test]
    fn laser_renderer_and_outline_preview_math() {
        let forge_off = atomic_forge_target_offset(Vec3::new(0.0, 0.0, 0.0), Vec3::new(5.0, 0.0, -5.0));
        assert_eq!(forge_off, Vec3::new(-0.5, 0.2, 0.5));

        let thick = beam_thickness(0, 0.0);
        assert!((thick - 0.03).abs() < 1e-6);
        assert!((core_beam_thickness(thick) - 0.006).abs() < 1e-6);

        let lerped = lerp_vec3(Vec3::ZERO, Vec3::new(10.0, 0.0, 0.0), BEAM_LERP_ALPHA);
        assert!(lerped.approx_eq(Vec3::new(0.6, 0.0, 0.0), 1e-6));

        let particle = impact_particle_pos(Vec3::new(5.0, 1.0, 5.0), Vec3::new(1.0, 0.0, 0.0));
        assert!(particle.approx_eq(Vec3::new(4.9, 1.0, 5.5), 1e-6));

        assert_eq!(
            resolve_preview_facing(MachinePreviewKind::LargeStorage, Direction::North, Direction::East, Direction::Up),
            Direction::West
        );
        assert_eq!(
            resolve_preview_facing(MachinePreviewKind::AugmentResearchStation, Direction::North, Direction::East, Direction::Up),
            Direction::Up
        );
        assert_eq!(
            resolve_preview_facing(MachinePreviewKind::MultiblockMachine, Direction::North, Direction::East, Direction::Up),
            Direction::North
        );
        assert_eq!(
            resolve_preview_facing(MachinePreviewKind::Other, Direction::North, Direction::East, Direction::Up),
            Direction::South
        );

        let boxes = build_preview_boxes(&[BlockPos::new(1, 0, 0)], Direction::South, BlockPos::new(10, 64, 10));
        assert_eq!(boxes.len(), 2);
        assert_eq!(boxes[0], Aabb::unit_at(BlockPos::new(-1, 0, 0)));
        assert_eq!(boxes[1], Aabb::unit_at(BlockPos::ZERO));
    }

    #[test]
    fn nuke_prime_and_nuclear_explosion_wave_machine() {
        let pose = Pose3d::translation(-500.0, 10.0, -500.0);
        let boring = plan_nuke_prime(true, BlockPos::new(500, 20, 500), pose);
        assert_eq!(
            boring,
            NukePrimePlan::BoringNuke {
                local_remove_pos: BlockPos::new(500, 20, 500),
                explode_world_pos: Vec3::new(0.5, 30.5, 0.5),
                power: 3.0,
                fire: true,
                sound_id: BORING_NUKE_SOUND_ID,
            }
        );

        let reactor = plan_nuke_prime(false, BlockPos::new(500, 20, 500), pose);
        assert_eq!(
            reactor,
            NukePrimePlan::ReactorExplosion {
                local_place_pos: BlockPos::new(500, 20, 500),
                block_id: REACTOR_EXPLOSION_MEDIUM_BLOCK_ID,
                sound_id: REACTOR_NUKE_SOUND_ID,
            }
        );

        let mut st = NuclearWaveState::new(NUKE_SHADOWED_DEFAULT_SIZE);
        let t0 = tick_nuclear_explosion(&mut st, 100, BlockPos::new(500, 20, 500), pose);
        assert_eq!(t0.len(), 3);
        assert_eq!(
            t0[0],
            NuclearTickAction::ExplosionSphere {
                radius: 7,
                strength: 200,
                pos: BlockPos::new(0, 30, 0),
            }
        );
        assert_eq!(
            t0[1],
            NuclearTickAction::ExplosionSphere {
                radius: 7,
                strength: 200,
                pos: BlockPos::new(500, 20, 500),
            }
        );
        assert_eq!(
            t0[2],
            NuclearTickAction::PlaySound {
                volume: 30.0,
                pitch: 1.0,
                pos: BlockPos::new(0, 30, 0),
            }
        );

        let t1 = tick_nuclear_explosion(&mut st, 101, BlockPos::new(500, 20, 500), pose);
        assert!(t1.contains(&NuclearTickAction::CreateWaves { size: 0 }));
        assert!(t1.contains(&NuclearTickAction::ClearProjectedCenter { pos: BlockPos::new(0, 30, 0) }));

        let t2 = tick_nuclear_explosion(&mut st, 102, BlockPos::new(500, 20, 500), pose);
        assert!(t2.contains(&NuclearTickAction::AdvanceWaves));
        assert!(t2.contains(&NuclearTickAction::ProcessBorderBlocks { count: 0 }));
        assert_eq!(st.wave_generations, 1);
    }

    #[test]
    fn sublevel_assembly_transform_and_fixups() {
        let tf = AssemblyTransform::new(BlockPos::new(10, 64, 10), BlockPos::new(1000, 0, 1000));
        assert_eq!(tf.apply(BlockPos::new(12, 65, 9)), BlockPos::new(1002, 1, 999));

        let blocks = [
            (BlockPos::new(10, 64, 10), AssemblyBlockKind::MultiblockController),
            (BlockPos::new(11, 64, 10), AssemblyBlockKind::Pipe),
            (BlockPos::new(12, 64, 10), AssemblyBlockKind::MultiblockController),
        ];

        // Exact upstream quirk: stops at first pipe.
        let quirk = plan_post_assembly_fixups(tf, &blocks, true);
        assert_eq!(quirk.len(), 2);
        assert_eq!(quirk[0], AssemblyFixup::MultiblockReset { controller_pos: BlockPos::new(1000, 0, 1000) });
        assert_eq!(quirk[1], AssemblyFixup::PipeReconnect { target_pos: BlockPos::new(1001, 0, 1000) });

        // Full mode processes every controller and pipe.
        let full = plan_post_assembly_fixups(tf, &blocks, false);
        assert_eq!(full.len(), 3);

        let origin = compute_assembled_origin(
            BlockPos::new(10, 64, 10),
            BlockPos::new(1000, 0, 1000),
            None,
            None,
        );
        assert_eq!(origin.rotation_point, Vec3::new(1000.5, 0.5, 1000.5));
    }

    #[test]
    fn compat_registry_lookup_and_projection() {
        let mut reg = CompatRegistry::new();
        reg.register(SubLevelPlot {
            id: "osc:airship".into(),
            bounds: Aabb::new(Vec3::new(1000.0, 0.0, 1000.0), Vec3::new(1100.0, 64.0, 1100.0)),
            pose: Pose3d::translation(-950.0, 50.0, -900.0),
        });
        assert_eq!(reg.len(), 1);
        let (id, world) = reg.project_out(Vec3::new(1010.0, 10.0, 1020.0)).unwrap();
        assert_eq!(id, "osc:airship");
        assert!(world.approx_eq(Vec3::new(60.0, 60.0, 120.0), 1e-9));
        let back = reg.project_into("osc:airship", world).unwrap();
        assert!(back.approx_eq(Vec3::new(1010.0, 10.0, 1020.0), 1e-9));
        assert!(reg.project_out(Vec3::ZERO).is_none());
        assert_eq!(reg.clear(), 1);
        assert!(reg.is_empty());
    }

    #[test]
    fn additional_helpers_and_edge_cases() {
        assert!(Pose3d::IDENTITY.is_identity_translation());
        assert!(!Pose3d::translation(1.0, 0.0, 0.0).is_identity_translation());

        let box_unit = Aabb::unit_at(BlockPos::new(5, 6, 7));
        assert!(box_unit.contains_block(BlockPos::new(5, 6, 7)));
        assert!(!box_unit.contains_block(BlockPos::new(6, 6, 7)));

        // Round-trip world_to_offset and offset_to_world for cardinal facings.
        let origin = BlockPos::new(10, 20, 30);
        let offset = BlockPos::new(2, 1, -3);
        for facing in [Direction::North, Direction::South, Direction::East, Direction::West] {
            let world = geometry_offset_to_world_pos(facing, offset, origin);
            let back = geometry_world_to_offset_pos(facing, world.lower_corner(), origin.lower_corner());
            assert!(back.approx_eq(offset.lower_corner(), 1e-9));
        }

        // SoundCooldownTracker::last_played.
        let mut tracker = SoundCooldownTracker::new();
        assert_eq!(tracker.last_played("oritech:hum"), None);
        assert!(tracker.try_acquire("oritech:hum", 50));
        assert_eq!(tracker.last_played("oritech:hum"), Some(50));

        // Visual target in sublevel (hunter mode vs block mode).
        let pose = Pose3d::translation(100.0, 0.0, 0.0);
        let hunter_vt = visual_target_in_sublevel(
            1,
            Some(Vec3::new(105.5, 64.0, 10.5)),
            BlockPos::new(0, 0, 0),
            Some(pose),
            Some(pose),
        );
        assert!(hunter_vt.approx_eq(Vec3::new(5.0, 64.0, 10.0), 1e-9));
        let block_vt_same = visual_target_in_sublevel(
            0,
            None,
            BlockPos::new(3, 4, 5),
            Some(pose),
            Some(pose),
        );
        assert!(block_vt_same.approx_eq(Vec3::new(3.5, 4.5, 5.5), 1e-9));

        // Distinct logical vs render pose mirrors Sable projectOutOfSubLevel(logical) -> render.inv.
        let render_pose = Pose3d::translation(102.0, 0.0, -1.0);
        let block_vt_moved = visual_target_in_sublevel(
            0,
            None,
            BlockPos::new(3, 4, 5),
            Some(pose),
            Some(render_pose),
        );
        assert!(block_vt_moved.approx_eq(Vec3::new(1.5, 4.5, 6.5), 1e-9));

        // Without a render pose, returns unprojected block center.
        let block_vt_none = visual_target_in_sublevel(
            0,
            None,
            BlockPos::new(3, 4, 5),
            Some(pose),
            None,
        );
        assert!(block_vt_none.approx_eq(Vec3::new(3.5, 4.5, 5.5), 1e-9));

        // Beam endpoint includes BEAM_START_OFFSET (0, 1.65, 0).
        let ep = laser_beam_endpoint(Direction::North, Vec3::new(5.0, 0.0, 2.0), Vec3::new(1.0, 0.0, 2.0));
        assert!(ep.approx_eq(Vec3::new(4.0, 1.65, 0.0), 1e-9));

        // Registry iter + remove.
        let mut reg = CompatRegistry::new();
        reg.register(SubLevelPlot {
            id: "osc:one".into(),
            bounds: Aabb::new(Vec3::ZERO, Vec3::new(10.0, 10.0, 10.0)),
            pose: Pose3d::IDENTITY,
        });
        reg.register(SubLevelPlot {
            id: "osc:two".into(),
            bounds: Aabb::new(Vec3::new(20.0, 0.0, 20.0), Vec3::new(30.0, 10.0, 30.0)),
            pose: Pose3d::translation(5.0, 0.0, 5.0),
        });
        let ids: Vec<&str> = reg.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(ids, vec!["osc:one", "osc:two"]);
        assert!(reg.remove("osc:one").is_some());
        assert!(reg.remove("osc:one").is_none());
        assert_eq!(reg.len(), 1);
    }

    #[test]
    fn bytecode_audit_helpers_and_constants() {
        // Sound keyframe trims whitespace like Java Float.parseFloat.
        let trimmed = parse_sound_keyframe("oritech:hum | 0.5 | 1.5 ").unwrap();
        assert_eq!(trimmed.sound_id, "oritech:hum");
        assert!((trimmed.base_volume - 0.5).abs() < 1e-6);
        assert!((trimmed.base_pitch - 1.5).abs() < 1e-6);

        // Outline preview anchor and unstable container source tags.
        assert_eq!(
            resolve_preview_anchor(BlockPos::new(1, 2, 3), Direction::Up, false),
            BlockPos::new(1, 3, 3)
        );
        assert_eq!(
            resolve_preview_anchor(BlockPos::new(1, 2, 3), Direction::Up, true),
            BlockPos::new(1, 2, 3)
        );
        assert!(is_valid_unstable_container_source(false, true, false));
        assert!(!is_valid_unstable_container_source(false, false, false));
        assert_eq!(UNSTABLE_CONTAINER_SOURCE_TAGS.len(), 3);

        // Enderic laser helpers.
        assert!(!should_expand_area_mining(1));
        assert!(should_expand_area_mining(2));
        assert_eq!(
            resolve_laser_target_pos(true, Some(BlockPos::new(9, 8, 7)), BlockPos::new(1, 2, 3)),
            BlockPos::new(9, 8, 7)
        );
        assert_eq!(
            resolve_laser_target_pos(true, None, BlockPos::new(1, 2, 3)),
            BlockPos::new(1, 2, 3)
        );
        assert_eq!(
            resolve_laser_target_pos(false, Some(BlockPos::new(9, 8, 7)), BlockPos::new(1, 2, 3)),
            BlockPos::new(1, 2, 3)
        );
        assert_eq!(select_basic_raycast_hit("first", false, "second"), "first");
        assert_eq!(select_basic_raycast_hit("first", true, "second"), "second");

        // Outer beam ARGB constants match bytecode literals (-1718947105, -1726784688).
        assert_eq!(BEAM_OUTER_COLOR_START as i32, -1_718_947_105);
        assert_eq!(BEAM_OUTER_COLOR_END as i32, -1_726_784_688);

        // Pose scaling round-trip and clip_aabb miss/parallel cases.
        let scaled = Pose3d {
            position: Vec3::new(10.0, 20.0, 30.0),
            orientation: Quat::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_2),
            rotation_point: Vec3::new(1.0, 2.0, 3.0),
            scale: Vec3::new(2.0, 0.5, 4.0),
        };
        let p = Vec3::new(3.0, 6.0, 5.0);
        assert!(scaled.transform_position_inverse(scaled.transform_position(p)).approx_eq(p, 1e-9));

        let unit = Aabb::unit_at(BlockPos::ZERO);
        assert!(clip_aabb(unit, Vec3::new(5.0, 0.5, 0.5), Vec3::new(6.0, 0.5, 0.5)).is_none());
        assert!(clip_aabb(unit, Vec3::new(-1.0, 2.0, 0.5), Vec3::new(2.0, 2.0, 0.5)).is_none());
        assert!(clip_aabb(unit, Vec3::new(-1.0, 0.5, 0.5), Vec3::new(2.0, 0.5, 0.5)).is_some());

        // Direction::opposite involution and nuclear wave non-zero size progression.
        for d in Direction::ALL {
            assert_eq!(d.opposite().opposite(), d);
        }
        let mut big = NuclearWaveState::new(3);
        let t0 = tick_nuclear_explosion(&mut big, 10, BlockPos::ZERO, Pose3d::IDENTITY);
        assert!(matches!(t0[0], NuclearTickAction::ExplosionSphere { radius: 10, .. }));
        let t2 = tick_nuclear_explosion(&mut big, 12, BlockPos::ZERO, Pose3d::IDENTITY);
        assert!(t2.contains(&NuclearTickAction::ProcessBorderBlocks { count: 9 }));
        assert!(!t2.iter().any(|a| matches!(a, NuclearTickAction::ClearProjectedCenter { .. })));
        let t7 = tick_nuclear_explosion(&mut big, 17, BlockPos::ZERO, Pose3d::IDENTITY);
        assert!(t7.iter().any(|a| matches!(a, NuclearTickAction::ClearProjectedCenter { .. })));
    }
}
