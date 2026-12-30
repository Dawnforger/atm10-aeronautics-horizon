#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::rules::*;

    #[test]
    fn mod_and_registry_ids_are_valid() {
        assert!(is_valid_id(MOD_ID));
        assert!(is_valid_id(DRAWER_STORAGE_TYPE_ID));
        assert!(is_valid_id(FLUID_DRAWER_STORAGE_TYPE_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("Invalid:Upper"));
    }

    #[test]
    fn relocatable_drawer_catalog_matches_upstream_tag_exactly() {
        let unique: HashSet<&str> = RELOCATABLE_DRAWERS.iter().copied().collect();
        assert_eq!(unique.len(), 44);
        let counts = catalog_counts();
        assert_eq!(counts.total, 44);
        assert_eq!(counts.item_standard, 33);
        assert_eq!(counts.compacting, 4);
        assert_eq!(counts.fluid, 6);
        assert_eq!(counts.ender, 1);

        assert!(is_relocatable_drawer("functionalstorage:oak_4"));
        assert!(is_relocatable_drawer("functionalstorage:framed_simple_compacting_drawer"));
        assert!(is_relocatable_drawer("functionalstorage:ender_drawer"));
        assert!(!is_relocatable_drawer("minecraft:chest"));

        assert!(is_mountable_item_drawer("functionalstorage:oak_1", false));
        assert!(is_mountable_item_drawer("functionalstorage:compacting_drawer", false));
        assert!(!is_mountable_item_drawer("functionalstorage:oak_1", true));
        assert!(!is_mountable_item_drawer("functionalstorage:ender_drawer", false));
        assert!(!is_mountable_item_drawer("functionalstorage:fluid_1", false));
        assert!(is_mountable_fluid_drawer("functionalstorage:fluid_1"));
        assert!(is_mountable_fluid_drawer("functionalstorage:framed_fluid_4"));
        assert!(!is_mountable_fluid_drawer("functionalstorage:oak_4"));
    }

    #[test]
    fn mixin_plugin_gates_only_sable_mixins() {
        let core = [
            "com.buuz135.functionalstoragecreateaero.mixin.DrawerInteractionMixin",
            "com.buuz135.functionalstoragecreateaero.mixin.FunctionalStorageLeftClickMixin",
        ];
        let sable = [
            "com.buuz135.functionalstoragecreateaero.mixin.TitaniumLocatorMixin",
            "com.buuz135.functionalstoragecreateaero.mixin.TitaniumClientMixin",
            "com.buuz135.functionalstoragecreateaero.mixin.SableAssemblyMixin",
            "com.buuz135.functionalstoragecreateaero.mixin.StorageControllerAssemblyMixin",
        ];
        for cls in core {
            assert!(should_apply_sable_compat(false, cls));
            assert!(should_apply_sable_compat(true, cls));
        }
        for cls in sable {
            assert!(!should_apply_sable_compat(false, cls));
            assert!(should_apply_sable_compat(true, cls));
        }
    }

    #[test]
    fn clamp_helpers_handle_boundaries() {
        assert_eq!(clamp_f64_to_i32(-5.0), 0);
        assert_eq!(clamp_f64_to_i32(f64::NAN), 0);
        assert_eq!(clamp_f64_to_i32(127.9), 127);
        assert_eq!(clamp_f64_to_i32(1.0e20), i32::MAX);

        assert_eq!(clamp_i64_to_i32(-1), 0);
        assert_eq!(clamp_i64_to_i32(42), 42);
        assert_eq!(clamp_i64_to_i32(i64::MAX), i32::MAX);
    }

    #[test]
    fn big_drawer_insert_extract_lock_void_and_denylist() {
        let mut s = MountedDrawerStorage::new_big(
            vec![ItemStackData::empty(), ItemStackData::new("minecraft:diamond", 1)],
            vec![0, 100],
            2.0,
            false,
            false,
            false,
        );
        assert_eq!(s.slot_count(), 2);
        assert_eq!(s.slot_limit(0), 128);
        assert_eq!(s.slot_limit(1), 128);
        assert!(!s.is_dirty());

        // Denylisted item rejected
        let rem = s.insert(0, &ItemStackData::new("minecraft:shulker_box", 4), false, true);
        assert_eq!(rem.count, 4);
        assert!(!s.is_dirty());

        // Fill slot 1 past 128 leaves remainder
        let rem = s.insert(1, &ItemStackData::new("minecraft:diamond", 50), false, false);
        assert_eq!(rem.count, 22);
        assert_eq!(s.stack_in_slot(1).count, 128);
        assert!(s.is_dirty());

        // Component mismatch rejected
        let patched = ItemStackData::with_max_and_components("minecraft:diamond", 1, 64, "{custom:1}");
        assert_eq!(s.insert(1, &patched, false, false).count, 1);

        // Simulate extract does not mutate
        s.mark_clean();
        let sim = s.extract(1, 64, true);
        assert_eq!(sim.count, 64);
        assert_eq!(s.stack_in_slot(1).count, 128);
        assert!(!s.is_dirty());

        // Full extract on unlocked drawer clears prototype
        let got = s.extract(1, 200, false);
        assert_eq!(got.count, 128);
        assert!(s.stack_in_slot(1).is_empty());
        assert!(s.is_dirty());
        // Unlocked empty accepts new item
        assert!(s.insert(1, &ItemStackData::new("minecraft:emerald", 5), false, false).is_empty());
    }

    #[test]
    fn big_drawer_void_slot_and_overflow_voiding() {
        let mut s = MountedDrawerStorage::new_big(
            vec![ItemStackData::new("minecraft:cobblestone", 1)],
            vec![60],
            1.0,
            true,
            true,
            false,
        );
        assert_eq!(s.slot_count(), 2);
        assert!(s.is_void_slot(1));
        assert_eq!(s.slot_limit(1), i32::MAX);

        // Overflow on physical slot is voided (returns empty)
        let rem = s.insert(0, &ItemStackData::new("minecraft:cobblestone", 20), false, false);
        assert!(rem.is_empty());
        assert_eq!(s.stack_in_slot(0).count, 64);

        // Void slot accepts matching item and discards it
        let cobble = ItemStackData::new("minecraft:cobblestone", 16);
        assert!(s.is_item_valid(1, &cobble, false));
        assert!(s.insert(1, &cobble, false, false).is_empty());
        assert_eq!(s.stack_in_slot(0).count, 64);

        // Void slot rejects non-matching item
        let dirt = ItemStackData::new("minecraft:dirt", 16);
        assert!(!s.is_item_valid(1, &dirt, false));
        assert_eq!(s.insert(1, &dirt, false, false).count, 16);

        // Locked drawer retains prototype when drained to zero
        let drained = s.extract(0, 64, false);
        assert_eq!(drained.count, 64);
        assert!(s.stack_in_slot(0).is_empty());
        assert_eq!(s.insert(0, &dirt, false, false).count, 16);
        assert!(s.insert(0, &cobble, false, false).is_empty());
    }

    #[test]
    fn big_drawer_creative_mode_never_consumes_or_dirties_on_extract() {
        // Upstream getStackInSlot returns i32::MAX in creative regardless of internal amount;
        // extractBig clamps by amounts[slot], so a populated creative drawer stores i32::MAX.
        let mut s = MountedDrawerStorage::new_big(
            vec![ItemStackData::new("minecraft:gold_ingot", 1)],
            vec![1],
            1.0,
            false,
            false,
            true,
        );
        assert!(s.is_creative());
        assert!(!s.is_compacting());
        assert!(!s.is_voided());
        assert!(!s.is_locked());
        assert_eq!(s.multiplier(), 1.0);
        assert!(s.parent().is_empty());
        assert_eq!(s.slot_limit(0), i32::MAX);
        // Creative getStackInSlot reports i32::MAX even when internal amount is 1
        assert_eq!(s.stored_amount(0), 1);
        assert_eq!(s.stack_in_slot(0).count, i32::MAX);
        let out = s.extract(0, 64, false);
        assert_eq!(out.count, 1);
        assert_eq!(s.stored_amount(0), 1);
        assert_eq!(s.stack_in_slot(0).count, i32::MAX);
        assert!(!s.is_dirty());
        // Inserting an item already present anywhere in creative drawer voids & leaves clean
        assert!(s.insert(0, &ItemStackData::new("minecraft:gold_ingot", 100), false, false).is_empty());
        assert!(!s.is_dirty());
        // Inserting a non-matching item into an occupied slot is rejected
        assert_eq!(s.insert(0, &ItemStackData::new("minecraft:diamond", 5), false, false).count, 5);

        // set_stack_in_slot enforces matchesSlot (cannot overwrite gold_ingot with diamond)
        s.set_stack_in_slot(0, ItemStackData::new("minecraft:diamond", 5));
        assert_eq!(s.stack_in_slot(0).id, "minecraft:gold_ingot");
        assert!(s.is_dirty());

        // Matching set_stack_in_slot clamps to bigSlotLimit (64) even in creative
        s.set_stack_in_slot(0, ItemStackData::new("minecraft:gold_ingot", 500));
        assert_eq!(s.stored_amount(0), 64);
        assert_eq!(s.stack_in_slot(0).count, i32::MAX);

        // Clearing an unlocked drawer allows inserting a new item (delegates to insertBig)
        s.set_stack_in_slot(0, ItemStackData::empty());
        assert!(s.stack_in_slot(0).is_empty());
        let rem = s.insert(0, &ItemStackData::new("minecraft:diamond", 70), false, false);
        assert_eq!(rem.count, 6); // 70 - 64 bigSlotLimit = 6 remainder
        assert_eq!(s.stored_amount(0), 64);
        assert_eq!(s.stack_in_slot(0).id, "minecraft:diamond");
        assert_eq!(s.stack_in_slot(0).count, i32::MAX);

        // Constants sanity check
        assert_eq!(RAYTRACE_DISTANCE, 32.0);
        assert_eq!(HIGHLIGHT_ALPHA, 0.5);
    }

    #[test]
    fn compacting_drawer_set_stack_guards_matches_slot_and_creative_void() {
        let mut c2 = MountedDrawerStorage::new_compacting(
            vec![
                ItemStackData::new("minecraft:iron_block", 1),
                ItemStackData::new("minecraft:iron_ingot", 1),
            ],
            90,
            vec![9, 1],
            ItemStackData::new("minecraft:iron_ingot", 1),
            1.0,
            false,
            false,
            false,
        );
        // Mismatched set_stack_in_slot leaves amount untouched but marks dirty (upstream exact)
        c2.set_stack_in_slot(0, ItemStackData::new("minecraft:gold_block", 10));
        assert_eq!(c2.compacting_amount(), 90);
        assert!(c2.is_dirty());
        // Matching set_stack_in_slot clamps to total capacity (576)
        c2.mark_clean();
        c2.set_stack_in_slot(0, ItemStackData::new("minecraft:iron_block", 100));
        assert_eq!(c2.compacting_amount(), 576);
        assert!(c2.is_dirty());

        // Creative compacting drawer reports i32::MAX from stack_in_slot and voids matching inserts
        let mut cc = MountedDrawerStorage::new_compacting(
            vec![
                ItemStackData::new("minecraft:iron_block", 1),
                ItemStackData::new("minecraft:iron_ingot", 1),
            ],
            1,
            vec![9, 1],
            ItemStackData::new("minecraft:iron_ingot", 1),
            1.0,
            false,
            false,
            true,
        );
        assert_eq!(cc.stack_in_slot(0).count, i32::MAX);
        assert_eq!(cc.stack_in_slot(1).count, i32::MAX);
        assert!(cc.insert(0, &ItemStackData::new("minecraft:iron_ingot", 32), false, false).is_empty());
        assert!(!cc.is_dirty());
        assert_eq!(cc.insert(0, &ItemStackData::new("minecraft:diamond", 3), false, false).count, 3);
    }

    #[test]
    fn compacting_drawer_two_and_three_tier_math() {
        // 2-tier: 576 * 1.0 = 576 units
        let mut c2 = MountedDrawerStorage::new_compacting(
            vec![
                ItemStackData::new("minecraft:iron_block", 1),
                ItemStackData::new("minecraft:iron_ingot", 1),
            ],
            500,
            vec![9, 1],
            ItemStackData::new("minecraft:iron_ingot", 1),
            1.0,
            false,
            false,
            false,
        );
        assert_eq!(c2.compacting_total_capacity(), 576.0);
        assert_eq!(c2.slot_limit(0), 64);
        assert_eq!(c2.slot_limit(1), 576);
        assert_eq!(c2.stack_in_slot(0).count, 55); // 500 / 9 = 55
        assert_eq!(c2.stack_in_slot(1).count, 500);

        // Insert 10 blocks -> only 8 fit (8*9=72 <= 76 space units)
        let rem = c2.insert(0, &ItemStackData::new("minecraft:iron_block", 10), false, false);
        assert_eq!(rem.count, 2);
        assert_eq!(c2.compacting_amount(), 572);

        // Drain all ingots via unlocked extract resets both tiers & needed[]
        let drained = c2.extract(1, 576, false);
        assert_eq!(drained.count, 572);
        assert_eq!(c2.compacting_amount(), 0);
        assert!(!c2.is_compacting_setup());
        assert_eq!(c2.compacting_needed(0), 1);

        // 3-tier: 5184 * 2.0 = 10368 units
        let c3 = MountedDrawerStorage::new_compacting(
            vec![
                ItemStackData::new("minecraft:gold_block", 1),
                ItemStackData::new("minecraft:gold_ingot", 1),
                ItemStackData::new("minecraft:gold_nugget", 1),
            ],
            81,
            vec![81, 9, 1],
            ItemStackData::new("minecraft:gold_nugget", 1),
            2.0,
            false,
            false,
            false,
        );
        assert_eq!(c3.compacting_total_capacity(), 10368.0);
        assert_eq!(c3.slot_limit(0), 128);
        assert_eq!(c3.slot_limit(1), 1152);
        assert_eq!(c3.slot_limit(2), 10368);
        assert_eq!(c3.stack_in_slot(0).count, 1);
        assert_eq!(c3.stack_in_slot(1).count, 9);
        assert_eq!(c3.stack_in_slot(2).count, 81);
    }

    #[test]
    fn fluid_drawer_fill_drain_lock_void_creative() {
        let mut f = MountedFluidDrawerStorage::new(
            vec![FluidStackData::empty(), FluidStackData::new("minecraft:water", 1)],
            vec![0, 2000],
            vec![FluidStackData::empty(), FluidStackData::new("minecraft:water", 1)],
            4000,
            false,
            false,
            false,
        );
        assert_eq!(f.tanks(), 2);
        assert_eq!(f.tank_capacity(0), 4000);
        assert_eq!(f.tank_capacity(9), 0);

        // Denylisted fluid rejected
        assert_eq!(f.fill_tank(0, &FluidStackData::new("minecraft:lava", 1000), false, true), 0);

        // Fill uses upstream two-pass single-tank semantics:
        // matches tank 1 first (water), fills ONLY tank 1 up to capacity, leaves tank 0 empty.
        let filled = f.fill(&FluidStackData::new("minecraft:water", 5000), false, false);
        assert_eq!(filled, 2000);
        assert_eq!(f.fluid_in_tank(0).amount, 0);
        assert_eq!(f.fluid_in_tank(1).amount, 4000);
        assert!(f.is_dirty());

        // Fill lava goes to first empty valid tank (tank 0) and stops at capacity
        let filled_lava = f.fill(&FluidStackData::new("minecraft:lava", 5000), false, false);
        assert_eq!(filled_lava, 4000);
        assert_eq!(f.fluid_in_tank(0).id, "minecraft:lava");
        assert_eq!(f.fluid_in_tank(0).amount, 4000);

        // Drain matching drains from first matching tank (tank 1 = water)
        let drained = f.drain_matching(&FluidStackData::new("minecraft:water", 1500), false);
        assert_eq!(drained.amount, 1500);
        assert_eq!(f.fluid_in_tank(1).amount, 2500);

        // Drain by amount from first non-empty tank (tank 0 = lava)
        let drained2 = f.drain_amount(500, false);
        assert_eq!(drained2.id, "minecraft:lava");
        assert_eq!(drained2.amount, 500);
        assert_eq!(f.fluid_in_tank(0).amount, 3500);

        // Locked tank with amount=0 stops drain_amount/drain_matching immediately (upstream exact)
        let mut lf = MountedFluidDrawerStorage::new(
            vec![
                FluidStackData::new("minecraft:water", 1),
                FluidStackData::new("minecraft:water", 1),
            ],
            vec![0, 1000],
            vec![
                FluidStackData::new("minecraft:water", 1),
                FluidStackData::new("minecraft:water", 1),
            ],
            4000,
            false,
            true,
            false,
        );
        assert!(lf.is_locked());
        assert!(!lf.is_voided());
        assert!(!lf.is_creative());
        assert_eq!(lf.capacity(), 4000);
        assert_eq!(lf.filter_in_tank(0).id, "minecraft:water");
        assert!(lf.drain_matching(&FluidStackData::new("minecraft:water", 500), false).is_empty());
        assert!(lf.drain_amount(500, false).is_empty());

        // Voiding + locked accepts overflow even past capacity
        let mut vf = MountedFluidDrawerStorage::new(
            vec![FluidStackData::empty()],
            vec![0],
            vec![FluidStackData::new("minecraft:lava", 1)],
            1000,
            true,
            true,
            false,
        );
        assert_eq!(vf.fill_tank(0, &FluidStackData::new("minecraft:water", 500), false, false), 0);
        assert_eq!(vf.fill_tank(0, &FluidStackData::new("minecraft:lava", 5000), false, false), 5000);
        assert_eq!(vf.fluid_in_tank(0).amount, 1000);

        // Creative tank sets internal amount to 1 on initial fill, reports i32::MAX, never depletes
        let mut cf = MountedFluidDrawerStorage::new(
            vec![FluidStackData::empty()],
            vec![0],
            vec![FluidStackData::empty()],
            1000,
            false,
            false,
            true,
        );
        assert_eq!(cf.tank_capacity(0), i32::MAX);
        assert_eq!(cf.fill_tank(0, &FluidStackData::new("minecraft:water", 500), false, false), 500);
        assert_eq!(cf.stored_amount(0), 1);
        assert_eq!(cf.fluid_in_tank(0).amount, i32::MAX);
        cf.mark_clean();
        assert_eq!(cf.drain_tank(0, 10_000, false).amount, 10_000);
        assert_eq!(cf.stored_amount(0), 1);
        assert_eq!(cf.fluid_in_tank(0).amount, i32::MAX);
        assert!(!cf.is_dirty());
    }

    #[test]
    fn drawer_hit_resolver_inflates_and_maps_quadrants() {
        let shapes = canonical_quad_drawer_shapes();
        // Top-left (+X, +Y on north face) -> slot 0
        assert_eq!(resolve_drawer_slot(&shapes, [10, 64, 5], [10, 64, 5], [10.75, 64.75, 5.02], -1), 0);
        // Top-right (-X, +Y) -> slot 1
        assert_eq!(resolve_drawer_slot(&shapes, [10, 64, 5], [10, 64, 5], [10.25, 64.75, 5.02], -1), 1);
        // Bottom-left -> slot 2
        assert_eq!(resolve_drawer_slot(&shapes, [10, 64, 5], [10, 64, 5], [10.75, 64.25, 5.02], -1), 2);
        // Bottom-right -> slot 3
        assert_eq!(resolve_drawer_slot(&shapes, [10, 64, 5], [10, 64, 5], [10.25, 64.25, 5.02], -1), 3);
        // Within 0.01 inflation outside Z=0.0
        assert_eq!(resolve_drawer_slot(&shapes, [0, 0, 0], [0, 0, 0], [0.75, 0.75, -0.005], -1), 0);
        // Outside inflation falls back
        assert_eq!(resolve_drawer_slot(&shapes, [0, 0, 0], [0, 0, 0], [0.75, 0.75, -0.02], 7), 7);
        // Mismatched hit block_pos falls back
        assert_eq!(resolve_drawer_slot(&shapes, [0, 0, 0], [1, 0, 0], [0.75, 0.75, 0.02], 3), 3);
    }

    #[test]
    fn highlight_ray_picks_closest_box_and_guards_zero_distance() {
        let boxes = [
            Aabb::new([0.0, 0.0, 0.5], [1.0, 1.0, 1.0]), // farther
            Aabb::new([0.0, 0.0, 0.0], [1.0, 1.0, 0.4]), // closer
        ];
        // Ray from -Z toward +Z hits box 1 first
        let picked = closest_highlight_shape(&boxes, [0.5, 0.5, -2.0], [0.5, 0.5, 0.0], [0, 0, 0]);
        assert_eq!(picked, Some(1));

        // Ray from +Z toward -Z hits box 0 first
        let picked_back = closest_highlight_shape(&boxes, [0.5, 0.5, 3.0], [0.5, 0.5, 1.0], [0, 0, 0]);
        assert_eq!(picked_back, Some(0));

        // Camera coinciding with hit location returns None (1e-8 guard)
        assert_eq!(closest_highlight_shape(&boxes, [0.5, 0.5, 0.0], [0.5, 0.5, 0.0], [0, 0, 0]), None);
    }

    #[test]
    fn sable_assembly_tracker_restores_links_deterministically() {
        let mut tracker = SableAssemblyTracker::new();
        assert!(!tracker.is_active());
        // Inactive capture is a no-op
        tracker.capture([100, 64, 100], &[[1, 64, 2]], |p| p);
        assert!(tracker.finish().is_empty());

        tracker.begin();
        assert!(tracker.is_active());
        tracker.capture(
            [10, 70, 20],
            &[[0, 64, 1], [0, 64, 2]],
            |[x, y, z]| [x + 10, y + 6, z + 20],
        );
        tracker.capture(
            [30, 70, 40],
            &[[20, 64, 21]],
            |[x, y, z]| [x + 10, y + 6, z + 20],
        );
        let restored = tracker.finish();
        assert!(!tracker.is_active());
        assert_eq!(
            restored,
            vec![
                ([10, 70, 20], vec![[10, 70, 21], [10, 70, 22]]),
                ([30, 70, 40], vec![[30, 70, 41]]),
            ]
        );
        assert!(tracker.finish().is_empty());
    }

    #[test]
    fn relocation_tag_file_contains_all_44_removed_drawers() {
        let tag_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../mod/data/c/tags/block/relocation_not_supported.json"
        );
        let raw = std::fs::read_to_string(tag_path).expect("relocation_not_supported.json exists");
        assert!(raw.contains("\"replace\": false"), "expected replace:false");
        assert!(raw.contains("\"remove\""), "tag file is missing NeoForge remove array!");
        for id in RELOCATABLE_DRAWERS {
            let needle = format!("\"{id}\"");
            assert!(raw.contains(&needle), "tag file missing removal entry {id}");
        }
    }
}
