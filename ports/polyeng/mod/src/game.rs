//! Thin Horizon host helpers bridging `rules.rs` and Horizon's `ServerHost` / `DrawContext`.

use crate::rules::{
    self, ConflictSnapshot, SPRITES_CURRENT_OUTPUT, SPRITES_OUTPUT, SPRITES_SELECTOR, TerminalKind,
    OUTPUT_BUTTON_SIZE, SELECTOR_BUTTON_SIZE,
};
use mod_api::*;

/// Emit command feedback honoring silence/track-output settings.
pub fn feedback(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}

/// Flush players queued for `PlayerRef::crafting_changed(host)` on the next `server_tick`.
///
/// Horizon's docs explicitly state that if a mod's `crafting_recipe_choice` answer changed
/// while the grid did not, `crafting_changed` refreshes the result slot and syncs the client.
pub fn flush_pending_refreshes(host: &mut dyn ServerHost, players: Vec<u128>) {
    for uuid in players {
        if let Some(player) = host.player(uuid) {
            let _ = player.crafting_changed(host);
        }
    }
}

/// Draw the Polymorphic Energistics terminal overlay using the extracted LGPLv3.0 sprites.
///
/// Uses `polyeng:selector_button`, `polyeng:output_button`, `polyeng:current_output`, and
/// their `_highlighted` variants from `assets/polyeng/textures/gui/sprites/`.
#[allow(clippy::too_many_arguments)]
pub fn draw_terminal_widget(
    _host: &dyn ClientHost,
    batch: &mut dyn DrawContext,
    kind: TerminalKind,
    screen_origin: [f32; 2],
    output_slot_rel: [i32; 2],
    mouse: [f32; 2],
    ae2wtlib_loaded: bool,
    conflicts: &ConflictSnapshot,
    result_stacks: &[ItemStack],
    preferred: Option<&str>,
    popup_open: bool,
) {
    let layout = rules::compute_widget_layout(
        kind,
        screen_origin,
        output_slot_rel,
        ae2wtlib_loaded,
        conflicts.recipes.len(),
        popup_open,
    );

    let sel_hovered = layout.selector.contains(mouse);
    let sel_sprite = if sel_hovered {
        SPRITES_SELECTOR.highlighted
    } else {
        SPRITES_SELECTOR.enabled
    };
    let drawn = batch.sprite(
        sel_sprite,
        [0.0, 0.0, SELECTOR_BUTTON_SIZE, SELECTOR_BUTTON_SIZE],
        layout.selector.to_array(),
        None,
    );
    if !drawn {
        let color = if sel_hovered { 0xFF6B_A6E5 } else { 0xFF3E_5C76 };
        batch.fill(layout.selector.to_array(), color);
    }

    let mut hovered_tooltip: Option<Vec<Text>> = None;
    for (idx, rect) in &layout.popup_buttons {
        let recipe_id = conflicts.recipes.get(*idx).map(String::as_str);
        let is_current = match preferred {
            Some(sel) => recipe_id == Some(sel),
            None => *idx == 0,
        };
        let hovered = rect.contains(mouse);
        let pair = if is_current {
            SPRITES_CURRENT_OUTPUT
        } else {
            SPRITES_OUTPUT
        };
        let sprite = if hovered { pair.highlighted } else { pair.enabled };
        let ok = batch.sprite(
            sprite,
            [0.0, 0.0, OUTPUT_BUTTON_SIZE, OUTPUT_BUTTON_SIZE],
            rect.to_array(),
            None,
        );
        if !ok {
            let color = match (is_current, hovered) {
                (true, true) => 0xFF5D_C46E,
                (true, false) => 0xFF3D_9A4E,
                (false, true) => 0xFF90_90A0,
                (false, false) => 0xFF55_5560,
            };
            batch.fill(rect.to_array(), color);
        }
        let stack = result_stacks.get(*idx);
        if let Some(st) = stack {
            if !batch.item_stack(st, [rect.x + 4.5, rect.y + 4.5], 16.0) {
                let _ = batch.item(st.item(), [rect.x + 4.5, rect.y + 4.5], 16.0);
            }
        }
        if hovered
            && let Some(recipe) = recipe_id
        {
            let suffix = if is_current { " (selected)" } else { "" };
            hovered_tooltip = Some(vec![Text::literal(format!("{recipe}{suffix}"))]);
        }
    }

    if let Some(lines) = hovered_tooltip {
        let _ = batch.gui_tooltip(&lines, mouse);
    } else if sel_hovered {
        let label = if popup_open {
            "Hide conflicting recipes".to_owned()
        } else {
            format!("Conflicting recipes ({})", conflicts.recipes.len())
        };
        let _ = batch.gui_tooltip(&[Text::literal(label)], mouse);
    }
}
