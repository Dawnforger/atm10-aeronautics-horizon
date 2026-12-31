//! Native client control screens for Lumen Lance:
//! - Emitter Configuration (capacitor/lens/filter tiers, radius/length, mode, analog, face roles, FE bar)
//! - Orbital Uplink Configuration (radius/depth, charge bar, target status)
//! - Filter Editor (break/damage toggles, mode lock, drop mode, primary/secondary RGB presets, beam shape, particles)

use crate::rules::{
    BeamShape, CapacitorTier, DropMode, FaceRole, FilterSettings, FilterTier, FiringMode, LensTier,
    ParticleSet,
};
use mod_api::{ClientHost, DrawContext, ScreenView};
use std::sync::{Mutex, MutexGuard, PoisonError};

#[derive(Clone, Debug)]
pub enum ScreenKind {
    Emitter {
        pos: [i32; 3],
        cap: CapacitorTier,
        lens: LensTier,
        filter_tier: FilterTier,
        mode: FiringMode,
        radius: i32,
        length: i32,
        analog: bool,
        roles: [FaceRole; 5],
        energy_fe: u64,
        max_fe: u64,
        firing: bool,
    },
    Uplink {
        pos: [i32; 3],
        radius: i32,
        depth: i32,
        charge: f64,
        cost: f64,
        target: Option<[i32; 3]>,
    },
    Filter {
        settings: FilterSettings,
    },
}

#[derive(Clone, Debug)]
pub enum ScreenAction {
    EmitterCycleCap([i32; 3]),
    EmitterCycleLens([i32; 3]),
    EmitterCycleFilter([i32; 3]),
    EmitterCycleMode([i32; 3]),
    EmitterRadius([i32; 3], i32),
    EmitterLength([i32; 3], i32),
    EmitterToggleAnalog([i32; 3]),
    EmitterCycleRole([i32; 3], usize),
    EmitterToggleFire([i32; 3]),
    UplinkRadius([i32; 3], i32),
    UplinkDepth([i32; 3], i32),
    UplinkTrigger([i32; 3]),
    FilterToggleBlocks,
    FilterToggleEntities,
    FilterCycleDrop,
    FilterCycleShape,
    FilterCycleParticles,
    FilterPreset(&'static str),
    Close,
}

struct HitRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: String,
    action: ScreenAction,
}

impl HitRect {
    fn contains(&self, p: [f32; 2]) -> bool {
        p[0] >= self.x && p[0] < self.x + self.w && p[1] >= self.y && p[1] < self.y + self.h
    }
}

static ACTIVE: Mutex<Option<ScreenKind>> = Mutex::new(None);
static PENDING_ACTIONS: Mutex<Vec<ScreenAction>> = Mutex::new(Vec::new());

fn active() -> MutexGuard<'static, Option<ScreenKind>> {
    ACTIVE.lock().unwrap_or_else(PoisonError::into_inner)
}

pub fn open(host: &mut dyn ClientHost, mod_id: &str, kind: ScreenKind) {
    if host.mod_screen() == Some(mod_id) || host.mod_screen_open(mod_id) {
        *active() = Some(kind);
    }
}

pub fn is_open() -> bool {
    active().is_some()
}

pub fn on_closing() {
    *active() = None;
}

pub fn drain_actions() -> Vec<ScreenAction> {
    std::mem::take(&mut *PENDING_ACTIONS.lock().unwrap_or_else(PoisonError::into_inner))
}

pub fn update_active(kind: ScreenKind) {
    if active().is_some() {
        *active() = Some(kind);
    }
}

fn panel(sw: f32, sh: f32) -> (f32, f32, f32, f32) {
    let pw = 320.0_f32.min(sw - 16.0);
    let ph = 196.0_f32.min(sh - 16.0);
    (((sw - pw) * 0.5).round(), ((sh - ph) * 0.5).round(), pw, ph)
}

fn build_buttons(kind: &ScreenKind, sw: f32, sh: f32) -> Vec<HitRect> {
    let (px, py, pw, ph) = panel(sw, sh);
    let mut b = Vec::new();
    let x0 = px + 10.0;
    let cw = (pw - 26.0) * 0.5;
    let x1 = x0 + cw + 6.0;

    let mut push = |x: f32, y: f32, w: f32, label: String, action: ScreenAction| {
        b.push(HitRect {
            x,
            y,
            w,
            h: 18.0,
            label,
            action,
        });
    };

    match kind {
        ScreenKind::Emitter {
            pos,
            cap,
            lens,
            filter_tier,
            mode,
            radius,
            length,
            analog,
            roles,
            firing,
            ..
        } => {
            let p = *pos;
            push(x0, py + 38.0, cw, format!("Cap: {}", cap.key()), ScreenAction::EmitterCycleCap(p));
            push(x1, py + 38.0, cw, format!("Lens: {}", lens.key()), ScreenAction::EmitterCycleLens(p));
            push(x0, py + 60.0, cw, format!("Filter: {}", filter_tier.key()), ScreenAction::EmitterCycleFilter(p));
            push(x1, py + 60.0, cw, format!("Mode: {}", mode.label()), ScreenAction::EmitterCycleMode(p));

            push(x0, py + 82.0, cw * 0.45, format!("R- ({radius})"), ScreenAction::EmitterRadius(p, -1));
            push(x0 + cw * 0.5, py + 82.0, cw * 0.5, "R+".to_owned(), ScreenAction::EmitterRadius(p, 1));
            push(x1, py + 82.0, cw * 0.45, format!("L- ({length})"), ScreenAction::EmitterLength(p, -4));
            push(x1 + cw * 0.5, py + 82.0, cw * 0.5, "L+".to_owned(), ScreenAction::EmitterLength(p, 4));

            push(
                x0,
                py + 104.0,
                cw,
                format!("Analog: {}", if *analog { "ON" } else { "OFF" }),
                ScreenAction::EmitterToggleAnalog(p),
            );
            push(
                x1,
                py + 104.0,
                cw,
                if *firing { "Stop Beam".to_owned() } else { "Fire Beam".to_owned() },
                ScreenAction::EmitterToggleFire(p),
            );

            let names = ["Back", "Left", "Right", "Top", "Bot"];
            let rw = (pw - 20.0 - 16.0) / 5.0;
            for i in 0..5 {
                push(
                    x0 + i as f32 * (rw + 4.0),
                    py + 128.0,
                    rw,
                    format!("{}:{}", names[i], &roles[i].label()[..2]),
                    ScreenAction::EmitterCycleRole(p, i),
                );
            }
        }
        ScreenKind::Uplink {
            pos,
            radius,
            depth,
            ..
        } => {
            let p = *pos;
            push(x0, py + 64.0, cw * 0.48, format!("R- ({radius})"), ScreenAction::UplinkRadius(p, -1));
            push(x0 + cw * 0.52, py + 64.0, cw * 0.48, "R+".to_owned(), ScreenAction::UplinkRadius(p, 1));
            push(x1, py + 64.0, cw * 0.48, format!("D- ({depth})"), ScreenAction::UplinkDepth(p, -2));
            push(x1 + cw * 0.52, py + 64.0, cw * 0.48, "D+".to_owned(), ScreenAction::UplinkDepth(p, 2));
            push(x0, py + 92.0, pw - 20.0, "Initiate Orbital Strike".to_owned(), ScreenAction::UplinkTrigger(p));
        }
        ScreenKind::Filter { settings } => {
            push(
                x0,
                py + 36.0,
                cw,
                format!("Blocks: {}", if settings.break_blocks { "Destroy" } else { "Stop" }),
                ScreenAction::FilterToggleBlocks,
            );
            push(
                x1,
                py + 36.0,
                cw,
                format!("Entities: {}", if settings.damage_entities { "Hurt" } else { "Pass" }),
                ScreenAction::FilterToggleEntities,
            );
            push(x0, py + 58.0, cw, format!("Drops: {}", settings.drop_mode.as_str()), ScreenAction::FilterCycleDrop);
            push(x1, py + 58.0, cw, format!("Shape: {}", settings.look.shape.label()), ScreenAction::FilterCycleShape);
            push(x0, py + 80.0, pw - 20.0, format!("Particles: {}", settings.look.particles.as_str()), ScreenAction::FilterCycleParticles);
            let bw = (pw - 20.0 - 8.0) / 3.0;
            push(x0, py + 106.0, bw, "Preset: Miner".to_owned(), ScreenAction::FilterPreset("miner"));
            push(x0 + bw + 4.0, py + 106.0, bw, "Preset: Weapon".to_owned(), ScreenAction::FilterPreset("weapon"));
            push(x0 + (bw + 4.0) * 2.0, py + 106.0, bw, "Preset: Siege".to_owned(), ScreenAction::FilterPreset("siege"));
        }
    }

    push(px + pw * 0.5 - 40.0, py + ph - 26.0, 80.0, "Done".to_owned(), ScreenAction::Close);
    b
}

pub fn render(draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    let [sw, sh] = draw.size();
    let Some(kind) = active().clone() else {
        return;
    };
    let (px, py, pw, ph) = panel(sw, sh);
    draw.fill([0.0, 0.0, sw, sh], 0x7000_0000);
    draw.fill([px, py, pw, ph], 0xE814_1722);
    outline(draw, px, py, pw, ph, 0xFF38_D9FF);

    let title = match &kind {
        ScreenKind::Emitter { .. } => "Lumen Lance Emitter",
        ScreenKind::Uplink { .. } => "Orbital Uplink",
        ScreenKind::Filter { .. } => "Lumen Filter Settings",
    };
    let tw = draw.text_width(title);
    draw.text(title, [px + (pw - tw) * 0.5, py + 8.0], 0xFF88_ECFF, true);

    match &kind {
        ScreenKind::Emitter {
            energy_fe, max_fe, ..
        } => {
            let frac = if *max_fe > 0 {
                (*energy_fe as f32 / *max_fe as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            draw.fill([px + 10.0, py + 22.0, pw - 20.0, 10.0], 0xFF1F_2430);
            draw.fill([px + 11.0, py + 23.0, (pw - 22.0) * frac, 8.0], 0xFF28_D9FF);
            let txt = format!("{energy_fe} / {max_fe} FE");
            let w = draw.text_width(&txt);
            draw.text(&txt, [px + (pw - w) * 0.5, py + 23.0], 0xFFFF_FFFF, true);
        }
        ScreenKind::Uplink {
            charge, cost, target, ..
        } => {
            let frac = if *cost > 0.0 {
                (*charge / *cost).clamp(0.0, 1.0) as f32
            } else {
                0.0
            };
            draw.fill([px + 10.0, py + 24.0, pw - 20.0, 12.0], 0xFF1F_2430);
            draw.fill([px + 11.0, py + 25.0, (pw - 22.0) * frac, 10.0], 0xFFFF_8833);
            let tgt = match target {
                Some(p) => format!("Target: ({}, {}, {})", p[0], p[1], p[2]),
                None => "Target: None (use Targeting Card)".to_owned(),
            };
            draw.text(&tgt, [px + 12.0, py + 44.0], 0xFFDD_E6FF, true);
        }
        ScreenKind::Filter { settings } => {
            let p_argb = 0xFF00_0000 | (settings.look.primary_rgb & 0x00FF_FFFF);
            let s_argb = 0xFF00_0000 | (settings.look.secondary_rgb & 0x00FF_FFFF);
            draw.fill([px + 10.0, py + 132.0, 32.0, 14.0], p_argb);
            draw.fill([px + 48.0, py + 132.0, 32.0, 14.0], s_argb);
            draw.text(
                &format!("Rules: {} block, {} entity", settings.block_rules.len(), settings.entity_rules.len()),
                [px + 88.0, py + 135.0],
                0xFFAA_B4C8,
                true,
            );
        }
    }

    let buttons = build_buttons(&kind, sw, sh);
    for b in buttons {
        let hovered = b.contains(screen.mouse);
        let bg = if hovered { 0xFF3E_5678 } else { 0xFF26_2E3F };
        let bd = if hovered { 0xFFFF_FFFF } else { 0xFF56_7094 };
        draw.fill([b.x, b.y, b.w, b.h], bg);
        outline(draw, b.x, b.y, b.w, b.h, bd);
        let lw = draw.text_width(&b.label);
        draw.text(
            &b.label,
            [b.x + (b.w - lw) * 0.5, b.y + (b.h - 8.0) * 0.5],
            0xFFFF_FFFF,
            true,
        );
    }
}

pub fn mouse_pressed(screen: &ScreenView<'_>, button: i32) -> bool {
    if button != 0 {
        return false;
    }
    let Some(kind) = active().clone() else {
        return false;
    };
    let sw = screen.rect[2].max(320.0);
    let sh = screen.rect[3].max(200.0);
    for b in build_buttons(&kind, sw, sh) {
        if b.contains(screen.mouse) {
            PENDING_ACTIONS
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(b.action);
            return true;
        }
    }
    true
}

fn outline(draw: &mut dyn DrawContext, x: f32, y: f32, w: f32, h: f32, argb: u32) {
    draw.fill([x, y, w, 1.0], argb);
    draw.fill([x, y + h - 1.0, w, 1.0], argb);
    draw.fill([x, y, 1.0, h], argb);
    draw.fill([x + w - 1.0, y, 1.0, h], argb);
}

#[allow(dead_code)]
fn _keep_enums_used(_: (DropMode, BeamShape, ParticleSet)) {}
