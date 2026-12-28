//! Thin helpers bridging Colorful Hearts' pure rules and Horizon host types.

use std::borrow::Cow;

use mod_api::client::hud_layout::{Blend, GuiDraw, HealthInputs, HeartKind};
use mod_api::{
    ClientHost, CommandArgumentValue, CommandInvocation, ConfigFileError, ConfigFiles, ConfigPath,
    Identifier, SoundPlay, SoundSource, Text,
};

use crate::rules::{
    ColorfulConfig, CONFIG_FILE, HeartEffect, HudElement, HudSnapshot, ResolvedDraw,
};

/// Convert Horizon's [`HeartKind`] to our pure-Rust [`HeartEffect`].
pub fn heart_effect(kind: HeartKind) -> HeartEffect {
    match kind {
        HeartKind::Normal => HeartEffect::Normal,
        HeartKind::Poisoned => HeartEffect::Poisoned,
        HeartKind::Withered => HeartEffect::Withered,
        HeartKind::Frozen => HeartEffect::Frozen,
    }
}

/// Convert Horizon's [`HealthInputs`] to our pure-Rust [`HudSnapshot`].
pub fn snapshot_from_inputs(i: &HealthInputs) -> HudSnapshot {
    HudSnapshot {
        tick: i.tick,
        millis: i.millis,
        health: i.health,
        max_health: i.max_health,
        absorption: i.absorption,
        armor: i.armor,
        food: i.food,
        saturation: i.saturation,
        effect: heart_effect(i.kind),
        regeneration: i.regeneration,
        hunger: i.hunger,
        hardcore: i.hardcore,
        damage_cooldown: i.damage_cooldown,
        air: i.air,
        max_air: i.max_air,
        under_water: i.under_water,
        vehicle_hearts: i.vehicle_hearts,
    }
}

/// Convert a single pure-Rust [`HudElement`] into Horizon's [`GuiDraw`].
pub fn element_to_gui_draw(el: HudElement) -> Option<GuiDraw> {
    match el.draw {
        ResolvedDraw::Sprite { sprite, color } => Some(GuiDraw::Sprite {
            sprite: Cow::Owned(sprite),
            x: el.x,
            y: el.y,
            w: el.w,
            h: el.h,
            region: None,
            color,
            blend: Blend::Textured,
        }),
        ResolvedDraw::Texture {
            namespace,
            path,
            tex_size,
            color,
        } => {
            let id = Identifier::from_parts(namespace, &path).ok()?;
            Some(GuiDraw::Texture {
                id,
                x: el.x,
                y: el.y,
                w: el.w,
                h: el.h,
                uv: [0.0, 0.0],
                src: tex_size,
                tex: tex_size,
                color,
            })
        }
    }
}

/// Play vanilla's `ui.hud.bubble_pop` sound locally on the Players mixer group.
pub fn play_bubble_pop(host: &dyn ClientHost, volume: f32, pitch: f32) {
    if !mod_api::__private::access_allowed(
        "play_local_sound",
        mod_api::__private::LoadAccess::ClientSetup,
    ) {
        return;
    }
    let mut play = SoundPlay::ui("minecraft:ui.hud.bubble_pop")
        .with_volume(volume)
        .with_pitch(pitch);
    play.source = SoundSource::Players;
    let _ = host.play_local_sound(&play, 0);
}

/// Persist the config to `config/colorfulhearts.toml` via Horizon's scoped `ConfigFiles` service.
pub fn save_config(files: &dyn ConfigFiles, cfg: &ColorfulConfig) -> Result<(), ConfigFileError> {
    let path = ConfigPath::new(CONFIG_FILE)?;
    files.write(&path, cfg.to_toml().as_bytes())
}

/// Send a local client chat feedback line when the host phase permits it.
pub fn chat_feedback(host: &mut dyn ClientHost, msg: String) {
    if mod_api::__private::access_allowed(
        "chat_line",
        mod_api::__private::LoadAccess::WorldOnly,
    ) {
        let _ = host.chat_line(Text::literal(msg));
    }
}

/// Whether `host.config_files()` is accessible in the current load phase.
/// Always true at runtime in `World`/`Setup`/`Config`; returns false only in
/// external `FakeHost` unit tests where `horizon-mod-vocab`'s `current_phase()`
/// defaults to `Packages`.
pub fn can_write_config() -> bool {
    mod_api::__private::access_allowed(
        "config_files",
        mod_api::__private::LoadAccess::ClientSetup,
    )
}

/// Read an integer command argument by name from a [`CommandInvocation`].
pub fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    cmd.arguments.iter().find_map(|a| {
        if a.name == name {
            if let CommandArgumentValue::Integer(v) = a.value {
                return Some(v);
            }
        }
        None
    })
}

/// Read a string/word command argument by name from a [`CommandInvocation`].
pub fn arg_str<'a>(cmd: &'a CommandInvocation, name: &str) -> Option<&'a str> {
    cmd.arguments.iter().find_map(|a| {
        if a.name == name {
            if let CommandArgumentValue::String(ref v) = a.value {
                return Some(v.as_str());
            }
        }
        None
    })
}

/// Read a boolean command argument by name from a [`CommandInvocation`].
pub fn arg_bool(cmd: &CommandInvocation, name: &str) -> Option<bool> {
    cmd.arguments.iter().find_map(|a| {
        if a.name == name {
            if let CommandArgumentValue::Boolean(v) = a.value {
                return Some(v);
            }
        }
        None
    })
}
