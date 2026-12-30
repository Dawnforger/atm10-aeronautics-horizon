#[cfg(test)]
#[allow(dead_code)] // Pure rules module exposes the full public API used by the mod crate.
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::{
        self, BlueprintGraph, BlueprintNode, ConditionRow, EditorSession, IoSettings, IoSide,
        LimitEntry, NodeCategory, NodeLayout, NodeSettings, NodeType, PinRole, RfmConfig,
        RoundRobinMode, Severity, TagMode, connect_error, graph_serde, sfml_gen, sfml_import,
    };
    use std::collections::BTreeSet;

    #[test]
    fn mod_id_and_uuid_helpers() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("UPPER"));

        let u1 = rules::deterministic_uuid(1);
        let u2 = rules::deterministic_uuid(2);
        assert_ne!(u1, u2);
        assert_eq!(rules::normalize_uuid(&u1.to_ascii_uppercase()), Some(u1.clone()));
        assert_eq!(rules::normalize_uuid("not-a-uuid"), None);
    }

    #[test]
    fn node_types_pins_and_categories_match_upstream() {
        assert_eq!(NodeType::TimerTrigger.category(), NodeCategory::Trigger);
        assert!(NodeType::TimerTrigger.is_trigger());
        assert_eq!(NodeType::TimerTrigger.pins(), &[PinRole::ExecOut]);
        assert!(!NodeType::RedstoneTrigger.has_pin(PinRole::ExecIn));

        assert_eq!(NodeType::Input.category(), NodeCategory::Io);
        assert_eq!(NodeType::Output.continuation_pin(), PinRole::ExecOut);

        assert_eq!(NodeType::If.category(), NodeCategory::Flow);
        assert_eq!(
            NodeType::If.output_pins(),
            &[PinRole::TrueOut, PinRole::FalseOut, PinRole::AfterOut]
        );
        assert_eq!(NodeType::If.continuation_pin(), PinRole::AfterOut);
        assert!(PinRole::TrueOut.has_label());
        assert!(!PinRole::ExecOut.has_label());

        assert_eq!(NodeType::Comment.category(), NodeCategory::Misc);
        assert_eq!(NodeType::ALL.len(), 7);
    }

    #[test]
    fn graph_connect_enforces_validation_and_replaces_existing_wires() {
        let mut g = BlueprintGraph::new("test");
        let trig = g.add_new_node(NodeType::TimerTrigger, 0.0, 0.0);
        let inp = g.add_new_node(NodeType::Input, 240.0, 0.0);
        let out = g.add_new_node(NodeType::Output, 480.0, 0.0);
        let out2 = g.add_new_node(NodeType::Output, 480.0, 120.0);

        assert_eq!(g.connect("missing", PinRole::ExecOut, &inp), Err(connect_error::NODE_MISSING));
        assert_eq!(g.connect(&inp, PinRole::ExecOut, &inp), Err(connect_error::SELF_CONNECT));
        assert_eq!(g.connect(&inp, PinRole::ExecIn, &out), Err(connect_error::INVALID_SOURCE));
        assert_eq!(g.connect(&inp, PinRole::TrueOut, &out), Err(connect_error::INVALID_SOURCE));
        assert_eq!(g.connect(&inp, PinRole::ExecOut, &trig), Err(connect_error::NO_INPUT_PIN));

        assert!(g.connect(&trig, PinRole::ExecOut, &inp).is_ok());
        assert!(g.connect(&inp, PinRole::ExecOut, &out).is_ok());
        assert_eq!(g.connect(&out, PinRole::ExecOut, &inp), Err(connect_error::CYCLE));

        // Connecting inp -> out2 replaces inp -> out.
        assert!(g.connect(&inp, PinRole::ExecOut, &out2).is_ok());
        assert_eq!(g.edge_from(&inp, PinRole::ExecOut).unwrap().to_node, out2);
        assert!(g.edge_into(&out).is_none());

        // Removing node drops connected edges.
        g.remove_nodes(&[inp.clone()]);
        assert_eq!(g.node_count(), 3);
        assert_eq!(g.edge_count(), 0);
    }

    #[test]
    fn quote_label_handles_identifiers_keywords_and_special_chars() {
        assert_eq!(sfml_gen::quote_label("chests"), "chests");
        assert_eq!(sfml_gen::quote_label("in_1"), "in_1");
        assert_eq!(sfml_gen::quote_label("INPUT"), "\"INPUT\"");
        assert_eq!(sfml_gen::quote_label("from"), "\"from\"");
        assert_eq!(sfml_gen::quote_label("ore chest"), "\"ore chest\"");
        assert_eq!(sfml_gen::quote_label("a\"b\\c"), "\"a\\\"b\\\\c\"");
        assert_eq!(sfml_gen::KEYWORDS.len(), 64);
    }

    #[test]
    fn limit_entry_and_condition_row_format_exact_sfml() {
        let mut lim = LimitEntry::new(64, 16, vec!["minecraft:iron_ingot".into(), "minecraft:gold_ingot".into()]);
        lim.tag_mode = TagMode::With;
        lim.tags = vec!["c:ingots".into(), "minecraft:trim_materials".into()];
        lim.tags_or = true;
        assert_eq!(
            lim.to_sfml(),
            "64 RETAIN 16 minecraft:iron_ingot OR minecraft:gold_ingot WITH (#c:ingots OR #minecraft:trim_materials)"
        );

        let rs = ConditionRow {
            amount: 5,
            comparison: ">=".into(),
            ..ConditionRow::default_redstone()
        };
        assert_eq!(rs.to_sfml(), "REDSTONE >= 5");

        let lbl = ConditionRow {
            set_op: "SOME".into(),
            label: "FROM".into(), // reserved keyword must be quoted
            comparison: ">".into(),
            amount: 10,
            resource: "minecraft:cobblestone".into(),
            ..ConditionRow::default_label()
        };
        assert_eq!(lbl.to_sfml(), "SOME \"FROM\" HAS > 10 minecraft:cobblestone");
    }

    #[test]
    fn sfml_generator_emits_full_program_and_line_owners() {
        let mut g = BlueprintGraph::new("factory \"1\"");
        let trig_id = g.alloc_id();
        g.add_node(BlueprintNode {
            id: trig_id.clone(),
            x: 0.0,
            y: 0.0,
            settings: NodeSettings::Timer {
                amount: 40,
                seconds: false,
                global: true,
                offset: 5,
            },
        });
        let if_id = g.alloc_id();
        g.add_node(BlueprintNode {
            id: if_id.clone(),
            x: 240.0,
            y: 0.0,
            settings: NodeSettings::If {
                condition: String::new(),
                rows: vec![ConditionRow {
                    negate: true,
                    amount: 0,
                    ..ConditionRow::default_redstone()
                }],
                join_or: false,
                use_text: false,
            },
        });
        let in_id = g.alloc_id();
        g.add_node(BlueprintNode {
            id: in_id.clone(),
            x: 480.0,
            y: -110.0,
            settings: NodeSettings::Input(IoSettings {
                labels: vec!["src".into()],
                each: true,
                limits: vec![LimitEntry::new(64, -1, vec!["minecraft:coal".into()])],
                except: vec!["minecraft:dirt".into()],
                round_robin: RoundRobinMode::ByLabel,
                sides: vec![IoSide::Top, IoSide::Bottom],
                slots: "0-5".into(),
                ..IoSettings::default()
            }),
        });
        let out_id = g.alloc_id();
        g.add_node(BlueprintNode {
            id: out_id.clone(),
            x: 480.0,
            y: 110.0,
            settings: NodeSettings::Output(IoSettings {
                labels: vec!["dst".into()],
                empty_slots_only: true,
                each_side: true,
                ..IoSettings::default()
            }),
        });
        let forget_id = g.add_new_node(NodeType::Forget, 720.0, 0.0);

        g.connect(&trig_id, PinRole::ExecOut, &if_id).unwrap();
        g.connect(&if_id, PinRole::TrueOut, &in_id).unwrap();
        g.connect(&if_id, PinRole::FalseOut, &out_id).unwrap();
        g.connect(&if_id, PinRole::AfterOut, &forget_id).unwrap();

        let generated = sfml_gen::generate_detailed(&g);
        let expected = "\
NAME \"factory 1\"

EVERY 40 GLOBAL + 5 TICKS DO
    IF NOT REDSTONE > 0 THEN
        INPUT 64 minecraft:coal EXCEPT minecraft:dirt FROM EACH src ROUND ROBIN BY LABEL TOP, BOTTOM SIDE SLOTS 0-5
    ELSE
        OUTPUT TO EMPTY SLOTS IN dst EACH SIDE
    END
    FORGET
END";
        assert_eq!(generated.text, expected);
        assert_eq!(generated.line_owners.get(&3).map(String::as_str), Some(trig_id.as_str()));
        assert_eq!(generated.line_owners.get(&4).map(String::as_str), Some(if_id.as_str()));
        assert_eq!(generated.line_owners.get(&5).map(String::as_str), Some(in_id.as_str()));
        assert_eq!(generated.line_owners.get(&7).map(String::as_str), Some(out_id.as_str()));
        assert_eq!(generated.line_owners.get(&9).map(String::as_str), Some(forget_id.as_str()));
    }

    #[test]
    fn graph_serde_roundtrip_and_strip() {
        let mut g = BlueprintGraph::new("embedded");
        let t = g.add_new_node(NodeType::RedstoneTrigger, 0.0, 0.0);
        let c = g.add_new_node(NodeType::Comment, 240.0, 0.0);
        g.connect(&t, PinRole::ExecOut, &c).unwrap();

        let sfml = sfml_gen::generate(&g);
        let combined = graph_serde::embed_into_program(&sfml, &g).unwrap();
        assert!(combined.contains(rules::GRAPH_MARKER));
        assert_eq!(graph_serde::strip(&combined), sfml);

        let decoded = graph_serde::extract(&combined).expect("decode embedded graph");
        assert_eq!(decoded.name, g.name);
        assert_eq!(decoded.node_count(), 2);
        assert_eq!(decoded.edge_count(), 1);

        // Legacy Input JSON with flat quantity/retain/resources folds into limits.
        let legacy_json = r#"{
            "type": "INPUT",
            "labels": ["chest"],
            "quantity": 32,
            "retain": 8,
            "resources": ["minecraft:iron_ore"]
        }"#;
        let parsed: NodeSettings = serde_json::from_str(legacy_json).unwrap();
        let io = parsed.as_io().unwrap();
        assert_eq!(io.limits.len(), 1);
        assert_eq!(io.limits[0].quantity, 32);
        assert_eq!(io.limits[0].retain, 8);
        assert_eq!(io.limits[0].resources, vec!["minecraft:iron_ore"]);
    }

    #[test]
    fn sfml_importer_parses_text_program_and_verifies_roundtrip() {
        let src = "\
NAME \"auto_smelt\"
EVERY 20 GLOBAL + 2 TICKS DO
    INPUT 64 minecraft:iron_ore FROM raw_in TOP SIDE SLOTS 0-8
    IF raw_in HAS >= 1 minecraft:iron_ore THEN
        OUTPUT TO EMPTY SLOTS IN furnaces ROUND ROBIN BY BLOCK
    ELSE
        FORGET raw_in
    END
END";
        let res = sfml_import::import_program(src).expect("should import");
        assert_eq!(res.graph.name, "auto_smelt");
        assert_eq!(res.graph.node_count(), 5);
        assert_eq!(res.graph.edge_count(), 4);
        assert!(res.lossless, "notes: {:?}", res.notes);

        // Embedded graph marker bypasses text re-layout and restores exact coordinates.
        let mut exact = res.graph.copy();
        exact.add_new_node(NodeType::Comment, 512.0, 256.0);
        let embedded = graph_serde::embed_into_program(src, &exact).unwrap();
        let restored = sfml_import::import_program(&embedded).unwrap();
        assert!(restored.lossless);
        assert_eq!(restored.graph.node_count(), 6);
    }

    #[test]
    fn layout_geometry_and_validation_rules() {
        let mut g = BlueprintGraph::new("val");
        let fast = g.alloc_id();
        g.add_node(BlueprintNode {
            id: fast.clone(),
            x: 0.0,
            y: 0.0,
            settings: NodeSettings::Timer {
                amount: 10,
                seconds: false,
                global: false,
                offset: 12,
            },
        });
        let unset_in = g.add_new_node(NodeType::Input, 240.0, 0.0);
        g.connect(&fast, PinRole::ExecOut, &unset_in).unwrap();

        let known: BTreeSet<String> = ["chest"].into_iter().map(String::from).collect();
        let diags = rules::validate_graph(&g, Some(&known));
        assert!(diags.iter().any(|d| d.key == "gui.retrofactorymanager.warn_fast_timer"));
        assert!(diags.iter().any(|d| d.key == "gui.retrofactorymanager.offset_warning"));
        assert!(diags.iter().any(|d| d.key == "gui.retrofactorymanager.warn_no_labels"));

        // Energy-only downstream IO suppresses fast-timer warning.
        let mut fe = BlueprintGraph::new("fe");
        let t = fe.alloc_id();
        fe.add_node(BlueprintNode {
            id: t.clone(),
            x: 0.0,
            y: 0.0,
            settings: NodeSettings::Timer {
                amount: 1,
                seconds: false,
                global: false,
                offset: 0,
            },
        });
        let fe_in = fe.alloc_id();
        fe.add_node(BlueprintNode {
            id: fe_in.clone(),
            x: 240.0,
            y: 0.0,
            settings: NodeSettings::Input(IoSettings {
                labels: vec!["battery".into()],
                limits: vec![LimitEntry::new(-1, -1, vec!["fe::".into()])],
                ..IoSettings::default()
            }),
        });
        fe.connect(&t, PinRole::ExecOut, &fe_in).unwrap();
        let fe_diags = rules::validate_graph(&fe, None);
        assert!(
            !fe_diags.iter().any(|d| d.key == "gui.retrofactorymanager.warn_fast_timer"),
            "energy-only IO should suppress fast timer warning: {fe_diags:?}"
        );

        // Invalid slot syntax produces an Error.
        let mut bad_slots = BlueprintGraph::new("slots");
        bad_slots.add_node(BlueprintNode {
            id: "00000000-0000-4000-8000-000000000001".into(),
            x: 0.0,
            y: 0.0,
            settings: NodeSettings::Output(IoSettings {
                labels: vec!["box".into()],
                slots: "9-2".into(),
                ..IoSettings::default()
            }),
        });
        let slot_diags = rules::validate_graph(&bad_slots, None);
        assert!(slot_diags.iter().any(|d| d.severity == Severity::Error));

        // Layout bounds & segment hit distance.
        let node = fe.node(&fe_in).unwrap();
        let layout = NodeLayout::of(node);
        assert!(layout.width >= rules::NODE_MIN_WIDTH && layout.width <= rules::NODE_MAX_WIDTH);
        assert!(layout.contains(node, node.x + 10.0, node.y + 10.0));
        assert!(!layout.contains(node, node.x - 10.0, node.y));
        assert!((rules::distance_to_segment(0.0, 0.0, 10.0, 0.0, 5.0, 3.0) - 3.0).abs() < 1e-6);
    }

    #[test]
    fn editor_session_history_clipboard_zoom_and_config() {
        let mut session = EditorSession::new("ed");
        let n1 = session.add_node_settings(NodeSettings::default_for(NodeType::TimerTrigger), 15.0, 17.0);
        assert_eq!(session.graph.node(&n1).unwrap().x, 16.0);
        assert_eq!(session.graph.node(&n1).unwrap().y, 16.0);

        let n2 = session.add_node_settings(NodeSettings::default_for(NodeType::Comment), 100.0, 16.0);
        assert!(session.graph.connect(&n1, PinRole::ExecOut, &n2).is_ok());
        assert_eq!(session.copy_selection(&[n1.clone(), n2.clone()]), 2);
        let pasted = session.paste_clipboard(32.0, 32.0);
        assert_eq!(pasted.len(), 2);
        assert_eq!(session.graph.node_count(), 4);
        assert_eq!(session.graph.edge_count(), 2);

        // Undo/redo depth works and caps at MAX_HISTORY.
        assert!(session.undo());
        assert_eq!(session.graph.node_count(), 2);
        assert!(session.redo());
        assert_eq!(session.graph.node_count(), 4);
        for _ in 0..80 {
            session.push_undo();
        }
        assert_eq!(session.undo_depth(), rules::MAX_HISTORY);

        // Zoom clamping.
        session.zoom_by(100.0);
        assert_eq!(session.zoom, rules::MAX_ZOOM);
        session.zoom_by(-100.0);
        assert_eq!(session.zoom, rules::MIN_ZOOM);

        // Config editor switching mirrors RFMEditorSwitcher + RFMDefaultEditorHandler.
        let mut cfg = RfmConfig::default();
        assert!(cfg.set_blueprint_as_default_editor);
        assert!(!cfg.apply_default_on_load());
        cfg.select_editor("sfm:v1");
        assert!(!cfg.set_blueprint_as_default_editor);
        assert_eq!(cfg.preferred_editor, "sfm:v1");
        assert!(!cfg.apply_default_on_load());
        cfg.set_blueprint_as_default_editor = true;
        assert!(cfg.apply_default_on_load());
        assert_eq!(cfg.preferred_editor, rules::BLUEPRINT_EDITOR_ID);
    }

    #[test]
    fn graph_preserves_insertion_order_and_validates_edge_pins() {
        let mut g = BlueprintGraph::new("ordered");
        let n1 = g.add_new_node(NodeType::TimerTrigger, 0.0, 0.0);
        let n2 = g.add_new_node(NodeType::Input, 240.0, 0.0);
        let n3 = g.add_new_node(NodeType::Output, 480.0, 0.0);

        // Regression: deterministic_uuid mixes bits, so BTreeMap order != insertion order.
        assert_eq!(g.node_id_at_index(1).as_deref(), Some(n1.as_str()));
        assert_eq!(g.node_id_at_index(2).as_deref(), Some(n2.as_str()));
        assert_eq!(g.node_id_at_index(3).as_deref(), Some(n3.as_str()));
        assert_eq!(g.index_of(&n1), Some(1));
        assert_eq!(g.index_of(&n2), Some(2));
        assert_eq!(g.index_of(&n3), Some(3));
        assert_eq!(g.node_id_at_index(0), None);
        assert_eq!(g.node_id_at_index(4), None);

        g.connect(&n1, PinRole::ExecOut, &n2).unwrap();
        g.connect(&n2, PinRole::ExecOut, &n3).unwrap();
        let sfml = sfml_gen::generate(&g);
        let in_pos = sfml.find("INPUT").unwrap();
        let out_pos = sfml.find("OUTPUT").unwrap();
        assert!(in_pos < out_pos, "INPUT must precede OUTPUT:\n{sfml}");

        // Replacing an existing node preserves its slot in insertion order.
        let mut updated = g.node(&n2).unwrap().clone();
        updated.x = 300.0;
        g.add_node(updated);
        assert_eq!(g.node_count(), 3);
        assert_eq!(g.index_of(&n2), Some(2));

        // Round-trip via JSON preserves insertion order.
        let json = serde_json::to_string(&g).unwrap();
        let decoded: BlueprintGraph = serde_json::from_str(&json).unwrap();
        let order: Vec<&str> = decoded.nodes().map(|n| n.id.as_str()).collect();
        assert_eq!(order, vec![n1.as_str(), n2.as_str(), n3.as_str()]);

        // from_parts drops edges with pins that do not exist on source/target node types.
        let bad_edge = rules::BlueprintEdge {
            from_node: n2.clone(),
            from_pin: PinRole::TrueOut, // Input has no TrueOut pin
            to_node: n3.clone(),
            to_pin: PinRole::ExecIn,
        };
        let bad_to_pin = rules::BlueprintEdge {
            from_node: n2.clone(),
            from_pin: PinRole::ExecOut,
            to_node: n1.clone(), // Timer has no ExecIn pin
            to_pin: PinRole::ExecIn,
        };
        let good_edge = rules::BlueprintEdge {
            from_node: n1.clone(),
            from_pin: PinRole::ExecOut,
            to_node: n2.clone(),
            to_pin: PinRole::ExecIn,
        };
        let filtered = BlueprintGraph::from_parts(
            "f",
            g.nodes().cloned().collect(),
            vec![bad_edge, bad_to_pin, good_edge],
        );
        assert_eq!(filtered.edge_count(), 1);
    }

    #[test]
    fn default_if_node_and_node_summaries_match_upstream() {
        let def_if = NodeSettings::default_for(NodeType::If);
        assert_eq!(
            def_if,
            NodeSettings::If {
                condition: String::new(),
                rows: vec![ConditionRow::default_redstone()],
                join_or: false,
                use_text: false,
            }
        );

        let empty_rows_if = NodeSettings::If {
            condition: String::new(),
            rows: Vec::new(),
            join_or: false,
            use_text: false,
        };
        assert_eq!(rules::summary_lines(&empty_rows_if), vec!["TRUE"]);

        let empty_text_if = NodeSettings::If {
            condition: "   ".into(),
            rows: Vec::new(),
            join_or: false,
            use_text: true,
        };
        assert_eq!(rules::summary_lines(&empty_text_if), vec!["(no condition)"]);

        let io = NodeSettings::Input(IoSettings {
            labels: vec!["src".into()],
            limits: vec![
                LimitEntry::new(
                    64,
                    -1,
                    vec![
                        "minecraft:iron_ore".into(),
                        "minecraft:gold_ore".into(),
                        "minecraft:copper_ore".into(),
                    ],
                ),
                LimitEntry::new(16, -1, vec!["minecraft:coal".into()]),
            ],
            round_robin: RoundRobinMode::ByBlock,
            sides: vec![IoSide::Top],
            slots: "0-5".into(),
            ..IoSettings::default()
        });
        assert_eq!(
            rules::summary_lines(&io),
            vec![
                "From: src",
                "64 minecraft:iron_ore +2 more",
                "16 minecraft:coal",
                "Round robin: By block",
                "Top side",
                "Slots 0-5",
            ]
        );
    }

    #[test]
    fn sfml_importer_handles_unparen_tags_complex_expressions_and_keywords() {
        // Unparenthesized WITH tag must not swallow FROM <label>.
        let simple_tag = "\
NAME \"tags\"
EVERY 20 TICKS DO
    INPUT 64 WITH #c:ores FROM quarry
    OUTPUT TO smelter
END";
        let res = sfml_import::import_program(simple_tag).unwrap();
        assert_eq!(res.graph.node_count(), 3);
        let inp = res.graph.node_id_at_index(2).unwrap();
        let io = res.graph.node(&inp).unwrap().settings.as_io().unwrap();
        assert_eq!(io.labels, vec!["quarry"]);
        assert_eq!(io.limits.len(), 1);
        assert_eq!(io.limits[0].tag_mode, TagMode::With);
        assert_eq!(io.limits[0].tags, vec!["c:ores"]);

        // Complex nested WITH tag tree is consumed cleanly, noted, and dropped.
        let complex_tag = "\
EVERY 20 TICKS DO
    INPUT 64 WITH ((#c:ores AND #c:raw_materials) OR #c:ingots) FROM inbox
    OUTPUT TO vault
END";
        let res = sfml_import::import_program(complex_tag).unwrap();
        assert!(!res.lossless);
        assert!(res.notes.iter().any(|n| n.contains("WITH")));
        let inp = res.graph.node_id_at_index(2).unwrap();
        let io = res.graph.node(&inp).unwrap().settings.as_io().unwrap();
        assert_eq!(io.labels, vec!["inbox"]);
        assert!(io.limits[0].tags.is_empty());

        // Parenthesized boolean expression stays in text mode.
        let paren_if = "\
EVERY REDSTONE PULSE DO
    IF (REDSTONE > 0 AND \"INPUT\" HAS >= 1 minecraft:iron_ingot) OR \"TOP\" HAS > 5 THEN
        OUTPUT TO \"END\"
    END
END";
        let res = sfml_import::import_program(paren_if).unwrap();
        assert_eq!(res.graph.node_count(), 3);
        let if_id = res.graph.node_id_at_index(2).unwrap();
        match &res.graph.node(&if_id).unwrap().settings {
            NodeSettings::If { use_text, condition, .. } => {
                assert!(*use_text);
                assert!(condition.contains("REDSTONE"));
            }
            other => panic!("expected If node, got {other:?}"),
        }
        let out_id = res.graph.node_id_at_index(3).unwrap();
        assert_eq!(res.graph.node(&out_id).unwrap().settings.as_io().unwrap().labels, vec!["END"]);

        // Multiple labels on FORGET, SECONDS timer, and EXCEPT clause.
        let full = "\
NAME \"misc\"
EVERY 5 SECONDS DO
    INPUT 32 minecraft:coal EXCEPT minecraft:charcoal FROM fuel
    FORGET fuel, ash
END";
        let res = sfml_import::import_program(full).unwrap();
        assert!(res.lossless, "notes: {:?}", res.notes);
        let t = res.graph.node_id_at_index(1).unwrap();
        assert_eq!(
            res.graph.node(&t).unwrap().settings,
            NodeSettings::Timer {
                amount: 5,
                seconds: true,
                global: false,
                offset: 0,
            }
        );
        let f = res.graph.node_id_at_index(3).unwrap();
        assert_eq!(
            res.graph.node(&f).unwrap().settings,
            NodeSettings::Forget {
                labels: vec!["fuel".into(), "ash".into()],
            }
        );
    }

    #[test]
    fn graph_serde_handles_invalid_and_crlf_payloads_and_slot_edge_cases() {
        assert!(graph_serde::extract("-- rfm:graph:v1 not-valid-base64!!!").is_none());
        assert!(graph_serde::extract("-- rfm:graph:v1 ").is_none());
        assert!(graph_serde::extract("NAME \"plain\"").is_none());

        let mut g = BlueprintGraph::new("crlf");
        g.add_new_node(NodeType::RedstoneTrigger, 0.0, 0.0);
        let line = graph_serde::embed(&g).unwrap();
        let with_crlf = format!("NAME \"crlf\"\r\n{line}\r\n");
        let extracted = graph_serde::extract(&with_crlf).unwrap();
        assert_eq!(extracted.name, "crlf");
        assert_eq!(extracted.node_count(), 1);

        assert!(rules::is_valid_slot_spec("0"));
        assert!(rules::is_valid_slot_spec("0-5, 8, 10-12"));
        assert!(!rules::is_valid_slot_spec(""));
        assert!(!rules::is_valid_slot_spec("0-"));
        assert!(!rules::is_valid_slot_spec("-5"));
        assert!(!rules::is_valid_slot_spec("9-2"));
        assert!(!rules::is_valid_slot_spec("0-2-4"));
        assert!(!rules::is_valid_slot_spec("abc"));
    }
}
