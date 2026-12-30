#[cfg(test)]
#[allow(dead_code)] // `mod` crate uses the remaining host-facing constants/helpers
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, BlockEdit, BlueprintData, BlueprintStore, OperationQueue, PosSelection,
        RotationMirror, ScanToolState, Shape, ShapeParams, TagAnchorData, UndoRedoError,
        BLOCK_FLUID_SUBSTITUTION, BLOCK_SOLID_SUBSTITUTION, BLOCK_SUBSTITUTION,
    };

    #[test]
    fn id_and_name_validation() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id("structurize:blocksubstitution"));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("Bad:ID"));

        assert!(rules::is_valid_blueprint_name("big_well"));
        assert!(rules::is_valid_blueprint_name("house-v2"));
        assert!(!rules::is_valid_blueprint_name(""));
        assert!(!rules::is_valid_blueprint_name("../escape"));
        assert!(!rules::is_valid_blueprint_name("has space"));

        assert!(rules::is_valid_tag_name("groundlevel"));
        assert!(rules::is_valid_tag_name("minecolonies:corner"));
        assert!(!rules::is_valid_tag_name(""));
        assert!(!rules::is_valid_tag_name("two words"));
    }

    #[test]
    fn rotation_mirror_tables_match_bytecode() {
        for rm in RotationMirror::ALL {
            assert_eq!(rm.next_rotate().next_rotate().next_rotate().next_rotate(), rm);
            assert_eq!(rm.mirror_fb().mirror_fb(), rm);
            assert_eq!(rm.mirror_lr().mirror_lr(), rm);
            assert_eq!(RotationMirror::parse(rm.as_str()), Some(rm));
        }
        assert_eq!(RotationMirror::R90.mirror_fb(), RotationMirror::MirR270);
        assert_eq!(RotationMirror::R270.mirror_fb(), RotationMirror::MirR90);
        assert_eq!(RotationMirror::None.mirror_lr(), RotationMirror::MirR180);
        assert_eq!(RotationMirror::R180.mirror_lr(), RotationMirror::MirNone);
        assert_eq!(RotationMirror::R90.transform_offset([2, 3, 5]), [-5, 3, 2]);
        assert_eq!(RotationMirror::MirNone.transform_offset([2, 3, 5]), [-2, 3, 5]);
    }

    #[test]
    fn caliper_0d_1d_2d_3d_exact_formatting() {
        assert_eq!(rules::measure_caliper([5, 64, 5], [5, 64, 5]).format_message(), "That's the same block!");
        assert_eq!(rules::measure_caliper([0, 64, 0], [9, 64, 0]).format_message(), "That's a 10 blocks line");
        assert_eq!(rules::measure_caliper([0, 64, 0], [3, 64, 4]).format_message(), "That's a 4 by 5 blocks square");
        assert_eq!(rules::measure_caliper([0, 60, 0], [2, 63, 4]).format_message(), "That's a 3 by 4 by 5 blocks cube");
        assert_eq!(rules::measure_caliper([0, 60, 0], [2, 63, 4]).lang_key(), "item.caliper.message.3d");
    }

    #[test]
    fn cube_solid_and_hollow_counts() {
        let solid = rules::generate_shape(&ShapeParams {
            shape: Shape::Cube,
            length: 4,
            width: 4,
            height: 4,
            hollow: false,
            main_block: "minecraft:stone".into(),
            fill_block: "minecraft:cobblestone".into(),
            ..Default::default()
        });
        assert_eq!(solid.blocks.len(), 64);
        assert_eq!(solid.block_counts().get("minecraft:cobblestone"), Some(&8));

        let hollow = rules::generate_shape(&ShapeParams {
            shape: Shape::Cube,
            length: 4,
            width: 4,
            height: 4,
            hollow: true,
            main_block: "minecraft:stone".into(),
            fill_block: "minecraft:cobblestone".into(),
            ..Default::default()
        });
        assert_eq!(hollow.blocks.len(), 56);
        assert!(!hollow.block_counts().contains_key("minecraft:cobblestone"));
    }

    #[test]
    fn all_eleven_shapes_generate_non_empty() {
        for shape in Shape::ALL {
            assert_eq!(Shape::parse(shape.as_str()), Some(shape));
            let bp = rules::generate_shape(&ShapeParams {
                shape,
                length: 8,
                width: 8,
                height: 8,
                frequency: 2,
                hollow: false,
                main_block: "minecraft:stone".into(),
                fill_block: "minecraft:dirt".into(),
            });
            assert!(!bp.blocks.is_empty(), "shape {} was empty", shape.as_str());
        }
        // Half sphere has fewer blocks than full sphere; hollow sphere <= solid sphere
        let sp = rules::generate_shape(&ShapeParams {
            shape: Shape::Sphere,
            height: 10,
            ..Default::default()
        });
        let hs = rules::generate_shape(&ShapeParams {
            shape: Shape::HalfSphere,
            height: 10,
            ..Default::default()
        });
        let sp_hollow = rules::generate_shape(&ShapeParams {
            shape: Shape::Sphere,
            height: 10,
            hollow: true,
            ..Default::default()
        });
        assert!(hs.blocks.len() < sp.blocks.len());
        assert!(sp_hollow.blocks.len() < sp.blocks.len());
    }

    #[test]
    fn placeholder_resolution_matches_structurize() {
        assert_eq!(
            rules::resolve_placeholder(BLOCK_SUBSTITUTION, "minecraft:stone", "minecraft:dirt", "minecraft:water"),
            None
        );
        assert_eq!(
            rules::resolve_placeholder(BLOCK_SOLID_SUBSTITUTION, "minecraft:air", "minecraft:dirt", "minecraft:water"),
            Some("minecraft:dirt")
        );
        assert_eq!(
            rules::resolve_placeholder(BLOCK_SOLID_SUBSTITUTION, "minecraft:stone", "minecraft:dirt", "minecraft:water"),
            None
        );
        assert_eq!(
            rules::resolve_placeholder(BLOCK_FLUID_SUBSTITUTION, "minecraft:air", "minecraft:dirt", "minecraft:water"),
            Some("minecraft:water")
        );
        assert_eq!(
            rules::resolve_placeholder(BLOCK_FLUID_SUBSTITUTION, "minecraft:stone", "minecraft:dirt", "minecraft:water"),
            None
        );
        assert_eq!(
            rules::resolve_placeholder(BLOCK_FLUID_SUBSTITUTION, "minecraft:cave_air", "minecraft:dirt", "minecraft:water"),
            Some("minecraft:water")
        );
        assert_eq!(
            rules::resolve_placeholder(BLOCK_SOLID_SUBSTITUTION, "minecraft:water", "minecraft:dirt", "minecraft:water"),
            Some("minecraft:dirt")
        );
        assert_eq!(
            rules::resolve_placeholder(rules::BLOCK_TAG_SUBSTITUTION, "minecraft:air", "minecraft:dirt", "minecraft:water"),
            Some(rules::BLOCK_TAG_SUBSTITUTION)
        );
        assert_eq!(
            rules::resolve_placeholder("minecraft:oak_planks", "minecraft:air", "minecraft:dirt", "minecraft:water"),
            Some("minecraft:oak_planks")
        );
    }

    #[test]
    fn blueprint_sbp_roundtrip_and_edits() {
        let mut bp = BlueprintData::new("test_house", [3, 2, 3]);
        bp.anchor = [1, 0, 1];
        bp.blocks.insert([0, 0, 0], "minecraft:stone".into());
        bp.blocks.insert([2, 1, 2], "minecraft:oak_planks".into());
        bp.tags.insert([0, -1, 0], vec!["groundlevel".into()]);

        let sbp = bp.to_sbp();
        let decoded = BlueprintData::from_sbp(&sbp).expect("valid sbp");
        assert_eq!(decoded, bp);

        assert_eq!(decoded.clone().replace_block("minecraft:stone", "minecraft:cobblestone"), 1);
        let mut edited = decoded.clone();
        assert_eq!(edited.remove_block("minecraft:oak_planks"), 1);
        assert_eq!(edited.blocks.len(), 1);
    }

    #[test]
    fn scan_tool_selection_and_slots() {
        let mut sel = PosSelection::default();
        assert_eq!(sel.set_next_corner([5, 64, 10]), "pos1");
        assert_eq!(sel.set_next_corner([2, 60, 12]), "pos2");
        assert_eq!(sel.bounds(), Some(([2, 60, 10], [5, 64, 12])));
        assert_eq!(sel.size(), Some([4, 5, 3]));
        assert_eq!(sel.volume(), Some(60));
        assert!(sel.fits_limit(100));
        assert!(!sel.fits_limit(50));

        let mut scan = ScanToolState::default();
        assert_eq!(scan.slots.len(), 10);
        assert!(scan.set_slot(9));
        assert!(!scan.set_slot(10));
    }

    #[test]
    fn tag_anchor_operations() {
        let mut data = TagAnchorData::default();
        assert_eq!(data.add_tag([10, 64, 10], [12, 64, 10], "door"), Ok(true));
        assert_eq!(data.add_tag([10, 64, 10], [12, 64, 10], "door"), Ok(false));
        assert_eq!(data.add_tag([10, 64, 10], [12, 64, 10], "bad tag"), Err("invalid tag name"));
        assert_eq!(data.tags_at([10, 64, 10], [12, 64, 10]), &["door".to_string()]);
        assert!(data.remove_tag([10, 64, 10], [12, 64, 10], "door"));
        assert_eq!(data.total_tag_count(), 0);
    }

    #[test]
    fn operation_queue_batching_undo_redo() {
        let mut q = OperationQueue::new(2, 5);
        let p = 42u128;
        let edits = vec![
            BlockEdit { pos: [0, 0, 0], new_block: "minecraft:stone".into(), old_block: None },
            BlockEdit { pos: [1, 0, 0], new_block: "minecraft:stone".into(), old_block: None },
            BlockEdit { pos: [2, 0, 0], new_block: "minecraft:stone".into(), old_block: None },
        ];
        let id = q.enqueue(p, "minecraft:overworld", "shape:line", edits);
        assert_eq!(q.undo(p, Some(id)), Err(UndoRedoError::InProgress));

        let b1 = q.pop_tick_batch();
        assert_eq!(b1.len(), 2);
        for (rid, pl, _, _, e) in b1 {
            q.record_applied(rid, pl, BlockEdit { pos: e.pos, new_block: e.new_block, old_block: Some("minecraft:air".into()) });
        }
        assert_eq!(q.undo(p, Some(id)), Err(UndoRedoError::InProgress));

        let b2 = q.pop_tick_batch();
        assert_eq!(b2.len(), 1);
        for (rid, pl, _, _, e) in b2 {
            q.record_applied(rid, pl, BlockEdit { pos: e.pos, new_block: e.new_block, old_block: Some("minecraft:air".into()) });
        }

        // Now op is done and undoable in reverse order
        assert_eq!(q.undo(p, None), Ok(id));
        assert_eq!(q.undo(p, Some(id)), Err(UndoRedoError::InProgress));
        let undo_batch = q.pop_tick_batch();
        assert_eq!(undo_batch.len(), 2);
        assert_eq!(undo_batch[0].4.pos, [2, 0, 0]);
        assert_eq!(undo_batch[0].4.new_block, "minecraft:air");
        assert!(undo_batch[0].3); // is_history_replay
        let _ = q.pop_tick_batch(); // finish undo
        assert_eq!(q.undo(p, None), Err(UndoRedoError::NotFound));
        assert_eq!(q.redo(p, None), Ok(id));
        let redo_batch = q.pop_tick_batch();
        assert_eq!(redo_batch[0].4.pos, [0, 0, 0]);
        assert_eq!(redo_batch[0].4.new_block, "minecraft:stone");
        let _ = q.pop_tick_batch(); // finish redo
        assert_eq!(q.history(p)[0], (id, "shape:line", true, false, 3));
    }

    #[test]
    fn undo_walks_multiple_ops_and_sbp_rejects_negative_index() {
        let mut q = OperationQueue::new(10, 5);
        let p = 7u128;
        let id1 = q.enqueue(p, "minecraft:overworld", "op1", vec![BlockEdit { pos: [0, 0, 0], new_block: "minecraft:stone".into(), old_block: None }]);
        for (rid, pl, _, _, e) in q.pop_tick_batch() {
            q.record_applied(rid, pl, BlockEdit { pos: e.pos, new_block: e.new_block, old_block: Some("minecraft:air".into()) });
        }
        let id2 = q.enqueue(p, "minecraft:overworld", "op2", vec![BlockEdit { pos: [1, 0, 0], new_block: "minecraft:dirt".into(), old_block: None }]);
        for (rid, pl, _, _, e) in q.pop_tick_batch() {
            q.record_applied(rid, pl, BlockEdit { pos: e.pos, new_block: e.new_block, old_block: Some("minecraft:air".into()) });
        }
        assert_eq!(q.undo(p, None), Ok(id2));
        let _ = q.pop_tick_batch();
        assert_eq!(q.undo(p, None), Ok(id1));
        let _ = q.pop_tick_batch();
        assert_eq!(q.undo(p, None), Err(UndoRedoError::NotFound));
        assert_eq!(q.redo(p, None), Ok(id2));

        let bad_sbp = "NAME bad\nSIZE 1 1 1\nPAL minecraft:air\nBLK 0 0 0 -1\n";
        assert!(BlueprintData::from_sbp(bad_sbp).unwrap_err().contains("negative palette index"));
    }

    #[test]
    fn blueprint_store_evicts_oldest() {
        let mut store = BlueprintStore::new(2);
        store.save("a", BlueprintData::new("a", [1, 1, 1]));
        store.save("b", BlueprintData::new("b", [1, 1, 1]));
        store.save("c", BlueprintData::new("c", [1, 1, 1]));
        assert!(store.get("a").is_none());
        assert!(store.get("b").is_some());
        assert!(store.get("c").is_some());
    }
}
