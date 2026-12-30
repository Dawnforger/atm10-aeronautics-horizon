//! Pure domain rules for Polymorphic Energistics (`polyeng`).
//!
//! Zero Horizon types — unit-tested standalone in `tests/logic/`.
//!
//! Clean-room Rust port matching every class in `polyeng-0.4.1.jar`:
//! - `PolymorphicEnergistics` (`MOD_ID`, `SELECT_ACTION`, terminal factory dispatch)
//! - `BaseTerminalWidget` (sprite pairs, `selectRecipe` validation & action dispatch)
//! - `CraftingTerminalWidget` + `AE2WTLibIntegration` (`WCTMenu` Y-offset rule)
//! - `PatternTerminalWidget` (`EncodingMode::CRAFTING` render/click gating)
//! - `CraftingTermMenuMixin` (`onServerDataSync`, player-scoped recipe override)
//! - `PatternEncodingTermMenuMixin` (`currentRecipe` reset on `setItem` / action)
//! - `MEStorageScreenMixin` (`resetWidgetOffsets` on `toggleTerminalStyle`)

use std::collections::{HashMap, HashSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "polyeng";

/// Upstream AE2 client action string registered on crafting and pattern encoding menus.
pub const SELECT_ACTION: &str = "polyeng$selectRecipe";

/// Custom play payload channel for client->server recipe selection requests.
pub const SELECT_CHANNEL: &str = "polyeng:select_recipe";

/// Optional dependency mod IDs detected at runtime.
pub const AE2_MOD_ID: &str = "ae2";
pub const AE2WTLIB_MOD_ID: &str = "ae2wtlib";
pub const POLYMORPH_MOD_ID: &str = "polymorph";

/// Known AE2 / AE2WTLib terminal menu IDs targeted by `polyeng`.
pub const AE2_CRAFTING_TERM_MENU: &str = "ae2:crafting_term";
pub const AE2_PATTERN_ENCODING_TERM_MENU: &str = "ae2:pattern_encoding_term";
pub const AE2WTLIB_WCT_MENU: &str = "ae2wtlib:wireless_crafting_term";

/// `CraftingTerminalWidget.getYPos()` offset passed to `AE2WTLibIntegration.getWidgetYPos`.
/// Upstream bytecode passes `bipush -19` and computes `outputSlotY - (-19) = outputSlotY + 19`.
pub const AE2WTLIB_Y_OFFSET: i32 = -19;

/// Dimensions of the extracted LGPLv3.0 GUI sprites (`assets/polyeng/textures/gui/sprites/*.png`).
pub const OUTPUT_BUTTON_SIZE: f32 = 25.0;
pub const SELECTOR_BUTTON_SIZE: f32 = 16.0;

/// Horizontal spacing between output option buttons in the popup row.
pub const OUTPUT_BUTTON_GAP: f32 = 2.0;

/// Maximum serialized payload size accepted on `polyeng:select_recipe`.
pub const MAX_PAYLOAD_BYTES: usize = 256;

/// Maximum recipe ID length accepted by payload/command parsing.
pub const MAX_RECIPE_ID_LEN: usize = 192;

/// Wire tag bytes for [`SelectMessage`].
const TAG_SELECT_RECIPE: u8 = 1;
const TAG_CLEAR: u8 = 2;
const TAG_SET_MODE: u8 = 3;

/// Base sprite pair mirroring `net.minecraft.client.gui.components.WidgetSprites`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WidgetSprites {
    /// Normal (unfocused) sprite resource ID.
    pub enabled: &'static str,
    /// Highlighted (hovered/focused) sprite resource ID.
    pub highlighted: &'static str,
}

/// Output choice button sprite pair (`BaseTerminalWidget.OUTPUT`).
pub const SPRITES_OUTPUT: WidgetSprites = WidgetSprites {
    enabled: "polyeng:output_button",
    highlighted: "polyeng:output_button_highlighted",
};

/// Currently selected output button sprite pair (`BaseTerminalWidget.CURRENT_OUTPUT`).
pub const SPRITES_CURRENT_OUTPUT: WidgetSprites = WidgetSprites {
    enabled: "polyeng:current_output",
    highlighted: "polyeng:current_output_highlighted",
};

/// Popup toggle button sprite pair (`BaseTerminalWidget.SELECTOR`).
pub const SPRITES_SELECTOR: WidgetSprites = WidgetSprites {
    enabled: "polyeng:selector_button",
    highlighted: "polyeng:selector_button_highlighted",
};

/// Terminal menu variants supported by Polymorphic Energistics.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TerminalKind {
    /// `appeng.menu.me.items.CraftingTermMenu` / `CraftingTermScreen`.
    CraftingTerminal,
    /// `de.mari_023.ae2wtlib.wct.WCTMenu` (subtype of `CraftingTermMenu`).
    WirelessCraftingTerminal,
    /// `appeng.menu.me.items.PatternEncodingTermMenu` / `PatternEncodingTermScreen`.
    PatternEncodingTerminal,
}

/// AE2 pattern encoding modes (`appeng.parts.encoding.EncodingMode`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EncodingMode {
    /// Standard crafting pattern mode (only mode where `PatternTerminalWidget` is active).
    #[default]
    Crafting,
    /// Processing pattern mode (widget hidden and ignores clicks).
    Processing,
    /// Smithing table pattern mode (widget hidden and ignores clicks).
    SmithingTable,
    /// Stonecutting pattern mode (widget hidden and ignores clicks).
    Stonecutting,
}

impl EncodingMode {
    /// Parse a case-insensitive mode name for `/polyeng mode <mode>`.
    pub fn parse(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "crafting" | "craft" => Some(Self::Crafting),
            "processing" | "process" => Some(Self::Processing),
            "smithing" | "smithing_table" => Some(Self::SmithingTable),
            "stonecutting" | "stonecutter" => Some(Self::Stonecutting),
            _ => None,
        }
    }

    /// Canonical lowercase mode identifier.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Crafting => "crafting",
            Self::Processing => "processing",
            Self::SmithingTable => "smithing_table",
            Self::Stonecutting => "stonecutting",
        }
    }

    fn to_byte(self) -> u8 {
        match self {
            Self::Crafting => 0,
            Self::Processing => 1,
            Self::SmithingTable => 2,
            Self::Stonecutting => 3,
        }
    }

    fn from_byte(b: u8) -> Option<Self> {
        match b {
            0 => Some(Self::Crafting),
            1 => Some(Self::Processing),
            2 => Some(Self::SmithingTable),
            3 => Some(Self::Stonecutting),
            _ => None,
        }
    }
}

/// Returns `true` if `id` is a valid lowercase mod ID or `namespace:path` resource ID.
pub fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_RECIPE_ID_LEN
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b':' | b'/'))
}

/// Returns `true` if `id` is a valid namespaced resource identifier (`ns:path`).
pub fn is_valid_resource_id(id: &str) -> bool {
    if id.len() > MAX_RECIPE_ID_LEN {
        return false;
    }
    let Some((ns, path)) = id.split_once(':') else {
        return false;
    };
    !ns.is_empty()
        && !path.is_empty()
        && !path.contains(':')
        && ns
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.'))
        && is_valid_id(path)
}

/// Classify a menu identifier as an AE2/AE2WTLib terminal supported by `polyeng`.
///
/// Mirrors the `instanceof` checks in `PolymorphicEnergistics` and `AE2WTLibIntegration`.
pub fn classify_terminal_menu(menu_id: Option<&str>) -> Option<TerminalKind> {
    let id = menu_id?;
    match id {
        AE2WTLIB_WCT_MENU => Some(TerminalKind::WirelessCraftingTerminal),
        AE2_CRAFTING_TERM_MENU => Some(TerminalKind::CraftingTerminal),
        AE2_PATTERN_ENCODING_TERM_MENU => Some(TerminalKind::PatternEncodingTerminal),
        _ => None,
    }
}

/// Exact port of `CraftingTerminalWidget.getYPos()` + `AE2WTLibIntegration.getWidgetYPos()`.
///
/// When `ae2wtlib` is loaded and the menu is a `WCTMenu` (`WirelessCraftingTerminal`),
/// returns `output_slot_y - offset` (upstream calls with `offset = -19`, yielding `output_slot_y + 19`).
/// Otherwise returns `default_y`.
pub fn ae2wtlib_widget_y(
    kind: TerminalKind,
    output_slot_y: i32,
    offset: i32,
    default_y: i32,
    ae2wtlib_loaded: bool,
) -> i32 {
    if ae2wtlib_loaded && kind == TerminalKind::WirelessCraftingTerminal {
        output_slot_y.saturating_sub(offset)
    } else {
        default_y
    }
}

/// Axis-aligned rectangle `[x, y, width, height]` in GUI pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    /// Convert to Horizon `DrawContext` `[x, y, w, h]` array.
    pub fn to_array(self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }

    /// Inclusive top-left, exclusive bottom-right hit test.
    pub fn contains(self, point: [f32; 2]) -> bool {
        point[0] >= self.x
            && point[0] < self.x + self.w
            && point[1] >= self.y
            && point[1] < self.y + self.h
    }
}

/// Computed widget geometry for a terminal overlay.
#[derive(Clone, Debug, PartialEq)]
pub struct WidgetLayout {
    /// Toggle button opening/closing the conflict list (`selector_button`, 16x16).
    pub selector: Rect,
    /// Popup buttons for each matching recipe (`output_button` / `current_output`, 25x25).
    pub popup_buttons: Vec<(usize, Rect)>,
}

/// Compute screen-space coordinates for the selector button and optional popup row.
///
/// Matches Polymorph's `PlayerRecipesWidget` placement above the output slot, with
/// `AE2WTLibIntegration` adjusting `y` by `-AE2WTLIB_Y_OFFSET` (+19) on WCT menus.
pub fn compute_widget_layout(
    kind: TerminalKind,
    screen_origin: [f32; 2],
    output_slot_rel: [i32; 2],
    ae2wtlib_loaded: bool,
    conflict_count: usize,
    popup_open: bool,
) -> WidgetLayout {
    let default_y = output_slot_rel[1] - (SELECTOR_BUTTON_SIZE as i32) - 4;
    let selector_rel_y = ae2wtlib_widget_y(
        kind,
        output_slot_rel[1],
        AE2WTLIB_Y_OFFSET,
        default_y,
        ae2wtlib_loaded,
    );
    let selector = Rect {
        x: screen_origin[0] + output_slot_rel[0] as f32 + 4.0,
        y: screen_origin[1] + selector_rel_y as f32,
        w: SELECTOR_BUTTON_SIZE,
        h: SELECTOR_BUTTON_SIZE,
    };

    let mut popup_buttons = Vec::new();
    if popup_open && conflict_count > 1 {
        let count = conflict_count.min(9);
        let row_w =
            (count as f32) * OUTPUT_BUTTON_SIZE + ((count.saturating_sub(1)) as f32) * OUTPUT_BUTTON_GAP;
        let start_x = selector.x + (SELECTOR_BUTTON_SIZE - row_w) * 0.5;
        let row_y = selector.y - OUTPUT_BUTTON_SIZE - 4.0;
        for i in 0..count {
            popup_buttons.push((
                i,
                Rect {
                    x: start_x + (i as f32) * (OUTPUT_BUTTON_SIZE + OUTPUT_BUTTON_GAP),
                    y: row_y,
                    w: OUTPUT_BUTTON_SIZE,
                    h: OUTPUT_BUTTON_SIZE,
                },
            ));
        }
    }

    WidgetLayout {
        selector,
        popup_buttons,
    }
}

/// Per-terminal menu state mirroring `CraftingTermMenuMixin`, `PatternEncodingTermMenuMixin`,
/// and `MEStorageScreenMixin`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminalMenuState {
    pub kind: TerminalKind,
    pub encoding_mode: EncodingMode,
    /// Mirrors `PatternEncodingTermMenuMixin.currentRecipe`.
    pub current_recipe: Option<String>,
    /// Set by `onServerDataSync` or `polyeng$selectRecipe` until refreshed.
    pub output_sync_pending: bool,
    /// Set by `MEStorageScreenMixin.toggleTerminalStyle` until layout recomputes.
    pub widget_offsets_dirty: bool,
    /// Whether the recipe choice popup is expanded on the client.
    pub popup_open: bool,
}

impl TerminalMenuState {
    pub fn new(kind: TerminalKind) -> Self {
        Self {
            kind,
            encoding_mode: EncodingMode::Crafting,
            current_recipe: None,
            output_sync_pending: false,
            widget_offsets_dirty: false,
            popup_open: false,
        }
    }

    /// Returns `true` when the widget should render and accept mouse clicks.
    ///
    /// Mirrors `PatternTerminalWidget.render` / `mouseClicked`, which check
    /// `menu.mode == EncodingMode.CRAFTING`.
    pub fn is_widget_active(&self) -> bool {
        match self.kind {
            TerminalKind::CraftingTerminal | TerminalKind::WirelessCraftingTerminal => true,
            TerminalKind::PatternEncodingTerminal => self.encoding_mode == EncodingMode::Crafting,
        }
    }

    /// Mirrors `PatternEncodingTermMenuMixin.resetRecipe` (injected at `setItem` HEAD).
    pub fn on_set_item_slot(&mut self) {
        if self.kind == TerminalKind::PatternEncodingTerminal {
            self.current_recipe = None;
        }
    }

    /// Mirrors `CraftingTermMenuMixin.onServerDataSync`.
    pub fn on_server_data_sync(&mut self) {
        if matches!(
            self.kind,
            TerminalKind::CraftingTerminal | TerminalKind::WirelessCraftingTerminal
        ) {
            self.output_sync_pending = true;
        }
    }

    /// Mirrors `MEStorageScreenMixin.toggleTerminalStyle` -> `resetWidgetOffsets()`.
    pub fn on_toggle_terminal_style(&mut self) {
        self.widget_offsets_dirty = true;
    }

    /// Consume the dirty offset flag when recomputing layout.
    pub fn take_offsets_dirty(&mut self) -> bool {
        std::mem::take(&mut self.widget_offsets_dirty)
    }

    /// Mirrors the `"polyeng$selectRecipe"` client action handler registered on both menus.
    pub fn on_select_action(&mut self, recipe_id: &str) {
        if self.kind == TerminalKind::PatternEncodingTerminal {
            self.current_recipe = None;
        }
        self.current_recipe = Some(recipe_id.to_owned());
        self.output_sync_pending = true;
    }

    /// Change the encoding mode on a pattern terminal; hides popup if leaving crafting mode.
    pub fn set_encoding_mode(&mut self, mode: EncodingMode) {
        self.encoding_mode = mode;
        if mode != EncodingMode::Crafting && self.kind == TerminalKind::PatternEncodingTerminal {
            self.popup_open = false;
        }
    }
}

/// Snapshot of the most recent crafting conflict observed for a player.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConflictSnapshot {
    pub recipes: Vec<String>,
    pub result_ids: Vec<String>,
    pub grid_signature: u64,
    pub width: u32,
}

/// Deterministic FNV-1a hasher suitable for reproducible crafting-grid signatures.
#[derive(Clone, Copy, Debug)]
pub struct Fnv1aHasher(u64);

impl Default for Fnv1aHasher {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Fnv1aHasher {
    /// Hash raw bytes in order.
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 ^= u64::from(b);
            self.0 = self.0.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }

    /// Return the accumulated 64-bit hash.
    pub fn finish_u64(self) -> u64 {
        self.0
    }
}

impl std::hash::Hasher for Fnv1aHasher {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        self.write_bytes(bytes);
    }
}

/// Deterministic FNV-1a signature for a crafting grid (item IDs + counts + width).
pub fn grid_signature(width: u32, cells: &[(Option<&str>, u32)]) -> u64 {
    let mut hasher = Fnv1aHasher::default();
    hasher.write_bytes(&width.to_le_bytes());
    for (item, count) in cells {
        match item {
            Some(id) => {
                hasher.write_bytes(&[1]);
                hasher.write_bytes(id.as_bytes());
                hasher.write_bytes(&count.to_le_bytes());
            }
            None => hasher.write_bytes(&[0]),
        }
    }
    hasher.finish_u64()
}

/// Client->server payload messages sent on [`SELECT_CHANNEL`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectMessage {
    /// Player selected a specific recipe ID (`polyeng$selectRecipe`).
    SelectRecipe(String),
    /// Clear the player's explicit `polyeng` selection override.
    Clear,
    /// Update the pattern encoding terminal mode (for active-mode gating).
    SetMode(EncodingMode),
}

impl SelectMessage {
    /// Encode into bounded opaque bytes for `PayloadBytes`.
    pub fn encode(&self) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        match self {
            Self::SelectRecipe(id) => {
                if !is_valid_resource_id(id) {
                    return None;
                }
                let bytes = id.as_bytes();
                let len = u16::try_from(bytes.len()).ok()?;
                out.push(TAG_SELECT_RECIPE);
                out.extend_from_slice(&len.to_le_bytes());
                out.extend_from_slice(bytes);
            }
            Self::Clear => out.push(TAG_CLEAR),
            Self::SetMode(mode) => {
                out.push(TAG_SET_MODE);
                out.push(mode.to_byte());
            }
        }
        (out.len() <= MAX_PAYLOAD_BYTES).then_some(out)
    }

    /// Decode and strictly validate bytes received from a client.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.is_empty() || bytes.len() > MAX_PAYLOAD_BYTES {
            return None;
        }
        match bytes[0] {
            TAG_SELECT_RECIPE => {
                if bytes.len() < 3 {
                    return None;
                }
                let len = u16::from_le_bytes([bytes[1], bytes[2]]) as usize;
                if len == 0 || bytes.len() != 3 + len {
                    return None;
                }
                let id = std::str::from_utf8(&bytes[3..]).ok()?;
                if !is_valid_resource_id(id) {
                    return None;
                }
                Some(Self::SelectRecipe(id.to_owned()))
            }
            TAG_CLEAR if bytes.len() == 1 => Some(Self::Clear),
            TAG_SET_MODE if bytes.len() == 2 => Some(Self::SetMode(EncodingMode::from_byte(bytes[1])?)),
            _ => None,
        }
    }
}

/// Outcome of applying a selection update to [`SelectionStore`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SelectOutcome {
    /// New preferred recipe stored and player queued for crafting refresh.
    Applied(String),
    /// Preferred recipe was already set to this value.
    Unchanged(String),
    /// Rejected because the recipe ID is not valid.
    InvalidId,
    /// Rejected because the recipe ID is not in the currently active conflict set.
    NotInAvailableRecipes,
    /// Previous override removed and player queued for crafting refresh.
    Cleared,
    /// No override was active.
    AlreadyClear,
}

/// Pure-Rust per-player recipe selection and terminal state store.
///
/// Used identically by both the `crafting_recipe_choice` hook (fast read-only lookup)
/// and the command / payload handlers.
#[derive(Default)]
pub struct SelectionStore {
    preferred: HashMap<u128, String>,
    terminals: HashMap<u128, TerminalMenuState>,
    conflicts: HashMap<u128, ConflictSnapshot>,
    pending_refresh: HashSet<u128>,
}

impl SelectionStore {
    pub fn new() -> Self {
        Self::default()
    }

    /// Look up the index of the player's explicitly selected recipe within `recipes`.
    ///
    /// Returns `None` when the player has no `polyeng` preference or their preference does not
    /// match any candidate, leaving `event.choice` untouched so `polymorph` (or vanilla index 0)
    /// retains control.
    pub fn choose_index(&self, player: u128, recipes: &[String]) -> Option<u32> {
        let wanted = self.preferred.get(&player)?;
        recipes
            .iter()
            .position(|candidate| candidate == wanted)
            .and_then(|idx| u32::try_from(idx).ok())
    }

    /// Return the player's currently preferred recipe ID, if any.
    pub fn preferred(&self, player: u128) -> Option<&str> {
        self.preferred.get(&player).map(String::as_str)
    }

    /// Record the latest matching recipe candidates for `player`.
    pub fn record_conflicts(
        &mut self,
        player: u128,
        recipes: &[String],
        result_ids: &[String],
        grid_sig: u64,
        width: u32,
    ) {
        if recipes.len() <= 1 {
            self.conflicts.remove(&player);
            return;
        }
        self.conflicts.insert(
            player,
            ConflictSnapshot {
                recipes: recipes.to_vec(),
                result_ids: result_ids.to_vec(),
                grid_signature: grid_sig,
                width,
            },
        );
    }

    /// Get the last recorded conflict snapshot for `player`.
    pub fn last_conflicts(&self, player: u128) -> Option<&ConflictSnapshot> {
        self.conflicts.get(&player)
    }

    /// Select a preferred recipe ID for `player`.
    ///
    /// If `require_in_conflicts` is true, mirrors `BaseTerminalWidget.selectRecipe` checking
    /// `RecipeManager.byKey(id).ifPresent(...)` against the active candidate list.
    pub fn select_recipe(
        &mut self,
        player: u128,
        recipe_id: &str,
        require_in_conflicts: bool,
    ) -> SelectOutcome {
        if !is_valid_resource_id(recipe_id) {
            return SelectOutcome::InvalidId;
        }
        if require_in_conflicts {
            let found = self
                .conflicts
                .get(&player)
                .is_some_and(|c| c.recipes.iter().any(|r| r == recipe_id));
            if !found {
                return SelectOutcome::NotInAvailableRecipes;
            }
        }
        if self.preferred.get(&player).map(String::as_str) == Some(recipe_id) {
            return SelectOutcome::Unchanged(recipe_id.to_owned());
        }
        self.preferred.insert(player, recipe_id.to_owned());
        self.pending_refresh.insert(player);
        if let Some(term) = self.terminals.get_mut(&player) {
            term.on_select_action(recipe_id);
        }
        SelectOutcome::Applied(recipe_id.to_owned())
    }

    /// Pick a recipe by 0-based index from the player's last recorded conflict list.
    pub fn pick_index(&mut self, player: u128, index: i32) -> Result<String, &'static str> {
        if index < 0 {
            return Err("index must be >= 0");
        }
        let recipe = self
            .conflicts
            .get(&player)
            .and_then(|c| c.recipes.get(index as usize))
            .cloned()
            .ok_or("no conflicting recipe at that index")?;
        let _ = self.select_recipe(player, &recipe, false);
        Ok(recipe)
    }

    /// Clear any explicit recipe preference for `player`.
    pub fn clear_player(&mut self, player: u128) -> SelectOutcome {
        if self.preferred.remove(&player).is_some() {
            self.pending_refresh.insert(player);
            if let Some(term) = self.terminals.get_mut(&player) {
                term.current_recipe = None;
                term.output_sync_pending = true;
            }
            SelectOutcome::Cleared
        } else {
            SelectOutcome::AlreadyClear
        }
    }

    /// Ensure a [`TerminalMenuState`] exists for `player` and return it mutably.
    pub fn terminal_mut(&mut self, player: u128, kind: TerminalKind) -> &mut TerminalMenuState {
        self.terminals
            .entry(player)
            .and_modify(|s| {
                if s.kind != kind {
                    *s = TerminalMenuState::new(kind);
                }
            })
            .or_insert_with(|| TerminalMenuState::new(kind))
    }

    /// Inspect a player's terminal menu state.
    pub fn terminal(&self, player: u128) -> Option<&TerminalMenuState> {
        self.terminals.get(&player)
    }

    /// Update the pattern encoding mode for `player`.
    pub fn set_encoding_mode(&mut self, player: u128, mode: EncodingMode) {
        let state = self
            .terminals
            .entry(player)
            .or_insert_with(|| TerminalMenuState::new(TerminalKind::PatternEncodingTerminal));
        state.set_encoding_mode(mode);
    }

    /// Clean up transient menu state when `player` closes a menu.
    pub fn on_menu_closed(&mut self, player: u128) {
        self.conflicts.remove(&player);
        if let Some(term) = self.terminals.get_mut(&player) {
            term.popup_open = false;
            term.output_sync_pending = false;
        }
    }

    /// Drain all players waiting for `PlayerRef::crafting_changed(host)` in deterministic order.
    pub fn take_pending_refreshes(&mut self) -> Vec<u128> {
        if self.pending_refresh.is_empty() {
            return Vec::new();
        }
        let mut out: Vec<u128> = self.pending_refresh.drain().collect();
        out.sort_unstable();
        out
    }

    /// Number of players with an active preferred recipe override.
    pub fn override_count(&self) -> usize {
        self.preferred.len()
    }
}

/// Format a concise status line for `/polyeng status`.
pub fn format_status(
    ae2_loaded: bool,
    ae2wtlib_loaded: bool,
    polymorph_loaded: bool,
    preferred: Option<&str>,
    conflict_count: usize,
    mode: EncodingMode,
) -> String {
    format!(
        "polyeng ready (ae2={}, ae2wtlib={}, polymorph={}, selected={}, conflicts={}, mode={})",
        ae2_loaded,
        ae2wtlib_loaded,
        polymorph_loaded,
        preferred.unwrap_or("none"),
        conflict_count,
        mode.as_str()
    )
}

/// Format the player's current conflicting recipes for `/polyeng list`.
pub fn format_conflict_list(snapshot: Option<&ConflictSnapshot>, preferred: Option<&str>) -> String {
    let Some(snap) = snapshot else {
        return "polyeng: no active recipe conflicts".to_owned();
    };
    if snap.recipes.is_empty() {
        return "polyeng: no active recipe conflicts".to_owned();
    }
    let items: Vec<String> = snap
        .recipes
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let mark = if preferred == Some(id.as_str()) { "*" } else { "" };
            format!("[{i}]{mark} {id}")
        })
        .collect();
    format!("polyeng conflicts ({}): {}", snap.recipes.len(), items.join(", "))
}
