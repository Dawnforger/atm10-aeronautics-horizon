#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/rules.rs"]
mod rules;

#[cfg(test)]
#[allow(dead_code)]
#[path = "../../../mod/src/js.rs"]
mod js;

#[cfg(test)]
mod tests {
    use super::js::{JsValue, eval_member, eval_script, run_test_script};
    use super::rules::{
        self, DEFAULT_STATEMENT_LIMIT, MAX_LOG_LINES, NO_DISK, SandboxConfig, ScriptBinding,
        ScriptLogBuffer, ScriptingData, ScriptingNetwork, TokenKind,
    };

    #[test]
    fn ids_and_member_names_validated() {
        assert!(rules::is_valid_id(rules::MOD_ID));
        assert!(rules::is_valid_id(rules::BLOCK_MENDESITE));
        assert!(rules::is_valid_id(rules::BLOCK_SCRIPTING_DRIVE));
        assert!(rules::is_valid_id(rules::ITEM_SCRIPTING_DISK));
        assert!(!rules::is_valid_id(""));
        assert!(!rules::is_valid_id("UpperCase"));

        // ContainerTerminalScripting.VALID_MEMBER_NAME = [0-9a-zA-Z_]+
        assert!(rules::is_valid_member_name("myVar"));
        assert!(rules::is_valid_member_name("filter_chest_1"));
        assert!(rules::is_valid_member_name("_private"));
        assert!(!rules::is_valid_member_name(""));
        assert!(!rules::is_valid_member_name("bad-name"));
        assert!(!rules::is_valid_member_name("a.b"));
        assert!(!rules::is_valid_member_name("foo bar"));
    }

    #[test]
    fn script_path_validation_and_generation() {
        assert!(rules::is_valid_script_path("script0.js"));
        assert!(rules::is_valid_script_path("filters/items.mjs"));
        assert!(rules::is_valid_script_path("lib.cjs"));
        assert!(!rules::is_valid_script_path(""));
        assert!(!rules::is_valid_script_path("../escape.js"));
        assert!(!rules::is_valid_script_path("/abs.js"));
        assert!(!rules::is_valid_script_path("a\\b.js"));
        assert!(!rules::is_valid_script_path("notes.txt"));
        assert!(!rules::is_valid_script_path("dir/./script.js"));

        assert_eq!(rules::next_new_script_path([]), "script0.js");
        assert_eq!(
            rules::next_new_script_path(["script0.js", "script1.js"]),
            "script2.js"
        );
        assert_eq!(
            rules::next_new_script_path(["script0.js", "script2.js"]),
            "script1.js"
        );
    }

    #[test]
    fn sandbox_config_matches_general_config_defaults() {
        let cfg = SandboxConfig::default();
        assert!(!cfg.allow_create_process);
        assert!(!cfg.allow_create_thread);
        assert!(!cfg.allow_io);
        assert!(!cfg.allow_host_class_loading);
        assert!(!cfg.allow_environment);
        assert!(!cfg.allow_native);
        assert!(!cfg.allow_host_public_access);
        assert!(cfg.allow_host_array_access);
        assert!(cfg.allow_host_list_access);
        assert!(cfg.allow_host_map_access);
        assert_eq!(cfg.statement_limit, 16_384);
        assert_eq!(cfg.max_log_lines, 2_096);
    }

    #[test]
    fn log_buffer_enforces_max_lines() {
        let mut buf = ScriptLogBuffer::new(3);
        buf.push("l1");
        buf.push("l2");
        buf.push("l3");
        buf.push("l4");
        assert_eq!(buf.lines(), &["l2", "l3", "l4"]);
        assert_eq!(buf.to_text(), "l2\nl3\nl4");

        let mut full = ScriptLogBuffer::default();
        for i in 0..(MAX_LOG_LINES + 50) {
            full.push(format!("line {i}"));
        }
        assert_eq!(full.len(), MAX_LOG_LINES);
        assert_eq!(full.lines().first().unwrap(), "line 50");
    }

    #[test]
    fn scripting_data_disk_lifecycle_and_dirty_tracking() {
        let mut data = ScriptingData::new(10);
        let d0 = data.generate_disk_id();
        let d1 = data.generate_disk_id();
        assert_eq!(d0, 0);
        assert_eq!(d1, 1);

        let p0 = data.create_new_script(d0, None).unwrap();
        assert_eq!(p0, "script0.js");
        data.set_script(d0, &p0, "const myVar = 123;").unwrap();
        assert_eq!(data.get_script(d0, "script0.js"), Some("const myVar = 123;"));
        assert_eq!(data.disk_bytes(d0), "const myVar = 123;".len());
        assert_eq!(data.drain_dirty(), vec![(0, "script0.js".to_string())]);

        assert!(data.create_new_script(d0, Some("script0.js")).is_err());
        assert!(data.set_script(NO_DISK, "bad.js", "").is_err());
        assert!(data.set_script(d0, "../bad.js", "").is_err());

        data.append_stdout(d0, "script0.js", vec!["hello".to_string()]);
        assert_eq!(data.stdout(d0, "script0.js"), &["hello"]);

        assert!(data.delete_script(d0, "script0.js"));
        assert_eq!(data.get_script(d0, "script0.js"), None);
        assert_eq!(data.drain_deleted(), vec![(0, "script0.js".to_string())]);
        assert!(data.stdout(d0, "script0.js").is_empty());
    }

    #[test]
    fn scripting_network_refcounts_duplicate_disks() {
        let mut net = ScriptingNetwork::new();
        net.set_drive_disk("minecraft:overworld", [0, 64, 0], 5);
        net.set_drive_disk("minecraft:overworld", [1, 64, 0], 5);
        net.set_drive_disk("minecraft:overworld", [2, 64, 0], 7);
        assert_eq!(net.drive_count(), 3);
        assert_eq!(net.available_disks(), vec![5, 7]);

        net.remove_drive("minecraft:overworld", [0, 64, 0]);
        assert!(net.has_disk(5), "disk 5 still exposed by second drive");

        net.remove_drive("minecraft:overworld", [1, 64, 0]);
        assert!(!net.has_disk(5));
        assert_eq!(net.available_disks(), vec![7]);
    }

    #[test]
    fn binding_validation_and_tooltips() {
        let b = ScriptBinding::new(2, "filters/chest.js", "filterItem").unwrap();
        assert_eq!(
            b.tooltip_lines(),
            [
                "Disk ID: 2".to_string(),
                "Script Path: filters/chest.js".to_string(),
                "Member: filterItem".to_string(),
            ]
        );
        assert!(ScriptBinding::new(-1, "a.js", "x").is_err());
        assert!(ScriptBinding::new(0, "a.txt", "x").is_err());
        assert!(ScriptBinding::new(0, "a.js", "bad-name").is_err());
    }

    #[test]
    fn syntax_highlighter_classifies_tokens() {
        let spans = rules::markup_line("const x = true; // comment");
        assert!(spans.contains(&(TokenKind::Keyword, "const".to_string())));
        assert!(spans.contains(&(TokenKind::Constant, "true".to_string())));
        assert!(spans.contains(&(TokenKind::Symbol, "=".to_string())));
        assert!(spans.contains(&(TokenKind::Symbol, ";".to_string())));
        assert!(spans.contains(&(TokenKind::Comment, "// comment".to_string())));
    }

    #[test]
    fn typings_generator_declares_core_api() {
        let dts = rules::generate_typescript_typings();
        assert!(dts.contains("declare const idContext"));
        assert!(dts.contains("itemstackStackable"));
        assert!(dts.contains("declare interface IdItemStack"));
        assert!(dts.contains("declare const console"));
    }

    #[test]
    fn disk_tooltip_formatting() {
        assert!(rules::format_disk_tooltip(NO_DISK, None).is_empty());
        assert_eq!(rules::format_disk_tooltip(4, None), vec!["ID: 4"]);
        assert_eq!(rules::format_disk_tooltip(4, Some(128)), vec!["ID: 4", "Bytes: 128"]);
    }

    #[test]
    fn js_constants_and_arithmetic() {
        let out = eval_script("const a = 10; let b = a * 3 + 2; b;", DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Int(32));

        let out = eval_script("10 / 4", DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Float(2.5));

        let out = eval_script("'hello' + ' ' + 'world'", DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Str("hello world".to_string()));
    }

    #[test]
    fn js_functions_arrows_and_array_pipelines() {
        let src = r#"
            function sumEvenDoubled(nums) {
                return nums
                    .filter(n => n % 2 === 0)
                    .map(n => n * 2)
                    .reduce((acc, v) => acc + v, 0);
            }
        "#;
        let out = eval_member(
            src,
            "sumEvenDoubled",
            vec![JsValue::Array(vec![
                JsValue::Int(1),
                JsValue::Int(2),
                JsValue::Int(3),
                JsValue::Int(4),
                JsValue::Int(6),
            ])],
            DEFAULT_STATEMENT_LIMIT,
        )
        .unwrap();
        assert_eq!(out.value, JsValue::Int(24));
    }

    #[test]
    fn js_loops_and_conditionals() {
        let src = r#"
            function fact(n) {
                let res = 1;
                for (let i = 2; i <= n; i++) {
                    res *= i;
                }
                return res;
            }
        "#;
        let out = eval_member(src, "fact", vec![JsValue::Int(6)], DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Int(720));
    }

    #[test]
    fn js_statement_limit_blocks_infinite_loops() {
        let err = eval_script("while (true) {}", 256).unwrap_err();
        assert!(err.message.contains("Statement limit exceeded"), "got: {}", err.message);
    }

    #[test]
    fn js_id_context_ops_and_item_methods() {
        let src = r#"
            function filterItem(item) {
                return item.isStackable() && item.stacksize() >= 16 && item.mod() === 'minecraft';
            }
        "#;
        let stack_ok = JsValue::item_stack("minecraft:iron_ingot", 32, 64, false, false, "metal");
        let stack_small = JsValue::item_stack("minecraft:iron_ingot", 4, 64, false, false, "metal");
        let stack_sword = JsValue::item_stack("minecraft:diamond_sword", 1, 1, true, false, "metal");

        assert_eq!(
            eval_member(src, "filterItem", vec![stack_ok], DEFAULT_STATEMENT_LIMIT).unwrap().value,
            JsValue::Bool(true)
        );
        assert_eq!(
            eval_member(src, "filterItem", vec![stack_small], DEFAULT_STATEMENT_LIMIT).unwrap().value,
            JsValue::Bool(false)
        );
        assert_eq!(
            eval_member(src, "filterItem", vec![stack_sword], DEFAULT_STATEMENT_LIMIT).unwrap().value,
            JsValue::Bool(false)
        );

        let out = eval_script("idContext.ops.logicalNot(idContext.ops.relationalLt(10, 5))", DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Bool(true));
    }

    #[test]
    fn js_command_test_script_matches_upstream() {
        let out = run_test_script(DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Int(10));
        assert!(out.stdout.iter().any(|l| l.contains("Args: 10true[10,true][1,2,3]")));
        assert!(out.stdout.iter().any(|l| l == "object"));
        assert!(out.stdout.iter().any(|l| l == "true"));
        assert!(out.stdout.iter().any(|l| l == "grass"));
    }

    #[test]
    fn js_console_error_captured_separately() {
        let out = eval_script("console.log('ok'); console.error('warn'); 1;", DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.stdout, vec!["ok"]);
        assert_eq!(out.stderr, vec!["warn"]);
        assert_eq!(out.value, JsValue::Int(1));
    }

    #[test]
    fn js_json_stringify_and_math() {
        let out = eval_script("JSON.stringify({a: 1, b: [true, 'x']})", DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Str("{\"a\":1,\"b\":[true,\"x\"]}".to_string()));

        let out = eval_script("Math.max(3, 9, 4) + Math.floor(2.9)", DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Float(11.0));
    }

    #[test]
    fn horizontal_facing_from_yaw_matches_mc() {
        assert_eq!(rules::horizontal_facing_from_yaw(0.0), "south");
        assert_eq!(rules::horizontal_facing_from_yaw(44.9), "south");
        assert_eq!(rules::horizontal_facing_from_yaw(315.0), "south");
        assert_eq!(rules::horizontal_facing_from_yaw(90.0), "west");
        assert_eq!(rules::horizontal_facing_from_yaw(180.0), "north");
        assert_eq!(rules::horizontal_facing_from_yaw(-180.0), "north");
        assert_eq!(rules::horizontal_facing_from_yaw(270.0), "east");
        assert_eq!(rules::horizontal_facing_from_yaw(-90.0), "east");
    }

    #[test]
    fn split_eval_args_respects_quotes_and_brackets() {
        assert_eq!(
            rules::split_eval_args("[1, 2, 3] \"hello world\" 42"),
            vec!["[1, 2, 3]", "\"hello world\"", "42"]
        );
        assert_eq!(rules::split_eval_args("  'a b'   {\"k\": 1}  "), vec!["'a b'", "{\"k\": 1}"]);
        assert!(rules::split_eval_args("   ").is_empty());
    }

    #[test]
    fn dirty_log_tracking_marks_without_source_edit() {
        let mut data = ScriptingData::new(10);
        data.set_script(0, "log.js", "function f() { return 1; }").unwrap();
        assert_eq!(data.drain_dirty(), vec![(0, "log.js".to_string())]);
        assert!(data.drain_dirty_logs().is_empty());

        data.append_stdout(0, "log.js", vec!["ran".to_string()]);
        assert!(data.drain_dirty().is_empty());
        assert_eq!(data.drain_dirty_logs(), vec![(0, "log.js".to_string())]);

        data.append_stderr(0, "log.js", vec!["err".to_string()]);
        assert!(data.delete_script(0, "log.js"));
        assert!(data.drain_dirty_logs().is_empty());
    }

    #[test]
    fn js_extended_array_string_object_and_json_parse() {
        let src = r#"
            function check() {
                const nums = [1, 2, 3, 4];
                const hasEven = nums.some(n => n % 2 === 0);
                const allPos = nums.every(n => n > 0);
                const firstBig = nums.find(n => n >= 3);
                const sliced = nums.slice(1, 3).concat([9]).reverse();
                const parts = 'minecraft:oak_log'.split(':');
                const parsed = JSON.parse('{"x":7,"y":[10,20]}');
                const vals = Object.values({a: 1, b: 2});
                return hasEven && allPos && firstBig === 3
                    && sliced.join(',') === '9,3,2'
                    && nums.indexOf(4) === 3
                    && parts[0] === 'minecraft' && parts[1].replace('oak', 'birch') === 'birch_log'
                    && 'abcdef'.slice(1, -1) === 'bcde'
                    && 'abcdef'.indexOf('de') === 3
                    && parsed.x === 7 && parsed.y[1] === 20
                    && Array.isArray(vals) && vals.length === 2
                    && Object.entries({k: 5}).length === 1
                    && parseInt('42px') === 42
                    && idContext.ops.arithmeticModulus(10, 3) === 1
                    && idContext.ops.relationalNotEquals(1, 2)
                    && idContext.ops.relationalLte(3, 3)
                    && idContext.ops.relationalGte(5, 4);
            }
        "#;
        let out = eval_member(src, "check", vec![], DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(out.value, JsValue::Bool(true));

        let warn = eval_script("console.warn('careful'); 0;", DEFAULT_STATEMENT_LIMIT).unwrap();
        assert_eq!(warn.stderr, vec!["careful"]);
    }
}
