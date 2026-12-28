//! Thin helpers bridging `rules.rs` and Horizon 0342a42 host traits.

use mod_api::*;
use std::collections::HashMap;
use std::sync::OnceLock;

/// Cached registry key <-> id tables (process-local keys stay stable for the game lifetime).
struct Names {
    items: HashMap<ItemKey, &'static str>,
    blocks: HashMap<BlockKey, &'static str>,
}

static NAMES: OnceLock<Names> = OnceLock::new();

fn names(host: &dyn Host) -> &'static Names {
    NAMES.get_or_init(|| {
        let leak = |s: String| -> &'static str { Box::leak(s.into_boxed_str()) };
        let items = host
            .item_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        let blocks = host
            .block_keys()
            .into_iter()
            .map(|k| (k, leak(k.id(host))))
            .collect();
        Names { items, blocks }
    })
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Resolve an `ItemStack`'s registry id string, if present.
pub fn item_id(host: &dyn Host, stack: Option<&ItemStack>) -> Option<String> {
    let stack = stack?;
    names(host).items.get(&stack.item()).map(|s| (*s).to_string())
}

/// Resolve a `BlockKey`'s registry id string, if present.
pub fn block_name(host: &dyn Host, block: Option<BlockKey>) -> Option<&'static str> {
    let key = block?;
    names(host).blocks.get(&key).copied()
}

/// Check if the player is currently sneaking (holding shift / crouching).
pub fn is_sneaking(host: &dyn ServerHost, player: u128) -> bool {
    let Some(p) = host.player(player) else { return false };
    p.entity().is_shift_key_down(host).unwrap_or(false)
}

/// Tell neighboring blocks / comparators that output signal changed at `pos`.
pub fn notify_output_signal(host: &mut dyn ServerHost, dim: &str, pos: [i32; 3]) {
    let Some(level) = host.level(dim).or_else(|| host.level(host.dimension())) else { return };
    if let Some(state) = level.block_state(host, pos) {
        let _ = level.update_neighbors(host, pos, state, NeighbourUpdate::OutputSignal);
    }
}

/// Generic raw-NBT custom component accessor matching Occultism's `game::Nbt`.
pub struct NbtComponent(pub &'static str);

impl Component for NbtComponent {
    type Value = Tag;

    fn id(&self) -> &str {
        self.0
    }

    fn decode(&self, value: &Tag) -> Option<Tag> {
        Some(value.clone())
    }

    fn encode(&self, value: Tag) -> Tag {
        value
    }
}

/// Copy known Aeroworks module components (`module_config`, `submodules`) from `src` onto `dst`.
pub fn copy_module_components(src: &ItemStack, dst: &mut ItemStack) {
    for key in [
        crate::rules::COMPONENT_MODULE_CONFIG,
        crate::rules::COMPONENT_SUBMODULES,
    ] {
        let comp = NbtComponent(key);
        if let Some(tag) = src.get(&comp) {
            let _ = dst.set(&comp, tag);
        }
    }
}

/// Format a summary string for any command feedback or sneak-inspect message.
pub fn format_block_status(entry: &crate::rules::BlockStateEntry, cfg: &crate::rules::AeroworksConfig) -> String {
    use crate::rules::BlockStateEntry;
    match entry {
        BlockStateEntry::Console(c) => {
            let mut mods = Vec::new();
            for (idx, m) in &c.mounted {
                mods.push(format!("[{idx}:{}={}]", m.module_id, m.primary_output()));
            }
            let list = if mods.is_empty() {
                "none".to_string()
            } else {
                mods.join(", ")
            };
            format!(
                "{} | sockets={}/{} | output={} | busy={} | modules={list}",
                crate::rules::block_display_name(&c.block_id),
                c.mounted.len(),
                c.sockets().len(),
                c.analog_output(),
                c.active_player.is_some()
            )
        }
        BlockStateEntry::Gyroscope(g) => format!(
            "Gyroscope status: {} | eff_rpm={:.1} target_rpm={:.1} | cap={}% | fleet={}/{} | SU={:.1} | output={}",
            g.status().format(),
            g.effective_rpm,
            g.target_rpm,
            g.capacity_percent,
            g.gyro_count,
            g.gyros_needed,
            g.stress_applied(cfg),
            g.analog_output()
        ),
        BlockStateEntry::Joystick(j) => format!(
            "Joystick | X={} Y={} | spring_back={} | busy={} | output={}",
            j.x,
            j.y,
            j.spring_back,
            j.active_player.is_some(),
            j.analog_output()
        ),
        BlockStateEntry::MechanicalServo(s) => {
            let warn = if s.over_speed_warning() { " [WARNING: >96 RPM]" } else { "" };
            format!(
                "Mechanical Servo | angle={:.1}° target={:.1}° | sweep={:.1}°->{:.1}° ({}) | sig={:.0}% | rpm={:.1} | SU={:.1}{warn}",
                s.current_angle,
                s.target,
                s.start_angle,
                s.end_angle,
                s.direction.label(),
                s.signal_fraction * 100.0,
                s.input_rpm,
                s.stress_applied(cfg)
            )
        }
        BlockStateEntry::StepperServo(s) => {
            let warn = if s.over_speed_warning() { " [WARNING: >96 RPM]" } else { "" };
            format!(
                "Stepper Servo | angle={:.1}° target={:.1}° | step={}° | signal={} (L={} R={}) | rpm={:.1} | SU={:.1}{warn}",
                s.current_angle,
                s.target,
                s.step_degrees,
                s.signal_side().label(),
                s.left_signal,
                s.right_signal,
                s.input_rpm,
                s.stress_applied(cfg)
            )
        }
    }
}
