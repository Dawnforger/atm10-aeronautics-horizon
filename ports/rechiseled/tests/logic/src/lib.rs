#[cfg(test)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, convert_by_worth, find_chiselable_positions, BlockShape, ChiselState, RecipeIndex,
    };

    #[test]
    fn catalog_counts_match_atm10a_jar() {
        let idx = RecipeIndex::global();
        assert_eq!(idx.family_count(), 44);
        assert_eq!(idx.entry_count(), 708);
        assert_eq!(idx.rechiseled_item_count(), 3627);
        assert!(idx.item_count() > 3700); // 3627 rechiseled + vanilla blocks/slabs/stairs
    }

    #[test]
    fn lookup_finds_vanilla_and_rechiseled_variants() {
        let idx = RecipeIndex::global();
        let oak = idx.lookup("minecraft:oak_planks").expect("oak_planks");
        assert_eq!(oak.shape, BlockShape::Block);
        assert!(!oak.connecting);
        assert_eq!(oak.worth_milli, 1000);

        let oak_slab = idx.lookup("minecraft:oak_slab").expect("oak_slab");
        assert_eq!(oak_slab.family_idx, oak.family_idx);
        assert_eq!(oak_slab.shape, BlockShape::Slab);
        assert_eq!(oak_slab.worth_milli, 500);

        let bricks_ct = idx
            .lookup("rechiseled:oak_planks_bricks_connecting")
            .expect("oak_planks_bricks_connecting");
        assert_eq!(bricks_ct.family_idx, oak.family_idx);
        assert_eq!(bricks_ct.shape, BlockShape::Block);
        assert!(bricks_ct.connecting);
    }

    #[test]
    fn convert_same_worth_block_to_block() {
        let idx = RecipeIndex::global();
        let res = idx
            .convert_to_id(
                "minecraft:oak_planks",
                32,
                "rechiseled:oak_planks_bricks_connecting",
                64,
            )
            .expect("conversion");
        assert_eq!(res.output_item, "rechiseled:oak_planks_bricks_connecting");
        assert_eq!(res.output_count, 32);
        assert_eq!(res.consumed_source, 32);
        assert_eq!(res.remainder_count, 0);
    }

    #[test]
    fn convert_slabs_and_blocks_exact_worth_math() {
        let idx = RecipeIndex::global();

        // 1 block -> 2 slabs
        let b2s = idx
            .convert_to_id("minecraft:oak_planks", 1, "rechiseled:oak_planks_bricks_slab", 64)
            .expect("block to slab");
        assert_eq!(b2s.output_count, 2);
        assert_eq!(b2s.consumed_source, 1);
        assert_eq!(b2s.remainder_count, 0);

        // 3 slabs -> 1 block, 1 slab remainder
        let s2b = idx
            .convert_to_id("minecraft:oak_slab", 3, "rechiseled:oak_planks_bricks", 64)
            .expect("slab to block");
        assert_eq!(s2b.output_count, 1);
        assert_eq!(s2b.consumed_source, 2);
        assert_eq!(s2b.remainder_count, 1);

        // 1 slab -> block must refuse (insufficient worth)
        assert!(idx
            .convert_to_id("minecraft:oak_slab", 1, "rechiseled:oak_planks_bricks", 64)
            .is_none());

        // 33 blocks -> 64 slabs max stack, 1 block left over
        let cap = idx
            .convert_to_id("minecraft:oak_planks", 33, "rechiseled:oak_planks_bricks_slab", 64)
            .expect("capped block to slab");
        assert_eq!(cap.output_count, 64);
        assert_eq!(cap.consumed_source, 32);
        assert_eq!(cap.remainder_count, 1);
    }

    #[test]
    fn cross_family_conversion_refused() {
        let idx = RecipeIndex::global();
        assert!(idx
            .convert_to_id("minecraft:oak_planks", 10, "rechiseled:stone_bricks", 64)
            .is_none());
    }

    #[test]
    fn convert_by_worth_handles_zero_inputs() {
        assert!(convert_by_worth(0, 10, 1000, "x", 64).is_none());
        assert!(convert_by_worth(1000, 0, 1000, "x", 64).is_none());
        assert!(convert_by_worth(1000, 10, 0, "x", 64).is_none());
        assert!(convert_by_worth(1000, 10, 1000, "x", 0).is_none());
    }

    #[test]
    fn cycle_variant_wraps_around_family() {
        let idx = RecipeIndex::global();
        let next = idx.cycle_variant("minecraft:oak_planks", 1).expect("next");
        assert_ne!(next, "minecraft:oak_planks");
        let back = idx.cycle_variant(next, -1).expect("back");
        assert_eq!(back, "minecraft:oak_planks");

        // Full cycle returns to origin.
        let mut cur = "minecraft:oak_planks";
        let count = idx
            .variants(idx.lookup(cur).unwrap().family_idx, BlockShape::Block, false)
            .len();
        for _ in 0..count {
            cur = idx.cycle_variant(cur, 1).expect("step");
        }
        assert_eq!(cur, "minecraft:oak_planks");
    }

    #[test]
    fn variants_keep_non_connecting_fallback_entries() {
        let idx = RecipeIndex::global();
        let oak = idx.family_index_by_id("rechiseled:oak_planks").unwrap();
        let base = idx.variants(oak, BlockShape::Block, false);
        let ct = idx.variants(oak, BlockShape::Block, true);
        assert_eq!(base.len(), 20);
        assert_eq!(ct.len(), 20);
        assert!(ct.iter().any(|v| v.item == "minecraft:oak_planks" && !v.is_connecting));
        assert!(ct.iter().any(|v| v.item == "rechiseled:oak_planks_bricks_connecting" && v.is_connecting));
    }

    #[test]
    fn chisel_state_round_trip() {
        let mut s = ChiselState::default();
        assert!(s.select_item("rechiseled:stone_smooth_tiles_connecting"));
        s.page = 2;
        let encoded = s.encode();
        let decoded = ChiselState::decode(&encoded);
        assert_eq!(decoded, s);
        assert_eq!(decoded.selected_target.as_deref(), Some("rechiseled:stone_smooth_tiles_connecting"));
        assert!(decoded.connecting);
    }

    #[test]
    fn flood_fill_respects_face_plane_and_sneak() {
        // Horizontal top face (normal = +Y): fills XZ plane up to radius 1 (3x3 = 9).
        let positions = find_chiselable_positions([0, 64, 0], [0, 1, 0], false, 1, 9, |_| true);
        assert_eq!(positions.len(), 9);
        assert!(positions.iter().all(|p| p[1] == 64));

        // Sneaking: single block only.
        let single = find_chiselable_positions([0, 64, 0], [0, 1, 0], true, 1, 9, |_| true);
        assert_eq!(single, vec![[0, 64, 0]]);

        // Stops at non-matching neighbor.
        let line = find_chiselable_positions([0, 64, 0], [0, 0, 1], false, 2, 16, |p| {
            p[2] == 0 && p[1] == 64 && p[0] >= 0 && p[0] <= 2
        });
        assert_eq!(line.len(), 3);
        assert!(line.contains(&[0, 64, 0]));
        assert!(line.contains(&[1, 64, 0]));
        assert!(line.contains(&[2, 64, 0]));
    }

    #[test]
    fn human_name_formats_connecting_and_base_ids() {
        assert_eq!(
            rules::human_name("rechiseled:oak_planks_bricks_connecting"),
            "Oak Planks Bricks (Connecting)"
        );
        assert_eq!(rules::human_name("minecraft:stone"), "Stone");
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::CHISEL_ITEM));
        assert!(!rules::is_valid_id(""));
    }

    #[test]
    fn preserved_properties_cover_all_shapes() {
        assert_eq!(BlockShape::Block.preserved_properties(), &["axis"]);
        assert_eq!(BlockShape::Slab.preserved_properties(), &["type"]);
        assert_eq!(BlockShape::Stairs.preserved_properties(), &["facing", "half", "shape"]);
        assert_eq!(BlockShape::Block.next(), BlockShape::Slab);
        assert_eq!(BlockShape::Slab.next(), BlockShape::Stairs);
        assert_eq!(BlockShape::Stairs.next(), BlockShape::Block);
    }
}
