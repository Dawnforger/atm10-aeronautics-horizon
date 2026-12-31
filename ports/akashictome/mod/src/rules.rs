//! Pure domain rules for Akashic Tome (zero Horizon types; unit-tested in tests/logic).
//!
//! Clean-room Rust rewrite matching the mechanics and default configuration of
//! Akashic Tome (`AkashicTome-1.8-30.jar`).

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "akashictome";
/// Canonical item ID for the unmorphed Akashic Tome.
pub const TOME_ID: &str = "akashictome:tome";
/// Namespace representing vanilla / unmorphed tome state.
pub const MINECRAFT: &str = "minecraft";

/// Data component IDs registered by this mod.
pub const COMP_TOOL_CONTENT: &str = "akashictome:tool_content";
pub const COMP_IS_MORPHED: &str = "akashictome:is_morphed";
pub const COMP_OG_DISPLAY_NAME: &str = "akashictome:og_display_name";
pub const COMP_DEFINED_MOD: &str = "akashictome:defined_mod";
pub const COMP_CUSTOM_TOME_NAME: &str = "akashictome:custom_tome_name";

/// Custom network payload channels (matching upstream ids).
pub const CHANNEL_MORPH: &str = "akashictome:morph_tome";
pub const CHANNEL_UNMORPH: &str = "akashictome:unmorph_tome";

/// Custom crafting recipe serializer ID.
pub const RECIPE_ATTACHMENT: &str = "akashictome:attachment";

/// Default colour constants (ARGB) for tooltip & HUD lines.
pub const COLOR_WHITE: u32 = 0xFFFF_FFFF;
pub const COLOR_GRAY: u32 = 0xFFAA_AAAA;
pub const COLOR_GREEN: u32 = 0xFF55_FF55;
pub const COLOR_AQUA: u32 = 0xFF55_FFFF;

/// Maximum UTF-8 byte length accepted in a morph payload's mod id.
pub const MAX_MOD_ID_BYTES: usize = 256;

/// Default whitelisted items from `ConfigHandler.java`.
pub const DEFAULT_WHITELISTED_ITEMS: &[&str] = &[
    "roots:runedtablet",
    "opencomputers:tool:4",
    "immersiveengineering:tool:3",
    "integrateddynamics:on_the_dynamics_of_integration",
    "theoneprobe:probenote",
    "evilcraft:origins_of_darkness",
    "draconicevolution:info_tablet",
    "charset:tablet",
    "antiqueatlas:antique_atlas",
    "theurgy:grimiore",
    "tconstruct:materials_and_you",
    "tconstruct:puny_smelting",
    "tconstruct:mighty_smelting",
    "tconstruct:tinkers_gadgetry",
    "tconstruct:fantastic_foundry",
    "tetra:holo",
    "occultism:dictionary_of_spirits",
];

/// Default whitelisted name substrings from `ConfigHandler.java`.
pub const DEFAULT_WHITELISTED_NAMES: &[&str] = &[
    "book",
    "tome",
    "lexicon",
    "nomicon",
    "manual",
    "knowledge",
    "pedia",
    "compendium",
    "guide",
    "codex",
    "dictionary",
    "journal",
    "tablet",
    "grimoire",
    "bestiary",
];

/// Default blacklisted items from `ConfigHandler.java`.
pub const DEFAULT_BLACKLISTED_ITEMS: &[&str] = &[
    "primalmagick:lore_tablet_dirty",
    "primalmagick:lore_tablet_fragment",
];

/// Default mod alias mappings (`alias=target`) from `ConfigHandler.java`.
pub const DEFAULT_MOD_ALIASES: &[(&str, &str)] = &[
    ("nautralpledge", "botania"),
    ("thermalexpansion", "thermalfoundation"),
    ("thermaldynamics", "thermalfoundation"),
    ("thermalcultivation", "thermalfoundation"),
    ("redstonearsenal", "thermalfoundation"),
    ("rftoolsdim", "rftools"),
    ("rftoolspower", "rftools"),
    ("rftoolscontrol", "rftools"),
    ("ae2stuff", "appliedenergistics2"),
    ("animus", "bloodmagic"),
    ("integrateddynamics", "integratedtunnels"),
    ("mekanismgenerators", "mekanism"),
    ("mekanismtools", "mekanism"),
    ("deepresonance", "rftools"),
    ("xnet", "rftools"),
    ("buildcrafttransport", "buildcraft"),
    ("buildcraftfactory", "buildcraft"),
    ("buildcraftsilicon", "buildcraft"),
];

/// Pure configuration matching `ConfigHandler.java`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub all_items: bool,
    pub whitelisted_items: Vec<String>,
    pub whitelisted_names: Vec<String>,
    pub blacklisted_mods: Vec<String>,
    pub blacklisted_items: Vec<String>,
    pub mod_aliases: Vec<(String, String)>,
    pub hide_book_render: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            all_items: false,
            whitelisted_items: DEFAULT_WHITELISTED_ITEMS.iter().map(|s| (*s).to_string()).collect(),
            whitelisted_names: DEFAULT_WHITELISTED_NAMES.iter().map(|s| (*s).to_string()).collect(),
            blacklisted_mods: Vec::new(),
            blacklisted_items: DEFAULT_BLACKLISTED_ITEMS.iter().map(|s| (*s).to_string()).collect(),
            mod_aliases: DEFAULT_MOD_ALIASES
                .iter()
                .map(|(a, b)| ((*a).to_string(), (*b).to_string()))
                .collect(),
            hide_book_render: false,
        }
    }
}

/// Validates a namespaced resource id or bare identifier segment.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':')
        })
}

/// Extracts the namespace from a resource location (`"mod:item"` -> `"mod"`).
/// Defaults to `"minecraft"` when no colon is present.
pub fn namespace_of(id: &str) -> &str {
    match id.split_once(':') {
        Some((ns, _)) if !ns.is_empty() => ns,
        _ => MINECRAFT,
    }
}

/// Extracts the path from a resource location (`"mod:item"` -> `"item"`).
pub fn path_of(id: &str) -> &str {
    match id.split_once(':') {
        Some((_, path)) => path,
        None => id,
    }
}

/// Parses an `"alias=target"` entry using upstream's `.+?=.+` rule.
pub fn parse_alias_entry(entry: &str) -> Option<(String, String)> {
    let (lhs, rhs) = entry.split_once('=')?;
    if lhs.is_empty() || rhs.is_empty() {
        return None;
    }
    Some((lhs.to_ascii_lowercase(), rhs.to_ascii_lowercase()))
}

/// Resolves a mod id through the configured alias table (case-insensitive lookup
/// matching upstream `MorphingHandler.getModOrAlias`).
pub fn get_mod_or_alias(cfg: &Config, mod_id: &str) -> String {
    let low = mod_id.to_ascii_lowercase();
    for (alias, target) in &cfg.mod_aliases {
        if alias.eq_ignore_ascii_case(&low) {
            return target.clone();
        }
    }
    mod_id.to_string()
}

/// Returns the canonical mod id (after alias resolution) for an item id.
pub fn mod_from_item_id(cfg: &Config, item_id: &str) -> String {
    if item_id.is_empty() {
        return MINECRAFT.to_string();
    }
    get_mod_or_alias(cfg, namespace_of(item_id))
}

/// Returns `true` if the item is eligible to be attached to an Akashic Tome.
///
/// Mirrors `AttachementRecipe.isTarget` exactly:
/// 1. Empty items and existing Akashic Tomes (base or morphed) are rejected.
/// 2. Items whose resolved mod is `"minecraft"` are rejected.
/// 3. If `cfg.all_items` is `true`, accept immediately.
/// 4. Blacklisted mods are rejected.
/// 5. Explicit `whitelisted_items` (by `id` or `id:damage`) are accepted.
/// 6. Explicit `blacklisted_items` (by `id` or `id:damage`) are rejected.
/// 7. Any item whose lowercased path contains a `whitelisted_names` substring is accepted.
pub fn is_target(
    cfg: &Config,
    item_id: &str,
    damage: u32,
    is_tome: bool,
    is_morphed: bool,
) -> bool {
    if item_id.is_empty() || is_tome || is_morphed || item_id == TOME_ID {
        return false;
    }
    let resolved_mod = mod_from_item_id(cfg, item_id);
    if resolved_mod == MINECRAFT {
        return false;
    }
    if cfg.all_items {
        return true;
    }
    if cfg.blacklisted_mods.iter().any(|m| m == &resolved_mod) {
        return false;
    }
    let with_damage = format!("{item_id}:{damage}");
    if cfg
        .whitelisted_items
        .iter()
        .any(|w| w == item_id || w == &with_damage)
    {
        return true;
    }
    if cfg
        .blacklisted_items
        .iter()
        .any(|b| b == item_id || b == &with_damage)
    {
        return false;
    }
    let path_lower = path_of(item_id).to_ascii_lowercase();
    cfg.whitelisted_names
        .iter()
        .any(|sub| path_lower.contains(&sub.to_ascii_lowercase()))
}

/// Computes a collision-free `defined_mod` key for a newly attached book.
///
/// Mirrors `AttachementRecipe.assemble`: tries `base_mod`, then `base_mod0`..`base_mod98`.
pub fn unique_defined_mod(existing: &[String], base_mod: &str) -> String {
    let mut candidate = base_mod.to_string();
    let mut idx = 0u32;
    while existing.iter().any(|e| e == &candidate) && idx < 99 {
        candidate = format!("{base_mod}{idx}");
        idx += 1;
    }
    candidate
}

/// Formats the hover name of a morphed Akashic Tome.
///
/// Mirrors `MorphingHandler.makeMorphedStack`:
/// `"{base} (§a{og_name}§r)"` (default base `"Akashic Tome"`).
pub fn format_morphed_name(custom_tome_name: Option<&str>, og_name: &str) -> String {
    let base = custom_tome_name
        .filter(|s| !s.is_empty())
        .unwrap_or("Akashic Tome");
    format!("{base} (§a{og_name}§r)")
}

/// Formats a mod id into a readable fallback display name when the loader does not
/// supply one (`"applied_energistics"` -> `"Applied Energistics"`).
pub fn format_mod_display_name(mod_id: &str) -> String {
    if mod_id.is_empty() {
        return String::new();
    }
    let mut out = String::with_capacity(mod_id.len());
    let mut capitalize = true;
    for ch in mod_id.chars() {
        if ch == '_' || ch == '-' {
            out.push(' ');
            capitalize = true;
        } else if capitalize {
            for up in ch.to_uppercase() {
                out.push(up);
            }
            capitalize = false;
        } else {
            out.push(ch);
        }
    }
    out
}

/// Builds tooltip lines for an Akashic Tome holding `entries` (`(mod_id, item_display_name)`).
///
/// Returns `Vec<(text, argb_color)>`. Empty when there are no stored books.
pub fn build_tooltip_lines(entries: &[(String, String)], shift_down: bool) -> Vec<(String, u32)> {
    build_tooltip_lines_localized(entries, shift_down, None)
}

/// Builds tooltip lines using an optional translated shift-hint string from the client host.
pub fn build_tooltip_lines_localized(
    entries: &[(String, String)],
    shift_down: bool,
    shift_hint: Option<&str>,
) -> Vec<(String, u32)> {
    if entries.is_empty() {
        return Vec::new();
    }
    if !shift_down {
        let hint = shift_hint
            .filter(|s| !s.is_empty())
            .unwrap_or("§7Press §bSHIFT§7 to expand details");
        return vec![(hint.to_string(), COLOR_GRAY)];
    }
    let mut lines = Vec::new();
    let mut last_mod = String::new();
    for (mod_id, name) in entries {
        if name.is_empty() {
            continue;
        }
        if *mod_id != last_mod {
            lines.push((format_mod_display_name(mod_id), COLOR_AQUA));
            last_mod.clone_from(mod_id);
        }
        lines.push((format!("  - {name}"), COLOR_WHITE));
    }
    lines
}

/// Resolves a stored entry's effective mod key, ignoring empty `defined_mod` values.
pub fn resolve_defined_mod_key(cfg: &Config, defined_mod: Option<&str>, item_id: &str) -> String {
    if let Some(dm) = defined_mod.filter(|s| !s.is_empty()) {
        return dm.to_string();
    }
    mod_from_item_id(cfg, item_id)
}

/// Returns `true` when the crafting grid contains at least 2 slots (`canCraftInDimensions`).
pub fn can_craft_in_dimensions(width: usize, height: usize) -> bool {
    width.saturating_mul(height) >= 2
}

/// Whether `mod_id` is a base/unmorphed sentinel that should NOT be pushed back into
/// `tool_content` when morphing away from it.
pub fn is_tome_sentinel_mod(mod_id: &str) -> bool {
    mod_id.eq_ignore_ascii_case(MINECRAFT) || mod_id.eq_ignore_ascii_case(MOD_ID)
}

/// Computes centered grid slot positions (top-left of each `slot_size × slot_size` tile)
/// for the client book picker screen.
pub fn compute_picker_layout(
    count: usize,
    center: [f32; 2],
    slot_size: f32,
    gap: f32,
) -> Vec<[f32; 2]> {
    if count == 0 {
        return Vec::new();
    }
    let cols = (count as f32).sqrt().ceil().max(1.0) as usize;
    let cols = cols.min(7);
    let rows = count.div_ceil(cols);
    let step = slot_size + gap;
    let total_h = (rows as f32) * step - gap;
    let start_y = center[1] - total_h * 0.5;

    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let r = i / cols;
        let c = i % cols;
        let items_in_row = if r + 1 == rows { count - r * cols } else { cols };
        let row_w = (items_in_row as f32) * step - gap;
        let row_x = center[0] - row_w * 0.5;
        out.push([row_x + (c as f32) * step, start_y + (r as f32) * step]);
    }
    out
}

/// Encodes a `MessageMorphTome` payload (length-prefixed UTF-8).
pub fn encode_morph_payload(mod_id: &str) -> Vec<u8> {
    let bytes = mod_id.as_bytes();
    let len = bytes.len().min(MAX_MOD_ID_BYTES);
    let mut out = Vec::with_capacity(2 + len);
    out.extend_from_slice(&(len as u16).to_le_bytes());
    out.extend_from_slice(&bytes[..len]);
    out
}

/// Decodes a `MessageMorphTome` payload. Returns `None` on malformed or empty data.
pub fn decode_morph_payload(bytes: &[u8]) -> Option<String> {
    if bytes.len() < 2 {
        return None;
    }
    let len = u16::from_le_bytes([bytes[0], bytes[1]]) as usize;
    if len == 0 || len > MAX_MOD_ID_BYTES || bytes.len() != 2 + len {
        return None;
    }
    let s = std::str::from_utf8(&bytes[2..]).ok()?;
    Some(s.to_string())
}

/// Pure-Rust representation of a stored book inside an Akashic Tome (for unit tests
/// and state-machine verification).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BookEntry {
    pub item_id: String,
    pub defined_mod: String,
    pub display_name: String,
}

/// Pure-Rust state machine modeling an Akashic Tome stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TomeState {
    /// Currently active book, or `None` when in base `akashictome:tome` form.
    pub active: Option<BookEntry>,
    /// Stored books inside `akashictome:tool_content`.
    pub stored: Vec<BookEntry>,
    /// Preserved custom name of the tome (e.g. from an anvil).
    pub custom_tome_name: Option<String>,
}

impl Default for TomeState {
    fn default() -> Self {
        Self::new()
    }
}

impl TomeState {
    pub fn new() -> Self {
        Self {
            active: None,
            stored: Vec::new(),
            custom_tome_name: None,
        }
    }

    pub fn is_morphed(&self) -> bool {
        self.active.is_some()
    }

    pub fn current_mod(&self) -> &str {
        match &self.active {
            Some(book) => &book.defined_mod,
            None => MINECRAFT,
        }
    }

    /// Attaches a target book to the unmorphed tome (mirrors `AttachementRecipe.assemble`).
    pub fn attach(
        &mut self,
        cfg: &Config,
        item_id: &str,
        damage: u32,
        display_name: &str,
    ) -> Result<String, &'static str> {
        if self.is_morphed() {
            return Err("cannot attach to a morphed tome");
        }
        if !is_target(cfg, item_id, damage, false, false) {
            return Err("item is not a valid tome target");
        }
        let base_mod = mod_from_item_id(cfg, item_id);
        let existing: Vec<String> = self.stored.iter().map(|b| b.defined_mod.clone()).collect();
        let defined_mod = unique_defined_mod(&existing, &base_mod);
        self.stored.push(BookEntry {
            item_id: item_id.to_string(),
            defined_mod: defined_mod.clone(),
            display_name: display_name.to_string(),
        });
        Ok(defined_mod)
    }

    /// Finds a stored book matching `target_mod`: exact `defined_mod` match first,
    /// then fallback to alias-resolved item namespace.
    pub fn find_index_for_mod(&self, cfg: &Config, target_mod: &str) -> Option<usize> {
        self.stored
            .iter()
            .position(|b| b.defined_mod == target_mod)
            .or_else(|| {
                self.stored
                    .iter()
                    .position(|b| mod_from_item_id(cfg, &b.item_id) == target_mod)
            })
    }

    /// Morphs the tome to `target_mod` (or unmorphs when `target_mod == "minecraft"`).
    /// Returns `true` if the active form changed.
    pub fn morph_to(&mut self, cfg: &Config, target_mod: &str) -> bool {
        if self.current_mod() == target_mod {
            return false;
        }
        let prev = self.active.take();
        if let Some(prev_book) = prev {
            if !is_tome_sentinel_mod(&prev_book.defined_mod) {
                self.stored.push(prev_book);
            }
        }
        if target_mod == MINECRAFT {
            return true;
        }
        if let Some(idx) = self.find_index_for_mod(cfg, target_mod) {
            let next = self.stored.remove(idx);
            self.active = Some(next);
            true
        } else {
            // Match upstream: fallback to unmorphed base tome when target mod isn't present.
            true
        }
    }

    /// Unmorphs back to the base tome (`akashictome:tome`).
    pub fn unmorph(&mut self, cfg: &Config) -> bool {
        if !self.is_morphed() {
            return false;
        }
        self.morph_to(cfg, MINECRAFT)
    }

    /// Extracts the currently morphed book (mirrors Shift+Q `onItemDropped`).
    /// Returns the extracted clean book and leaves the tome unmorphed without re-inserting it.
    pub fn extract_active(&mut self) -> Option<BookEntry> {
        self.active.take()
    }

    /// Returns the display name of the tome in its current form.
    pub fn display_name(&self) -> String {
        match &self.active {
            Some(book) => format_morphed_name(self.custom_tome_name.as_deref(), &book.display_name),
            None => self
                .custom_tome_name
                .clone()
                .unwrap_or_else(|| "Akashic Tome".to_string()),
        }
    }
}
