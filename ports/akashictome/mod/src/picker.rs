//! Clean-room client UI for Akashic Tome:
//! - Book picker screen opened when right-clicking the base `akashictome:tome`.
//! - Crosshair morph hint HUD drawn in `gui_layer_post` when aiming at a block whose mod
//!   matches a stored book inside the held tome.

use crate::game;
use crate::rules::{self, Config, COLOR_GRAY, COLOR_GREEN, COLOR_WHITE};
use mod_api::*;
use std::sync::Mutex;

/// The id of every mod's own screen; whose it is says `ClientHost::mod_screen`.
const MOD_SCREEN: &str = "mod";

const SLOT_SIZE: f32 = 24.0;
const SLOT_GAP: f32 = 6.0;
const BG_DIM: u32 = 0xAA0A_0C14;
const PANEL_BG: u32 = 0xE618_1C28;
const PANEL_BORDER: u32 = 0xFF4F_7CAC;
const SLOT_BG: u32 = 0xCC24_2A3A;
const SLOT_HOVER: u32 = 0xEE3C_5A82;

#[derive(Clone)]
struct PickerEntry {
    defined_mod: String,
    display_mod: String,
    label: String,
    stack: ItemStack,
}

#[derive(Default)]
struct PickerState {
    open: bool,
    entries: Vec<PickerEntry>,
    rects: Vec<[f32; 4]>,
    pending_morph: Option<String>,
}

/// Thread-safe client state for the Akashic Tome picker screen.
#[derive(Default)]
pub struct Picker {
    state: Mutex<PickerState>,
}

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Picker {
    /// Opens the picker for the books currently stored in `tome`.
    /// Returns `false` if the tome has no stored books.
    pub fn open(&self, host: &dyn ClientHost, cfg: &Config, tome: &ItemStack) -> bool {
        let stored = game::read_tool_content(host, tome);
        if stored.is_empty() {
            return false;
        }
        let entries = stored
            .into_iter()
            .map(|stack| {
                let defined_mod = game::effective_mod(host, cfg, &stack);
                let display_mod = game::mod_from_stack(host, cfg, &stack);
                let label = game::stack_display_name(host, &stack);
                PickerEntry {
                    defined_mod,
                    display_mod,
                    label,
                    stack,
                }
            })
            .collect();
        let mut st = lock(&self.state);
        st.open = true;
        st.entries = entries;
        st.rects.clear();
        true
    }

    pub fn is_open(&self) -> bool {
        lock(&self.state).open
    }

    pub fn closed(&self, screen: &ScreenView<'_>) {
        if screen.id == MOD_SCREEN {
            let mut st = lock(&self.state);
            st.open = false;
            st.entries.clear();
            st.rects.clear();
        }
    }

    /// Takes any mod id selected by the player, to send to the server in `client_tick_post`.
    pub fn take_pending_morph(&self) -> Option<String> {
        lock(&self.state).pending_morph.take()
    }

    pub fn draw(&self, host: &dyn ClientHost, draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
        if screen.id != MOD_SCREEN {
            return;
        }
        let mut st = lock(&self.state);
        if !st.open {
            return;
        }

        let size = draw.size();
        let center = [size[0] * 0.5, size[1] * 0.5];
        draw.fill([0.0, 0.0, size[0], size[1]], BG_DIM);

        let title = host
            .translate("item.akashictome.tome")
            .unwrap_or_else(|| "Akashic Tome".to_string());
        let slots = rules::compute_picker_layout(st.entries.len(), center, SLOT_SIZE, SLOT_GAP);
        st.rects = slots
            .iter()
            .map(|&[x, y]| [x, y, SLOT_SIZE, SLOT_SIZE])
            .collect();

        // Compute panel bounds around all slots + header space.
        if let (Some(first), Some(last)) = (slots.first(), slots.last()) {
            let mut min_x = first[0];
            let mut max_x = last[0] + SLOT_SIZE;
            let mut min_y = first[1];
            let mut max_y = last[1] + SLOT_SIZE;
            for &[x, y] in &slots {
                min_x = min_x.min(x);
                max_x = max_x.max(x + SLOT_SIZE);
                min_y = min_y.min(y);
                max_y = max_y.max(y + SLOT_SIZE);
            }
            let pad = 16.0;
            let title_h = 18.0;
            let panel = [
                min_x - pad,
                min_y - pad - title_h,
                (max_x - min_x) + pad * 2.0,
                (max_y - min_y) + pad * 2.0 + title_h,
            ];
            draw.fill(panel, PANEL_BG);
            // 1px crisp border
            draw.fill([panel[0], panel[1], panel[2], 1.0], PANEL_BORDER);
            draw.fill(
                [panel[0], panel[1] + panel[3] - 1.0, panel[2], 1.0],
                PANEL_BORDER,
            );
            draw.fill([panel[0], panel[1], 1.0, panel[3]], PANEL_BORDER);
            draw.fill(
                [panel[0] + panel[2] - 1.0, panel[1], 1.0, panel[3]],
                PANEL_BORDER,
            );

            let tw = draw.text_width(&title);
            draw.text(
                &title,
                [center[0] - tw * 0.5, panel[1] + 8.0],
                COLOR_WHITE,
                true,
            );
        }

        let cursor = screen.mouse;
        let mut hovered: Option<(usize, [f32; 2])> = None;
        for (idx, (entry, rect)) in st.entries.iter().zip(st.rects.iter()).enumerate() {
            let is_hover = cursor[0] >= rect[0]
                && cursor[1] >= rect[1]
                && cursor[0] < rect[0] + rect[2]
                && cursor[1] < rect[1] + rect[3];
            draw.fill(*rect, if is_hover { SLOT_HOVER } else { SLOT_BG });
            let _ = draw.item_stack(&entry.stack, [rect[0] + 4.0, rect[1] + 4.0], 16.0);
            if is_hover {
                hovered = Some((idx, [cursor[0] + 10.0, cursor[1] - 12.0]));
            }
        }

        if let Some((idx, pos)) = hovered {
            if let Some(entry) = st.entries.get(idx) {
                let sub = rules::format_mod_display_name(&entry.display_mod);
                let w = draw.text_width(&entry.label).max(draw.text_width(&sub)) + 10.0;
                draw.fill([pos[0] - 4.0, pos[1] - 3.0, w, 22.0], 0xF010_1018);
                draw.text(&entry.label, pos, COLOR_GREEN, true);
                draw.text(&sub, [pos[0], pos[1] + 10.0], COLOR_GRAY, true);
            }
        }
    }

    pub fn press(&self, screen: &ScreenView<'_>, button: i32) -> Flow {
        if screen.id != MOD_SCREEN || button != 0 {
            return Flow::Continue;
        }
        let mut st = lock(&self.state);
        if !st.open {
            return Flow::Continue;
        }
        let cursor = screen.mouse;
        for (idx, rect) in st.rects.iter().enumerate() {
            let hit = cursor[0] >= rect[0]
                && cursor[1] >= rect[1]
                && cursor[0] < rect[0] + rect[2]
                && cursor[1] < rect[1] + rect[3];
            if hit {
                if let Some(entry) = st.entries.get(idx) {
                    st.pending_morph = Some(entry.defined_mod.clone());
                    st.open = false;
                    return Flow::Cancel;
                }
            }
        }
        Flow::Continue
    }

    pub fn key(&self, screen: &ScreenView<'_>, key: &str) -> Flow {
        if screen.id != MOD_SCREEN {
            return Flow::Continue;
        }
        let mut st = lock(&self.state);
        if !st.open {
            return Flow::Continue;
        }
        if key.eq_ignore_ascii_case("escape") {
            st.open = false;
        }
        Flow::Continue
    }
}

/// Draws the subtle crosshair morph hint when the local player holds an Akashic Tome and
/// looks at a block whose mod matches a stored book (mirrors `HUDHandler.onDrawScreen`).
pub fn draw_crosshair_hint(host: &dyn ClientHost, cfg: &Config, draw: &mut dyn DrawContext) {
    let Some(player) = host.local_player() else {
        return;
    };
    let Some(living) = host.living(player.entity()) else {
        return;
    };
    let held = living
        .hand_item(host, Hand::Main)
        .filter(|s| game::is_akashic_tome(host, s))
        .or_else(|| {
            living
                .hand_item(host, Hand::Off)
                .filter(|s| game::is_akashic_tome(host, s))
        });
    let Some(held) = held else {
        return;
    };

    let Some(CrosshairTarget::Block { pos, .. }) = host.crosshair_target() else {
        return;
    };
    let Some(level) = host.level(host.dimension()) else {
        return;
    };
    let block_id = game::block_name(host, level.block(host, [pos.x, pos.y, pos.z]));
    if block_id.is_empty() || block_id == "minecraft:air" {
        return;
    }
    let target_mod = rules::mod_from_item_id(cfg, &block_id);
    let Some(morphed) = game::get_shift_stack_for_mod(host, cfg, &held, &target_mod) else {
        return;
    };
    if game::is_base_tome(host, &morphed) {
        return;
    }

    let label = game::stack_display_name(host, &morphed);
    if label.is_empty() {
        return;
    }
    let hint = host
        .translate("akashictome.click_morph")
        .unwrap_or_else(|| "Sneak-use to cycle entries".to_string());

    let size = draw.size();
    let x = size[0] * 0.5 - 17.0;
    let y = size[1] * 0.5 + 2.0;
    let _ = draw.item_stack(&morphed, [x, y], 16.0);
    draw.text(&label, [x + 20.0, y + 4.0], COLOR_GREEN, true);
    draw.text(&hint, [x + 25.0, y + 14.0], COLOR_GRAY, true);
}
