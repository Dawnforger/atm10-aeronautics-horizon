//! Horizon port of Shrink (`shrink`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here and in
//! `game.rs`. Matches Shrink 2.0.1.47 (LGPL-3.0, Gigabit101):
//! - `shrink:shrinking_device` (Personal Shrinking Device): sneak-use toggles `minecraft:scale`
//!   modifier on self; normal use opens blockless scale configuration GUI; right-clicking living
//!   entities toggles their scale.
//! - `shrink:shrink_bottle` (Mob Bottle): right-clicking a shrunken non-player living entity with
//!   a vanilla glass bottle or empty shrink bottle captures its stripped NBT into the bottle with
//!   enchantment glint; using on a block releases it and returns an empty glass bottle.
//! - `/shrink` command suite for status, device scale configuration, charging, and toggling.

pub mod rules;
mod game;

use mod_api::*;
use std::sync::{Arc, Mutex};

/// Client-side snapshot of the currently open Shrinking Device menu (received via `screen_extra_data`).
#[derive(Clone, Copy, Debug)]
struct MenuView {
    scale: f64,
    energy: i64,
}

impl Default for MenuView {
    fn default() -> Self {
        Self {
            scale: 0.0,
            energy: 0,
        }
    }
}

/// Shared mod state across hooks and Parts.
#[derive(Default)]
pub struct State {
    cfg: rules::ShrinkConfig,
    menu_view: Mutex<MenuView>,
    last_extra: Mutex<Vec<u8>>,
}

impl State {
    fn sync_extra_data(&self, extra: &[u8]) {
        let changed = self
            .last_extra
            .lock()
            .map(|mut guard| {
                if guard.as_slice() == extra {
                    false
                } else {
                    guard.clear();
                    guard.extend_from_slice(extra);
                    true
                }
            })
            .unwrap_or(false);
        if changed && let Some((scale, energy)) = rules::decode_menu_extra(extra) {
            self.set_menu_view(scale, energy);
        }
    }

    fn set_menu_view(&self, scale: f64, energy: i64) {
        if let Ok(mut guard) = self.menu_view.lock() {
            *guard = MenuView {
                scale: self.cfg.clamp_scale(scale),
                energy: self.cfg.clamp_energy(energy),
            };
        }
    }

    fn get_menu_view(&self) -> MenuView {
        self.menu_view.lock().map(|g| *g).unwrap_or_default()
    }
}

/// Main Shrink mod entry point.
#[derive(Default)]
pub struct Shrink {
    state: Arc<State>,
}

/// ItemPart for `shrink:shrinking_device`.
struct DevicePart(Arc<State>);

/// ItemPart for `shrink:shrink_bottle`.
struct BottlePart;

/// MenuPart for the blockless `shrink:shrinking_device` GUI.
struct DeviceMenuPart(Arc<State>);

fn open_device_menu(
    host: &mut dyn ServerHost,
    state: &State,
    player: PlayerRef,
    stack: &ItemStack,
) {
    let menu_key = host
        .menu_keys()
        .into_iter()
        .find(|k| k.id(&*host) == rules::SHRINKING_DEVICE_MENU_ID);
    let Some(menu_key) = menu_key else {
        // Fallback hint if menu registry key wasn't loaded
        let scale = game::device_scale(stack, state.cfg);
        let energy = game::device_energy(stack, state.cfg);
        game::tell(
            host,
            player.uuid(),
            format!(
                "Personal Shrinking Device | scale={} | {} | use /shrink device <number>",
                rules::format_scale(scale),
                rules::format_energy_tooltip(energy, state.cfg.shrinking_device_capacity)
            ),
        );
        return;
    };
    let scale = game::device_scale(stack, state.cfg);
    let energy = game::device_energy(stack, state.cfg);
    let extra = rules::encode_menu_extra(scale, energy);
    let _ = player.open_mod_menu(
        host,
        menu_key,
        Text::translate("item.shrink.shrinking_device", Vec::new()),
        extra,
        None,
        MenuReplace::CloseFirst,
    );
}

#[mod_api::horizon_part]
impl ItemPart for DevicePart {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let Some(player) = host.player(event.player) else {
            return Some(InteractionResult::Fail);
        };
        let Some(living) = game::player_living(&*host, player) else {
            return Some(InteractionResult::Fail);
        };

        let has_scale_attr = game::has_scale_attribute(&*host, living);
        let is_shrunk = game::is_entity_shrunk(&*host, living);
        let is_sneaking = player.entity().is_shift_key_down(&*host).unwrap_or(false);
        let is_creative = player.is_creative(&*host).unwrap_or(false);
        let energy = game::device_energy(event.stack, self.0.cfg);
        let has_power = self.0.cfg.has_power(is_creative, energy);

        match rules::decide_self_use(has_scale_attr, is_shrunk, is_sneaking, has_power) {
            rules::SelfUseAction::MissingAttribute => {
                game::tell_tr(host, event.player, "shrink.message.missing");
                Some(InteractionResult::Fail)
            }
            rules::SelfUseAction::NotEnoughPower => {
                game::tell_tr(host, event.player, "shrink.message.power");
                Some(InteractionResult::Fail)
            }
            rules::SelfUseAction::ApplyShrink | rules::SelfUseAction::RemoveShrink => {
                match game::toggle_device_on_living(
                    host,
                    player,
                    event.hand,
                    event.stack,
                    living,
                    self.0.cfg,
                ) {
                    game::ToggleOutcome::Applied | game::ToggleOutcome::Removed => {
                        Some(InteractionResult::Success)
                    }
                    game::ToggleOutcome::NoPower => {
                        game::tell_tr(host, event.player, "shrink.message.power");
                        Some(InteractionResult::Fail)
                    }
                    game::ToggleOutcome::NotOwnedModifier => {
                        game::tell(
                            host,
                            event.player,
                            "Scale modifier is not owned by Shrink",
                        );
                        Some(InteractionResult::Fail)
                    }
                    game::ToggleOutcome::Failed => Some(InteractionResult::Fail),
                }
            }
            rules::SelfUseAction::OpenMenu => {
                open_device_menu(host, &self.0, player, event.stack);
                Some(InteractionResult::Success)
            }
            rules::SelfUseAction::AlreadyShrunk => {
                game::tell_tr(host, event.player, "shrink.message.already_shrunk");
                Some(InteractionResult::Success)
            }
        }
    }

    fn item_interact_mob(
        &self,
        host: HostSide<'_>,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return Some(InteractionResult::Success);
        };
        let player = host.players().acting_player()?;
        let target_ent = host.entity(event.entity as u32)?;
        let target = host.living(target_ent)?;
        let can_shrink = game::has_scale_attribute(&*host, target);
        let is_shrunk = game::is_entity_shrunk(&*host, target);
        let is_creative = player.is_creative(&*host).unwrap_or(false);
        let energy = game::device_energy(event.stack, self.0.cfg);
        let has_power = self.0.cfg.has_power(is_creative, energy);

        match rules::decide_entity_device(can_shrink, is_shrunk, has_power) {
            rules::EntityDeviceAction::Ignore => None,
            rules::EntityDeviceAction::ApplyShrink | rules::EntityDeviceAction::RemoveShrink => {
                match game::toggle_device_on_living(
                    host,
                    player,
                    event.hand,
                    event.stack,
                    target,
                    self.0.cfg,
                ) {
                    game::ToggleOutcome::Applied | game::ToggleOutcome::Removed => {
                        Some(InteractionResult::Success)
                    }
                    game::ToggleOutcome::NoPower => {
                        game::tell_tr(host, player.uuid(), "shrink.message.power");
                        Some(InteractionResult::Fail)
                    }
                    game::ToggleOutcome::NotOwnedModifier => {
                        game::tell(
                            host,
                            player.uuid(),
                            "Scale modifier is not owned by Shrink",
                        );
                        Some(InteractionResult::Fail)
                    }
                    game::ToggleOutcome::Failed => Some(InteractionResult::Fail),
                }
            }
        }
    }

    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let energy = game::device_energy(event.stack, self.0.cfg);
        let max_energy = self.0.cfg.shrinking_device_capacity;
        let scale = game::device_scale(event.stack, self.0.cfg);
        event
            .lines
            .push((Text::literal(rules::format_energy_tooltip(energy, max_energy)), 0xFF_AA_AA_AA));
        event.lines.push((
            Text::literal(format!("Scale modifier: {}", rules::format_scale(scale))),
            0xFF_77_CC_FF,
        ));
    }

    fn item_bar(&self, _host: &dyn ClientHost, event: &mut ItemBarEvent<'_>) {
        let energy = game::device_energy(event.stack, self.0.cfg);
        let max_energy = self.0.cfg.shrinking_device_capacity;
        if rules::bar_visible(energy, max_energy) {
            *event.bar = Some((
                rules::bar_width(energy, max_energy),
                rules::bar_color(energy, max_energy),
            ));
        } else {
            *event.bar = None;
        }
    }
}

#[mod_api::horizon_part]
impl ItemPart for BottlePart {
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return game::bottle_entity(event.stack).map(|_| InteractionResult::Success);
        };
        let player = host.player(event.player)?;
        game::release_bottle_entity(host, player, event.hand, event.stack, event.pos, event.face)
    }

    fn item_interact_mob(
        &self,
        host: HostSide<'_>,
        event: &mut ItemInteractMobEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return (event.kind != "minecraft:player" && game::bottle_entity(event.stack).is_none())
                .then_some(InteractionResult::Success);
        };
        if game::bottle_entity(event.stack).is_some() {
            return None;
        }
        let player = host.players().acting_player()?;
        let ent = host.entity(event.entity as u32)?;
        game::capture_entity_into_bottle(host, player, event.hand, event.stack, ent, event.kind)
    }

    fn tooltip(&self, _host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        match game::bottle_entity(event.stack) {
            Some((kind, _)) => {
                let (ns, path) = kind.split_once(':').unwrap_or(("minecraft", &kind));
                let entity_name = Text::translate(format!("entity.{ns}.{path}"), Vec::new());
                let line = match game::bottle_custom_name(event.stack) {
                    Some(custom) => Text::translate(
                        "item.mob_bottle.tooltip_with_name",
                        // Matches upstream ItemShrinkBottle.appendHoverText: (customName, entityName)
                        vec![Text::literal(custom), entity_name],
                    ),
                    None => Text::translate("item.mob_bottle.tooltip", vec![entity_name]),
                };
                event.lines.push((line, 0xFF_AA_AA_AA));
            }
            None => {
                event.lines.push((
                    Text::translate("item.mob_bottle.tooltip_empty", Vec::new()),
                    0xFF_AA_AA_AA,
                ));
            }
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for DeviceMenuPart {
    fn menu_slot_rules(&self, _host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        // Slot 0 exists only because Horizon 0342a42 menus require >= 1 container slot.
        event.may_place = false;
        event.max_stack = 0;
    }

    fn menu_button_click(&self, host: &mut dyn ServerHost, event: &mut MenuButtonClickEvent<'_>) {
        let Some(player) = host.player(event.context.player) else {
            return;
        };
        let Some((hand, mut stack)) = game::find_held_device(&*host, player) else {
            return;
        };
        let current = game::device_scale(&stack, self.0.cfg);
        let Some(next) = rules::apply_button(current, event.context.id, self.0.cfg) else {
            return;
        };
        game::set_device_scale(&mut stack, next, self.0.cfg);
        if let Some(living) = game::player_living(&*host, player) {
            let _ = living.set_hand_item(host, hand, Some(stack));
        }
        game::tell(
            host,
            event.context.player,
            format!("Scale modifier set to {}", rules::format_scale(next)),
        );
    }

    fn menu_screen(&self, host: &dyn ClientHost, _event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        if let Some(extra) = host.screen_extra_data()
            && let Some((scale, energy)) = rules::decode_menu_extra(&extra)
        {
            self.0.set_menu_view(scale, energy);
            if let Ok(mut guard) = self.0.last_extra.lock() {
                *guard = extra;
            }
        }
        Some(Screen {
            width: rules::GUI_WIDTH,
            height: rules::GUI_HEIGHT,
            slots: vec![Some([152.0, 62.0])],
            inventory_x: 8.0,
            inventory_y: 84.0,
            own_labels: false,
            own_background: false,
            recipe_book: None,
            recipe_book_toggle: None,
            ..Default::default()
        })
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        if let Some(extra) = host.screen_extra_data() {
            self.0.sync_extra_data(&extra);
        }
        let view = self.0.get_menu_view();
        let ox = event.origin[0];
        let oy = event.origin[1];
        let draw = &mut *event.draw;

        // Energy bar on left side (matching ShrinkScreen's vertical GuiEnergyBar)
        let bx = ox + 16.0;
        let by = oy + 24.0;
        let bw = 14.0;
        let bh = 48.0;
        let _ = draw.fill([bx, by, bw, bh], 0xFF_22_22_22);
        let cap = self.0.cfg.shrinking_device_capacity.max(1) as f32;
        let frac = (view.energy.max(0) as f32 / cap).clamp(0.0, 1.0);
        let filled_h = (bh - 2.0) * frac;
        if filled_h > 0.0 {
            let col = 0xFF_00_00_00 | rules::bar_color(view.energy, self.0.cfg.shrinking_device_capacity);
            let _ = draw.fill([bx + 1.0, by + bh - 1.0 - filled_h, bw - 2.0, filled_h], col);
        }

        // Current scale readout
        let scale_text = rules::format_scale(view.scale);
        let _ = draw.text(&scale_text, [ox + 60.0, oy + 45.0], 0xFF_33_33_33, false);

        // Adjustment buttons
        let buttons = [
            (rules::BTN_RECT_INC_SMALL, "^"),
            (rules::BTN_RECT_DEC_SMALL, "v"),
            (rules::BTN_RECT_INC_LARGE, "+1"),
            (rules::BTN_RECT_DEC_LARGE, "-1"),
            (rules::BTN_RECT_RESET, "0.0"),
        ];
        for (rect, label) in buttons {
            let _ = draw.fill([ox + rect[0], oy + rect[1], rect[2], rect[3]], 0xFF_C6_C6_C6);
            let _ = draw.text(label, [ox + rect[0] + 4.0, oy + rect[1] + 4.0], 0xFF_20_20_20, false);
        }
    }

    fn menu_screen_click(&self, _host: &dyn ClientHost, event: &mut MenuScreenClickEvent<'_>) -> Option<i32> {
        let btn = rules::hit_test_button(event.at[0], event.at[1])?;
        // Optimistically update client display
        let view = self.0.get_menu_view();
        if let Some(next) = rules::apply_button(view.scale, btn, self.0.cfg) {
            self.0.set_menu_view(next, view.energy);
        }
        Some(btn)
    }

    fn menu_screen_tooltip(&self, _host: &dyn ClientHost, event: &mut MenuScreenTooltipEvent<'_>) {
        if let Some(tip) = rules::button_tooltip(event.at[0], event.at[1]) {
            event.lines.push(tip.to_string());
        } else if rules::point_in_rect(event.at[0], event.at[1], [16.0, 24.0, 14.0, 48.0]) {
            let view = self.0.get_menu_view();
            event.lines.push(rules::format_energy_tooltip(
                view.energy,
                self.0.cfg.shrinking_device_capacity,
            ));
        }
    }
}

/// Namespaced NBT component types declared by Shrink.
pub const fn declared_components() -> &'static [&'static str] {
    &[
        rules::COMPONENT_SCALE,
        rules::COMPONENT_ENTITY_NAME,
        rules::COMPONENT_ENERGY,
    ]
}

#[mod_api::horizon_mod]
impl Hooks for Shrink {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        let dev_key = r.item_key(rules::SHRINKING_DEVICE_ID);
        r.item_part(dev_key, DevicePart(self.state.clone()));

        let bottle_key = r.item_key(rules::SHRINK_BOTTLE_ID);
        r.item_part(bottle_key, BottlePart);

        r.menu_part(rules::SHRINKING_DEVICE_MENU_ID, DeviceMenuPart(self.state.clone()));
    }

    fn component_types(&self, _ctx: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event
            .types
            .extend(declared_components().iter().map(|s| (*s).to_string()));
    }

    fn item_model_property(
        &self,
        _host: &dyn ClientHost,
        event: &mut ItemModelPropertyEvent<'_>,
    ) {
        if event.property == rules::PROPERTY_HAS_POWER {
            let energy = game::device_energy(event.stack, self.state.cfg);
            event.value = self.state.cfg.has_power(false, energy);
        }
    }

    fn entity_interact(
        &self,
        host: HostSide<'_>,
        event: &mut EntityInteractEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.stack?;
        let held_id = match &host {
            HostSide::Server(h) => game::item_id(&**h, stack),
            HostSide::Client(h) => game::item_id(&**h, stack),
        };

        // Handle vanilla glass bottle capture (matches Shrink.lambda$init$1)
        if held_id == rules::VANILLA_GLASS_BOTTLE_ID && event.kind != "minecraft:player" {
            let HostSide::Server(server) = host else {
                return None;
            };
            let player = server.players().acting_player()?;
            let ent = server.entity(event.entity as u32)?;
            return game::capture_entity_into_bottle(
                server,
                player,
                event.hand,
                stack,
                ent,
                event.kind,
            );
        }

        // Prevent villager trading/riding when right-clicking with a shrinking device
        if held_id == rules::SHRINKING_DEVICE_ID && event.kind != "minecraft:player" {
            let HostSide::Server(server) = host else {
                return Some(InteractionResult::Success);
            };
            let player = server.players().acting_player()?;
            let ent = server.entity(event.entity as u32)?;
            let living = server.living(ent)?;
            let can_shrink = game::has_scale_attribute(&*server, living);
            let is_shrunk = game::is_entity_shrunk(&*server, living);
            let is_creative = player.is_creative(&*server).unwrap_or(false);
            let energy = game::device_energy(stack, self.state.cfg);
            let has_power = self.state.cfg.has_power(is_creative, energy);
            if matches!(
                rules::decide_entity_device(can_shrink, is_shrunk, has_power),
                rules::EntityDeviceAction::ApplyShrink | rules::EntityDeviceAction::RemoveShrink
            ) {
                return match game::toggle_device_on_living(
                    server,
                    player,
                    event.hand,
                    stack,
                    living,
                    self.state.cfg,
                ) {
                    game::ToggleOutcome::Applied | game::ToggleOutcome::Removed => {
                        Some(InteractionResult::Success)
                    }
                    game::ToggleOutcome::NoPower => {
                        game::tell_tr(server, player.uuid(), "shrink.message.power");
                        Some(InteractionResult::Success)
                    }
                    game::ToggleOutcome::NotOwnedModifier => {
                        game::tell(
                            server,
                            player.uuid(),
                            "Scale modifier is not owned by Shrink",
                        );
                        Some(InteractionResult::Success)
                    }
                    game::ToggleOutcome::Failed => Some(InteractionResult::Fail),
                };
            }
            if can_shrink && !has_power {
                game::tell_tr(server, player.uuid(), "shrink.message.power");
                return Some(InteractionResult::Success);
            }
        }

        None
    }

    fn register_commands(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut RegisterCommandsEvent<'_>,
    ) {
        event.commands.push(Command::new("shrink help"));
        event.commands.push(Command::new("shrink status"));
        event
            .commands
            .push(Command::new("shrink device <value:number>"));
        event.commands.push(Command::new("shrink toggle"));
        event.commands.push(Command::op("shrink charge", 2));
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        let literals: Vec<&str> = event.command.literals.iter().map(String::as_str).collect();
        if literals.first() != Some(&"shrink") {
            return Flow::Continue;
        }
        if literals.as_slice() == ["shrink", "help"] {
            let _ = host.commands().feedback(Text::literal(
                "shrink commands: help | status | device <value> | toggle | charge (OP)",
            ));
            return Flow::Cancel;
        }
        let CommandSource::Player { player, .. } = event.source else {
            let _ = host.commands().feedback(Text::literal("shrink command requires a player"));
            return Flow::Cancel;
        };
        let player = *player;
        let player_uuid = player.uuid();
        let Some(living) = game::player_living(&*host, player) else {
            let _ = host.commands().feedback(Text::literal("living handle unavailable"));
            return Flow::Cancel;
        };

        let msg = match literals.as_slice() {
            ["shrink", "status"] => {
                let scale_val = living
                    .attribute_value(&*host, rules::SCALE_ATTRIBUTE_ID)
                    .unwrap_or(1.0);
                let shrunk = game::is_entity_shrunk(&*host, living);
                let dev_info = match game::find_held_device(&*host, player) {
                    Some((_, stack)) => format!(
                        " | device={} ({})",
                        rules::format_scale(game::device_scale(&stack, self.state.cfg)),
                        rules::format_energy_tooltip(
                            game::device_energy(&stack, self.state.cfg),
                            self.state.cfg.shrinking_device_capacity
                        )
                    ),
                    None => String::new(),
                };
                format!("shrink: scale={scale_val:.4} shrunk={shrunk}{dev_info}")
            }
            ["shrink", "device"] => {
                let Some(val) = event.command.arguments.first().and_then(|a| match a.value {
                    CommandArgumentValue::Number(v) => Some(v),
                    CommandArgumentValue::Integer(v) => Some(f64::from(v)),
                    _ => None,
                }) else {
                    let _ = host.commands().feedback(Text::literal("missing numeric scale value"));
                    return Flow::Cancel;
                };
                let Some((hand, mut stack)) = game::find_held_device(&*host, player) else {
                    let _ = host.commands().feedback(Text::literal("hold a shrink:shrinking_device"));
                    return Flow::Cancel;
                };
                let clamped = self.state.cfg.clamp_scale(val);
                game::set_device_scale(&mut stack, clamped, self.state.cfg);
                let _ = living.set_hand_item(host, hand, Some(stack));
                format!("shrink: device scale set to {}", rules::format_scale(clamped))
            }
            ["shrink", "charge"] => {
                let Some((hand, mut stack)) = game::find_held_device(&*host, player) else {
                    let _ = host.commands().feedback(Text::literal("hold a shrink:shrinking_device"));
                    return Flow::Cancel;
                };
                let cap = self.state.cfg.shrinking_device_capacity;
                game::set_device_energy(&mut stack, cap, self.state.cfg);
                let _ = living.set_hand_item(host, hand, Some(stack));
                format!("shrink: charged {}", rules::format_energy_tooltip(cap, cap))
            }
            ["shrink", "toggle"] => {
                let Some((hand, stack)) = game::find_held_device(&*host, player) else {
                    let _ = host.commands().feedback(Text::literal("hold a shrink:shrinking_device"));
                    return Flow::Cancel;
                };
                if !game::has_scale_attribute(&*host, living) {
                    game::tell_tr(host, player_uuid, "shrink.message.missing");
                    return Flow::Cancel;
                }
                match game::toggle_device_on_living(
                    host,
                    player,
                    hand,
                    &stack,
                    living,
                    self.state.cfg,
                ) {
                    game::ToggleOutcome::Applied => {
                        let scale = game::device_scale(&stack, self.state.cfg);
                        format!("shrink: applied modifier {}", rules::format_scale(scale))
                    }
                    game::ToggleOutcome::Removed => "shrink: restored normal scale".to_string(),
                    game::ToggleOutcome::NotOwnedModifier => {
                        "shrink: scale modifier is not owned by Shrink".to_string()
                    }
                    game::ToggleOutcome::NoPower => {
                        game::tell_tr(host, player_uuid, "shrink.message.power");
                        "shrink: not enough power".to_string()
                    }
                    game::ToggleOutcome::Failed => {
                        "shrink: failed to update scale modifier".to_string()
                    }
                }
            }
            _ => return Flow::Continue,
        };

        let _ = host.commands().feedback(Text::literal(msg));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_item(host: &mut FakeHost, raw_id: &str) -> ItemStack {
        use mod_api::prelude::ItemsHost;
        let id = Identifier::parse(raw_id).unwrap();
        let _ = host.registries.resolve_items([id.clone()]);
        let key = ItemsHost::item_key(host, &id).unwrap();
        ItemStack::new(key, 1).unwrap()
    }

    #[test]
    fn registers_cleanly_and_declares_components() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::SHRINKING_DEVICE_ID));
            assert!(rules::is_valid_id(rules::SHRINK_BOTTLE_ID));

            let types = declared_components();
            assert!(types.contains(&rules::COMPONENT_SCALE));
            assert!(types.contains(&rules::COMPONENT_ENTITY_NAME));
            assert!(types.contains(&rules::COMPONENT_ENERGY));
        });
    }

    #[test]
    fn registers_shrink_commands() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut event = RegisterCommandsEvent { commands: &mut cmds };
            Shrink::default().register_commands(&mut host, &mut event);
            let usages: Vec<&str> = cmds.iter().map(|c| c.usage.as_str()).collect();
            assert!(usages.contains(&"shrink help"));
            assert!(usages.contains(&"shrink status"));
            assert!(usages.contains(&"shrink device <value:number>"));
            assert!(usages.contains(&"shrink toggle"));
            assert!(usages.contains(&"shrink charge"));
            assert_eq!(cmds.len(), 5);
        });
    }

    #[test]
    fn bottle_entity_nbt_and_tooltip_roundtrip() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut stack = make_item(&mut host, rules::SHRINK_BOTTLE_ID);
            assert!(game::bottle_entity(&stack).is_none());

            let mut lines_empty = Vec::new();
            let mut ev_empty = TooltipEvent {
                stack: &stack,
                lines: &mut lines_empty,
            };
            BottlePart.tooltip(&host, &mut ev_empty);
            assert_eq!(lines_empty.len(), 1);

            let mut data = Compound::new();
            data.insert("id".into(), Tag::String("minecraft:pig".into()));
            data.insert("Pos".into(), Tag::Int(0));
            data.insert("Motion".into(), Tag::Int(0));
            data.insert("Health".into(), Tag::Float(10.0_f32.to_bits()));
            game::strip_entity_tags(&mut data);
            assert!(!data.contains_key(&"Pos".into()));
            assert!(!data.contains_key(&"Motion".into()));
            assert!(data.contains_key(&"Health".into()));

            stack
                .set(&game::Nbt(rules::COMPONENT_ENTITY_DATA), Tag::Compound(data))
                .unwrap();
            stack
                .set(
                    &game::Nbt(rules::COMPONENT_ENTITY_NAME),
                    Tag::String("Wilbur".into()),
                )
                .unwrap();

            let (kind, _) = game::bottle_entity(&stack).unwrap();
            assert_eq!(kind, "minecraft:pig");
            assert_eq!(game::bottle_custom_name(&stack).as_deref(), Some("Wilbur"));

            let mut lines_filled = Vec::new();
            let mut ev_filled = TooltipEvent {
                stack: &stack,
                lines: &mut lines_filled,
            };
            BottlePart.tooltip(&host, &mut ev_filled);
            assert_eq!(lines_filled.len(), 1);
            // Upstream ItemShrinkBottle.appendHoverText passes (customName, entityName)
            assert_eq!(
                lines_filled[0].0,
                Text::translate(
                    "item.mob_bottle.tooltip_with_name",
                    vec![
                        Text::literal("Wilbur"),
                        Text::translate("entity.minecraft.pig", Vec::new()),
                    ],
                )
            );
        });
    }

    #[test]
    fn menu_click_updates_client_view_optimistically() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let host = FakeHost::new();
            let state = Arc::new(State::default());
            let menu = DeviceMenuPart(state.clone());

            let cx = rules::BTN_RECT_DEC_SMALL[0] + 5.0;
            let cy = rules::BTN_RECT_DEC_SMALL[1] + 5.0;
            let mut ev = MenuScreenClickEvent {
                menu: rules::SHRINKING_DEVICE_MENU_ID,
                data: &[],
                at: [cx, cy],
                right: false,
            };
            assert_eq!(menu.menu_screen_click(&host, &mut ev), Some(rules::BTN_DEC_SMALL));
            assert_eq!(state.get_menu_view().scale, -0.1);

            let mut tips = Vec::new();
            let mut tip_ev = MenuScreenTooltipEvent {
                menu: rules::SHRINKING_DEVICE_MENU_ID,
                data: &[],
                at: [cx, cy],
                lines: &mut tips,
            };
            menu.menu_screen_tooltip(&host, &mut tip_ev);
            assert_eq!(tips, vec!["Decrease scale by -0.10".to_string()]);
        });
    }

    #[test]
    fn device_nbt_roundtrip_on_item_stack() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut stack = make_item(&mut host, rules::SHRINKING_DEVICE_ID);
            let cfg = rules::ShrinkConfig::default();

            assert_eq!(game::device_scale(&stack, cfg), 0.0);
            assert_eq!(game::device_energy(&stack, cfg), 0);

            game::set_device_scale(&mut stack, -0.5, cfg);
            game::set_device_energy(&mut stack, 50_000, cfg);
            assert_eq!(game::device_scale(&stack, cfg), -0.5);
            assert_eq!(game::device_energy(&stack, cfg), 50_000);

            // Clamping check
            game::set_device_scale(&mut stack, -9.0, cfg);
            game::set_device_energy(&mut stack, 999_999, cfg);
            assert_eq!(game::device_scale(&stack, cfg), -1.0);
            assert_eq!(game::device_energy(&stack, cfg), 100_000);
        });
    }

    #[test]
    fn device_tooltip_and_item_bar_hooks() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut stack = make_item(&mut host, rules::SHRINKING_DEVICE_ID);
            let state = Arc::new(State::default());
            game::set_device_scale(&mut stack, -0.4, state.cfg);
            game::set_device_energy(&mut stack, 50_000, state.cfg);

            let part = DevicePart(state.clone());

            let mut lines = Vec::new();
            let mut tip_ev = TooltipEvent {
                stack: &stack,
                lines: &mut lines,
            };
            part.tooltip(&host, &mut tip_ev);
            assert_eq!(lines.len(), 2);

            let mut bar: Option<(i32, u32)> = None;
            let mut bar_ev = ItemBarEvent {
                stack: &stack,
                bar: &mut bar,
            };
            part.item_bar(&host, &mut bar_ev);
            assert_eq!(bar, Some((6, rules::BAR_COLOR_HIGH)));

            // Full energy hides the bar
            game::set_device_energy(&mut stack, 100_000, state.cfg);
            let mut bar_ev_full = ItemBarEvent {
                stack: &stack,
                bar: &mut bar,
            };
            part.item_bar(&host, &mut bar_ev_full);
            assert_eq!(bar, None);
        });
    }

    #[test]
    fn item_model_property_has_power() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut stack = make_item(&mut host, rules::SHRINKING_DEVICE_ID);
            let shrink = Shrink::default();

            let mut ev_empty = ItemModelPropertyEvent {
                property: rules::PROPERTY_HAS_POWER,
                stack: &stack,
                bundle_selected: -1,
                value: false,
            };
            shrink.item_model_property(&host, &mut ev_empty);
            assert!(!ev_empty.value);

            game::set_device_energy(&mut stack, 100, shrink.state.cfg);
            let mut ev_powered = ItemModelPropertyEvent {
                property: rules::PROPERTY_HAS_POWER,
                stack: &stack,
                bundle_selected: -1,
                value: false,
            };
            shrink.item_model_property(&host, &mut ev_powered);
            assert!(ev_powered.value);
        });
    }

    #[test]
    fn component_scale_matches_upstream_and_help_command_runs() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            assert_eq!(rules::COMPONENT_SCALE, "shrink:scale");
            assert_eq!(rules::COMPONENT_ENTITY_NAME, "shrink:entity_name");
            assert_eq!(
                rules::SCALE_MODIFIER_ID,
                "shrink:e4388c41-4cf8-4631-98b4-b26eeaedcbdc"
            );

            let mut host = FakeHost::new();
            let cmd = CommandInvocation::new(
                vec!["shrink".into(), "help".into()],
                Vec::new(),
                DimensionKey::OVERWORLD,
                [0.0, 64.0, 0.0],
            );
            let source = CommandSource::Console {
                permission: PermissionLevel::Gamemasters,
            };
            let mut ev = RunModCommandEvent {
                command: &cmd,
                source: &source,
                cancelled: false,
            };
            assert_eq!(Shrink::default().run_mod_command(&mut host, &mut ev), Flow::Cancel);
        });
    }

    #[test]
    fn menu_slot_rules_and_extra_data_sync() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let stack = make_item(&mut host, rules::SHRINKING_DEVICE_ID);
            let state = Arc::new(State::default());
            let menu = DeviceMenuPart(state.clone());
            let ctx = MenuSlotContext::new(None, None, Vec::new());

            let mut ev = MenuSlotRulesEvent {
                menu: rules::SHRINKING_DEVICE_MENU_ID,
                slot: 0,
                container: MenuContainer::Main,
                stack: &stack,
                context: &ctx,
                may_place: true,
                max_stack: 64,
            };
            menu.menu_slot_rules(&host, &mut ev);
            assert!(!ev.may_place);
            assert_eq!(ev.max_stack, 0);

            let extra = rules::encode_menu_extra(-0.25, 12_345);
            state.sync_extra_data(&extra);
            let view = state.get_menu_view();
            assert_eq!(view.scale, -0.25);
            assert_eq!(view.energy, 12_345);
        });
    }

    #[test]
    fn empty_bottle_use_on_passes_through_and_missing_entity_id_ignored() {
        let entries = vec![ModEntry::new("shrink", Box::new(Shrink::default()))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut stack = make_item(&mut host, rules::SHRINK_BOTTLE_ID);
            // Compound without "id" must not count as a captured entity.
            let mut empty_data = Compound::new();
            empty_data.insert("Health".into(), Tag::Float(10.0_f32.to_bits()));
            stack
                .set(&game::Nbt(rules::COMPONENT_ENTITY_DATA), Tag::Compound(empty_data))
                .unwrap();
            assert!(game::bottle_entity(&stack).is_none());

            let mut ev = UseOnEvent {
                player: 0,
                player_entity_id: 1,
                hand: Hand::Main,
                stack: &stack,
                pos: [0, 64, 0],
                face: [0, 1, 0],
                hit: BlockHit::new([0.5, 65.0, 0.5], [0, 1, 0], false),
            };
            assert_eq!(BottlePart.use_on(HostSide::Client(&mut host), &mut ev), None);
        });
    }
}
