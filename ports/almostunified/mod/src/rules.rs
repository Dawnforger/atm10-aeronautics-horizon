//! Pure domain rules for AlmostUnified (zero Horizon types; unit-tested in tests/logic).
//!
//! Clean-room Rust implementation matching AlmostUnified 1.21.1-1.4.2's unification engine:
//! - Default configs matching `unify.json`, `duplicates.json`, `tags.json`,
//!   `placeholders.json`, `startup.json`, and `debug.json`.
//! - Deterministic regex-subset matcher for ignored tags, ignored items, ignored recipes,
//!   ignored loot tables, and tag inheritance patterns (zero external regex dependency).
//! - Placeholder expansion (`{material}`), custom tags, and tag substitutions.
//! - Stone variant preservation for ores (`c:ores/.+` and `(minecraft|c):.+_ores`).
//! - Mod priority and per-tag priority override resolution.
//! - Tag inheritance (`ALLOW` / `DENY` modes for item and block tags).
//! - Recursive loot table JSON unification (`pools` -> `entries` -> `children`).
//! - Recipe JSON comparison (`HigherRule`, `LowerRule`, ignored fields, overrides)
//!   and duplicate recipe detection.
//! - WorldStripper coordinate iterator state machine (`BLOCKS_PER_TICK = 4096`).

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "almostunified";

/// Maximum radius accepted by `/almostunified strip <radius>`.
pub const STRIP_MAX_RADIUS: i32 = 128;

/// Default radius used by `/almostunified strip` when omitted.
pub const STRIP_DEFAULT_RADIUS: i32 = 16;

/// Maximum blocks inspected per server tick by the world stripper.
pub const STRIP_BLOCKS_PER_TICK: usize = 4096;

/// Upstream default stone variants (sorted longest-first at lookup time).
pub const DEFAULT_STONE_VARIANTS: &[&str] = &[
    "stone",
    "andesite",
    "deepslate",
    "diorite",
    "granite",
    "netherrack",
    "end_stone",
];

/// Upstream default `{material}` placeholder values (44 materials).
pub const DEFAULT_MATERIALS: &[&str] = &[
    "aeternium",
    "aluminum",
    "amber",
    "apatite",
    "bitumen",
    "brass",
    "bronze",
    "chrome",
    "cinnabar",
    "cobalt",
    "constantan",
    "copper",
    "diamond",
    "electrum",
    "elementium",
    "emerald",
    "enderium",
    "fluorite",
    "gold",
    "graphite",
    "invar",
    "iridium",
    "iron",
    "lapis",
    "lead",
    "lumium",
    "mithril",
    "netherite",
    "nickel",
    "obsidian",
    "osmium",
    "peridot",
    "platinum",
    "potassium_nitrate",
    "ruby",
    "sapphire",
    "signalum",
    "silver",
    "steel",
    "sulfur",
    "tin",
    "tungsten",
    "uranium",
    "zinc",
];

/// Upstream default mod priority order (highest priority first).
pub const DEFAULT_MOD_PRIORITIES: &[&str] = &[
    "minecraft",
    "kubejs",
    "crafttweaker",
    "create",
    "thermal",
    "immersiveengineering",
    "mekanism",
    "techreborn",
    "modern_industrialization",
    "indrev",
];

/// Upstream default unified item tag patterns.
pub const DEFAULT_TAGS: &[&str] = &[
    "c:dusts/{material}",
    "c:gears/{material}",
    "c:gems/{material}",
    "c:ingots/{material}",
    "c:nuggets/{material}",
    "c:ores/{material}",
    "c:plates/{material}",
    "c:raw_materials/{material}",
    "c:rods/{material}",
    "c:storage_blocks/raw_{material}",
    "c:storage_blocks/{material}",
    "c:wires/{material}",
];

/// Upstream default ignored recipe types.
pub const DEFAULT_IGNORED_RECIPE_TYPES: &[&str] = &["cucumber:shaped_tag"];

/// Upstream default ignored fields during recipe duplicate comparison.
pub const DEFAULT_IGNORED_FIELDS: &[&str] = &[
    "neoforge:conditions",
    "fabric:load_conditions",
    "group",
    "category",
    "show_notification",
];

// ---------------------------------------------------------------------------
// Identifier helpers
// ---------------------------------------------------------------------------

/// Return whether `id` is a valid Horizon/Minecraft identifier or path token.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/')
        })
}

/// Normalize a resource location, defaulting a bare path to `minecraft:<path>`.
/// Strips a leading `#` if present.
pub fn normalize_id(raw: &str) -> String {
    let s = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    if s.contains(':') {
        s.to_owned()
    } else {
        format!("minecraft:{s}")
    }
}

/// Split a resource location into `(namespace, path)`. Defaults bare ids to `"minecraft"`.
pub fn split_id(raw: &str) -> (&str, &str) {
    let s = raw.trim().strip_prefix('#').unwrap_or(raw.trim());
    match s.split_once(':') {
        Some((ns, path)) => (ns, path),
        None => ("minecraft", s),
    }
}

/// Return the namespace portion of an identifier (defaulting bare ids to `"minecraft"`).
pub fn id_namespace(raw: &str) -> &str {
    split_id(raw).0
}

/// Return the path portion of an identifier.
pub fn id_path(raw: &str) -> &str {
    split_id(raw).1
}

/// Return true if a tag id matches upstream's `ORE_TAG_PATTERN`:
/// `(c:ores/.+|(minecraft|c):.+_ores)`.
pub fn is_ore_tag(tag_id: &str) -> bool {
    let tag = normalize_id(tag_id);
    let (ns, path) = split_id(&tag);
    (ns == "c" && path.starts_with("ores/") && path.len() > "ores/".len())
        || ((ns == "minecraft" || ns == "c")
            && path.ends_with("_ores")
            && path.len() > "_ores".len())
}

// ---------------------------------------------------------------------------
// Config structs (matching upstream JSON filenames and field names)
// ---------------------------------------------------------------------------

/// `config/almostunified/unify.json`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct UnificationConfig {
    pub mod_priorities: Vec<String>,
    pub priority_overrides: BTreeMap<String, String>,
    pub stone_variants: Vec<String>,
    pub tags: Vec<String>,
    pub ignored_tags: Vec<String>,
    pub ignored_items: Vec<String>,
    pub ignored_recipe_types: Vec<String>,
    pub ignored_recipe_ids: Vec<String>,
    pub recipe_viewer_hiding: bool,
    pub loot_unification: bool,
    pub ignored_loot_tables: Vec<String>,
}

impl Default for UnificationConfig {
    fn default() -> Self {
        Self {
            mod_priorities: DEFAULT_MOD_PRIORITIES.iter().map(|s| (*s).to_owned()).collect(),
            priority_overrides: BTreeMap::new(),
            stone_variants: DEFAULT_STONE_VARIANTS.iter().map(|s| (*s).to_owned()).collect(),
            tags: DEFAULT_TAGS.iter().map(|s| (*s).to_owned()).collect(),
            ignored_tags: Vec::new(),
            ignored_items: Vec::new(),
            ignored_recipe_types: DEFAULT_IGNORED_RECIPE_TYPES
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            ignored_recipe_ids: Vec::new(),
            recipe_viewer_hiding: true,
            loot_unification: false,
            ignored_loot_tables: Vec::new(),
        }
    }
}

/// Rule used when comparing numeric fields between duplicate recipes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompareRuleKind {
    #[serde(rename = "HigherRule", alias = "higher")]
    Higher,
    #[serde(rename = "LowerRule", alias = "lower")]
    Lower,
}

/// Settings for comparing two recipes of the same type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CompareSettings {
    #[serde(rename = "ignored_fields", alias = "ignore_fields")]
    pub ignored_fields: Vec<String>,
    pub rules: BTreeMap<String, CompareRuleKind>,
    pub handle_implicit_counts: bool,
}

impl Default for CompareSettings {
    fn default() -> Self {
        Self {
            ignored_fields: DEFAULT_IGNORED_FIELDS.iter().map(|s| (*s).to_owned()).collect(),
            rules: BTreeMap::new(),
            handle_implicit_counts: false,
        }
    }
}

impl CompareSettings {
    /// Upstream default duplicate rules (`cookingtime`, `energy`, `experience` prefer higher).
    pub fn default_duplicate_rules() -> Self {
        let mut s = Self::default();
        s.rules.insert("cookingtime".to_owned(), CompareRuleKind::Higher);
        s.rules.insert("energy".to_owned(), CompareRuleKind::Higher);
        s.rules.insert("experience".to_owned(), CompareRuleKind::Higher);
        s
    }

    /// Upstream default duplicate overrides (`minecraft:crafting_shaped` ignores `pattern`/`key`
    /// in raw field comparison, then compares the resolved shaped matrix via `compareShaped`).
    pub fn default_duplicate_overrides() -> BTreeMap<String, CompareSettings> {
        let mut shaped = Self::default();
        shaped.ignored_fields.push("pattern".to_owned());
        shaped.ignored_fields.push("key".to_owned());
        let mut map = BTreeMap::new();
        map.insert("minecraft:crafting_shaped".to_owned(), shaped);
        map
    }

    /// Return whether `field` should be stripped/ignored during duplicate comparison.
    pub fn is_ignored(&self, field: &str) -> bool {
        self.ignored_fields.iter().any(|f| f == field)
    }
}

/// `config/almostunified/duplicates.json`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DuplicateConfig {
    pub ignored_recipe_types: Vec<String>,
    pub ignored_recipe_ids: Vec<String>,
    pub default_duplicate_rules: CompareSettings,
    pub override_duplicate_rules: BTreeMap<String, CompareSettings>,
    pub compare_all: bool,
}

impl Default for DuplicateConfig {
    fn default() -> Self {
        Self {
            ignored_recipe_types: DEFAULT_IGNORED_RECIPE_TYPES
                .iter()
                .map(|s| (*s).to_owned())
                .collect(),
            ignored_recipe_ids: Vec::new(),
            default_duplicate_rules: CompareSettings::default_duplicate_rules(),
            override_duplicate_rules: CompareSettings::default_duplicate_overrides(),
            compare_all: false,
        }
    }
}

/// Mode controlling how tag inheritance filters tags.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum InheritanceMode {
    #[serde(rename = "ALLOW", alias = "allow")]
    #[default]
    Allow,
    #[serde(rename = "DENY", alias = "deny")]
    Deny,
}

/// Nested EMI section matching upstream `tags.json` (`"emi": { "emi_strict_hiding": false }`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
struct TagEmiConfig {
    emi_strict_hiding: bool,
}

/// `config/almostunified/tags.json`
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagConfig {
    pub custom_tags: BTreeMap<String, BTreeSet<String>>,
    pub tag_substitutions: BTreeMap<String, BTreeSet<String>>,
    pub item_tag_inheritance_mode: InheritanceMode,
    pub item_tag_inheritance: BTreeMap<String, BTreeSet<String>>,
    pub block_tag_inheritance_mode: InheritanceMode,
    pub block_tag_inheritance: BTreeMap<String, BTreeSet<String>>,
    pub emi_strict_hiding: bool,
}

#[derive(Serialize)]
struct TagConfigSer<'a> {
    custom_tags: &'a BTreeMap<String, BTreeSet<String>>,
    tag_substitutions: &'a BTreeMap<String, BTreeSet<String>>,
    item_tag_inheritance_mode: InheritanceMode,
    item_tag_inheritance: &'a BTreeMap<String, BTreeSet<String>>,
    block_tag_inheritance_mode: InheritanceMode,
    block_tag_inheritance: &'a BTreeMap<String, BTreeSet<String>>,
    emi: TagEmiConfig,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct TagConfigDe {
    custom_tags: BTreeMap<String, BTreeSet<String>>,
    tag_substitutions: BTreeMap<String, BTreeSet<String>>,
    item_tag_inheritance_mode: InheritanceMode,
    item_tag_inheritance: BTreeMap<String, BTreeSet<String>>,
    block_tag_inheritance_mode: InheritanceMode,
    block_tag_inheritance: BTreeMap<String, BTreeSet<String>>,
    emi: Option<TagEmiConfig>,
    emi_strict_hiding: Option<bool>,
}

impl Serialize for TagConfig {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        TagConfigSer {
            custom_tags: &self.custom_tags,
            tag_substitutions: &self.tag_substitutions,
            item_tag_inheritance_mode: self.item_tag_inheritance_mode,
            item_tag_inheritance: &self.item_tag_inheritance,
            block_tag_inheritance_mode: self.block_tag_inheritance_mode,
            block_tag_inheritance: &self.block_tag_inheritance,
            emi: TagEmiConfig {
                emi_strict_hiding: self.emi_strict_hiding,
            },
        }
        .serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for TagConfig {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let de = TagConfigDe::deserialize(deserializer)?;
        let emi_strict_hiding = de
            .emi
            .map(|e| e.emi_strict_hiding)
            .or(de.emi_strict_hiding)
            .unwrap_or(false);
        Ok(Self {
            custom_tags: de.custom_tags,
            tag_substitutions: de.tag_substitutions,
            item_tag_inheritance_mode: de.item_tag_inheritance_mode,
            item_tag_inheritance: de.item_tag_inheritance,
            block_tag_inheritance_mode: de.block_tag_inheritance_mode,
            block_tag_inheritance: de.block_tag_inheritance,
            emi_strict_hiding,
        })
    }
}

impl Default for TagConfig {
    fn default() -> Self {
        Self {
            custom_tags: BTreeMap::new(),
            tag_substitutions: BTreeMap::new(),
            item_tag_inheritance_mode: InheritanceMode::Allow,
            item_tag_inheritance: BTreeMap::new(),
            block_tag_inheritance_mode: InheritanceMode::Allow,
            block_tag_inheritance: BTreeMap::new(),
            emi_strict_hiding: false,
        }
    }
}

/// `config/almostunified/placeholders.json`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlaceholderConfig {
    pub placeholders: BTreeMap<String, Vec<String>>,
}

impl Default for PlaceholderConfig {
    fn default() -> Self {
        let mut placeholders = BTreeMap::new();
        placeholders.insert(
            "material".to_owned(),
            DEFAULT_MATERIALS.iter().map(|s| (*s).to_owned()).collect(),
        );
        Self { placeholders }
    }
}

/// `config/almostunified/startup.json`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct StartupConfig {
    pub server_only: bool,
    pub world_gen_unification: bool,
}

/// `config/almostunified/debug.json`
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DebugConfig {
    pub dump_duplicates: bool,
    pub dump_overview: bool,
    pub dump_recipes: bool,
    pub dump_tags: bool,
    pub dump_unification: bool,
    pub log_invalid_tags: bool,
    pub cache_recipe_conditions: bool,
}

impl Default for DebugConfig {
    fn default() -> Self {
        Self {
            dump_duplicates: false,
            dump_overview: false,
            dump_recipes: false,
            dump_tags: false,
            dump_unification: false,
            log_invalid_tags: false,
            cache_recipe_conditions: true,
        }
    }
}

/// Complete bundle of AlmostUnified configuration files.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct AlmostUnifiedConfig {
    pub unify: UnificationConfig,
    pub duplicates: DuplicateConfig,
    pub tags: TagConfig,
    pub placeholders: PlaceholderConfig,
    pub startup: StartupConfig,
    pub debug: DebugConfig,
}

impl AlmostUnifiedConfig {
    /// Load a single config section from JSON text, falling back to `Default` on error.
    pub fn parse_or_default<T: for<'de> Deserialize<'de> + Default>(json: &str) -> T {
        serde_json::from_str(json).unwrap_or_default()
    }

    /// Serialize any config section to pretty JSON.
    pub fn to_pretty_json<T: Serialize>(value: &T) -> Option<String> {
        serde_json::to_string_pretty(value).ok()
    }
}

// ---------------------------------------------------------------------------
// Pattern matching (lightweight zero-dep regex subset)
// ---------------------------------------------------------------------------

/// Match `text` against a pattern supporting literals, `.`, `*`, `+`, `?`, `|`,
/// character classes `[...]`, `^`/`$` anchors, and `\` escapes.
/// Matches the entire string (like Java's `Matcher.matches()`), unless unanchored
/// alternatives explicitly use `.*`.
pub fn pattern_matches(pattern: &str, text: &str) -> bool {
    let p = pattern.strip_prefix('^').unwrap_or(pattern);
    let p = p.strip_suffix('$').unwrap_or(p);
    let pat: Vec<char> = p.chars().collect();
    let txt: Vec<char> = text.chars().collect();
    match_alternation(&pat, &txt)
}

fn match_alternation(pat: &[char], txt: &[char]) -> bool {
    let mut depth = 0usize;
    let mut in_class = false;
    let mut escaped = false;
    let mut start = 0usize;
    for (i, &c) in pat.iter().enumerate() {
        if escaped {
            escaped = false;
            continue;
        }
        if c == '\\' {
            escaped = true;
            continue;
        }
        if c == '[' && !in_class {
            in_class = true;
        } else if c == ']' && in_class {
            in_class = false;
        } else if !in_class {
            if c == '(' {
                depth += 1;
            } else if c == ')' {
                depth = depth.saturating_sub(1);
            } else if c == '|' && depth == 0 {
                if match_seq(&pat[start..i], txt) {
                    return true;
                }
                start = i + 1;
            }
        }
    }
    match_seq(&pat[start..], txt)
}

fn match_seq(pat: &[char], txt: &[char]) -> bool {
    if pat.is_empty() {
        return txt.is_empty();
    }
    let (atom_end, is_group) = parse_atom_end(pat);
    let atom = &pat[..atom_end];
    let (quant, rest) = match pat.get(atom_end) {
        Some('*') => (Some('*'), &pat[atom_end + 1..]),
        Some('+') => (Some('+'), &pat[atom_end + 1..]),
        Some('?') => (Some('?'), &pat[atom_end + 1..]),
        _ => (None, &pat[atom_end..]),
    };

    if is_group {
        let inner = &atom[1..atom.len() - 1];
        match quant {
            None => {
                for split in 0..=txt.len() {
                    if match_alternation(inner, &txt[..split]) && match_seq(rest, &txt[split..]) {
                        return true;
                    }
                }
                false
            }
            Some('?') => {
                if match_seq(rest, txt) {
                    return true;
                }
                for split in 0..=txt.len() {
                    if match_alternation(inner, &txt[..split]) && match_seq(rest, &txt[split..]) {
                        return true;
                    }
                }
                false
            }
            Some('*') => {
                if match_seq(rest, txt) {
                    return true;
                }
                for split in 1..=txt.len() {
                    if match_alternation(inner, &txt[..split]) && match_seq(pat, &txt[split..]) {
                        return true;
                    }
                }
                false
            }
            Some('+') => {
                for split in 1..=txt.len() {
                    if match_alternation(inner, &txt[..split])
                        && (match_seq(rest, &txt[split..]) || match_seq(pat, &txt[split..]))
                    {
                        return true;
                    }
                }
                false
            }
            Some(_) => false,
        }
    } else {
        match quant {
            None => !txt.is_empty() && atom_matches_char(atom, txt[0]) && match_seq(rest, &txt[1..]),
            Some('?') => {
                match_seq(rest, txt)
                    || (!txt.is_empty() && atom_matches_char(atom, txt[0]) && match_seq(rest, &txt[1..]))
            }
            Some('*') => {
                let mut i = 0;
                loop {
                    if match_seq(rest, &txt[i..]) {
                        return true;
                    }
                    if i >= txt.len() || !atom_matches_char(atom, txt[i]) {
                        return false;
                    }
                    i += 1;
                }
            }
            Some('+') => {
                let mut i = 0;
                while i < txt.len() && atom_matches_char(atom, txt[i]) {
                    i += 1;
                    if match_seq(rest, &txt[i..]) {
                        return true;
                    }
                }
                false
            }
            Some(_) => false,
        }
    }
}

fn parse_atom_end(pat: &[char]) -> (usize, bool) {
    match pat[0] {
        '\\' => ((2).min(pat.len()), false),
        '[' => {
            let mut i = 1;
            let mut escaped = false;
            while i < pat.len() {
                if escaped {
                    escaped = false;
                } else if pat[i] == '\\' {
                    escaped = true;
                } else if pat[i] == ']' && i > 1 {
                    return (i + 1, false);
                }
                i += 1;
            }
            (pat.len(), false)
        }
        '(' => {
            let mut depth = 0usize;
            let mut in_class = false;
            let mut escaped = false;
            for (i, &c) in pat.iter().enumerate() {
                if escaped {
                    escaped = false;
                    continue;
                }
                if c == '\\' {
                    escaped = true;
                    continue;
                }
                if c == '[' && !in_class {
                    in_class = true;
                } else if c == ']' && in_class {
                    in_class = false;
                } else if !in_class {
                    if c == '(' {
                        depth += 1;
                    } else if c == ')' {
                        depth -= 1;
                        if depth == 0 {
                            return (i + 1, true);
                        }
                    }
                }
            }
            (pat.len(), false)
        }
        _ => (1, false),
    }
}

fn atom_matches_char(atom: &[char], ch: char) -> bool {
    if atom.is_empty() {
        return false;
    }
    match atom[0] {
        '.' => true,
        '\\' => atom.get(1).copied().is_some_and(|e| match e {
            'd' => ch.is_ascii_digit(),
            'w' => ch.is_ascii_alphanumeric() || ch == '_',
            's' => ch.is_whitespace(),
            lit => ch == lit,
        }),
        '[' => {
            let inner = &atom[1..atom.len().saturating_sub(1)];
            let (negated, body) = match inner.first() {
                Some('^') => (true, &inner[1..]),
                _ => (false, inner),
            };
            let mut i = 0;
            let mut matched = false;
            while i < body.len() {
                let start = body[i];
                if start == '\\' && i + 1 < body.len() {
                    if ch == body[i + 1] {
                        matched = true;
                    }
                    i += 2;
                    continue;
                }
                if i + 2 < body.len() && body[i + 1] == '-' {
                    let end = body[i + 2];
                    if ch >= start && ch <= end {
                        matched = true;
                    }
                    i += 3;
                } else {
                    if ch == start {
                        matched = true;
                    }
                    i += 1;
                }
            }
            if negated { !matched } else { matched }
        }
        lit => ch == lit,
    }
}

/// Return true if `value` matches any pattern in `patterns`.
pub fn matches_any(patterns: &[String], value: &str) -> bool {
    patterns.iter().any(|p| pattern_matches(p, value))
}

// ---------------------------------------------------------------------------
// Placeholders, stone variants, mod priorities, tag substitutions
// ---------------------------------------------------------------------------

/// Expand tag patterns containing `{placeholder}` tokens using `placeholders`.
/// Preserves deterministic order and deduplicates results.
pub fn expand_tag_patterns(
    patterns: &[String],
    placeholders: &BTreeMap<String, Vec<String>>,
) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for raw in patterns {
        let mut work = vec![raw.clone()];
        for (key, values) in placeholders {
            let token = format!("{{{key}}}");
            let mut next = Vec::new();
            for item in work {
                if item.contains(&token) {
                    for val in values {
                        next.push(item.replace(&token, val));
                    }
                } else {
                    next.push(item);
                }
            }
            work = next;
        }
        for expanded in work {
            if !expanded.contains('{') && !expanded.contains('}') {
                out.insert(normalize_id(&expanded));
            }
        }
    }
    out
}

/// Stone variant classifier matching upstream `StoneVariantsImpl`.
/// Prefers `c:ores_in_ground/<variant>` item/block tags (longest variant wins),
/// falling back to the path prefix heuristic (`deepslate_`, `end_stone_`, etc.).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoneVariants {
    /// Variants sorted longest-first so `end_stone` matches before `stone`.
    variants: Vec<String>,
    /// Optional `item_or_block_id -> stone_variant` populated from `c:ores_in_ground/<variant>` tags.
    tag_variants: BTreeMap<String, String>,
}

impl StoneVariants {
    pub fn new(variants: &[String]) -> Self {
        Self::with_tag_variants(variants, &BTreeMap::new(), &BTreeMap::new())
    }

    /// Build a classifier using both configured variant names and merged item/block tags
    /// (`c:ores_in_ground/<variant>`), matching upstream `StoneVariantsImpl.create`.
    pub fn with_tag_variants(
        variants: &[String],
        item_tags: &BTreeMap<String, BTreeSet<String>>,
        block_tags: &BTreeMap<String, BTreeSet<String>>,
    ) -> Self {
        let mut sorted: Vec<String> = variants
            .iter()
            .map(|v| v.trim().to_ascii_lowercase())
            .filter(|v| !v.is_empty())
            .collect();
        sorted.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
        sorted.dedup();

        let mut tag_variants: BTreeMap<String, String> = BTreeMap::new();
        for map in [item_tags, block_tags] {
            for v in &sorted {
                let tag_name = format!("c:ores_in_ground/{v}");
                if let Some(members) = map.get(&tag_name) {
                    let mapped = if v == "stone" {
                        String::new()
                    } else {
                        v.clone()
                    };
                    for raw_id in members {
                        let id = normalize_id(raw_id);
                        match tag_variants.get(&id) {
                            Some(existing) if existing.len() >= mapped.len() => {}
                            _ => {
                                tag_variants.insert(id, mapped.clone());
                            }
                        }
                    }
                }
            }
        }

        Self {
            variants: sorted,
            tag_variants,
        }
    }

    /// Return the stone variant prefix of an item id (`""` for default `"stone"` or no match).
    pub fn variant_of(&self, item_id: &str) -> &str {
        let norm = normalize_id(item_id);
        if let Some(v) = self.tag_variants.get(&norm) {
            return v.as_str();
        }
        let path = id_path(&norm);
        for v in &self.variants {
            let prefix_len = v.len();
            if path.starts_with(v.as_str())
                && path.as_bytes().get(prefix_len) == Some(&b'_')
                && path.contains("ore")
            {
                return if v == "stone" { "" } else { v.as_str() };
            }
        }
        ""
    }

    /// Return the ordered list of configured variants (longest first).
    pub fn variants(&self) -> &[String] {
        &self.variants
    }
}

/// Mod priority resolver matching upstream `ModPrioritiesImpl`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModPriorities {
    priorities: Vec<String>,
    overrides: BTreeMap<String, String>,
}

impl ModPriorities {
    pub fn new(priorities: Vec<String>, overrides: BTreeMap<String, String>) -> Self {
        let norm_overrides = overrides
            .into_iter()
            .map(|(tag, mod_id)| (normalize_id(&tag), mod_id))
            .collect();
        Self {
            priorities,
            overrides: norm_overrides,
        }
    }

    /// Rank of a mod namespace (lower is higher priority), or `None` if unlisted.
    pub fn rank_of(&self, namespace: &str) -> Option<usize> {
        self.priorities.iter().position(|m| m == namespace)
    }

    /// Return the override mod id configured for `tag`, if any.
    pub fn override_for(&self, tag: &str) -> Option<&str> {
        let norm = normalize_id(tag);
        self.overrides.get(&norm).map(String::as_str)
    }

    /// Find the target item matching the tag's explicit priority override, if present in `candidates`.
    pub fn find_priority_override_item<'a>(
        &self,
        tag: &str,
        candidates: &'a [String],
    ) -> Option<&'a str> {
        let override_mod = self.override_for(tag)?;
        candidates
            .iter()
            .find(|item| id_namespace(item) == override_mod)
            .map(String::as_str)
    }

    /// Find the winning target item among `candidates` for `tag`:
    /// checks `priority_overrides` first, then iterates `mod_priorities` in order.
    pub fn find_target_item<'a>(&self, tag: &str, candidates: &'a [String]) -> Option<&'a str> {
        if let Some(hit) = self.find_priority_override_item(tag, candidates) {
            return Some(hit);
        }
        for mod_id in &self.priorities {
            if let Some(hit) = candidates.iter().find(|item| id_namespace(item) == mod_id) {
                return Some(hit.as_str());
            }
        }
        None
    }

    /// Like `find_target_item`, but returns the lowest-priority-rank score among two items.
    /// Useful for choosing between competing crafting recipes.
    pub fn compare_items<'a>(&self, tag: Option<&str>, a: &'a str, b: &'a str) -> std::cmp::Ordering {
        let rank = |item: &'a str| -> (usize, usize, &'a str) {
            let ns = id_namespace(item);
            if let Some(t) = tag
                && self.override_for(t) == Some(ns)
            {
                return (0usize, 0usize, item);
            }
            match self.rank_of(ns) {
                Some(idx) => (1usize, idx, item),
                None => (2usize, usize::MAX, item),
            }
        };
        rank(a).cmp(&rank(b))
    }

    pub fn priorities(&self) -> &[String] {
        &self.priorities
    }
}

/// Bidirectional tag substitution table matching upstream `TagSubstitutionsImpl`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagSubstitutions {
    replaced_to_substitute: BTreeMap<String, String>,
    substitute_to_replaced: BTreeMap<String, BTreeSet<String>>,
}

impl TagSubstitutions {
    /// Build substitutions from `config.tag_substitutions` (`substitute -> {replaced...}`),
    /// keeping only tags that match `active_tag` predicate.
    pub fn from_config(raw: &BTreeMap<String, BTreeSet<String>>) -> Self {
        let mut replaced_to_substitute = BTreeMap::new();
        let mut substitute_to_replaced: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (sub_raw, replaced_set) in raw {
            let sub = normalize_id(sub_raw);
            for rep_raw in replaced_set {
                let rep = normalize_id(rep_raw);
                if rep == sub {
                    continue;
                }
                replaced_to_substitute.insert(rep.clone(), sub.clone());
                substitute_to_replaced
                    .entry(sub.clone())
                    .or_default()
                    .insert(rep);
            }
        }
        Self {
            replaced_to_substitute,
            substitute_to_replaced,
        }
    }

    /// Return the substitute tag for `tag`, if it is replaced.
    pub fn substitute_for(&self, tag: &str) -> Option<&str> {
        let norm = normalize_id(tag);
        self.replaced_to_substitute.get(&norm).map(String::as_str)
    }

    /// Return the canonical tag after following any substitution.
    pub fn canonical_tag(&self, tag: &str) -> String {
        let norm = normalize_id(tag);
        self.replaced_to_substitute
            .get(&norm)
            .cloned()
            .unwrap_or(norm)
    }

    /// Return all replaced tags pointing to `substitute`.
    pub fn replaced_by(&self, substitute: &str) -> Option<&BTreeSet<String>> {
        let norm = normalize_id(substitute);
        self.substitute_to_replaced.get(&norm)
    }

    /// Merge all items from replaced tags into their substitute tags.
    pub fn apply_to_tags(&self, tags: &mut BTreeMap<String, BTreeSet<String>>) -> usize {
        let mut added = 0usize;
        for (sub, replaced_set) in &self.substitute_to_replaced {
            let mut to_add = BTreeSet::new();
            for rep in replaced_set {
                if let Some(items) = tags.get(rep) {
                    to_add.extend(items.iter().cloned());
                }
            }
            if !to_add.is_empty() {
                let entry = tags.entry(sub.clone()).or_default();
                let before = entry.len();
                entry.extend(to_add);
                added += entry.len() - before;
            }
        }
        added
    }

    pub fn len(&self) -> usize {
        self.replaced_to_substitute.len()
    }

    pub fn is_empty(&self) -> bool {
        self.replaced_to_substitute.is_empty()
    }
}

/// Tag inheritance policy helper matching upstream `TagInheritance`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TagInheritancePolicy {
    pub mode: InheritanceMode,
    pub rules: BTreeMap<String, BTreeSet<String>>,
}

impl TagInheritancePolicy {
    pub fn new(mode: InheritanceMode, rules: BTreeMap<String, BTreeSet<String>>) -> Self {
        let normalized = rules
            .into_iter()
            .map(|(tag, pats)| (normalize_id(&tag), pats))
            .collect();
        Self {
            mode,
            rules: normalized,
        }
    }

    /// Return whether target item of `unified_tag` should inherit `other_tag`.
    /// Matches upstream `TagInheritance$Options.shouldInherit(otherTag, unifiedTags)`:
    /// rule keys are the inherited `other_tag`, and patterns match `unified_tag`.
    pub fn should_inherit(&self, unified_tag: &str, other_tag: &str) -> bool {
        let u = normalize_id(unified_tag);
        let o = normalize_id(other_tag);
        let matched = self
            .rules
            .get(&o)
            .is_some_and(|pats| pats.iter().any(|p| pattern_matches(p, &u)));
        match self.mode {
            InheritanceMode::Allow => matched,
            InheritanceMode::Deny => !matched,
        }
    }

    /// Return whether `other_tag` should be inherited given a collection of `unified_tags`.
    pub fn should_inherit_any(&self, unified_tags: &[&str], other_tag: &str) -> bool {
        let o = normalize_id(other_tag);
        let matched = self.rules.get(&o).is_some_and(|pats| {
            unified_tags.iter().any(|u| {
                let norm_u = normalize_id(u);
                pats.iter().any(|p| pattern_matches(p, &norm_u))
            })
        });
        match self.mode {
            InheritanceMode::Allow => matched,
            InheritanceMode::Deny => !matched,
        }
    }

    /// Compute `(target_item -> set of extra tags to add)` from current merged tags and lookup.
    pub fn compute_additions(
        &self,
        all_tags: &BTreeMap<String, BTreeSet<String>>,
        lookup: &UnificationLookup,
    ) -> BTreeMap<String, BTreeSet<String>> {
        let mut additions: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for unified_tag in lookup.tags() {
            let Some(members) = lookup.tag_entries(unified_tag) else {
                continue;
            };
            let Some(target) = lookup.tag_target_item(unified_tag) else {
                continue;
            };
            for (other_tag, other_items) in all_tags {
                if other_tag == unified_tag || !self.should_inherit(unified_tag, other_tag) {
                    continue;
                }
                if members.iter().any(|m| m != target && other_items.contains(m))
                    && !other_items.contains(target)
                {
                    additions
                        .entry(target.to_owned())
                        .or_default()
                        .insert(other_tag.clone());
                }
            }
        }
        additions
    }
}

/// Build Horizon `data_pack_files` overlay entries for `tags.json`'s `custom_tags`.
/// Uses `"replace": false` and `{"id": ..., "required": false}` so absent optional mods
/// never fail data-pack loading. Only emits tags with valid identifiers.
pub fn build_custom_tag_pack_files(config: &TagConfig) -> Vec<(String, Vec<u8>)> {
    let mut out = Vec::new();
    for (raw_tag, raw_items) in &config.custom_tags {
        if raw_items.is_empty() {
            continue;
        }
        let norm_tag = normalize_id(raw_tag);
        if !is_valid_id(&norm_tag) {
            continue;
        }
        let (ns, path) = split_id(&norm_tag);
        let values: Vec<Value> = raw_items
            .iter()
            .map(|raw| normalize_id(raw))
            .filter(|id| is_valid_id(id))
            .map(|id| {
                serde_json::json!({
                    "id": id,
                    "required": false
                })
            })
            .collect();
        if values.is_empty() {
            continue;
        }
        let payload = serde_json::json!({
            "replace": false,
            "values": values
        });
        if let Ok(bytes) = serde_json::to_vec(&payload) {
            out.push((format!("tags/{ns}:item/{path}"), bytes));
        }
    }
    out
}

// ---------------------------------------------------------------------------
// UnificationLookup
// ---------------------------------------------------------------------------

/// Summary counters for a built `UnificationLookup`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LookupStats {
    pub active_tags: usize,
    pub total_entries: usize,
    pub unified_mappings: usize,
    pub substituted_tags: usize,
}

/// Core deterministic lookup resolving items and tags to unified targets.
#[derive(Clone, Debug)]
pub struct UnificationLookup {
    priorities: ModPriorities,
    stone_variants: StoneVariants,
    substitutions: TagSubstitutions,
    ignored_items: Vec<String>,
    ignored_loot_tables: Vec<String>,
    ignored_recipe_types: Vec<String>,
    ignored_recipe_ids: Vec<String>,
    tags_to_entries: BTreeMap<String, Vec<String>>,
    item_to_tag: BTreeMap<String, String>,
    /// Precomputed `item_id -> target_item_id` for fast lookup on hot hooks.
    variant_targets: BTreeMap<String, String>,
}

impl Default for UnificationLookup {
    fn default() -> Self {
        Self::build(
            &AlmostUnifiedConfig::default(),
            &BTreeMap::new(),
        )
    }
}

impl UnificationLookup {
    /// Build a `UnificationLookup` from configuration and the server's merged item tags.
    pub fn build(
        config: &AlmostUnifiedConfig,
        raw_item_tags: &BTreeMap<String, BTreeSet<String>>,
    ) -> Self {
        Self::build_with_block_tags(config, raw_item_tags, &BTreeMap::new())
    }

    /// Build a `UnificationLookup` using both item and block tags so `c:ores_in_ground/<variant>`
    /// resolves ore stone variants identically to upstream `StoneVariantsImpl`.
    pub fn build_with_block_tags(
        config: &AlmostUnifiedConfig,
        raw_item_tags: &BTreeMap<String, BTreeSet<String>>,
        raw_block_tags: &BTreeMap<String, BTreeSet<String>>,
    ) -> Self {
        let mut merged_tags = raw_item_tags.clone();

        // Merge custom tags defined in tags.json
        for (tag_raw, items) in &config.tags.custom_tags {
            let tag = normalize_id(tag_raw);
            let entry = merged_tags.entry(tag).or_default();
            for item in items {
                entry.insert(normalize_id(item));
            }
        }

        // Apply tag substitutions
        let substitutions = TagSubstitutions::from_config(&config.tags.tag_substitutions);
        substitutions.apply_to_tags(&mut merged_tags);

        // Expand configured tag patterns using placeholders
        let expanded_tags =
            expand_tag_patterns(&config.unify.tags, &config.placeholders.placeholders);

        let priorities = ModPriorities::new(
            config.unify.mod_priorities.clone(),
            config.unify.priority_overrides.clone(),
        );
        let stone_variants = StoneVariants::with_tag_variants(
            &config.unify.stone_variants,
            &merged_tags,
            raw_block_tags,
        );

        let mut tags_to_entries: BTreeMap<String, Vec<String>> = BTreeMap::new();
        let mut item_to_tag: BTreeMap<String, String> = BTreeMap::new();

        for tag in expanded_tags {
            if matches_any(&config.unify.ignored_tags, &tag) {
                continue;
            }
            if substitutions.substitute_for(&tag).is_some() {
                continue;
            }
            let Some(members) = merged_tags.get(&tag) else {
                continue;
            };
            let filtered: Vec<String> = members
                .iter()
                .map(|m| normalize_id(m))
                .filter(|m| !matches_any(&config.unify.ignored_items, m))
                .collect();
            if filtered.is_empty() {
                continue;
            }
            for item in &filtered {
                item_to_tag.entry(item.clone()).or_insert_with(|| tag.clone());
            }
            tags_to_entries.insert(tag, filtered);
        }

        // Also register replaced tags in item_to_tag mapping pointing to substitute tag
        for (rep, sub) in &substitutions.replaced_to_substitute {
            if let Some(members) = merged_tags.get(rep) {
                if tags_to_entries.contains_key(sub) {
                    for m in members {
                        let norm = normalize_id(m);
                        if !matches_any(&config.unify.ignored_items, &norm) {
                            item_to_tag.entry(norm).or_insert_with(|| sub.clone());
                        }
                    }
                }
            }
        }

        // Precompute variant-aware targets
        let mut variant_targets = BTreeMap::new();
        for (tag, members) in &tags_to_entries {
            if is_ore_tag(tag) {
                // Group ore members by stone variant so deepslate iron ore only unifies to deepslate iron ore.
                let mut by_variant: BTreeMap<String, Vec<String>> = BTreeMap::new();
                for m in members {
                    let v = stone_variants.variant_of(m).to_owned();
                    by_variant.entry(v).or_default().push(m.clone());
                }
                for group in by_variant.values() {
                    if let Some(target) = priorities.find_target_item(tag, group) {
                        for m in group {
                            if m != target {
                                variant_targets.insert(m.clone(), target.to_owned());
                            }
                        }
                    }
                }
            } else if let Some(target) = priorities.find_target_item(tag, members) {
                for m in members {
                    if m != target {
                        variant_targets.insert(m.clone(), target.to_owned());
                    }
                }
            }
        }

        Self {
            priorities,
            stone_variants,
            substitutions,
            ignored_items: config.unify.ignored_items.clone(),
            ignored_loot_tables: config.unify.ignored_loot_tables.clone(),
            ignored_recipe_types: config.unify.ignored_recipe_types.clone(),
            ignored_recipe_ids: config.unify.ignored_recipe_ids.clone(),
            tags_to_entries,
            item_to_tag,
            variant_targets,
        }
    }

    pub fn priorities(&self) -> &ModPriorities {
        &self.priorities
    }

    pub fn stone_variants(&self) -> &StoneVariants {
        &self.stone_variants
    }

    pub fn substitutions(&self) -> &TagSubstitutions {
        &self.substitutions
    }

    pub fn tags(&self) -> impl Iterator<Item = &str> {
        self.tags_to_entries.keys().map(String::as_str)
    }

    pub fn tag_entries(&self, tag: &str) -> Option<&[String]> {
        let canonical = self.substitutions.canonical_tag(tag);
        self.tags_to_entries.get(&canonical).map(Vec::as_slice)
    }

    pub fn relevant_tag(&self, item_id: &str) -> Option<&str> {
        let norm = normalize_id(item_id);
        self.item_to_tag.get(&norm).map(String::as_str)
    }

    /// Return the target unified item for `tag` (ignoring stone variants).
    pub fn tag_target_item(&self, tag: &str) -> Option<&str> {
        let canonical = self.substitutions.canonical_tag(tag);
        let members = self.tags_to_entries.get(&canonical)?;
        self.priorities.find_target_item(&canonical, members)
    }

    /// Return the unified target item for `item_id` (respecting stone variants for ores).
    /// Returns `None` if the item is ignored, unknown, or already the target.
    pub fn variant_item_target(&self, item_id: &str) -> Option<&str> {
        let norm = normalize_id(item_id);
        if matches_any(&self.ignored_items, &norm) {
            return None;
        }
        self.variant_targets.get(&norm).map(String::as_str)
    }

    /// Return whether `loot_table_id` is excluded from loot unification.
    pub fn is_ignored_loot_table(&self, loot_table_id: &str) -> bool {
        let norm = normalize_id(loot_table_id);
        matches_any(&self.ignored_loot_tables, &norm)
    }

    /// Return whether `recipe_type` is excluded from recipe unification.
    pub fn is_ignored_recipe_type(&self, recipe_type: &str) -> bool {
        let norm = normalize_id(recipe_type);
        matches_any(&self.ignored_recipe_types, &norm)
    }

    /// Return whether `recipe_id` is excluded from recipe unification.
    pub fn is_ignored_recipe_id(&self, recipe_id: &str) -> bool {
        if recipe_id.is_empty() {
            return false;
        }
        let norm = normalize_id(recipe_id);
        matches_any(&self.ignored_recipe_ids, &norm)
    }

    /// Return whether a recipe (by optional type and optional id) is excluded from unification.
    pub fn is_ignored_recipe(&self, recipe_type: Option<&str>, recipe_id: Option<&str>) -> bool {
        if let Some(rt) = recipe_type
            && self.is_ignored_recipe_type(rt)
        {
            return true;
        }
        if let Some(rid) = recipe_id
            && self.is_ignored_recipe_id(rid)
        {
            return true;
        }
        false
    }

    /// Pick the winning recipe index among matching crafting recipes (`results`).
    /// Prefers recipes whose output item is unified to itself (highest mod priority),
    /// preserving index order on ties.
    pub fn choose_crafting_recipe(&self, results: &[&str]) -> usize {
        self.choose_crafting_recipe_with_ids(&[], results)
    }

    /// Pick the winning recipe index among matching crafting recipes, using output item priority
    /// first (for unified tag siblings) and breaking identical-output ties by recipe namespace priority.
    pub fn choose_crafting_recipe_with_ids(&self, recipe_ids: &[&str], results: &[&str]) -> usize {
        if results.len() <= 1 {
            return 0;
        }
        let mut best_idx = 0usize;
        for i in 1..results.len() {
            let a = normalize_id(results[best_idx]);
            let b = normalize_id(results[i]);
            let tag_a = self.relevant_tag(&a);
            let tag_b = self.relevant_tag(&b);
            if a == b {
                if let (Some(ra), Some(rb)) = (recipe_ids.get(best_idx), recipe_ids.get(i)) {
                    let rank_a = self.priorities.rank_of(id_namespace(ra)).unwrap_or(usize::MAX);
                    let rank_b = self.priorities.rank_of(id_namespace(rb)).unwrap_or(usize::MAX);
                    if rank_b < rank_a {
                        best_idx = i;
                    }
                }
            } else if let (Some(ta), Some(tb)) = (tag_a, tag_b)
                && ta == tb
                && self.priorities.compare_items(Some(ta), &b, &a) == std::cmp::Ordering::Less
            {
                best_idx = i;
            }
        }
        best_idx
    }

    /// Compute summary statistics for commands/logging.
    pub fn stats(&self) -> LookupStats {
        let total_entries: usize = self.tags_to_entries.values().map(Vec::len).sum();
        LookupStats {
            active_tags: self.tags_to_entries.len(),
            total_entries,
            unified_mappings: self.variant_targets.len(),
            substituted_tags: self.substitutions.len(),
        }
    }
}

// ---------------------------------------------------------------------------
// Loot table JSON unification (mirrors LootTableMixin / LootPoolMixin / LootItemMixin)
// ---------------------------------------------------------------------------

/// Recursively unify `minecraft:item` entry `"name"` fields inside a loot table JSON.
/// Returns `(changed, remapped_count)`.
pub fn unify_loot_table_json(
    table_id: &str,
    table: &mut Value,
    lookup: &UnificationLookup,
) -> (bool, usize) {
    if lookup.is_ignored_loot_table(table_id) {
        return (false, 0);
    }
    let mut remapped = 0usize;
    if let Some(pools) = table.get_mut("pools").and_then(Value::as_array_mut) {
        for pool in pools {
            if let Some(entries) = pool.get_mut("entries").and_then(Value::as_array_mut) {
                for entry in entries {
                    remapped += unify_loot_entry_json(entry, lookup);
                }
            }
        }
    }
    (remapped > 0, remapped)
}

fn unify_loot_entry_json(entry: &mut Value, lookup: &UnificationLookup) -> usize {
    let Some(obj) = entry.as_object_mut() else {
        return 0;
    };
    let entry_type = obj
        .get("type")
        .and_then(Value::as_str)
        .map(normalize_id)
        .unwrap_or_default();

    let mut remapped = 0usize;
    if entry_type == "minecraft:item"
        && let Some(name_val) = obj.get_mut("name")
        && let Some(name_str) = name_val.as_str()
        && let Some(target) = lookup.variant_item_target(name_str)
        && normalize_id(name_str) != target
    {
        *name_val = Value::String(target.to_owned());
        remapped += 1;
    }

    if let Some(children) = obj.get_mut("children").and_then(Value::as_array_mut) {
        for child in children {
            remapped += unify_loot_entry_json(child, lookup);
        }
    }
    remapped
}

// ---------------------------------------------------------------------------
// Recipe JSON comparison & duplicate detection (mirrors JsonCompare + RecipeLink)
// ---------------------------------------------------------------------------

/// A lightweight recipe snapshot passed into duplicate detection.
#[derive(Clone, Debug)]
pub struct RecipeRecord {
    pub id: String,
    pub recipe_type: String,
    pub json: Value,
}

/// A detected duplicate group with the winning recipe and shadowed duplicates.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplicateGroup {
    pub recipe_type: String,
    pub winner: String,
    pub duplicates: Vec<String>,
}

/// Summary of duplicate recipe detection.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DuplicateReport {
    pub total_recipes: usize,
    pub duplicate_groups: Vec<DuplicateGroup>,
    pub total_duplicates: usize,
}

/// Normalize a recipe JSON object by removing ignored fields, optionally collapsing implicit
/// `"count": 1` on `item`/`tag`/`id` objects, and sorting object keys.
pub fn canonicalize_recipe_json(value: &Value, settings: &CompareSettings) -> Value {
    canonicalize_inner(value, settings, true)
}

/// Normalize a recipe JSON object taking `recipe_type` into account.
/// For `minecraft:crafting_shaped` when `pattern` and `key` are in `ignored_fields`
/// (upstream default override), matches upstream `JsonCompare.compareShaped` by replacing
/// raw pattern characters and key symbols with the canonical resolved ingredient matrix.
/// Returns `None` if a shaped recipe references an undefined key character.
pub fn canonicalize_recipe_for_type(
    recipe_type: &str,
    value: &Value,
    settings: &CompareSettings,
) -> Option<Value> {
    let mut canon = canonicalize_inner(value, settings, true);
    let norm_type = normalize_id(recipe_type);
    if norm_type == "minecraft:crafting_shaped"
        && settings.is_ignored("pattern")
        && settings.is_ignored("key")
        && let Some(obj) = value.as_object()
        && obj.contains_key("pattern")
        && obj.contains_key("key")
    {
        let matrix = canonicalize_shaped_matrix(obj, settings)?;
        if let Some(out_obj) = canon.as_object_mut() {
            out_obj.insert("__almostunified_shaped_matrix__".to_owned(), matrix);
        }
    }
    Some(canon)
}

fn canonicalize_shaped_matrix(obj: &Map<String, Value>, settings: &CompareSettings) -> Option<Value> {
    let pattern_rows: Vec<&str> = match obj.get("pattern")? {
        Value::Array(arr) => arr.iter().map(Value::as_str).collect::<Option<Vec<_>>>()?,
        Value::String(s) => vec![s.as_str()],
        _ => return None,
    };
    let key_obj = obj.get("key")?.as_object()?;
    let mut key_map: BTreeMap<char, Value> = BTreeMap::new();
    for (k, v) in key_obj {
        let mut chars = k.chars();
        let ch = chars.next()?;
        if chars.next().is_some() {
            return None;
        }
        key_map.insert(ch, canonicalize_inner(v, settings, false));
    }

    let mut rows_out = Vec::with_capacity(pattern_rows.len());
    for row in pattern_rows {
        let mut cells = Vec::with_capacity(row.len());
        for ch in row.chars() {
            if ch == ' ' {
                cells.push(Value::Null);
            } else if let Some(val) = key_map.get(&ch) {
                cells.push(val.clone());
            } else {
                return None;
            }
        }
        rows_out.push(Value::Array(cells));
    }
    Some(Value::Array(rows_out))
}

fn is_implicit_count_one(map: &Map<String, Value>) -> bool {
    let sanitize_keys = map
        .keys()
        .filter(|k| matches!(k.as_str(), "item" | "tag" | "id"))
        .count();
    if sanitize_keys != 1 {
        return false;
    }
    map.get("count")
        .and_then(|v| v.as_u64())
        .is_some_and(|c| c == 1)
}

fn canonicalize_inner(value: &Value, settings: &CompareSettings, is_root: bool) -> Value {
    match value {
        Value::Object(map) => {
            let strip_count_one =
                !is_root && settings.handle_implicit_counts && is_implicit_count_one(map);
            let mut out = Map::new();
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            for k in keys {
                if is_root && settings.is_ignored(k) {
                    continue;
                }
                if is_root && settings.rules.contains_key(k) {
                    // Rule-compared numeric fields are resolved during winner selection, not equality.
                    continue;
                }
                if strip_count_one && k == "count" {
                    continue;
                }
                out.insert(k.clone(), canonicalize_inner(&map[k], settings, false));
            }
            Value::Object(out)
        }
        Value::Array(arr) => {
            Value::Array(arr.iter().map(|v| canonicalize_inner(v, settings, false)).collect())
        }
        other => other.clone(),
    }
}

/// Compare two recipe JSON objects using `settings` rules.
/// Returns `Ordering::Less` when `a` is preferred over `b`.
pub fn compare_recipe_rules(a: &Value, b: &Value, settings: &CompareSettings) -> std::cmp::Ordering {
    for (field, rule) in &settings.rules {
        let va = a.get(field).and_then(Value::as_f64).unwrap_or(0.0);
        let vb = b.get(field).and_then(Value::as_f64).unwrap_or(0.0);
        let ord = match rule {
            CompareRuleKind::Higher => vb.total_cmp(&va),
            CompareRuleKind::Lower => va.total_cmp(&vb),
        };
        if ord != std::cmp::Ordering::Equal {
            return ord;
        }
    }
    std::cmp::Ordering::Equal
}

/// Detect duplicate recipes using configured rules, overrides, ignored types/ids, and mod priorities.
pub fn detect_duplicates(
    recipes: &[RecipeRecord],
    config: &DuplicateConfig,
    priorities: &ModPriorities,
) -> DuplicateReport {
    let mut buckets: BTreeMap<(String, String), Vec<&RecipeRecord>> = BTreeMap::new();
    let mut total_recipes = 0usize;

    for r in recipes {
        let rtype = normalize_id(&r.recipe_type);
        let rid = normalize_id(&r.id);
        if matches_any(&config.ignored_recipe_types, &rtype)
            || matches_any(&config.ignored_recipe_ids, &rid)
        {
            continue;
        }
        let settings = config
            .override_duplicate_rules
            .get(&rtype)
            .unwrap_or(&config.default_duplicate_rules);
        let Some(canon) = canonicalize_recipe_for_type(&rtype, &r.json, settings) else {
            total_recipes += 1;
            continue;
        };
        let key = serde_json::to_string(&canon).unwrap_or_default();
        let group_type = if config.compare_all {
            "almostunified:all".to_owned()
        } else {
            rtype
        };
        buckets.entry((group_type, key)).or_default().push(r);
        total_recipes += 1;
    }

    let mut duplicate_groups = Vec::new();
    let mut total_duplicates = 0usize;

    for ((rtype, _), mut group) in buckets {
        if group.len() < 2 {
            continue;
        }
        let settings = config
            .override_duplicate_rules
            .get(&rtype)
            .unwrap_or(&config.default_duplicate_rules);
        group.sort_by(|a, b| {
            compare_recipe_rules(&a.json, &b.json, settings).then_with(|| {
                let rank_a = priorities.rank_of(id_namespace(&a.id)).unwrap_or(usize::MAX);
                let rank_b = priorities.rank_of(id_namespace(&b.id)).unwrap_or(usize::MAX);
                rank_a.cmp(&rank_b).then_with(|| a.id.cmp(&b.id))
            })
        });
        let winner = group[0].id.clone();
        let duplicates: Vec<String> = group[1..].iter().map(|r| r.id.clone()).collect();
        total_duplicates += duplicates.len();
        duplicate_groups.push(DuplicateGroup {
            recipe_type: rtype,
            winner,
            duplicates,
        });
    }

    DuplicateReport {
        total_recipes,
        duplicate_groups,
        total_duplicates,
    }
}

// ---------------------------------------------------------------------------
// WorldStripper state machine (mirrors WorldStripper.java)
// ---------------------------------------------------------------------------

/// Return whether a block id looks like an ore block when tag data is unavailable.
pub fn is_ore_block_id_heuristic(block_id: &str) -> bool {
    let path = id_path(block_id);
    path.ends_with("_ore") || path == "ancient_debris"
}

/// Return whether a block tag name identifies an ore block (matches upstream `WorldStripper`
/// predicate `tag.location().toString().startsWith("c:ores")`).
pub fn is_ore_block_tag_name(tag_name: &str) -> bool {
    normalize_id(tag_name).starts_with("c:ores")
}

/// Map a Horizon `prepare_block_craft` block kind id to its corresponding recipe type id.
pub fn block_kind_to_recipe_type(kind: &str) -> Option<&'static str> {
    match normalize_id(kind).as_str() {
        "minecraft:furnace" => Some("minecraft:smelting"),
        "minecraft:blast_furnace" => Some("minecraft:blasting"),
        "minecraft:smoker" => Some("minecraft:smoking"),
        "minecraft:campfire" | "minecraft:soul_campfire" => Some("minecraft:campfire_cooking"),
        "minecraft:crafter" => Some("minecraft:crafting_shaped"),
        _ => None,
    }
}

/// Exact upstream removal predicate for `/almostunified strip`:
/// never removes air, bedrock, blocks with block entities, or ores.
pub fn should_strip_block(is_air: bool, is_bedrock: bool, has_block_entity: bool, is_ore: bool) -> bool {
    !is_air && !is_bedrock && !has_block_entity && !is_ore
}

/// Deterministic bounded 3D cursor for stripping terrain around a player column by column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StripJob {
    pub dimension: String,
    pub min_x: i32,
    pub max_x: i32,
    pub min_y: i32,
    pub max_y: i32,
    pub min_z: i32,
    pub max_z: i32,
    pub cur_x: i32,
    pub cur_y: i32,
    pub cur_z: i32,
    pub inspected: u64,
    pub removed: u64,
    pub total: u64,
    done: bool,
}

impl StripJob {
    /// Create a new strip job centered at `(center_x, center_z)` with clamped radius `0..=128`.
    pub fn new(
        dimension: String,
        center_x: i32,
        center_z: i32,
        radius: i32,
        min_y: i32,
        max_y_exclusive: i32,
    ) -> Self {
        let r = radius.clamp(0, STRIP_MAX_RADIUS);
        let min_x = center_x - r;
        let max_x = center_x + r;
        let min_z = center_z - r;
        let max_z = center_z + r;
        let max_y = max_y_exclusive.saturating_sub(1);
        let done = min_y > max_y;
        let side = u64::from(r as u32) * 2 + 1;
        let height = if done {
            0
        } else {
            (i64::from(max_y) - i64::from(min_y) + 1) as u64
        };
        let total = side * side * height;
        Self {
            dimension,
            min_x,
            max_x,
            min_y,
            max_y,
            min_z,
            max_z,
            cur_x: min_x,
            cur_y: min_y,
            cur_z: min_z,
            inspected: 0,
            removed: 0,
            total,
            done,
        }
    }

    pub fn is_done(&self) -> bool {
        self.done
    }

    pub fn remaining(&self) -> u64 {
        self.total.saturating_sub(self.inspected)
    }

    /// Yield the next block coordinate to inspect, advancing the cursor.
    pub fn next_pos(&mut self) -> Option<[i32; 3]> {
        if self.done {
            return None;
        }
        let pos = [self.cur_x, self.cur_y, self.cur_z];
        self.inspected += 1;
        self.cur_z += 1;
        if self.cur_z > self.max_z {
            self.cur_z = self.min_z;
            self.cur_x += 1;
            if self.cur_x > self.max_x {
                self.cur_x = self.min_x;
                self.cur_y += 1;
                if self.cur_y > self.max_y {
                    self.done = true;
                }
            }
        }
        Some(pos)
    }
}

// ---------------------------------------------------------------------------
// Command response formatting
// ---------------------------------------------------------------------------

pub fn format_help_lines() -> Vec<String> {
    vec![
        "--------------------".to_owned(),
        "AlmostUnified Commands".to_owned(),
        "/almostunified strip [radius] - removes non-ore, non-bedrock blocks (0..128)".to_owned(),
        "/almostunified status - show unification lookup and runtime counters".to_owned(),
        "/almostunified lookup <item:id> - inspect unified target for an item".to_owned(),
        "/almostunified tag <tag:id> - inspect tag members and winning item".to_owned(),
        "/almostunified duplicates - list detected duplicate recipe groups".to_owned(),
        "/almostunified dump - write overview/tags/duplicates/unification dump files".to_owned(),
        "/almostunified reload - reload configs and rebuild lookup".to_owned(),
        "--------------------".to_owned(),
    ]
}

#[allow(clippy::too_many_arguments)]
pub fn format_status(
    stats: LookupStats,
    priorities_count: usize,
    loot_unification: bool,
    loot_tables_unified: u64,
    loot_drops_remapped: u64,
    duplicates_found: usize,
    strip_remaining: Option<u64>,
) -> String {
    format_status_extended(
        stats,
        priorities_count,
        loot_unification,
        loot_tables_unified,
        loot_drops_remapped,
        0,
        0,
        duplicates_found,
        strip_remaining,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn format_status_extended(
    stats: LookupStats,
    priorities_count: usize,
    loot_unification: bool,
    loot_tables_unified: u64,
    loot_drops_remapped: u64,
    crafts_unified: u64,
    block_crafts_unified: u64,
    duplicates_found: usize,
    strip_remaining: Option<u64>,
) -> String {
    let strip = match strip_remaining {
        Some(rem) => format!("active({rem} left)"),
        None => "idle".to_owned(),
    };
    format!(
        "AlmostUnified: tags={} entries={} unified={} substitutions={} priorities={} loot_unification={} loot_tables={} loot_drops={} crafts={} block_crafts={} duplicates={} strip={}",
        stats.active_tags,
        stats.total_entries,
        stats.unified_mappings,
        stats.substituted_tags,
        priorities_count,
        loot_unification,
        loot_tables_unified,
        loot_drops_remapped,
        crafts_unified,
        block_crafts_unified,
        duplicates_found,
        strip,
    )
}

/// Summarize duplicate recipes for `/almostunified duplicates`.
pub fn format_duplicates(report: &DuplicateReport, limit: usize) -> Vec<String> {
    let mut lines = vec![format!(
        "AlmostUnified duplicates: groups={} duplicates={} scanned={}",
        report.duplicate_groups.len(),
        report.total_duplicates,
        report.total_recipes,
    )];
    for group in report.duplicate_groups.iter().take(limit) {
        lines.push(format!(
            "  [{}] winner={} shadowed=[{}]",
            group.recipe_type,
            group.winner,
            group.duplicates.join(", ")
        ));
    }
    if report.duplicate_groups.len() > limit {
        lines.push(format!(
            "  ... and {} more groups (use /almostunified dump)",
            report.duplicate_groups.len() - limit
        ));
    }
    lines
}

/// Format `dumps/overview.txt` matching upstream `DebugHandler`.
#[allow(clippy::too_many_arguments)]
pub fn format_debug_overview(
    stats: LookupStats,
    priorities: &[String],
    duplicates: &DuplicateReport,
    loot_unification: bool,
    crafts_unified: u64,
    block_crafts_unified: u64,
    loot_tables_unified: u64,
    loot_drops_remapped: u64,
) -> String {
    format!(
        "# Statistics:\n\
         Active Tags: {}\n\
         Total Tag Entries: {}\n\
         Unified Mappings: {}\n\
         Substituted Tags: {}\n\
         Mod Priorities: {}\n\
         Recipes Scanned: {}\n\
         Duplicate Groups: {}\n\
         Total Duplicates: {}\n\
         Loot Unification: {}\n\
         Loot Tables Unified: {}\n\
         Loot Drops Remapped: {}\n\
         Crafts Unified: {}\n\
         Block Crafts Unified: {}\n",
        stats.active_tags,
        stats.total_entries,
        stats.unified_mappings,
        stats.substituted_tags,
        priorities.join(", "),
        duplicates.total_recipes,
        duplicates.duplicate_groups.len(),
        duplicates.total_duplicates,
        loot_unification,
        loot_tables_unified,
        loot_drops_remapped,
        crafts_unified,
        block_crafts_unified,
    )
}

/// Format `dumps/tags.txt` matching upstream `DebugHandler`.
pub fn format_debug_tags(lookup: &UnificationLookup) -> String {
    let mut out = String::new();
    for tag in lookup.tags() {
        let target = lookup.tag_target_item(tag).unwrap_or("none");
        let members = lookup.tag_entries(tag).unwrap_or(&[]);
        out.push_str(&format!("#{tag} (target={target}) {{\n"));
        for m in members {
            out.push_str(&format!("\t{m}\n"));
        }
        out.push_str("}\n\n");
    }
    out
}

/// Format `dumps/duplicates.txt` matching upstream `DebugHandler`.
pub fn format_debug_duplicates(report: &DuplicateReport) -> String {
    let mut out = format!(
        "# Statistics:\nRecipes Scanned: {}\nDuplicate Groups: {}\nTotal Duplicates: {}\n\n",
        report.total_recipes,
        report.duplicate_groups.len(),
        report.total_duplicates
    );
    for group in &report.duplicate_groups {
        out.push_str(&format!("{} -> {} {{\n", group.recipe_type, group.winner));
        for dup in &group.duplicates {
            out.push_str(&format!("\t{dup}\n"));
        }
        out.push_str("}\n\n");
    }
    out
}

/// Format `dumps/unification.txt` matching upstream `DebugHandler`.
pub fn format_debug_unification(lookup: &UnificationLookup) -> String {
    let mut out = String::new();
    for (from, to) in &lookup.variant_targets {
        let tag = lookup.relevant_tag(from).unwrap_or("unknown");
        out.push_str(&format!("#{tag}: {from} -> {to}\n"));
    }
    out
}

/// Format an optional advanced (F3+H) client tooltip line for items belonging to a unified tag.
pub fn format_tooltip_line(item_id: &str, lookup: &UnificationLookup) -> Option<String> {
    let norm = normalize_id(item_id);
    let tag = lookup.relevant_tag(&norm)?;
    match lookup.variant_item_target(&norm) {
        Some(target) if target != norm => Some(format!("AlmostUnified: #{tag} -> {target}")),
        _ => Some(format!("AlmostUnified: Unified (#{tag})")),
    }
}

pub fn format_lookup(item_id: &str, lookup: &UnificationLookup) -> String {
    let norm = normalize_id(item_id);
    match lookup.relevant_tag(&norm) {
        Some(tag) => {
            let target = lookup
                .variant_item_target(&norm)
                .unwrap_or(norm.as_str());
            let variant = lookup.stone_variants().variant_of(&norm);
            let variant_disp = if variant.is_empty() { "default" } else { variant };
            format!(
                "AlmostUnified lookup {norm}: tag=#{tag} variant={variant_disp} target={target}"
            )
        }
        None => format!("AlmostUnified lookup {norm}: not in any unified tag"),
    }
}

pub fn format_tag(tag_id: &str, lookup: &UnificationLookup) -> String {
    let norm = normalize_id(tag_id);
    match lookup.tag_entries(&norm) {
        Some(members) => {
            let target = lookup.tag_target_item(&norm).unwrap_or("none");
            format!(
                "AlmostUnified tag #{norm}: target={target} members={} [{}]",
                members.len(),
                members.join(", ")
            )
        }
        None => format!("AlmostUnified tag #{norm}: not unified or empty"),
    }
}
