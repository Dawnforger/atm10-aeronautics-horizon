//! Logic & content-integrity tests for moogs_voyager_structures.
//! Zero external dependencies (pure std) so tests run offline instantly.

/// Computes Moog's Structure Lib `AdvancedRandomSpread` spacing/separation
/// matching Horizon's `crates/horizon-port-pack/src/worldgen.rs` (`MOOGS_SPACING = 1.65`).
pub fn scale_moogs_spread(raw_spacing: i64, raw_separation: i64) -> (i64, i64) {
    const MOOGS_SPACING: f64 = 1.65;
    let spacing = ((raw_spacing as f64) * MOOGS_SPACING).round().max(1.0) as i64;
    let separation = ((raw_separation as f64) * MOOGS_SPACING)
        .round()
        .max(0.0)
        .min((spacing - 1) as f64) as i64;
    (spacing, separation)
}

#[cfg(test)]
mod tests {
    use super::scale_moogs_spread;
    use std::collections::{BTreeMap, BTreeSet};
    use std::fs;
    use std::path::{Path, PathBuf};

    const UPSTREAM_SHA512: &str = "80e9e4a6543e8fc7d24d7e1fb4d4245d1d30f9aaf02ae2ba1098956106bea411a4502ce1d4b8fa97b935c9421a0eebf42226a46c8172cbbf621cc8ca16a50457";

    fn mod_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../mod")
    }

    fn data_dir() -> PathBuf {
        mod_dir().join("data/mvs")
    }

    fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = fs::read_dir(dir) else {
            return;
        };
        for entry in rd.flatten() {
            let p = entry.path();
            if p.is_dir() {
                walk_files(&p, out);
            } else if p.is_file() {
                out.push(p);
            }
        }
    }

    fn list_json(sub: &str) -> Vec<PathBuf> {
        let mut files = Vec::new();
        walk_files(&data_dir().join(sub), &mut files);
        files.retain(|p| p.extension().and_then(|e| e.to_str()) == Some("json"));
        files.sort();
        files
    }

    fn rel_id(sub: &str, path: &Path) -> String {
        let base = data_dir().join(sub);
        let rel = path.strip_prefix(&base).unwrap();
        let mut s = rel.to_string_lossy().replace('\\', "/");
        if let Some(stripped) = s.strip_suffix(".json") {
            s = stripped.to_string();
        }
        format!("mvs:{s}")
    }

    /// Minimal JSON value reader (pure std) so integrity tests stay zero-dependency.
    #[derive(Debug, Clone, PartialEq)]
    enum Json {
        Null,
        Bool(bool),
        Num(f64),
        Str(String),
        Arr(Vec<Json>),
        Obj(BTreeMap<String, Json>),
    }

    impl Json {
        fn as_str(&self) -> Option<&str> {
            match self {
                Json::Str(s) => Some(s),
                _ => None,
            }
        }
        fn as_f64(&self) -> Option<f64> {
            match self {
                Json::Num(n) => Some(*n),
                _ => None,
            }
        }
        fn as_arr(&self) -> Option<&[Json]> {
            match self {
                Json::Arr(a) => Some(a),
                _ => None,
            }
        }
        fn as_obj(&self) -> Option<&BTreeMap<String, Json>> {
            match self {
                Json::Obj(o) => Some(o),
                _ => None,
            }
        }
        fn get(&self, k: &str) -> Option<&Json> {
            self.as_obj()?.get(k)
        }
    }

    struct Parser<'a> {
        b: &'a [u8],
        i: usize,
    }

    impl<'a> Parser<'a> {
        fn ws(&mut self) {
            while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
                self.i += 1;
            }
        }
        fn peek(&self) -> u8 {
            self.b[self.i]
        }
        fn parse_str(&mut self) -> String {
            assert_eq!(self.b[self.i], b'"');
            self.i += 1;
            let mut out = String::new();
            while self.i < self.b.len() {
                let c = self.b[self.i];
                self.i += 1;
                if c == b'"' {
                    return out;
                }
                if c == b'\\' {
                    let esc = self.b[self.i];
                    self.i += 1;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let hex = std::str::from_utf8(&self.b[self.i..self.i + 4]).unwrap();
                            self.i += 4;
                            let cp = u32::from_str_radix(hex, 16).unwrap();
                            out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                        }
                        other => panic!("unexpected escape \\{}", other as char),
                    }
                } else {
                    out.push(c as char);
                }
            }
            panic!("unterminated string");
        }
        fn parse_val(&mut self) -> Json {
            self.ws();
            match self.peek() {
                b'{' => {
                    self.i += 1;
                    let mut map = BTreeMap::new();
                    self.ws();
                    if self.peek() == b'}' {
                        self.i += 1;
                        return Json::Obj(map);
                    }
                    loop {
                        self.ws();
                        let k = self.parse_str();
                        self.ws();
                        assert_eq!(self.b[self.i], b':');
                        self.i += 1;
                        let v = self.parse_val();
                        map.insert(k, v);
                        self.ws();
                        match self.peek() {
                            b',' => self.i += 1,
                            b'}' => {
                                self.i += 1;
                                return Json::Obj(map);
                            }
                            other => panic!("expected , or }}, got {}", other as char),
                        }
                    }
                }
                b'[' => {
                    self.i += 1;
                    let mut arr = Vec::new();
                    self.ws();
                    if self.peek() == b']' {
                        self.i += 1;
                        return Json::Arr(arr);
                    }
                    loop {
                        arr.push(self.parse_val());
                        self.ws();
                        match self.peek() {
                            b',' => self.i += 1,
                            b']' => {
                                self.i += 1;
                                return Json::Arr(arr);
                            }
                            other => panic!("expected , or ], got {}", other as char),
                        }
                    }
                }
                b'"' => Json::Str(self.parse_str()),
                b't' => {
                    assert!(&self.b[self.i..self.i + 4] == b"true");
                    self.i += 4;
                    Json::Bool(true)
                }
                b'f' => {
                    assert!(&self.b[self.i..self.i + 5] == b"false");
                    self.i += 5;
                    Json::Bool(false)
                }
                b'n' => {
                    assert!(&self.b[self.i..self.i + 4] == b"null");
                    self.i += 4;
                    Json::Null
                }
                _ => {
                    let start = self.i;
                    while self.i < self.b.len()
                        && matches!(self.b[self.i], b'-' | b'+' | b'.' | b'e' | b'E' | b'0'..=b'9')
                    {
                        self.i += 1;
                    }
                    let s = std::str::from_utf8(&self.b[start..self.i]).unwrap();
                    Json::Num(s.parse().unwrap())
                }
            }
        }
    }

    fn parse_json(path: &Path) -> Json {
        let raw = fs::read_to_string(path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
        let mut p = Parser {
            b: raw.as_bytes(),
            i: 0,
        };
        let v = p.parse_val();
        p.ws();
        assert_eq!(p.i, p.b.len(), "trailing bytes in {path:?}");
        v
    }

    #[test]
    fn moogs_spacing_formula_matches_horizon() {
        assert_eq!(scale_moogs_spread(26, 16), (43, 26));
        assert_eq!(scale_moogs_spread(1, 0), (2, 0));
        // Separation must always stay strictly below spacing.
        assert_eq!(scale_moogs_spread(2, 2), (3, 2));
        assert_eq!(scale_moogs_spread(1, 5), (2, 1));
        assert_eq!(scale_moogs_spread(0, 0), (1, 0));
    }

    #[test]
    fn arr_use_jar_keeps_assets_and_nbt_out_of_mod() {
        let root = mod_dir();
        let mut asset_files = Vec::new();
        walk_files(&root.join("assets"), &mut asset_files);
        assert!(
            asset_files.is_empty(),
            "ARR_USE_JAR violation: mod/assets/ must be empty, found: {asset_files:?}"
        );

        let mut data_files = Vec::new();
        walk_files(&root.join("data"), &mut data_files);
        assert!(!data_files.is_empty(), "expected generated data files in mod/data/");
        for f in &data_files {
            assert_ne!(
                f.extension().and_then(|e| e.to_str()),
                Some("nbt"),
                "ARR_USE_JAR violation: upstream .nbt file copied into mod/: {f:?}"
            );
        }

        let manifest = fs::read_to_string(root.join("horizon-mod.toml")).unwrap();
        assert!(manifest.contains("[[jar]]"), "horizon-mod.toml must declare [[jar]]");
        assert!(manifest.contains(UPSTREAM_SHA512), "[[jar]] must pin exact upstream SHA-512");
        assert!(
            manifest.contains("\"data/mvs/structure\""),
            "[[jar]] must take data/mvs/structure"
        );
        assert!(
            manifest.contains("\"data/mvs/tags\""),
            "[[jar]] must take data/mvs/tags"
        );
        assert!(
            manifest.contains("\"assets/mvs\""),
            "[[jar]] must take assets/mvs for runtime icon/lang layering"
        );
        assert!(
            !manifest.contains("\"data/mvs/loot_table\""),
            "unconverted 1.21.1 loot tables must not be taken from [[jar]]"
        );
        assert!(
            manifest.contains("namespaces = [\"mvs\"]"),
            "manifest should own only namespace mvs"
        );
        for forbidden in ["curios", "jei", "emi", "rei", "patchouli", "kubejs"] {
            assert!(
                !manifest.contains(&format!("\"{forbidden}\"")),
                "forbidden compat namespace {forbidden} in horizon-mod.toml"
            );
        }
    }

    #[test]
    fn worldgen_counts_and_horizon_26_4_1_conversion() {
        let structures = list_json("worldgen/structure");
        let sets = list_json("worldgen/structure_set");
        let pools = list_json("worldgen/template_pool");
        let procs = list_json("worldgen/processor_list");
        let loot = list_json("loot_table");
        let c_tags = list_json("tags/worldgen/biome/c");

        assert_eq!(structures.len(), 130, "expected 130 structures");
        assert_eq!(sets.len(), 116, "expected 116 structure sets");
        assert_eq!(pools.len(), 170, "expected 170 template pools");
        assert_eq!(procs.len(), 13, "expected 13 processor lists");
        assert_eq!(loot.len(), 32, "expected 32 converted loot tables");
        assert_eq!(c_tags.len(), 16, "expected 16 clean-room c-compat biome tags");

        for f in &structures {
            let txt = fs::read_to_string(f).unwrap();
            assert!(txt.contains("\"type\": \"minecraft:jigsaw\""), "bad structure type in {f:?}");
            assert!(!txt.contains("moogs_structures:"), "leftover moogs_structures ref in {f:?}");
            assert!(!txt.contains("\"#c:"), "leftover #c: tag ref in {f:?}");
            assert!(txt.contains("\"horizon:piece_limited\""), "missing piece_limited in {f:?}");
            assert!(
                txt.contains("\"horizon:enhanced_terrain_adaptation\""),
                "missing enhanced_terrain_adaptation in {f:?}"
            );
        }

        for f in &sets {
            let txt = fs::read_to_string(f).unwrap();
            assert!(
                txt.contains("\"type\": \"minecraft:random_spread\""),
                "bad placement type in {f:?}"
            );
            assert!(!txt.contains("moogs_structures:"), "leftover moogs_structures ref in {f:?}");
            assert!(
                txt.contains("\"horizon:min_distance_from_world_origin\""),
                "missing min_distance_from_world_origin in {f:?}"
            );
        }
    }

    #[test]
    fn all_structure_sets_cover_all_130_structures_with_valid_spread_and_unique_salts() {
        let structure_ids: BTreeSet<String> = list_json("worldgen/structure")
            .iter()
            .map(|p| rel_id("worldgen/structure", p))
            .collect();
        let mut referenced = BTreeSet::new();
        let mut salts = BTreeMap::new();

        for f in list_json("worldgen/structure_set") {
            let j = parse_json(&f);
            let pl = j.get("placement").expect("missing placement");
            let spacing = pl.get("spacing").and_then(Json::as_f64).unwrap() as i64;
            let separation = pl.get("separation").and_then(Json::as_f64).unwrap() as i64;
            assert!(spacing >= 1, "invalid spacing {spacing} in {f:?}");
            assert!(
                separation >= 0 && separation < spacing,
                "invalid separation {separation} >= spacing {spacing} in {f:?}"
            );
            let salt = pl.get("salt").and_then(Json::as_f64).unwrap() as i64;
            if let Some(prev) = salts.insert(salt, f.clone()) {
                panic!("duplicate salt {salt} in {f:?} and {prev:?}");
            }
            let min_dist = pl
                .get("horizon:min_distance_from_world_origin")
                .and_then(Json::as_f64)
                .unwrap() as i64;
            assert!(min_dist >= 150, "unexpected min_distance {min_dist} in {f:?}");

            let entries = j.get("structures").and_then(Json::as_arr).unwrap();
            assert!(!entries.is_empty(), "empty structures list in {f:?}");
            for e in entries {
                let sid = e.get("structure").and_then(Json::as_str).unwrap();
                assert!(
                    structure_ids.contains(sid),
                    "structure_set {f:?} references missing structure {sid}"
                );
                let w = e.get("weight").and_then(Json::as_f64).unwrap();
                assert!(w > 0.0, "non-positive weight in {f:?}");
                referenced.insert(sid.to_string());
            }
        }
        let missing: Vec<_> = structure_ids.difference(&referenced).collect();
        assert!(missing.is_empty(), "structures missing from all structure_sets: {missing:?}");
    }

    #[test]
    fn all_structures_resolve_start_pools_and_biome_tags() {
        let pool_ids: BTreeSet<String> = list_json("worldgen/template_pool")
            .iter()
            .map(|p| rel_id("worldgen/template_pool", p))
            .collect();
        let mut biome_tags: BTreeSet<String> = list_json("tags/worldgen/biome/c")
            .iter()
            .map(|p| format!("#{}", rel_id("tags/worldgen/biome", p)))
            .collect();
        // Also allow the 4 biome tags layered from [[jar]] take = ["data/mvs/tags"].
        for jar_tag in [
            "#mvs:is_dark_forest",
            "#mvs:primary_wood_type/cherry",
            "#mvs:primary_wood_type/crimson",
            "#mvs:primary_wood_type/mangrove",
        ] {
            biome_tags.insert(jar_tag.to_string());
        }

        let mut liquid_protected = 0usize;
        for f in list_json("worldgen/structure") {
            let j = parse_json(&f);
            let sp = j.get("start_pool").and_then(Json::as_str).unwrap();
            assert!(
                pool_ids.contains(sp),
                "structure {f:?} references missing start_pool {sp}"
            );
            let biome = j.get("biomes").and_then(Json::as_str).unwrap();
            assert!(
                biome_tags.contains(biome),
                "structure {f:?} references unknown biome tag {biome}"
            );
            if j.get("horizon:piece_limited")
                .and_then(|o| o.get("no_liquid"))
                == Some(&Json::Bool(true))
            {
                liquid_protected += 1;
            }
        }
        // 125 upstream structures specify cannot_spawn_in_liquid (2 are false: ocean_tower, small_ship).
        assert_eq!(liquid_protected, 123, "expected 123 no_liquid structures");
    }

    #[test]
    fn all_template_pools_resolve_fallbacks_processors_and_positive_weights() {
        let pool_ids: BTreeSet<String> = list_json("worldgen/template_pool")
            .iter()
            .map(|p| rel_id("worldgen/template_pool", p))
            .collect();
        let proc_ids: BTreeSet<String> = list_json("worldgen/processor_list")
            .iter()
            .map(|p| rel_id("worldgen/processor_list", p))
            .collect();

        let mut element_count = 0usize;
        for f in list_json("worldgen/template_pool") {
            let j = parse_json(&f);
            let fb = j.get("fallback").and_then(Json::as_str).unwrap();
            assert!(
                fb == "minecraft:empty" || pool_ids.contains(fb),
                "pool {f:?} references missing fallback {fb}"
            );
            let elems = j.get("elements").and_then(Json::as_arr).unwrap();
            assert!(!elems.is_empty(), "empty template pool {f:?}");
            for e in elems {
                let w = e.get("weight").and_then(Json::as_f64).unwrap();
                assert!(w > 0.0, "non-positive weight in {f:?}");
                let el = e.get("element").unwrap();
                assert_eq!(
                    el.get("element_type").and_then(Json::as_str),
                    Some("minecraft:single_pool_element"),
                    "bad element_type in {f:?}"
                );
                assert!(el.get("locations").is_none(), "leftover versioned locations in {f:?}");
                let loc = el.get("location").and_then(Json::as_str).unwrap();
                assert!(loc.starts_with("mvs:"), "unexpected template namespace {loc} in {f:?}");
                let proc = el.get("processors").and_then(Json::as_str).unwrap();
                assert!(
                    proc == "minecraft:empty" || proc_ids.contains(proc),
                    "pool {f:?} references missing processor_list {proc}"
                );
                element_count += 1;
            }
        }
        assert_eq!(element_count, 226, "expected 226 pool elements across 170 template pools");
    }

    #[test]
    fn all_processor_lists_have_valid_spawner_mobs_and_26_4_1_rules() {
        let mut spawner_lists = 0usize;
        let mut rule_count = 0usize;
        for f in list_json("worldgen/processor_list") {
            let txt = fs::read_to_string(&f).unwrap();
            assert!(!txt.contains("moogs_structures:"), "leftover moogs_structures ref in {f:?}");
            assert!(!txt.contains("\"Name\":"), "unconverted 1.21.1 blockstate Name in {f:?}");
            assert!(!txt.contains("\"Properties\":"), "unconverted Properties in {f:?}");

            let j = parse_json(&f);
            for pr in j.get("processors").and_then(Json::as_arr).unwrap() {
                match pr.get("processor_type").and_then(Json::as_str) {
                    Some("horizon:spawner_mobs") => {
                        let mobs = pr.get("mobs").and_then(Json::as_arr).unwrap();
                        assert!(!mobs.is_empty(), "empty spawner_mobs in {f:?}");
                        for m in mobs {
                            let id = m.get("entity").and_then(|e| e.get("id")).and_then(Json::as_str).unwrap();
                            assert!(id.starts_with("minecraft:"), "non-vanilla spawner mob {id} in {f:?}");
                            assert!(m.get("weight").and_then(Json::as_f64).unwrap() > 0.0);
                        }
                        spawner_lists += 1;
                    }
                    Some("minecraft:rule") => {
                        let rules = pr.get("rules").and_then(Json::as_arr).unwrap();
                        assert!(!rules.is_empty(), "empty rule processor in {f:?}");
                        for r in rules {
                            let out_id = r
                                .get("output_state")
                                .and_then(|o| o.get("id"))
                                .and_then(Json::as_str)
                                .unwrap();
                            assert!(out_id.starts_with("minecraft:"), "bad rule output {out_id} in {f:?}");
                            rule_count += 1;
                        }
                    }
                    other => panic!("unexpected processor_type {other:?} in {f:?}"),
                }
            }
        }
        assert_eq!(spawner_lists, 8, "expected 8 horizon:spawner_mobs processors");
        assert_eq!(rule_count, 13, "expected 13 minecraft:rule entries");
    }

    #[test]
    fn all_32_loot_tables_are_valid_26_4_1_format() {
        fn check_node(node: &Json, file: &Path) {
            match node {
                Json::Obj(map) => {
                    assert!(!map.contains_key("functions"), "leftover functions in {file:?}");
                    assert!(!map.contains_key("function"), "leftover function in {file:?}");
                    assert!(!map.contains_key("conditions"), "leftover conditions in {file:?}");
                    if map.contains_key("min") && map.contains_key("max") {
                        assert_eq!(
                            map.get("type").and_then(Json::as_str),
                            Some("minecraft:uniform"),
                            "untyped min/max provider in {file:?}: {map:?}"
                        );
                    }
                    if map.get("type").and_then(Json::as_str) == Some("minecraft:item") {
                        let name = map.get("name").and_then(Json::as_str).unwrap();
                        assert!(
                            name.starts_with("minecraft:"),
                            "non-vanilla loot item {name} in {file:?}"
                        );
                    }
                    for v in map.values() {
                        check_node(v, file);
                    }
                }
                Json::Arr(arr) => {
                    for v in arr {
                        check_node(v, file);
                    }
                }
                _ => {}
            }
        }

        let mut total_items = 0usize;
        for f in list_json("loot_table") {
            let j = parse_json(&f);
            check_node(&j, &f);
            let pools = j.get("pools").and_then(Json::as_arr).unwrap();
            assert!(!pools.is_empty(), "empty loot table {f:?}");
            for p in pools {
                for e in p.get("entries").and_then(Json::as_arr).unwrap() {
                    if e.get("type").and_then(Json::as_str) == Some("minecraft:item") {
                        total_items += 1;
                    }
                }
            }
        }
        assert_eq!(total_items, 295, "expected 295 item entries across 32 loot tables");

        // Verify key special modifiers survived conversion.
        let pillager = parse_json(&data_dir().join("loot_table/pillager.json"));
        let horn_mod = pillager.get("pools").unwrap().as_arr().unwrap()[4]
            .get("modifier")
            .unwrap()
            .as_arr()
            .unwrap();
        assert_eq!(horn_mod[0].get("type").and_then(Json::as_str), Some("minecraft:set_instrument"));
        assert_eq!(
            horn_mod[0].get("options").and_then(Json::as_str),
            Some("#minecraft:regular_goat_horns")
        );

        let cart = parse_json(&data_dir().join("loot_table/cart.json"));
        assert_eq!(
            cart.get("pools").unwrap().as_arr().unwrap()[2]
                .get("bonus_rolls")
                .unwrap()
                .get("type")
                .and_then(Json::as_str),
            Some("minecraft:uniform")
        );
    }

    #[test]
    fn clean_room_biome_tags_are_non_empty_vanilla_refs() {
        for f in list_json("tags/worldgen/biome/c") {
            let j = parse_json(&f);
            let vals = j.get("values").and_then(Json::as_arr).unwrap();
            assert!(!vals.is_empty(), "empty biome tag {f:?}");
            for v in vals {
                let s = v.as_str().unwrap();
                assert!(
                    s.starts_with("minecraft:") || s.starts_with("#minecraft:"),
                    "non-vanilla entry {s} in clean-room tag {f:?}"
                );
            }
        }
    }

    #[test]
    fn clean_room_acacia_log_pile_exact_conversion() {
        let s = fs::read_to_string(data_dir().join("worldgen/structure/acacia_log_pile.json"))
            .unwrap();
        assert!(s.contains("\"biomes\": \"#mvs:c/is_savanna\""));
        assert!(s.contains("\"liquid\": \"top\""));
        assert!(s.contains("\"no_liquid\": true"));

        let ss = fs::read_to_string(data_dir().join("worldgen/structure_set/acacia_log_pile.json"))
            .unwrap();
        assert!(ss.contains("\"spacing\": 43"));
        assert!(ss.contains("\"separation\": 26"));
        assert!(ss.contains("\"horizon:min_distance_from_world_origin\": 150"));
    }

    #[test]
    fn ocean_tower_cathedral_gate_and_nether_special_fields_preserved() {
        let ocean =
            fs::read_to_string(data_dir().join("worldgen/structure/ocean_tower.json")).unwrap();
        assert!(ocean.contains("\"biome_radius\": 4"));
        assert!(ocean.contains("\"terrain_radius\": 2"));
        assert!(ocean.contains("\"terrain_range\": 5"));
        assert!(ocean.contains("\"min_y\": 0"));
        assert!(ocean.contains("\"max_y\": 41"));
        assert!(ocean.contains("\"burying\": \"average_land\""));
        assert!(!ocean.contains("\"no_liquid\": true"));

        let cathedral =
            fs::read_to_string(data_dir().join("worldgen/structure/cathedral.json")).unwrap();
        assert!(cathedral.contains("\"size\": 17"));
        assert!(cathedral.contains("\"max_distance_from_center\": 35"));
        assert!(cathedral.contains("\"liquid_settings\": \"ignore_waterlogging\""));

        let gate =
            fs::read_to_string(data_dir().join("worldgen/structure/sunzi_gate.json")).unwrap();
        assert!(gate.contains("\"use_expansion_hack\": true"));

        for nether in ["crimson_enchanting_table", "nether_devil", "nether_well"] {
            let txt = fs::read_to_string(data_dir().join(format!("worldgen/structure/{nether}.json")))
                .unwrap();
            assert!(
                txt.contains("\"land_search\": \"highest_land\""),
                "missing land_search in {nether}"
            );
        }
    }
}
