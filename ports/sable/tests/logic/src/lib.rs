#[cfg(test)]
#[allow(dead_code)] // Shared modules include host-facing helpers tested in mod/src/lib.rs
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
#[allow(dead_code)] // Shared modules include host-facing helpers tested in mod/src/lib.rs
#[path = "../../../mod/src/physics.rs"]
mod physics;

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::physics::{
        self, JointKind, Mat3, Quat, SubLevel, SubLevelBlock, SubLevelWorld, Vec3,
    };
    use super::rules::{self, ForceGroup, SableConfig};

    fn single_block_map(spec: &str) -> BTreeMap<[i32; 3], SubLevelBlock> {
        let mut m = BTreeMap::new();
        m.insert([0, 0, 0], SubLevelBlock::new(spec));
        m
    }

    #[test]
    fn mod_id_and_force_groups_match_sable() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert_eq!(ForceGroup::ALL.len(), 7);
        assert_eq!(ForceGroup::Gravity.id(), "sable:gravity");
        assert_eq!(ForceGroup::BalloonLift.id(), "sable:balloon_lift");
        assert_eq!(ForceGroup::MagneticForce.id(), "sable:magnetic_force");
    }

    #[test]
    fn default_config_and_dimension_physics_match_sable_206() {
        let mut cfg = SableConfig::default();
        assert_eq!(cfg.substeps_per_tick, 2);
        assert!(!cfg.storage_pruning);
        assert_eq!(cfg.set_substeps(0), 1);
        assert_eq!(cfg.set_substeps(99), 10);
        assert_eq!(cfg.set_contact_spring_natural_frequency(-5.0), None);
        assert_eq!(cfg.set_contact_spring_damping_ratio(f64::NAN), None);
        assert_eq!(cfg.set_contact_spring_natural_frequency(45.0), Some(45.0));

        let dp = rules::DimensionPhysics::default_for("minecraft:overworld");
        assert_eq!(dp.gravity, [0.0, -11.0, 0.0]);
        assert!((dp.universal_drag - 0.09).abs() < 1e-9);
        assert!((dp.base_pressure - 1.0).abs() < 1e-9);
        assert_eq!(dp.magnetic_north, [0.0, 0.0, 0.0]);
    }

    #[test]
    fn block_physics_properties_and_state_overrides() {
        let bedrock = rules::lookup_block_props("minecraft:bedrock", &[]);
        assert_eq!(bedrock.mass, 1000.0);

        let iron = rules::lookup_block_props("iron_block", &[]);
        assert_eq!(iron.mass, 4.0);

        let stone = rules::lookup_block_props("minecraft:stone", &[]);
        assert_eq!(stone.mass, 2.0);

        let plank = rules::lookup_block_props("minecraft:oak_planks", &[]);
        assert_eq!(plank.mass, 0.5);

        let wool = rules::lookup_block_props("minecraft:white_wool", &[]);
        assert_eq!(wool.mass, 0.25);

        let slime = rules::lookup_block_props("minecraft:slime_block", &[]);
        assert_eq!(slime.restitution, 0.5);

        let ice = rules::lookup_block_props("minecraft:ice", &[]);
        assert_eq!(ice.friction, 0.0);
        assert!(ice.fragile);

        let lily = rules::lookup_block_props("minecraft:lily_pad", &[]);
        assert_eq!(lily.mass, 0.25);
        assert!(lily.fragile);

        let honey = rules::lookup_block_props("minecraft:honey_block", &[]);
        assert_eq!(honey.friction, 1.65);

        // Wooden slabs are super_light (priority 1001 in Sable 2.0.6)
        let slab_half = rules::lookup_block_props("minecraft:oak_slab", &[]);
        assert_eq!(slab_half.volume, 0.5);
        assert_eq!(slab_half.mass, 0.25);
        let slab_double = rules::lookup_block_props("minecraft:oak_slab", &[("type", "double")]);
        assert_eq!(slab_double.volume, 1.0);
        assert_eq!(slab_double.mass, 0.5);

        // Stone slabs are in #sable:normal_slabs (mass 1.0, double 2.0)
        let stone_slab = rules::lookup_block_props("minecraft:stone_slab", &[]);
        assert_eq!(stone_slab.volume, 0.5);
        assert_eq!(stone_slab.mass, 1.0);
        let stone_slab_double =
            rules::lookup_block_props("minecraft:stone_slab", &[("type", "double")]);
        assert_eq!(stone_slab_double.mass, 2.0);

        // Other slabs default to light (mass 0.5, double 1.0)
        let brick_slab = rules::lookup_block_props("minecraft:brick_slab", &[]);
        assert_eq!(brick_slab.volume, 0.5);
        assert_eq!(brick_slab.mass, 0.5);

        let end_slab = rules::lookup_block_props("minecraft:end_stone_brick_slab", &[]);
        assert_eq!(end_slab.floating_material, Some("sable:end_stone"));
        assert_eq!(end_slab.floating_scale, 0.5);
        let end_double =
            rules::lookup_block_props("minecraft:end_stone_brick_slab", &[("type", "double")]);
        assert_eq!(end_double.floating_scale, 1.0);

        let piston_retracted = rules::lookup_block_props("minecraft:piston", &[]);
        let piston_ext = rules::lookup_block_props("minecraft:piston", &[("extended", "true")]);
        assert_eq!(piston_retracted.mass, 1.0);
        assert_eq!(piston_ext.mass, 0.5);

        let fw_x = rules::lookup_block_props("create:flywheel", &[("axis", "x")]);
        assert_eq!(fw_x.mass, 4.0);
        assert_eq!(fw_x.inertia_override, Some([2.25, 1.125, 1.125]));

        // Upstream explicitly removes minecraft:copper_block from #sable:super_heavy
        let copper = rules::lookup_block_props("minecraft:copper_block", &[]);
        assert_eq!(copper.mass, 1.0);

        // Blocks containing "stone" that are not full stone blocks must not be heavy (2.0)
        assert_eq!(rules::lookup_block_props("minecraft:end_stone", &[]).mass, 1.0);
        assert_eq!(rules::lookup_block_props("minecraft:end_stone_brick_stairs", &[]).mass, 0.5);
        assert_eq!(rules::lookup_block_props("minecraft:stone_stairs", &[]).mass, 0.5);
        assert_eq!(rules::lookup_block_props("minecraft:glowstone", &[]).mass, 1.0);
        assert_eq!(rules::lookup_block_props("minecraft:grindstone", &[]).mass, 1.0);
        assert_eq!(rules::lookup_block_props("minecraft:grindstone", &[]).friction, 0.05);
        assert_eq!(rules::lookup_block_props("minecraft:bamboo_block", &[]).mass, 0.5);
        assert_eq!(rules::lookup_block_props("minecraft:cobblestone_wall", &[]).volume, 1.0);
    }

    #[test]
    fn quat_and_mat3_math_are_accurate() {
        let q = Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_2);
        let rotated = q.rotate_vec(Vec3::new(1.0, 0.0, 0.0));
        assert!((rotated.x).abs() < 1e-9);
        assert!((rotated.y).abs() < 1e-9);
        assert!((rotated.z + 1.0).abs() < 1e-9);

        let m = Mat3 {
            m: [[4.0, 1.0, 0.0], [1.0, 3.0, 0.5], [0.0, 0.5, 2.0]],
        };
        let inv = m.inverse().expect("invertible");
        let prod = m.mul_mat(inv);
        for r in 0..3 {
            for c in 0..3 {
                let target = if r == c { 1.0 } else { 0.0 };
                assert!((prod.m[r][c] - target).abs() < 1e-9);
            }
        }
    }

    #[test]
    fn mass_data_parallel_axis_and_weightless_handling() {
        // Single cube of stone (mass=2.0): I = m/6 = 1/3 on each axis
        let md1 = physics::compute_mass_data(&single_block_map("minecraft:stone"));
        assert!((md1.mass - 2.0).abs() < 1e-9);
        assert!((md1.center_of_mass.x - 0.5).abs() < 1e-9);
        assert!((md1.inertia.m[0][0] - 1.0 / 3.0).abs() < 1e-9);

        // Two stones along X at 0 and 2 (centers 0.5 and 2.5 -> COM at 1.5, r = +/-1.0)
        let mut two = BTreeMap::new();
        two.insert([0, 0, 0], SubLevelBlock::new("minecraft:stone"));
        two.insert([2, 0, 0], SubLevelBlock::new("minecraft:stone"));
        let md2 = physics::compute_mass_data(&two);
        assert!((md2.mass - 4.0).abs() < 1e-9);
        assert!((md2.center_of_mass.x - 1.5).abs() < 1e-9);
        // Ixx = 2*(m/6) = 2/3, Iyy = Izz = 2*(m/6 + m*1^2) = 14/3
        assert!((md2.inertia.m[0][0] - 2.0 / 3.0).abs() < 1e-9);
        assert!((md2.inertia.m[1][1] - 14.0 / 3.0).abs() < 1e-9);

        // Weightless body is invalid/static
        let wl = SubLevel::new(1, "minecraft:overworld", Vec3::ZERO, single_block_map("create:rope"));
        assert!(wl.mass_data.is_invalid());
        assert!(wl.static_body);
    }

    #[test]
    fn gravity_drag_pause_and_floating_material_physics() {
        let mut world = SubLevelWorld::new();
        let stone_id = world.insert_sub_level(
            "minecraft:overworld",
            Vec3::new(0.0, 50.0, 0.0),
            single_block_map("minecraft:stone"),
        );
        let end_id = world.insert_sub_level(
            "minecraft:overworld",
            Vec3::new(5.0, 50.0, 0.0),
            single_block_map("minecraft:end_stone"),
        );

        // Advance 20 ticks (1 second)
        for _ in 0..20 {
            world.step(rules::TICK_DT_SECONDS);
        }

        let stone = &world.sub_levels[&stone_id];
        let end = &world.sub_levels[&end_id];
        assert!(stone.position.y < 46.0, "stone should fall under -11 m/s^2 gravity, got {}", stone.position.y);
        assert!((end.position.y - 50.0).abs() < 1e-6, "end_stone should hover via prevent_self_lift, got {}", end.position.y);

        // Pause prevents movement
        world.paused = true;
        let y_paused = stone.position.y;
        world.step(rules::TICK_DT_SECONDS);
        assert_eq!(world.sub_levels[&stone_id].position.y, y_paused);
    }

    #[test]
    fn floor_collision_bounces_slime_higher_than_stone() {
        let mut world = SubLevelWorld::new();
        let stone = world.insert_sub_level(
            "minecraft:overworld",
            Vec3::new(0.0, 1.0, 0.0),
            single_block_map("minecraft:stone"),
        );
        let slime = world.insert_sub_level(
            "minecraft:overworld",
            Vec3::new(4.0, 1.0, 0.0),
            single_block_map("minecraft:slime_block"),
        );
        world.sub_levels.get_mut(&stone).unwrap().floor_y = Some(0.0);
        world.sub_levels.get_mut(&slime).unwrap().floor_y = Some(0.0);
        world.sub_levels.get_mut(&stone).unwrap().linear_velocity = Vec3::new(0.0, -8.0, 0.0);
        world.sub_levels.get_mut(&slime).unwrap().linear_velocity = Vec3::new(0.0, -8.0, 0.0);

        for _ in 0..10 {
            world.step(rules::TICK_DT_SECONDS);
        }
        assert!(
            world.sub_levels[&slime].position.y > world.sub_levels[&stone].position.y + 0.2,
            "slime ({}) should bounce higher than stone ({})",
            world.sub_levels[&slime].position.y,
            world.sub_levels[&stone].position.y
        );
    }

    #[test]
    fn local_vs_global_impulses_respect_orientation() {
        let mut sl = SubLevel::new(1, "minecraft:overworld", Vec3::ZERO, single_block_map("minecraft:oak_slab"));
        // Rotate 90 degrees about +Y so local +X points toward world -Z
        sl.orientation = Quat::from_axis_angle(Vec3::UNIT_Y, std::f64::consts::FRAC_PI_2);
        sl.apply_linear_impulse(Vec3::new(1.0, 0.0, 0.0), true);
        assert!(sl.linear_velocity.x.abs() < 1e-9);
        assert!((sl.linear_velocity.z + 4.0).abs() < 1e-9); // oak_slab mass=0.25 -> dv=4.0

        sl.apply_angular_impulse(Vec3::new(0.0, 1.0, 0.0), false);
        assert!(sl.angular_velocity.y > 0.0);
    }

    #[test]
    fn fixed_and_rotary_joints_constrain_bodies() {
        let mut world = SubLevelWorld::new();
        let a = world.insert_sub_level(
            "minecraft:overworld",
            Vec3::new(0.0, 10.0, 0.0),
            single_block_map("minecraft:stone"),
        );
        world
            .add_joint(a, None, Vec3::new(0.5, 0.5, 0.5), Vec3::new(0.0, 10.0, 0.0), JointKind::Fixed)
            .unwrap();
        for _ in 0..20 {
            world.step(rules::TICK_DT_SECONDS);
        }
        assert!(
            world.sub_levels[&a].position.distance(Vec3::new(0.0, 10.0, 0.0)) < 1e-3,
            "fixed world-anchored body should stay pinned"
        );

        let b = world.insert_sub_level(
            "minecraft:overworld",
            Vec3::new(5.0, 10.0, 0.0),
            single_block_map("minecraft:stone"),
        );
        world
            .add_joint(
                b,
                None,
                Vec3::new(0.5, 0.5, 0.5),
                Vec3::new(5.0, 10.0, 0.0),
                JointKind::Rotary { axis1: Vec3::UNIT_Y, axis2: Vec3::UNIT_Y },
            )
            .unwrap();
        world.sub_levels.get_mut(&b).unwrap().angular_velocity = Vec3::new(3.0, 2.0, -1.0);
        world.step(rules::TICK_DT_SECONDS);
        let w_b = world.sub_levels[&b].angular_velocity;
        assert!(w_b.x.abs() < 1e-6 && w_b.z.abs() < 1e-6);
        assert!(w_b.y > 1.5);

        // Two-body fixed joint where body1 is static must not overwrite body1's orientation
        let mut w2 = SubLevelWorld::new();
        let anchor = w2.insert_sub_level("minecraft:overworld", Vec3::new(0.0, 20.0, 0.0), single_block_map("minecraft:stone"));
        let dyn_b = w2.insert_sub_level("minecraft:overworld", Vec3::new(1.0, 20.0, 0.0), single_block_map("minecraft:oak_planks"));
        w2.sub_levels.get_mut(&anchor).unwrap().static_body = true;
        w2.sub_levels.get_mut(&dyn_b).unwrap().orientation = Quat::from_axis_angle(Vec3::UNIT_Y, 1.0);
        w2.add_joint(anchor, Some(dyn_b), Vec3::new(1.0, 0.5, 0.5), Vec3::new(0.0, 0.5, 0.5), JointKind::Fixed).unwrap();
        w2.step(rules::TICK_DT_SECONDS);
        assert_eq!(w2.sub_levels[&anchor].orientation, Quat::IDENTITY);
        assert_eq!(w2.sub_levels[&dyn_b].orientation, Quat::IDENTITY);
    }

    #[test]
    fn flood_fill_connected_respects_connectivity_and_capacity() {
        let filled = physics::flood_fill_connected([0, 0, 0], 3, |pos| {
            // 5-block line along X plus a disconnected block at X=10
            if pos[1] == 0 && pos[2] == 0 && ((0..=4).contains(&pos[0]) || pos[0] == 10) {
                Some(SubLevelBlock::new("minecraft:stone"))
            } else {
                None
            }
        });
        assert_eq!(filled.len(), 3);
        assert!(!filled.contains_key(&[10, 0, 0]));
    }

    #[test]
    fn shatter_clone_spawn_and_selectors_work() {
        let mut world = SubLevelWorld::new();
        let plat = world.spawn_platform("minecraft:overworld", Vec3::new(10.0, 64.0, 0.0), 2, "minecraft:oak_planks");
        assert_eq!(world.sub_levels[&plat].blocks.len(), 4);
        world.sub_levels.get_mut(&plat).unwrap().name = Some("raft".into());

        let cloned = world.clone_sub_level(plat, Vec3::new(0.0, 5.0, 0.0)).unwrap();
        assert_eq!(world.sub_levels[&cloned].name.as_deref(), Some("raft_clone"));

        assert_eq!(world.resolve_selector("@all", Vec3::ZERO).len(), 2);
        assert_eq!(world.resolve_selector("latest", Vec3::ZERO), vec![cloned]);
        assert_eq!(world.resolve_selector("nearest", Vec3::new(10.0, 64.0, 0.0)), vec![plat]);
        assert_eq!(world.resolve_selector("raft", Vec3::ZERO), vec![plat]);

        let pieces = world.shatter_sub_level(plat).unwrap();
        assert_eq!(pieces.len(), 4);
        assert!(world.shatter_sub_level(pieces[0]).is_err());

        let jenga = world.spawn_jenga("minecraft:overworld", Vec3::ZERO, 3);
        assert_eq!(jenga.len(), 9);
        let sphere = world.spawn_sphere("minecraft:overworld", Vec3::new(0.0, 20.0, 0.0), 2, "minecraft:stone");
        assert_eq!(world.sub_levels[&sphere].blocks.len(), 33);
    }

    #[test]
    fn snapshot_encode_decode_round_trips_state() {
        let mut world = SubLevelWorld::new();
        world.paused = true;
        world.config.set_substeps(5);
        world.config.set_solver_iterations(9);
        world.config.set_contact_spring_damping_ratio(2.5);
        let a = world.spawn_cube("minecraft:overworld", Vec3::new(1.5, 65.0, -3.25), 2, "minecraft:end_stone");
        let b = world.spawn_platform("minecraft:overworld", Vec3::new(4.0, 65.0, 0.0), 2, "minecraft:oak_planks");
        world.sub_levels.get_mut(&a).unwrap().name = Some("core\t1".into());
        world.sub_levels.get_mut(&a).unwrap().linear_velocity = Vec3::new(0.5, -1.2, 2.3);
        world.sub_levels.get_mut(&a).unwrap().forceloaded = true;
        world.sub_levels.get_mut(&b).unwrap().static_body = true;
        world
            .add_joint(
                a,
                Some(b),
                Vec3::new(0.5, 0.5, 0.5),
                Vec3::new(0.0, 0.5, 0.0),
                JointKind::Rotary {
                    axis1: Vec3::new(0.0, 1.0, 0.0),
                    axis2: Vec3::new(0.0, 1.0, 0.0),
                },
            )
            .unwrap();

        let encoded = world.encode_snapshot();
        let decoded = SubLevelWorld::decode_snapshot(&encoded).expect("decode snapshot");
        assert_eq!(decoded.paused, world.paused);
        assert_eq!(decoded.config.substeps_per_tick, 5);
        assert_eq!(decoded.config.solver_iterations, 9);
        assert!((decoded.config.contact_spring_damping_ratio - 2.5).abs() < 1e-12);
        assert_eq!(decoded.sub_levels.len(), 2);
        assert_eq!(decoded.joints.len(), 1);
        assert_eq!(decoded.sub_levels[&a].name.as_deref(), Some("core\t1"));
        assert!(decoded.sub_levels[&a].forceloaded);
        assert!(!decoded.sub_levels[&a].static_body);
        assert!(decoded.sub_levels[&b].static_body);
        assert_eq!(decoded.sub_levels[&a].blocks.len(), 8);
        assert!((decoded.sub_levels[&a].linear_velocity.z - 2.3).abs() < 1e-12);
        assert_eq!(decoded.sub_levels[&a].floating_material, Some("sable:end_stone"));
    }

    #[test]
    fn region_volume_validation_and_chunk_pos() {
        assert_eq!(rules::validate_region_volume([0, 0, 0], [1, 1, 1], 16), Ok(8));
        assert!(rules::validate_region_volume([0, 0, 0], [10, 10, 10], 100).is_err());
        assert_eq!(rules::chunk_of_pos(-1.0, 16.5), [-1, 1]);
    }
}
