//! Pure domain rules for TrashSlot (zero Horizon types; unit-tested in tests/logic).
//!
//! Clean-room Rust rewrite of TrashSlot's mechanics:
//! - Per-container slot layout, anchoring, edge-snapping (13 render styles), collision clamping
//! - Deletion rules (`#trashslot:cannot_delete` tag + configurable deny list)
//! - Survival single-item undo slot & stack splitting (left/right click) vs instant/creative delete
//! - Keybind gating (toggle, toggle lock, delete, delete all) in survival & creative
//! - First-time hint tracking and timed toast/hint lifecycle
//! - Compact, bounds-checked wire codecs for client<->server payload synchronization
//! - Clean-room procedural pixel-art trash-can icon rectangles (ARR-safe, zero copied assets)

use std::collections::{BTreeMap, BTreeSet};

/// Mod identifier used in Horizon namespaces.
pub const MOD_ID: &str = "trashslot";

/// Item tag that prevents items from being trashed.
pub const TAG_CANNOT_DELETE: &str = "trashslot:cannot_delete";

/// Key under player persistent data where the last trashed item is stored.
pub const PERSISTENT_KEY: &str = "TrashSlot";

/// Payload channel: client -> server click on the trash slot.
pub const PAYLOAD_CLICK: &str = "trashslot:trash_slot_click";
/// Payload channel: client -> server delete hovered slot (or -1 to empty trash slot).
pub const PAYLOAD_DELETE_FROM_SLOT: &str = "trashslot:delete_from_slot";
/// Payload channel: server -> client sync of the player's current trash slot stack.
pub const PAYLOAD_CONTENT: &str = "trashslot:trash_slot_content";

/// Distance in GUI pixels within which the trash slot snaps to a container edge.
pub const SNAP_SIZE: f32 = 16.0;

/// Default duration for hints shown next to the trash slot (milliseconds).
pub const HINT_DURATION_MS: u64 = 5_000;

/// Maximum serialized string length accepted by wire codecs.
const MAX_WIRE_STR_LEN: usize = 256;

/// All 13 render styles TrashSlot uses when lone or snapped to a container panel edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SlotRenderStyle {
    Lone,
    AttachTopCenter,
    AttachTopLeft,
    AttachTopRight,
    AttachBottomCenter,
    AttachBottomLeft,
    AttachBottomRight,
    AttachLeftCenter,
    AttachLeftTop,
    AttachLeftBottom,
    AttachRightCenter,
    AttachRightTop,
    AttachRightBottom,
}

impl SlotRenderStyle {
    /// Logical slot frame width (matching `LONE`).
    pub const fn width(self) -> i32 {
        28
    }

    /// Logical slot frame height (matching `LONE`).
    pub const fn height(self) -> i32 {
        28
    }

    /// Rendered tab width in GUI pixels.
    pub const fn render_width(self) -> i32 {
        match self {
            Self::Lone => 28,
            Self::AttachTopCenter
            | Self::AttachTopLeft
            | Self::AttachTopRight
            | Self::AttachBottomCenter
            | Self::AttachBottomLeft
            | Self::AttachBottomRight => 32,
            Self::AttachLeftCenter
            | Self::AttachLeftTop
            | Self::AttachLeftBottom
            | Self::AttachRightCenter
            | Self::AttachRightTop
            | Self::AttachRightBottom => 25,
        }
    }

    /// Rendered tab height in GUI pixels (matches upstream `SlotRenderStyle`).
    pub const fn render_height(self) -> i32 {
        match self {
            Self::Lone => 28,
            Self::AttachTopCenter
            | Self::AttachTopLeft
            | Self::AttachTopRight
            | Self::AttachBottomCenter
            | Self::AttachBottomLeft
            | Self::AttachBottomRight => 25,
            Self::AttachLeftCenter
            | Self::AttachLeftTop
            | Self::AttachLeftBottom
            | Self::AttachRightCenter
            | Self::AttachRightTop
            | Self::AttachRightBottom => 31,
        }
    }

    /// Offset from the rendered tab origin to the inner 16x16 item slot.
    pub const fn slot_offset(self) -> (i32, i32) {
        match self {
            Self::Lone => (6, 6),
            Self::AttachTopCenter | Self::AttachTopLeft => (8, 13),
            Self::AttachTopRight => (4, 13),
            Self::AttachBottomCenter | Self::AttachBottomLeft => (8, -1),
            Self::AttachBottomRight => (4, -1),
            Self::AttachLeftCenter | Self::AttachLeftTop => (13, 7),
            Self::AttachLeftBottom => (13, 4),
            Self::AttachRightCenter | Self::AttachRightTop => (-1, 7),
            Self::AttachRightBottom => (-1, 4),
        }
    }

    /// Offset from the anchored slot origin to the rendered tab origin.
    pub const fn render_offset(self) -> (i32, i32) {
        match self {
            Self::Lone => (0, 0),
            Self::AttachTopCenter | Self::AttachTopLeft => (0, 7),
            Self::AttachTopRight => (-4, 7),
            Self::AttachBottomCenter | Self::AttachBottomLeft => (0, -4),
            Self::AttachBottomRight => (-4, -4),
            Self::AttachLeftCenter | Self::AttachLeftTop => (7, 0),
            Self::AttachLeftBottom => (7, -3),
            Self::AttachRightCenter | Self::AttachRightTop => (-4, 0),
            Self::AttachRightBottom => (-4, -3),
        }
    }

    /// Extra Y nudge used on chest container screens (matches `ChestContainerLayout$1`).
    pub const fn chest_slot_offset_y(self) -> i32 {
        match self {
            Self::AttachBottomCenter
            | Self::AttachBottomLeft
            | Self::AttachBottomRight
            | Self::AttachLeftBottom
            | Self::AttachRightBottom => -1,
            _ => 0,
        }
    }

    /// Whether this style is attached to one of the four container edges.
    pub const fn is_attached(self) -> bool {
        !matches!(self, Self::Lone)
    }
}

/// How a snap guide constrains the slot during dragging.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnapType {
    Vertical,
    Horizontal,
    Fixed,
}

/// A snap target line or fixed point in container-panel GUI coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Snap {
    pub snap_type: SnapType,
    pub x: i32,
    pub y: i32,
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
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub const fn from_array(a: [f32; 4]) -> Self {
        Self {
            x: a[0],
            y: a[1],
            w: a[2],
            h: a[3],
        }
    }

    pub const fn to_array(self) -> [f32; 4] {
        [self.x, self.y, self.w, self.h]
    }

    pub fn contains(self, px: f32, py: f32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }

    pub fn intersects(self, other: Self) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }
}

/// Per-container saved slot placement and state.
#[derive(Clone, Debug, PartialEq)]
pub struct ContainerSettings {
    /// X offset relative to the anchored container point.
    pub slot_x: i32,
    /// Y offset relative to the anchored container point.
    pub slot_y: i32,
    /// Horizontal anchor fraction (0.0 left, 0.5 center, 1.0 right).
    pub anchor_x: f32,
    /// Vertical anchor fraction (0.0 top, 0.5 center, 1.0 bottom).
    pub anchor_y: f32,
    /// Whether the trash slot is visible on this container screen.
    pub enabled: bool,
    /// Whether the trash slot position is locked against dragging.
    pub locked: bool,
}

impl ContainerSettings {
    /// Build default settings for a container panel matching TrashSlot's defaults.
    pub fn default_for_panel(panel: Rect, enabled_by_default: bool) -> Self {
        let (dx, dy) = default_slot_pos(panel.w, panel.h);
        Self {
            slot_x: dx,
            slot_y: dy,
            anchor_x: 0.5,
            anchor_y: 0.5,
            enabled: enabled_by_default,
            locked: false,
        }
    }

    /// Compute the top-left GUI coordinate of the logical 28x28 slot box.
    pub fn anchored_origin(&self, panel: Rect) -> (f32, f32) {
        let x = panel.x + panel.w * self.anchor_x + self.slot_x as f32;
        let y = panel.y + panel.h * self.anchor_y + self.slot_y as f32;
        (x.round(), y.round())
    }

    /// Store a GUI coordinate back as an offset relative to the current anchor.
    pub fn set_from_gui_pos(&mut self, panel: Rect, gui_x: f32, gui_y: f32) {
        self.slot_x = (gui_x - (panel.x + panel.w * self.anchor_x)).round() as i32;
        self.slot_y = (gui_y - (panel.y + panel.h * self.anchor_y)).round() as i32;
    }
}

/// Default TrashSlot offset relative to container center `(0.5, 0.5)`.
/// Places the slot directly beneath the right-bottom edge of standard 176x166 screens
/// or neatly attached to the right edge so it never obscures inventory slots.
pub fn default_slot_pos(panel_w: f32, panel_h: f32) -> (i32, i32) {
    // Matches SimpleGuiContainerLayout: imageWidth / 2 - LONE.width()
    // Attached cleanly at bottom-right just under the panel when snapped,
    // matching TrashSlot's well-known default location.
    let _ = panel_h;
    let x = (panel_w * 0.5).floor() as i32 - SlotRenderStyle::Lone.width();
    let y = (panel_h * 0.5).floor() as i32;
    (x, y)
}

/// Resolved TrashSlot layout geometry for the current frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ResolvedSlotLayout {
    pub style: SlotRenderStyle,
    /// Origin of the logical 28x28 slot box.
    pub origin_x: f32,
    pub origin_y: f32,
    /// Drawn frame rectangle (clickable & exclusion area).
    pub frame: Rect,
    /// Inner 16x16 item slot rectangle.
    pub item_rect: Rect,
}

/// Compute the full frame & item slot geometry for `settings` against `panel`.
pub fn resolve_layout(
    panel: Rect,
    settings: &ContainerSettings,
    is_chest: bool,
    viewport_w: f32,
    viewport_h: f32,
) -> ResolvedSlotLayout {
    let (raw_x, raw_y) = settings.anchored_origin(panel);
    let (snapped_x, snapped_y, style) = snap_to_panel_edges(panel, raw_x, raw_y);
    let (ox, oy) = clamp_to_viewport(
        snapped_x,
        snapped_y,
        SlotRenderStyle::Lone.width() as f32,
        SlotRenderStyle::Lone.height() as f32,
        viewport_w,
        viewport_h,
    );
    let (rx, ry) = style.render_offset();
    let chest_y = if is_chest {
        style.chest_slot_offset_y()
    } else {
        0
    };
    let fx = ox + rx as f32;
    let fy = oy + ry as f32 + chest_y as f32;
    let frame = Rect::new(
        fx,
        fy,
        style.render_width() as f32,
        style.render_height() as f32,
    );
    let (sx, sy) = style.slot_offset();
    let item_rect = Rect::new(fx + sx as f32, fy + sy as f32, 16.0, 16.0);
    ResolvedSlotLayout {
        style,
        origin_x: ox,
        origin_y: oy,
        frame,
        item_rect,
    }
}

/// Determine whether a dragged slot origin snaps to one of the four container panel edges
/// and select the matching `SlotRenderStyle`.
pub fn snap_to_panel_edges(panel: Rect, raw_x: f32, raw_y: f32) -> (f32, f32, SlotRenderStyle) {
    let w = SlotRenderStyle::Lone.width() as f32;
    let h = SlotRenderStyle::Lone.height() as f32;
    let x = raw_x;
    let y = raw_y;
    let right_x = x + w;
    let bottom_y = y + h;
    let p_right = panel.x + panel.w;
    let p_bottom = panel.y + panel.h;

    let near_y = y >= panel.y - SNAP_SIZE && bottom_y <= p_bottom + SNAP_SIZE;
    let near_x = x >= panel.x - SNAP_SIZE && right_x <= p_right + SNAP_SIZE;

    // Exact or near top edge (slot sits above panel).
    if (bottom_y - panel.y).abs() <= SNAP_SIZE && near_x {
        let clamped_x = x.clamp(panel.x, (p_right - w).max(panel.x));
        let style = if (clamped_x - panel.x).abs() < 1.0 {
            SlotRenderStyle::AttachTopLeft
        } else if (clamped_x + w - p_right).abs() < 1.0 {
            SlotRenderStyle::AttachTopRight
        } else {
            SlotRenderStyle::AttachTopCenter
        };
        return (clamped_x.round(), (panel.y - h).round(), style);
    }

    // Bottom edge (slot sits below panel).
    if (y - p_bottom).abs() <= SNAP_SIZE && near_x {
        let clamped_x = x.clamp(panel.x, (p_right - w).max(panel.x));
        let style = if (clamped_x - panel.x).abs() < 1.0 {
            SlotRenderStyle::AttachBottomLeft
        } else if (clamped_x + w - p_right).abs() < 1.0 {
            SlotRenderStyle::AttachBottomRight
        } else {
            SlotRenderStyle::AttachBottomCenter
        };
        return (clamped_x.round(), p_bottom.round(), style);
    }

    // Left edge (slot sits left of panel).
    if (right_x - panel.x).abs() <= SNAP_SIZE && near_y {
        let clamped_y = y.clamp(panel.y, (p_bottom - h).max(panel.y));
        let style = if (clamped_y - panel.y).abs() < 1.0 {
            SlotRenderStyle::AttachLeftTop
        } else if (clamped_y + h - p_bottom).abs() < 1.0 {
            SlotRenderStyle::AttachLeftBottom
        } else {
            SlotRenderStyle::AttachLeftCenter
        };
        return ((panel.x - w).round(), clamped_y.round(), style);
    }

    // Right edge (slot sits right of panel).
    if (x - p_right).abs() <= SNAP_SIZE && near_y {
        let clamped_y = y.clamp(panel.y, (p_bottom - h).max(panel.y));
        let style = if (clamped_y - panel.y).abs() < 1.0 {
            SlotRenderStyle::AttachRightTop
        } else if (clamped_y + h - p_bottom).abs() < 1.0 {
            SlotRenderStyle::AttachRightBottom
        } else {
            SlotRenderStyle::AttachRightCenter
        };
        return (p_right.round(), clamped_y.round(), style);
    }

    // Push away if overlapping the container interior when detached.
    let slot_rect = Rect::new(x, y, w, h);
    if slot_rect.intersects(panel) {
        let (px, py) = push_outside_panel(panel, slot_rect);
        return (px, py, SlotRenderStyle::Lone);
    }

    (x.round(), y.round(), SlotRenderStyle::Lone)
}

/// Push an overlapping detached slot rect out along the shortest axis to the panel edge.
pub fn push_outside_panel(panel: Rect, slot: Rect) -> (f32, f32) {
    let push_left = (slot.x + slot.w) - panel.x;
    let push_right = (panel.x + panel.w) - slot.x;
    let push_up = (slot.y + slot.h) - panel.y;
    let push_down = (panel.y + panel.h) - slot.y;

    let min_x = push_left.min(push_right);
    let min_y = push_up.min(push_down);
    if min_x <= min_y {
        if push_left <= push_right {
            ((panel.x - slot.w).round(), slot.y.round())
        } else {
            ((panel.x + panel.w).round(), slot.y.round())
        }
    } else if push_up <= push_down {
        (slot.x.round(), (panel.y - slot.h).round())
    } else {
        (slot.x.round(), (panel.y + panel.h).round())
    }
}

/// Clamp a slot origin inside the viewport when viewport dimensions are positive.
pub fn clamp_to_viewport(x: f32, y: f32, w: f32, h: f32, vp_w: f32, vp_h: f32) -> (f32, f32) {
    let max_x = if vp_w > w { vp_w - w } else { 0.0 };
    let max_y = if vp_h > h { vp_h - h } else { 0.0 };
    if vp_w <= 0.0 || vp_h <= 0.0 {
        (x, y)
    } else {
        (x.clamp(0.0, max_x), y.clamp(0.0, max_y))
    }
}

/// Compute the persistent layout key for a screen/menu, matching `ChestContainerLayout`
/// (separating single vs double chests above 63 total slots).
pub fn container_id(screen_id: &str, menu_type: Option<&str>, slot_count: usize) -> String {
    let base = match (screen_id, menu_type) {
        ("creative", _) => "minecraft:creative".to_owned(),
        (_, Some(menu)) if !menu.is_empty() => menu.to_owned(),
        (id, None) => format!("screen:{id}"),
        (id, Some(_)) => format!("screen:{id}"),
    };
    if is_chest_menu(menu_type) && slot_count > 63 {
        format!("{base}_large")
    } else {
        base
    }
}

/// True for generic chest-like menus (`generic_9x*`).
pub fn is_chest_menu(menu_type: Option<&str>) -> bool {
    matches!(
        menu_type,
        Some(
            "minecraft:generic_9x1"
                | "minecraft:generic_9x2"
                | "minecraft:generic_9x3"
                | "minecraft:generic_9x4"
                | "minecraft:generic_9x5"
                | "minecraft:generic_9x6"
        )
    )
}

/// Whether the given screen supports TrashSlot at all.
pub fn is_supported_screen(screen_id: &str) -> bool {
    matches!(screen_id, "inventory" | "creative")
}

/// Whether TrashSlot is enabled by default on this screen/menu, matching `TrashSlotClient`:
/// InventoryScreen, CraftingScreen, and ContainerScreen (chests) are enabled by default;
/// other container menus (furnaces, anvils, brewing stands, etc.) start hidden until toggled.
pub fn is_enabled_by_default(screen_id: &str, menu_type: Option<&str>) -> bool {
    match (screen_id, menu_type) {
        ("inventory", None) => true,
        ("inventory", Some("minecraft:crafting")) => true,
        ("inventory", menu) if is_chest_menu(menu) => true,
        _ => false,
    }
}

/// TrashSlot configuration matching `TrashSlotConfigData` defaults verbatim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrashConfig {
    /// If true, trashing deletes items immediately with no undo slot.
    pub instant_deletion: bool,
    /// If true, Delete / Shift+Delete keybinds work in creative mode too.
    pub enable_delete_keys_in_creative: bool,
    /// If true, show one-time contextual hints.
    pub enable_hints: bool,
    /// If true, allow Delete / Shift+Delete even while the trash slot is hidden.
    pub allow_deletion_while_invisible: bool,
    /// Item IDs that cannot be deleted (normalized `namespace:path`).
    pub deletion_deny_list: BTreeSet<String>,
}

impl Default for TrashConfig {
    fn default() -> Self {
        Self {
            instant_deletion: false,
            enable_delete_keys_in_creative: true,
            enable_hints: true,
            allow_deletion_while_invisible: false,
            deletion_deny_list: BTreeSet::new(),
        }
    }
}

impl TrashConfig {
    /// Add an item id to the deny list (normalized with `minecraft:` default namespace).
    /// Returns `true` if newly inserted, `false` if invalid or already present.
    pub fn deny_add(&mut self, raw: &str) -> Result<String, &'static str> {
        let id = normalize_item_id(raw).ok_or("invalid item id")?;
        if self.deletion_deny_list.insert(id.clone()) {
            Ok(id)
        } else {
            Err("item is already in deny list")
        }
    }

    /// Remove an item id from the deny list. Returns normalized id if removed.
    pub fn deny_remove(&mut self, raw: &str) -> Option<String> {
        let id = normalize_item_id(raw)?;
        self.deletion_deny_list.remove(&id).then_some(id)
    }

    /// Check if `item_id` is explicitly in the deny list.
    pub fn is_denied(&self, item_id: &str) -> bool {
        normalize_item_id(item_id).is_some_and(|id| self.deletion_deny_list.contains(&id))
    }
}

/// Validate and normalize an item identifier (adds `minecraft:` when unqualified).
pub fn normalize_item_id(raw: &str) -> Option<String> {
    let s = raw.trim();
    if s.is_empty() || s.len() > MAX_WIRE_STR_LEN {
        return None;
    }
    let (ns, path) = match s.split_once(':') {
        Some((ns, path)) => (ns, path),
        None => ("minecraft", s),
    };
    if ns.is_empty() || path.is_empty() {
        return None;
    }
    let valid_ns = ns
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.'));
    let valid_path = path.bytes().all(|b| {
        b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-' | b'.' | b'/')
    });
    (valid_ns && valid_path).then(|| format!("{ns}:{path}"))
}

/// Check whether `item_id` may be deleted (`TrashHelper.canDelete`).
pub fn can_delete(item_id: &str, in_cannot_delete_tag: bool, deny_list: &BTreeSet<String>) -> bool {
    if in_cannot_delete_tag {
        return false;
    }
    match normalize_item_id(item_id) {
        Some(norm) => !deny_list.contains(&norm),
        None => false,
    }
}

/// Simple pure representation of an item stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemSnapshot {
    pub id: String,
    pub count: u32,
}

impl ItemSnapshot {
    pub fn new(id: impl Into<String>, count: u32) -> Option<Self> {
        let norm = normalize_item_id(&id.into())?;
        (count > 0).then_some(Self { id: norm, count })
    }
}

/// Pure outcome of clicking the trash slot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrashClickOutcome {
    /// No state change (spectator, empty+empty, or undelete disabled).
    NoOp,
    /// Blocked by `#trashslot:cannot_delete` or deny list.
    Denied,
    /// Move `trashed` from cursor into trash slot (leaving `remaining_cursor`).
    Trash {
        trashed: ItemSnapshot,
        remaining_cursor: Option<ItemSnapshot>,
        /// True when instant deletion or creative mode discards the undo slot immediately.
        instant_discard: bool,
    },
    /// Restore `restored` from trash slot back to cursor (leaving `remaining_trash`).
    Untrash {
        restored: ItemSnapshot,
        remaining_trash: Option<ItemSnapshot>,
    },
}

/// Compute the exact state transition when clicking the trash slot, matching
/// `MessageTrashSlotClick` + `DefaultDeletionProvider` + `CreativeDeletionProvider`.
pub fn plan_trash_click(
    carried: Option<&ItemSnapshot>,
    trash_slot: Option<&ItemSnapshot>,
    right_click: bool,
    is_spectator: bool,
    instant_or_creative: bool,
    can_delete_carried: bool,
) -> TrashClickOutcome {
    if is_spectator {
        return TrashClickOutcome::NoOp;
    }

    match (carried, trash_slot) {
        // Empty cursor + occupied trash slot -> untrash (if undo enabled).
        (None, Some(stored)) => {
            if instant_or_creative || stored.count == 0 {
                return TrashClickOutcome::NoOp;
            }
            if right_click && stored.count > 1 {
                TrashClickOutcome::Untrash {
                    restored: ItemSnapshot {
                        id: stored.id.clone(),
                        count: 1,
                    },
                    remaining_trash: Some(ItemSnapshot {
                        id: stored.id.clone(),
                        count: stored.count - 1,
                    }),
                }
            } else {
                TrashClickOutcome::Untrash {
                    restored: stored.clone(),
                    remaining_trash: None,
                }
            }
        }
        // Empty cursor + empty trash slot -> nothing.
        (None, None) => TrashClickOutcome::NoOp,
        // Non-empty cursor -> trash whole stack (left click) or 1 item (right click).
        (Some(cur), _) => {
            if !can_delete_carried {
                return TrashClickOutcome::Denied;
            }
            if cur.count == 0 {
                return TrashClickOutcome::NoOp;
            }
            let (trashed, remaining_cursor) = if right_click && cur.count > 1 {
                (
                    ItemSnapshot {
                        id: cur.id.clone(),
                        count: 1,
                    },
                    Some(ItemSnapshot {
                        id: cur.id.clone(),
                        count: cur.count - 1,
                    }),
                )
            } else {
                (cur.clone(), None)
            };
            TrashClickOutcome::Trash {
                trashed,
                remaining_cursor,
                instant_discard: instant_or_creative,
            }
        }
    }
}

/// Pure decision for pressing Delete / Shift+Delete over a slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeleteKeyDecision {
    Ignore,
    DeleteOne,
    DeleteAll,
}

/// Check whether the server's carried item matches the client's expected item for a click.
/// Matches upstream `ItemStack.isSameItem(carried, message.itemStack)`, except that in
/// creative mode Horizon cannot inspect `screen_menu()` so `expected == None` is treated as
/// a wildcard cursor-clear request.
pub fn expected_item_matches(
    expected: Option<&str>,
    actual_id: Option<&str>,
    is_creative: bool,
) -> bool {
    if is_creative && expected.is_none() {
        return true;
    }
    match (expected, actual_id) {
        (None, None) => true,
        (Some(exp), Some(act)) => {
            normalize_item_id(exp).as_deref() == normalize_item_id(act).as_deref()
        }
        _ => false,
    }
}

/// Gate Delete / Shift+Delete key presses matching TrashSlot's config & creative rules.
pub fn plan_delete_key(
    delete_all: bool,
    is_creative: bool,
    is_spectator: bool,
    slot_visible: bool,
    cursor_empty: bool,
    is_result_slot: bool,
    cfg: &TrashConfig,
) -> DeleteKeyDecision {
    if is_spectator || !cursor_empty || is_result_slot {
        return DeleteKeyDecision::Ignore;
    }
    if !slot_visible && !cfg.allow_deletion_while_invisible {
        return DeleteKeyDecision::Ignore;
    }
    if is_creative && !cfg.enable_delete_keys_in_creative {
        return DeleteKeyDecision::Ignore;
    }
    if delete_all {
        DeleteKeyDecision::DeleteAll
    } else {
        DeleteKeyDecision::DeleteOne
    }
}

/// Contextual hint keys matching upstream `Hints.java`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum HintKind {
    ToggleOn,
    ToggledOff,
    DeletedWhileHidden,
    DeletionDenied,
    Locked,
    Unlocked,
}

impl HintKind {
    pub const fn key(self) -> &'static str {
        match self {
            Self::ToggleOn => "toggleOn",
            Self::ToggledOff => "toggledOff",
            Self::DeletedWhileHidden => "deletedWhileHidden",
            Self::DeletionDenied => "deletionDenied",
            Self::Locked => "locked",
            Self::Unlocked => "unlocked",
        }
    }

    pub fn message(self, toggle_key: &str, lock_key: &str) -> String {
        match self {
            Self::ToggleOn => format!("Press {toggle_key} to enable the trash slot for this screen!"),
            Self::ToggledOff => {
                format!("You've toggled off the trash slot! Press {toggle_key} to re-enable it.")
            }
            Self::DeletedWhileHidden => "Item trashed!".to_owned(),
            Self::DeletionDenied => "This item is protected from deletion.".to_owned(),
            Self::Locked => format!("Trash slot locked. Press {lock_key} to unlock it."),
            Self::Unlocked => format!("Trash slot unlocked. Press {lock_key} to lock it."),
        }
    }

    /// Display duration matching upstream `TrashSlotGuiHandler`.
    pub const fn duration_ms(self) -> u64 {
        match self {
            Self::DeletedWhileHidden => 800,
            Self::DeletionDenied => 1_000,
            Self::ToggleOn | Self::ToggledOff | Self::Locked | Self::Unlocked => HINT_DURATION_MS,
        }
    }

    /// Hints shown only once per session/save match TrashSlot's `hintsSeen` set.
    pub const fn show_once(self) -> bool {
        matches!(self, Self::ToggleOn | Self::ToggledOff)
    }
}

/// Tracks seen hints and the currently visible timed hint.
#[derive(Clone, Debug, Default)]
pub struct HintState {
    pub seen: BTreeSet<HintKind>,
    active: Option<(HintKind, String, u64)>,
}

impl HintState {
    /// Request displaying `kind` until `now_ms + duration_ms`.
    /// Returns `true` if the hint was shown, `false` if disabled or already seen.
    pub fn show(
        &mut self,
        kind: HintKind,
        text: String,
        now_ms: u64,
        duration_ms: u64,
        enabled: bool,
    ) -> bool {
        if !enabled {
            return false;
        }
        if kind.show_once() && !self.seen.insert(kind) {
            return false;
        }
        self.active = Some((kind, text, now_ms.saturating_add(duration_ms)));
        true
    }

    /// Read the currently active hint if it has not expired at `now_ms`.
    pub fn current(&mut self, now_ms: u64) -> Option<(HintKind, &str)> {
        let expired = self.active.as_ref().is_some_and(|(_, _, until)| now_ms >= *until);
        if expired {
            self.active = None;
        }
        self.active.as_ref().map(|(k, msg, _)| (*k, msg.as_str()))
    }

    pub fn clear(&mut self) {
        self.active = None;
    }
}

/// Per-container saved settings table + seen hints (`TrashSlotSaveState`).
#[derive(Clone, Debug, Default)]
pub struct SaveState {
    pub containers: BTreeMap<String, ContainerSettings>,
    pub hints: HintState,
}

impl SaveState {
    /// Fetch or initialize settings for `id`.
    pub fn settings_mut(
        &mut self,
        id: &str,
        panel: Rect,
        enabled_by_default: bool,
    ) -> &mut ContainerSettings {
        self.containers
            .entry(id.to_owned())
            .or_insert_with(|| ContainerSettings::default_for_panel(panel, enabled_by_default))
    }

    pub fn get(&self, id: &str) -> Option<&ContainerSettings> {
        self.containers.get(id)
    }
}

/// Compact client -> server messages over registered raw payload channels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClientMessage {
    /// Click on the trash slot (`trashslot:trash_slot_click`).
    TrashSlotClick {
        right_click: bool,
        expected_item: Option<String>,
    },
    /// Delete from container menu slot (`slot == -1` empties the trash slot).
    DeleteFromSlot {
        slot: i32,
        delete_all: bool,
    },
}

/// Server -> client trash slot sync message (`trashslot:trash_slot_content`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContentMessage {
    pub item: Option<ItemSnapshot>,
}

fn write_opt_str(out: &mut Vec<u8>, s: Option<&str>) -> Result<(), &'static str> {
    match s {
        None => out.push(0),
        Some(v) => {
            if v.len() > MAX_WIRE_STR_LEN {
                return Err("string exceeds wire limit");
            }
            out.push(1);
            out.extend_from_slice(&(v.len() as u16).to_le_bytes());
            out.extend_from_slice(v.as_bytes());
        }
    }
    Ok(())
}

fn read_opt_str(input: &[u8], pos: &mut usize) -> Result<Option<String>, &'static str> {
    let tag = *input.get(*pos).ok_or("truncated wire flag")?;
    *pos += 1;
    match tag {
        0 => Ok(None),
        1 => {
            let len_bytes: [u8; 2] = input
                .get(*pos..*pos + 2)
                .ok_or("truncated string length")?
                .try_into()
                .map_err(|_| "bad string length")?;
            *pos += 2;
            let len = u16::from_le_bytes(len_bytes) as usize;
            if len > MAX_WIRE_STR_LEN {
                return Err("string exceeds wire limit");
            }
            let slice = input.get(*pos..*pos + len).ok_or("truncated string body")?;
            *pos += len;
            let s = std::str::from_utf8(slice).map_err(|_| "invalid utf-8")?;
            Ok(Some(s.to_owned()))
        }
        _ => Err("invalid wire option tag"),
    }
}

impl ClientMessage {
    pub fn channel_id(&self) -> &'static str {
        match self {
            Self::TrashSlotClick { .. } => PAYLOAD_CLICK,
            Self::DeleteFromSlot { .. } => PAYLOAD_DELETE_FROM_SLOT,
        }
    }

    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::with_capacity(32);
        match self {
            Self::TrashSlotClick {
                right_click,
                expected_item,
            } => {
                out.push(if *right_click { 1 } else { 0 });
                write_opt_str(&mut out, expected_item.as_deref())?;
            }
            Self::DeleteFromSlot { slot, delete_all } => {
                out.extend_from_slice(&slot.to_le_bytes());
                out.push(if *delete_all { 1 } else { 0 });
            }
        }
        Ok(out)
    }

    pub fn decode_click(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.is_empty() {
            return Err("empty click payload");
        }
        let right_click = match bytes[0] {
            0 => false,
            1 => true,
            _ => return Err("invalid click boolean"),
        };
        let mut pos = 1;
        let expected_item = read_opt_str(bytes, &mut pos)?;
        if pos != bytes.len() {
            return Err("trailing bytes in click payload");
        }
        if let Some(ref id) = expected_item
            && normalize_item_id(id).is_none()
        {
            return Err("invalid expected item id");
        }
        Ok(Self::TrashSlotClick {
            right_click,
            expected_item,
        })
    }

    pub fn decode_delete(bytes: &[u8]) -> Result<Self, &'static str> {
        if bytes.len() != 5 {
            return Err("invalid delete payload length");
        }
        let slot = i32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
        if slot < -1 {
            return Err("invalid slot index");
        }
        let delete_all = match bytes[4] {
            0 => false,
            1 => true,
            _ => return Err("invalid delete_all boolean"),
        };
        Ok(Self::DeleteFromSlot { slot, delete_all })
    }
}

impl ContentMessage {
    pub fn encode(&self) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::with_capacity(32);
        match &self.item {
            None => out.push(0),
            Some(stack) => {
                let norm = normalize_item_id(&stack.id).ok_or("invalid item id")?;
                if stack.count == 0 {
                    out.push(0);
                } else {
                    out.push(1);
                    write_opt_str(&mut out, Some(&norm))?;
                    out.extend_from_slice(&stack.count.to_le_bytes());
                }
            }
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self, &'static str> {
        let flag = *bytes.first().ok_or("empty content payload")?;
        match flag {
            0 => {
                if bytes.len() != 1 {
                    return Err("trailing bytes in empty content payload");
                }
                Ok(Self { item: None })
            }
            1 => {
                let mut pos = 1;
                let id = read_opt_str(bytes, &mut pos)?.ok_or("missing content item id")?;
                let norm = normalize_item_id(&id).ok_or("invalid content item id")?;
                let count_bytes: [u8; 4] = bytes
                    .get(pos..pos + 4)
                    .ok_or("truncated content count")?
                    .try_into()
                    .map_err(|_| "bad content count")?;
                pos += 4;
                if pos != bytes.len() {
                    return Err("trailing bytes in content payload");
                }
                let count = u32::from_le_bytes(count_bytes);
                let item = (count > 0).then_some(ItemSnapshot { id: norm, count });
                Ok(Self { item })
            }
            _ => Err("invalid content tag"),
        }
    }
}

/// Clean-room procedural pixel rectangle relative to a 16x16 slot box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct IconRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub argb: u32,
}

/// Build a crisp, clean-room 16x16 trash-can silhouette drawn solely with rectangles.
/// `open_lid` shifts the lid upward slightly when hovered with a deletable item.
pub fn trash_icon_rects(open_lid: bool, tint_argb: u32) -> Vec<IconRect> {
    let lid_shift = if open_lid { -1.5 } else { 0.0 };
    let dark = (tint_argb & 0xFF00_0000) | darken_rgb(tint_argb & 0x00FF_FFFF, 55, 100);
    vec![
        // Handle
        IconRect { x: 6.0, y: 2.0 + lid_shift, w: 4.0, h: 1.0, argb: tint_argb },
        // Lid bar
        IconRect { x: 3.0, y: 3.5 + lid_shift, w: 10.0, h: 1.5, argb: tint_argb },
        // Bin body outline/fill
        IconRect { x: 4.0, y: 6.0, w: 8.0, h: 8.0, argb: tint_argb },
        // Inner vertical slats
        IconRect { x: 5.5, y: 7.0, w: 1.0, h: 6.0, argb: dark },
        IconRect { x: 7.5, y: 7.0, w: 1.0, h: 6.0, argb: dark },
        IconRect { x: 9.5, y: 7.0, w: 1.0, h: 6.0, argb: dark },
    ]
}

/// Clean-room tiny 5x6 padlock icon rendered in the corner when the slot is locked.
pub fn lock_icon_rects(argb: u32) -> [IconRect; 4] {
    [
        IconRect { x: 1.0, y: 0.0, w: 3.0, h: 1.0, argb },
        IconRect { x: 1.0, y: 1.0, w: 1.0, h: 1.5, argb },
        IconRect { x: 3.0, y: 1.0, w: 1.0, h: 1.5, argb },
        IconRect { x: 0.0, y: 2.5, w: 5.0, h: 3.5, argb },
    ]
}

/// Clean-room 8x8 deny cross overlay when hovering a non-deletable item.
pub fn deny_cross_rects(argb: u32) -> Vec<IconRect> {
    let mut rects = Vec::with_capacity(12);
    for i in 0..6 {
        let off = 4.0 + i as f32 * 1.25;
        rects.push(IconRect { x: off, y: off, w: 1.75, h: 1.75, argb });
        rects.push(IconRect { x: 10.25 - i as f32 * 1.25, y: off, w: 1.75, h: 1.75, argb });
    }
    rects
}

const fn darken_rgb(rgb: u32, num: u32, den: u32) -> u32 {
    let r = (((rgb >> 16) & 0xFF) * num) / den;
    let g = (((rgb >> 8) & 0xFF) * num) / den;
    let b = ((rgb & 0xFF) * num) / den;
    (r << 16) | (g << 8) | b
}

/// Pretty-format an item snapshot for chat/tooltip output.
pub fn format_stack(stack: &ItemSnapshot) -> String {
    let short = stack.id.strip_prefix("minecraft:").unwrap_or(&stack.id);
    if stack.count > 1 {
        format!("{}x {short}", stack.count)
    } else {
        short.to_owned()
    }
}

/// Format a keybind name like `key.keyboard.t` or `key.keyboard.delete` for human hints.
pub fn format_key_name(key: &str) -> String {
    if key.is_empty() || key == "key.keyboard.unknown" {
        return "Unbound".to_owned();
    }
    let tail = key
        .strip_prefix("key.keyboard.")
        .or_else(|| key.strip_prefix("key.mouse."))
        .unwrap_or(key);
    tail.replace('.', " ").to_ascii_uppercase()
}
