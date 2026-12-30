#[cfg(test)]
#[path = "../../../mod/src/snbt.rs"]
mod snbt;

#[cfg(test)]
#[allow(dead_code)] // logic test crate compiles rules.rs as a private module outside ftbquests
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
mod tests {
    use super::rules::*;
    use super::snbt;

    #[test]
    fn mod_id_and_hex_code_strings() {
        assert!(is_valid_id(MOD_ID));
        assert!(!is_valid_id(""));
        assert!(!is_valid_id("UPPER"));

        assert_eq!(format_code_string(1), "0000000000000001");
        assert_eq!(format_code_string(0x3001), "0000000000003001");
        assert_eq!(parse_code_string("0000000000003001"), Some(0x3001));
        assert_eq!(parse_code_string("#3001"), Some(0x3001));
        assert_eq!(parse_code_string("1"), Some(1));
        assert_eq!(parse_code_string(""), None);
        assert_eq!(parse_code_string("zzzz"), None);
        assert_eq!(parse_code_string("12345678901234567"), None);
    }

    #[test]
    fn block_and_item_registry_counts_match_jar() {
        assert_eq!(BLOCK_IDS.len(), 9);
        assert_eq!(STANDALONE_ITEM_IDS.len(), 5);
        for id in BLOCK_IDS.iter().chain(STANDALONE_ITEM_IDS.iter()) {
            assert!(is_valid_id(id), "invalid id: {id}");
            assert!(id.starts_with("ftbquests:"));
        }
    }

    #[test]
    fn default_starter_structure_and_progression() {
        let file = QuestFile::default_starter();
        assert_eq!(file.chapters.len(), 2);
        assert_eq!(file.quests.len(), 8);
        assert_eq!(file.tasks.len(), 8);
        assert_eq!(file.rewards.len(), 9);
        assert_eq!(file.reward_tables.len(), 2);

        let mut team = TeamData::default();
        // Dependent quest 0x3002 is locked until 0x3001 completes
        assert!(team.can_start_quest(&file, 0x3001));
        assert!(!team.can_start_quest(&file, 0x3002));
        let u = team.set_task_progress(&file, 0x4002, 4, 1);
        assert!(u.completed_quests.is_empty());

        // Completing 0x3001 unlocks 0x3002 and 0x3004
        let u = team.set_task_progress(&file, 0x4001, 1, 10);
        assert_eq!(u.completed_tasks, vec![0x4001]);
        assert_eq!(u.completed_quests, vec![0x3001]);
        assert!(team.can_start_quest(&file, 0x3002));
        assert!(team.can_start_quest(&file, 0x3004));
        assert!(!team.can_start_quest(&file, 0x3003));

        // Partial item progress stays incomplete
        let u = team.set_task_progress(&file, 0x4002, 2, 12);
        assert!(u.completed_quests.is_empty());
        assert_eq!(team.task_progress(0x4002), 2);
        let u = team.set_task_progress(&file, 0x4002, 4, 13);
        assert_eq!(u.completed_quests, vec![0x3002]);
        assert!(team.can_start_quest(&file, 0x3003));
    }

    #[test]
    fn dependency_requirements_and_min_required() {
        let mut file = QuestFile::default();
        file.add_quest(
            Quest {
                id: 10,
                chapter_id: 1,
                title: "A".into(),
                subtitle: String::new(),
                x: 0,
                y: 0,
                dependencies: vec![],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![100],
                rewards: vec![],
            },
            vec![Task { id: 100, quest_id: 10, title: "t".into(), kind: TaskKind::Checkmark, optional: false }],
            vec![],
        );
        file.add_quest(
            Quest {
                id: 20,
                chapter_id: 1,
                title: "B".into(),
                subtitle: String::new(),
                x: 0,
                y: 0,
                dependencies: vec![],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![200],
                rewards: vec![],
            },
            vec![Task { id: 200, quest_id: 20, title: "t".into(), kind: TaskKind::Checkmark, optional: false }],
            vec![],
        );
        file.add_quest(
            Quest {
                id: 30,
                chapter_id: 1,
                title: "OneOf".into(),
                subtitle: String::new(),
                x: 0,
                y: 0,
                dependencies: vec![10, 20],
                dependency_requirement: DependencyRequirement::OneCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![300],
                rewards: vec![],
            },
            vec![Task { id: 300, quest_id: 30, title: "t".into(), kind: TaskKind::Checkmark, optional: false }],
            vec![],
        );
        file.add_quest(
            Quest {
                id: 40,
                chapter_id: 1,
                title: "MinTwo".into(),
                subtitle: String::new(),
                x: 0,
                y: 0,
                dependencies: vec![10, 20],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 2,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![400],
                rewards: vec![],
            },
            vec![Task { id: 400, quest_id: 40, title: "t".into(), kind: TaskKind::Checkmark, optional: false }],
            vec![],
        );

        let mut team = TeamData::default();
        assert!(!team.can_start_quest(&file, 30));
        assert!(!team.can_start_quest(&file, 40));

        team.set_task_progress(&file, 100, 1, 1);
        assert!(team.can_start_quest(&file, 30));
        assert!(!team.can_start_quest(&file, 40));

        team.set_task_progress(&file, 200, 1, 2);
        assert!(team.can_start_quest(&file, 40));
    }

    #[test]
    fn repeatable_cooldown_and_auto_claim_rewards() {
        let file = QuestFile::default_starter();
        let mut team = TeamData::default();

        // Repeatable quest 0x3006 (5 zombies, 60s cooldown)
        for i in 1..=5 {
            team.add_task_progress(&file, 0x4006, 1, 100 + i);
        }
        assert!(team.is_completed(0x3006));
        assert!(!team.can_repeat_quest(&file, 0x3006, 150));
        assert!(team.can_repeat_quest(&file, 0x3006, 165));

        // Auto-claim reward on 0x3008 (Quarry Worker)
        let u = team.set_task_progress(&file, 0x4008, 16, 200);
        assert_eq!(u.completed_quests, vec![0x3008]);
        assert_eq!(u.auto_claim_rewards, vec![0x5009]);

        // Blocked rewards prevent claiming
        team.rewards_blocked = true;
        assert!(!team.claim_reward(&file, 0x5009, 1, 201));
        assert!(team.claimable_rewards(&file, 1, true).is_empty());
        team.rewards_blocked = false;
        assert!(team.claim_reward(&file, 0x5009, 1, 202));
        assert!(!team.claim_reward(&file, 0x5009, 1, 203));
    }

    #[test]
    fn locked_flag_blocks_progress_and_reset_clears_state() {
        let file = QuestFile::default_starter();
        let mut team = TeamData::default();
        team.locked = true;
        assert!(!team.can_start_quest(&file, 0x3001));
        assert!(team.set_task_progress(&file, 0x4001, 1, 1).completed_tasks.is_empty());

        team.locked = false;
        team.force_complete(&file, ROOT_FILE_ID, 5);
        assert_eq!(
            team.completed.len(),
            file.chapters.len() + file.quests.len() + file.tasks.len()
        );
        assert!(team.is_completed(0x2001));
        assert!(team.is_completed(0x2002));

        team.reset_progress(&file, 0x3001);
        assert!(!team.is_completed(0x3001));
        assert!(!team.is_completed(0x2001));
        assert!(team.is_completed(0x3002));
        assert!(team.is_completed(0x2002));

        team.reset_progress(&file, ROOT_FILE_ID);
        assert!(team.completed.is_empty());
        assert!(team.task_progress.is_empty());
    }

    #[test]
    fn reward_table_deterministic_rolling_and_empty_cleanup() {
        let mut file = QuestFile::default_starter();
        let table = file.reward_tables.get(&0x9001).unwrap();
        assert_eq!(table.total_weight(), 120);
        let r1 = table.roll(12345);
        let r2 = table.roll(12345);
        assert_eq!(r1, r2);
        assert_eq!(r1.len(), 1);

        let table2 = file.reward_tables.get(&0x9002).unwrap();
        assert_eq!(table2.total_weight(), 105);
        assert_eq!(table2.roll(99), table2.roll(99));

        assert!(file.find_crate_table("starter").is_some());
        assert!(file.find_crate_table("0000000000009002").is_some());
        assert!(file.find_crate_table("missing").is_none());

        file.reward_tables.insert(
            0x9999,
            RewardTable {
                id: 0x9999,
                title: "Empty".into(),
                empty_weight: 0,
                loot_size: 1,
                rewards: vec![],
                loot_crate: None,
            },
        );
        assert_eq!(file.delete_empty_reward_tables(), 1);
        assert_eq!(file.delete_empty_reward_tables(), 0);
    }

    #[test]
    fn barriers_detector_opener_and_task_screen_geometry() {
        let file = QuestFile::default_starter();
        let mut team = TeamData::default();
        assert!(!team.is_quest_barrier_open("0000000000003001"));
        team.set_task_progress(&file, 0x4001, 1, 1);
        assert!(team.is_quest_barrier_open("0000000000003001"));

        assert!(!team.is_stage_barrier_open("boss_dead"));
        team.stages.insert("boss_dead".into());
        assert!(team.is_stage_barrier_open("boss_dead"));

        assert!(is_in_detector_radius([0, 64, 0], [8.5, 64.5, -7.5], 8));
        assert!(!is_in_detector_radius([0, 64, 0], [10.0, 64.5, 0.0], 8));

        assert!(is_in_location_box("minecraft:overworld", [1.0, 65.0, 2.0], "minecraft:overworld", [0, 64, 0], [4, 4, 4]));
        assert!(!is_in_location_box("minecraft:the_nether", [1.0, 65.0, 2.0], "minecraft:overworld", [0, 64, 0], [4, 4, 4]));

        let mut buf = LootCrateOpenerBuffer::default();
        for i in 0..LOOT_CRATE_OPENER_MAX_ITEM_TYPES {
            assert!(buf.insert(&format!("minecraft:item_{i}"), 1));
        }
        assert!(!buf.insert("minecraft:overflow", 1));
        assert!(buf.insert("minecraft:item_0", 4));
        assert_eq!(buf.total_count(), (LOOT_CRATE_OPENER_MAX_ITEM_TYPES + 4) as u64);
        assert_eq!(buf.pop_first(3), Some(("minecraft:item_0".into(), 3)));

        assert_eq!(task_screen_size("ftbquests:screen_1"), Some(1));
        assert_eq!(task_screen_size("ftbquests:screen_3"), Some(3));
        assert_eq!(task_screen_size("ftbquests:screen_5"), Some(5));
        assert_eq!(task_screen_size("ftbquests:screen_7"), Some(7));
        assert_eq!(task_screen_size("minecraft:stone"), None);
        assert_eq!(task_screen_aux_offsets(1, Facing::North).len(), 0);
        assert_eq!(task_screen_aux_offsets(3, Facing::North).len(), 8);
        assert_eq!(task_screen_aux_offsets(5, Facing::East).len(), 24);
        assert_eq!(task_screen_aux_offsets(7, Facing::South).len(), 48);
    }

    #[test]
    fn snbt_parser_and_chapter_table_loader() {
        let chapter_snbt = r#"
        {
            # FTB Quests comment
            id: "000000000000A001"
            group: "0000000000000100"
            title: "Custom SNBT Chapter"
            order_index: 2
            icon: { id: "minecraft:compass" }
            quests: [
                {
                    id: "000000000000B001"
                    title: "Find Diamond"
                    x: 1.5d
                    y: -2.0d
                    dependencies: ["0000000000003001"]
                    tasks: [
                        {
                            id: "000000000000C001"
                            type: "item"
                            item: "minecraft:diamond"
                            count: 3L
                        }
                    ]
                    rewards: [
                        {
                            id: "000000000000D001"
                            type: "xp_levels"
                            xp_levels: 5
                            auto: "enabled"
                        }
                    ]
                }
            ]
        }
        "#;
        let table_snbt = r#"
        {
            id: "000000000000E001"
            title: "Custom Crate"
            loot_size: 2
            empty_weight: 0
            rewards: [
                { item: "minecraft:apple", count: 3, weight: 10 },
                { item: "minecraft:gold_ingot", count: 2, weight: 5 },
            ]
            loot_crate: {
                string_id: "custom_crate"
                item_name: "Custom Crate"
                color: 65280
                drops: { passive: 0, monster: 10, boss: 50 }
            }
        }
        "#;
        let mut file = QuestFile::default_starter();
        let cid = file.load_chapter_snbt(chapter_snbt).expect("parse chapter");
        let tid = file.load_reward_table_snbt(table_snbt).expect("parse table");
        assert_eq!(cid, 0xA001);
        assert_eq!(tid, 0xE001);
        assert_eq!(file.chapters[&cid].title, "Custom SNBT Chapter");
        assert_eq!(file.tasks[&0xC001].kind.max_progress(), 3);
        assert!(file.find_crate_table("custom_crate").is_some());

        let arr = snbt::parse("{ ints: [I; 1, 2, 3], bytes: [B; 1b, 2b], flag: true }").unwrap();
        assert_eq!(arr.get_bool("flag"), Some(true));
        assert!(matches!(arr.get("ints"), Some(snbt::SnbtValue::IntArray(v)) if v == &[1, 2, 3]));
        assert!(matches!(arr.get("bytes"), Some(snbt::SnbtValue::ByteArray(v)) if v == &[1, 2]));
    }

    #[test]
    fn snbt_modern_item_compounds_location_triples_stat_and_custom() {
        let chapter_snbt = r#"
        {
            id: "000000000000A100"
            title: "Modern SNBT"
            quests: [
                {
                    id: "000000000000B100"
                    title: "Compound Fields"
                    tasks: [
                        {
                            id: "000000000000C101"
                            type: "item"
                            item: { id: "minecraft:emerald", count: 7 }
                        },
                        {
                            id: "000000000000C102"
                            type: "location"
                            dimension: "minecraft:the_end"
                            position: [I; 10, 72, -20]
                            size: [I; 12, 6, 14]
                        },
                        {
                            id: "000000000000C103"
                            type: "stat"
                            stat_type: "minecraft:mined"
                            stat: "minecraft:obsidian"
                            value: 4
                        },
                        {
                            id: "000000000000C104"
                            type: "custom"
                            custom_id: "modpack:boss_trial"
                            value: 3
                        }
                    ]
                    rewards: [
                        {
                            id: "000000000000D101"
                            type: "item"
                            item: { id: "minecraft:golden_carrot", count: 5 }
                        },
                        {
                            id: "000000000000D102"
                            type: "loot"
                            table_id: 37377
                        }
                    ]
                }
            ]
        }
        "#;
        let table_snbt = r#"
        {
            id: "000000000000E100"
            title: "Modern Table"
            rewards: [
                { item: { id: "minecraft:copper_ingot", count: 9 }, weight: 12.5f }
            ]
        }
        "#;
        let mut file = QuestFile::default();
        file.load_chapter_snbt(chapter_snbt).expect("chapter");
        file.load_reward_table_snbt(table_snbt).expect("table");

        assert_eq!(
            file.tasks[&0xC101].kind,
            TaskKind::Item {
                item: "minecraft:emerald".into(),
                count: 7,
                consume_items: false,
            }
        );
        assert_eq!(
            file.tasks[&0xC102].kind,
            TaskKind::Location {
                dimension: "minecraft:the_end".into(),
                x: 10,
                y: 72,
                z: -20,
                w: 12,
                h: 6,
                d: 14,
            }
        );
        assert_eq!(
            file.tasks[&0xC103].kind,
            TaskKind::Stat {
                stat_type: "minecraft:mined".into(),
                stat: "minecraft:obsidian".into(),
                value: 4,
            }
        );
        assert_eq!(
            file.tasks[&0xC104].kind,
            TaskKind::Custom {
                id: "modpack:boss_trial".into(),
                max_progress: 3,
            }
        );
        assert_eq!(
            file.rewards[&0xD101].kind,
            RewardKind::Item {
                item: "minecraft:golden_carrot".into(),
                count: 5,
            }
        );
        assert_eq!(file.rewards[&0xD102].kind, RewardKind::Loot { table_id: 37377 });
        assert_eq!(file.reward_tables[&0xE100].rewards[0].count, 9);
        assert_eq!(file.reward_tables[&0xE100].rewards[0].weight, 13);
    }

    #[test]
    fn single_task_force_complete_respects_other_required_tasks_and_gamestage_advances() {
        let mut file = QuestFile::default();
        file.chapters.insert(
            10,
            Chapter {
                id: 10,
                group_id: 0,
                title: "Multi".into(),
                icon: "ftbquests:book".into(),
                order_index: 0,
                quests: vec![20],
            },
        );
        file.add_quest(
            Quest {
                id: 20,
                chapter_id: 10,
                title: "Two Tasks".into(),
                subtitle: String::new(),
                x: 0,
                y: 0,
                dependencies: vec![],
                dependency_requirement: DependencyRequirement::AllCompleted,
                min_required_dependencies: 0,
                optional: false,
                repeatable: false,
                repeat_cooldown_secs: 0,
                hide_until_deps_complete: false,
                tasks: vec![30, 31],
                rewards: vec![],
            },
            vec![
                Task {
                    id: 30,
                    quest_id: 20,
                    title: "A".into(),
                    kind: TaskKind::Checkmark,
                    optional: false,
                },
                Task {
                    id: 31,
                    quest_id: 20,
                    title: "B".into(),
                    kind: TaskKind::GameStage { stage: "act_two".into() },
                    optional: false,
                },
            ],
            vec![],
        );

        let mut team = TeamData::default();
        team.force_complete(&file, 30, 1);
        assert!(team.is_completed(30));
        assert!(!team.is_completed(20));
        assert!(!team.is_completed(10));

        let u = team.check_game_stage(&file, "act_two", 2);
        assert_eq!(u.completed_quests, vec![20]);
        assert!(team.is_completed(20));
        assert!(team.is_completed(10));

        team.reset_progress(&file, 31);
        assert!(!team.is_completed(31));
        assert!(!team.is_completed(10));
    }
}
