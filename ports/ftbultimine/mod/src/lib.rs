//! Horizon port of FTB Ultimine (`ftbultimine`).
//!
//! Pure domain rules live in [`rules`] (zero Horizon types, unit-tested in `tests/logic`).
//! Horizon host glue lives in `game.rs` and here.

mod game;
pub mod rules;

use game::{
    ActiveBreak, block_id_at, find_mature_crops, find_matching_blocks, harvest_single_crop,
    main_hand_stack, off_hand_stack, resolve_hit_face, swing_hand, tell,
};
use mod_api::*;
use rules::{ClientConfig, Face, PlayerUltimineState, Pos3, ServerConfig, ShapeKind};
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

/// Key mapping ID registered on Options > Controls.
pub const KEY_MAPPING_ID: &str = "ultimine";
/// Canonical mapping name reported to `key_mapping_pre`.
pub const KEY_MAPPING_NAME: &str = "ftbultimine.ultimine";

/// Client -> server payload sent when the player presses or releases the Ultimine key.
#[derive(Clone, Debug, Default, PartialEq, Eq, PayloadCodec)]
pub struct KeyPressedPayload {
    pub pressed: bool,
}

/// Client -> server payload sent when the player cycles the active mining shape.
#[derive(Clone, Debug, Default, PartialEq, Eq, PayloadCodec)]
pub struct ModeChangedPayload {
    pub next: bool,
}

/// Server -> client payload syncing active shape and preview positions.
#[derive(Clone, Debug, Default, PartialEq, Eq, PayloadCodec)]
pub struct SyncShapePayload {
    pub shape_index: VarInt,
    pub block_count: VarInt,
}

/// Server -> client payload syncing cooldown state (in game ticks).
#[derive(Clone, Debug, Default, PartialEq, Eq, PayloadCodec)]
pub struct SyncCooldownPayload {
    pub cooldown_ticks: VarLong,
    pub last_used_tick: VarLong,
}

/// Shared client-side mirror updated by payloads and input hooks.
#[derive(Default)]
struct ClientState {
    key_held: bool,
    shape: ShapeKind,
    server_block_count: usize,
    cooldown_ticks: u64,
    last_used_tick: Option<u64>,
    current_tick: u64,
    preview_positions: Vec<Pos3>,
    preview_origin: Option<Pos3>,
    preview_shape: ShapeKind,
}

static KEY_PRESSED_TX: OnceLock<ToServer<KeyPressedPayload>> = OnceLock::new();
static MODE_CHANGED_TX: OnceLock<ToServer<ModeChangedPayload>> = OnceLock::new();
static SYNC_SHAPE_TX: OnceLock<ToClient<SyncShapePayload>> = OnceLock::new();
static SYNC_COOLDOWN_TX: OnceLock<ToClient<SyncCooldownPayload>> = OnceLock::new();

// Shared state accessible from payload handlers (which only get IPayloadContext).
static SERVER_PLAYERS: OnceLock<Mutex<BTreeMap<u128, PlayerUltimineState>>> = OnceLock::new();
static CLIENT_STATE: OnceLock<Mutex<ClientState>> = OnceLock::new();

fn server_players() -> &'static Mutex<BTreeMap<u128, PlayerUltimineState>> {
    SERVER_PLAYERS.get_or_init(|| Mutex::new(BTreeMap::new()))
}

fn client_state() -> &'static Mutex<ClientState> {
    CLIENT_STATE.get_or_init(|| Mutex::new(ClientState::default()))
}

/// Main FTB Ultimine mod struct.
#[derive(Default)]
pub struct Ftbultimine {
    config: Mutex<ServerConfig>,
    client_config: Mutex<ClientConfig>,
    active_break: Mutex<ActiveBreak>,
}

impl Ftbultimine {
    fn current_config(&self) -> ServerConfig {
        self.config.lock().unwrap().clone()
    }

    fn set_config(&self, cfg: ServerConfig) {
        *self.config.lock().unwrap() = cfg;
    }

    fn update_player_state<R>(&self, uuid: u128, f: impl FnOnce(&mut PlayerUltimineState) -> R) -> R {
        let mut map = server_players().lock().unwrap();
        let entry = map.entry(uuid).or_default();
        f(entry)
    }

    fn send_shape_sync(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        shape: ShapeKind,
        block_count: usize,
    ) {
        if let Some(tx) = SYNC_SHAPE_TX.get() {
            let payload = SyncShapePayload {
                shape_index: VarInt(shape.index() as i32),
                block_count: VarInt(block_count as i32),
            };
            let _ = tx.send(host, player, &payload);
        }
    }

    fn send_cooldown_sync(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        cooldown_ticks: u64,
        last_used_tick: u64,
    ) {
        if let Some(tx) = SYNC_COOLDOWN_TX.get() {
            let payload = SyncCooldownPayload {
                cooldown_ticks: VarLong(cooldown_ticks as i64),
                last_used_tick: VarLong(last_used_tick as i64),
            };
            let _ = tx.send(host, player, &payload);
        }
    }

    fn handle_command_line(
        &self,
        host: &mut dyn ServerHost,
        sender: Option<u128>,
        raw: &str,
        is_op: bool,
    ) -> Option<String> {
        let trimmed = raw.trim().trim_start_matches('/');
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.first().copied() != Some("ftbultimine") {
            return None;
        }
        let sub = parts.get(1).copied().unwrap_or("status");
        match sub {
            "status" => {
                let cfg = self.current_config();
                let (pressed, shape) = sender
                    .map(|uuid| {
                        self.update_player_state(uuid, |s| (s.pressed, s.shape))
                    })
                    .unwrap_or((false, ShapeKind::Shapeless));
                Some(format!(
                    "FTB Ultimine: active={}, shape={} ({}), max_blocks={}, exhaustion={:.1}, cooldown={}t",
                    pressed,
                    shape.display_name(),
                    shape.slug(),
                    cfg.max_blocks,
                    cfg.exhaustion_per_block,
                    cfg.ultimine_cooldown
                ))
            }
            "toggle" => {
                let uuid = sender?;
                let (pressed, shape) = self.update_player_state(uuid, |s| {
                    s.pressed = !s.pressed;
                    s.cached_positions.clear();
                    (s.pressed, s.shape)
                });
                if let Some(p) = host.player(uuid) {
                    self.send_shape_sync(host, p, shape, 0);
                }
                Some(format!(
                    "FTB Ultimine {} (shape: {})",
                    if pressed { "ENABLED" } else { "DISABLED" },
                    shape.display_name()
                ))
            }
            "shape" => {
                let uuid = sender?;
                let Some(arg) = parts.get(2).copied() else {
                    return Some(
                        "Usage: /ftbultimine shape <shapeless|small_tunnel|small_square|large_tunnel|mining_tunnel|escape_tunnel>"
                            .to_owned(),
                    );
                };
                let Some(shape) = ShapeKind::from_id(arg) else {
                    return Some(format!(
                        "Unknown shape '{arg}'. Valid: shapeless, small_tunnel, small_square, large_tunnel, mining_tunnel, escape_tunnel"
                    ));
                };
                self.update_player_state(uuid, |s| s.set_shape(shape));
                if let Some(p) = host.player(uuid) {
                    self.send_shape_sync(host, p, shape, 0);
                }
                Some(format!(
                    "FTB Ultimine shape set to {} ({})",
                    shape.display_name(),
                    shape.id()
                ))
            }
            "next" | "prev" => {
                let uuid = sender?;
                let delta = if sub == "next" { 1 } else { -1 };
                let shape = self.update_player_state(uuid, |s| s.cycle_shape(delta));
                if let Some(p) = host.player(uuid) {
                    self.send_shape_sync(host, p, shape, 0);
                }
                Some(format!(
                    "FTB Ultimine shape: {} ({})",
                    shape.display_name(),
                    shape.slug()
                ))
            }
            "config" | "serverconfig" => {
                let cfg = self.current_config();
                Some(format!(
                    "FTB Ultimine config: max_blocks={}, exhaustion={:.1}, xp={:.1}, cooldown={}t, require_tool={}, require_valid_tool={}, prevent_break={}, cancel_on_fail={}, axe={}, shovel={}, hoe={}, harvest={}, single_crop={}",
                    cfg.max_blocks,
                    cfg.exhaustion_per_block,
                    cfg.experience_per_block,
                    cfg.ultimine_cooldown,
                    cfg.require_tool,
                    cfg.require_valid_tool_for_block,
                    cfg.prevent_tool_break,
                    cfg.cancel_on_block_break_fail,
                    cfg.right_click_axe,
                    cfg.right_click_shovel,
                    cfg.right_click_hoe,
                    cfg.right_click_harvesting,
                    cfg.single_crop_harvesting
                ))
            }
            "clientconfig" => {
                let cc = self.client_config.lock().unwrap().clone();
                Some(format!(
                    "FTB Ultimine client config: render_outline={}, overlay_enabled={}, overlay=({},{}), max_outline_blocks={}",
                    cc.render_outline,
                    cc.overlay_enabled,
                    cc.overlay_x,
                    cc.overlay_y,
                    cc.max_outline_blocks
                ))
            }
            "set_max_blocks" => {
                if !is_op {
                    return Some("You need operator permission to change max_blocks.".to_owned());
                }
                let Some(val) = parts.get(2).and_then(|s| s.parse::<usize>().ok()) else {
                    return Some("Usage: /ftbultimine set_max_blocks <count>".to_owned());
                };
                let clamped = val.clamp(1, rules::MAX_BLOCKS_HARD_LIMIT);
                let mut cfg = self.current_config();
                cfg.max_blocks = clamped;
                self.set_config(cfg);
                if clamped > rules::WARN_MAX_BLOCKS {
                    Some(format!(
                        "FTB Ultimine max_blocks set to {clamped} (warning: > {} may affect performance)",
                        rules::WARN_MAX_BLOCKS
                    ))
                } else {
                    Some(format!("FTB Ultimine max_blocks set to {clamped}"))
                }
            }
            _ => Some(
                "Usage: /ftbultimine <status|toggle|shape <id>|next|prev|config|serverconfig|clientconfig|set_max_blocks <count>>"
                    .to_owned(),
            ),
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Ftbultimine {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Key binding (default: grave accent / `~`, matching FTB Ultimine)
        r.register_key_mapping(
            KeyRegistration::new(KEY_MAPPING_ID, "key.keyboard.grave_accent")
                .context(KeyConflictContext::InGame),
        );

        // Client settings visible under Options > Mods > FTB Ultimine
        let _ = r.register_setting(SettingSpec::toggle(
            "render_outline",
            "ftbultimine.setting.render_outline",
            true,
        ));
        let _ = r.register_setting(SettingSpec::toggle(
            "overlay_enabled",
            "ftbultimine.setting.overlay_enabled",
            true,
        ));

        // Bidirectional typed payloads
        let mut payloads = r.payload_handlers();
        let mut view = payloads.registrar("1");

        let kp_tx = view.play_to_server_typed::<KeyPressedPayload>(
            PayloadId("ftbultimine:key_pressed".to_owned()),
            |value, cx| {
                if let Ok(player) = cx.player() {
                    let mut map = server_players().lock().unwrap();
                    let state = map.entry(player.uuid()).or_default();
                    state.pressed = value.pressed;
                    if !value.pressed {
                        state.cached_positions.clear();
                    }
                }
                Ok(())
            },
        );
        let _ = KEY_PRESSED_TX.set(kp_tx);

        let mc_tx = view.play_to_server_typed::<ModeChangedPayload>(
            PayloadId("ftbultimine:mode_changed".to_owned()),
            |value, cx| {
                if let Ok(player) = cx.player() {
                    let shape = {
                        let mut map = server_players().lock().unwrap();
                        let state = map.entry(player.uuid()).or_default();
                        state.cycle_shape(if value.next { 1 } else { -1 })
                    };
                    if let Some(tx) = SYNC_SHAPE_TX.get() {
                        let _ = tx.reply(
                            cx,
                            &SyncShapePayload {
                                shape_index: VarInt(shape.index() as i32),
                                block_count: VarInt(0),
                            },
                        );
                    }
                }
                Ok(())
            },
        );
        let _ = MODE_CHANGED_TX.set(mc_tx);

        let ss_tx = view.play_to_client_typed::<SyncShapePayload>(
            PayloadId("ftbultimine:send_shape".to_owned()),
            |value, _cx| {
                let mut cs = client_state().lock().unwrap();
                cs.shape = ShapeKind::from_index(value.shape_index.0);
                cs.server_block_count = value.block_count.0.max(0) as usize;
                Ok(())
            },
        );
        let _ = SYNC_SHAPE_TX.set(ss_tx);

        let sc_tx = view.play_to_client_typed::<SyncCooldownPayload>(
            PayloadId("ftbultimine:sync_time".to_owned()),
            |value, _cx| {
                let mut cs = client_state().lock().unwrap();
                cs.cooldown_ticks = value.cooldown_ticks.0.max(0) as u64;
                cs.last_used_tick = if value.last_used_tick.0 >= 0 {
                    Some(value.last_used_tick.0 as u64)
                } else {
                    None
                };
                Ok(())
            },
        );
        let _ = SYNC_COOLDOWN_TX.set(sc_tx);
    }

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event.configs.push(Config::new(
            rules::MOD_ID,
            ConfigKind::Server,
            &ServerConfig::default().to_toml(),
        ));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        if event.config.mod_id == rules::MOD_ID && event.config.kind == ConfigKind::Server {
            self.set_config(ServerConfig::from_toml(&event.config.text));
        }
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        if event.config.mod_id == rules::MOD_ID && event.config.kind == ConfigKind::Server {
            self.set_config(ServerConfig::from_toml(&event.config.text));
        }
    }

    fn setting_changed(&self, host: &mut dyn ClientHost, event: &mut SettingChangedEvent<'_>) {
        if event.mod_id != rules::MOD_ID {
            return;
        }
        let Some(raw) = host.setting(event.mod_id, event.key) else {
            return;
        };
        let v = raw == "true";
        let mut cc = self.client_config.lock().unwrap();
        match event.key {
            "render_outline" => cc.render_outline = v,
            "overlay_enabled" => cc.overlay_enabled = v,
            _ => {}
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new("ftbultimine"));
        event.commands.push(Command::new("ftbultimine status"));
        event.commands.push(Command::new("ftbultimine toggle"));
        event
            .commands
            .push(Command::new("ftbultimine shape <shape:id>"));
        event.commands.push(Command::new("ftbultimine next"));
        event.commands.push(Command::new("ftbultimine prev"));
        event.commands.push(Command::new("ftbultimine config"));
        event.commands.push(Command::new("ftbultimine serverconfig"));
        event.commands.push(Command::new("ftbultimine clientconfig"));
        event.commands.push(Command::new("ftbultimine set_max_blocks <count:integer>"));
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        let mut parts: Vec<String> = event.command.literals.clone();
        if let Some(CommandArgumentValue::Id(shape)) = event.command.argument("shape") {
            parts.push(shape.to_string());
        } else if let Some(CommandArgumentValue::String(shape)) = event.command.argument("shape") {
            parts.push(shape.clone());
        }
        if let Some(CommandArgumentValue::Integer(n)) = event.command.argument("count") {
            parts.push(n.to_string());
        }
        let line = parts.join(" ");
        let (sender, is_op) = match event.source {
            CommandSource::Player { player, .. } => {
                let uuid = player.uuid();
                let op = player.permission_level(host).map(|l| l >= 2).unwrap_or(false);
                (Some(uuid), op)
            }
            _ => (None, true),
        };
        if let Some(reply) = self.handle_command_line(host, sender, &line, is_op) {
            match sender {
                Some(uuid) => tell(host, uuid, reply),
                None => {
                    let _ = host.messages().broadcast(Text::literal(reply));
                }
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn player_command(&self, host: &mut dyn ServerHost, event: &mut PlayerCommandEvent<'_>) -> Flow {
        let is_op = host
            .player(event.player)
            .and_then(|p| p.permission_level(host))
            .map(|lvl| lvl >= 2)
            .unwrap_or(false);
        if let Some(reply) = self.handle_command_line(host, Some(event.player), event.command, is_op)
        {
            tell(host, event.player, reply);
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn console_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut ConsoleCommandEvent<'_>,
    ) -> Flow {
        if let Some(reply) = self.handle_command_line(host, None, event.line, true) {
            let _ = host.messages().broadcast(Text::literal(reply));
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn key_mapping_pre(
        &self,
        host: &mut dyn ClientHost,
        event: &mut KeyMappingPreEvent<'_>,
    ) -> Flow {
        if event.mapping == KEY_MAPPING_NAME || event.mapping == KEY_MAPPING_ID {
            let changed = {
                let mut cs = client_state().lock().unwrap();
                let diff = cs.key_held != event.pressed;
                cs.key_held = event.pressed;
                if !event.pressed {
                    cs.preview_positions.clear();
                    cs.preview_origin = None;
                }
                diff
            };
            if changed
                && let Some(tx) = KEY_PRESSED_TX.get()
            {
                let _ = tx.send(
                    host,
                    &KeyPressedPayload {
                        pressed: event.pressed,
                    },
                );
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn mouse_scrolling(
        &self,
        host: &mut dyn ClientHost,
        event: &mut MouseScrollingEvent,
    ) -> Flow {
        let shift_held = (event.modifiers & 1) != 0;
        let held = client_state().lock().unwrap().key_held;
        if held && shift_held && event.scroll[1].abs() > 0.0 {
            let next = event.scroll[1] < 0.0;
            {
                let mut cs = client_state().lock().unwrap();
                cs.shape = cs.shape.cycle(if next { 1 } else { -1 });
                cs.preview_origin = None;
            }
            if let Some(tx) = MODE_CHANGED_TX.get() {
                let _ = tx.send(host, &ModeChangedPayload { next });
            }
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn break_block(&self, host: &mut dyn ServerHost, event: &mut BreakBlockEvent<'_>) -> Flow {
        // Guard against recursion from our own `player.destroy_block` calls.
        if self.active_break.lock().unwrap().busy {
            return Flow::Continue;
        }
        let Some(player) = host.players().acting_player() else {
            return Flow::Continue;
        };
        let uuid = player.uuid();
        let (pressed, shape, last_used_tick) =
            self.update_player_state(uuid, |s| (s.pressed, s.shape, s.last_used_tick));
        if !pressed {
            return Flow::Continue;
        }
        let Some(level) = player.level(host) else {
            return Flow::Continue;
        };
        let cfg = self.current_config();
        let now_tick = level.game_time(host).unwrap_or(0).max(0) as u64;
        let is_creative = player.is_creative(host).unwrap_or(false);

        if !is_creative && rules::is_on_cooldown(now_tick, last_used_tick, cfg.ultimine_cooldown) {
            return Flow::Continue;
        }
        if !is_creative
            && let Some(food) = player.food(host)
            && !rules::can_start_with_food(false, food.level, food.saturation, food.exhaustion)
        {
            return Flow::Continue;
        }

        let tool = main_hand_stack(host, player);
        let off_hand = off_hand_stack(host, player);
        let had_tool = tool.is_some();
        if !is_creative && !game::is_allowed_tool(host, tool.as_ref(), off_hand.as_ref(), &cfg) {
            return Flow::Continue;
        }
        if !is_creative
            && cfg.require_valid_tool_for_block
            && !player
                .has_correct_tool_for_drops(host, event.state)
                .unwrap_or(false)
        {
            return Flow::Continue;
        }

        let origin = event.pos;
        let Some(origin_id) = block_id_at(host, level, origin) else {
            return Flow::Continue;
        };
        if !game::is_block_allowed(host, &origin_id) {
            return Flow::Continue;
        }

        let face = resolve_hit_face(host, level, player, origin);
        let positions =
            find_matching_blocks(host, level, player, origin, &origin_id, face, shape, &cfg);
        if positions.is_empty() {
            return Flow::Continue;
        }

        // Check XP affordability before breaking if configured.
        if !is_creative && cfg.experience_per_block > 0.0 {
            let need = ((positions.len() as f64) * cfg.experience_per_block).floor() as i32;
            let have = player.experience(host).map(|x| x.total).unwrap_or(0);
            if have < need {
                return Flow::Continue;
            }
        }

        // Enter guarded batch break, collecting drops & XP into `active_break`.
        self.active_break.lock().unwrap().begin(uuid, &positions);

        let origin_hardness = game::block_hardness(host, level, origin);
        let exhaustion = rules::exhaustion_cost_per_block(cfg.exhaustion_per_block);
        let mut broken = 0usize;
        for &pos in &positions {
            if !is_creative && pos != origin {
                if let (Some(oh), Some(nh)) =
                    (origin_hardness, game::block_hardness(host, level, pos))
                    && !rules::can_break_neighbor(false, oh, nh)
                {
                    continue;
                }
                if cfg.require_valid_tool_for_block
                    && let Some(state) = level.block_state(host, pos)
                    && !player
                        .has_correct_tool_for_drops(host, state)
                        .unwrap_or(false)
                {
                    continue;
                }
            }

            let ok = player.destroy_block(host, pos, false);
            if !ok {
                if cfg.cancel_on_block_break_fail {
                    break;
                }
                continue;
            }
            broken += 1;

            if !is_creative {
                player.add_exhaustion(host, exhaustion);
                if let Some(food) = player.food(host)
                    && rules::is_too_exhausted(false, food.level, food.saturation, food.exhaustion)
                {
                    break;
                }
                let cur_tool = main_hand_stack(host, player);
                let (has_tool_now, damageable, dmg, max_dmg) = match cur_tool.as_ref() {
                    Some(t) => (
                        true,
                        ItemResource::of(t).damageable(host),
                        t.damage() as i32,
                        host.max_damage(t.item()).unwrap_or(0) as i32,
                    ),
                    None => (false, false, 0, 0),
                };
                if rules::should_stop_on_tool_change(
                    had_tool,
                    has_tool_now,
                    damageable,
                    cfg.prevent_tool_break,
                    dmg,
                    max_dmg,
                ) {
                    break;
                }
            }
        }

        let (raw_drops, total_xp) = self.active_break.lock().unwrap().finish();

        // Spawn merged drops and XP at the origin block (matches FTB Ultimine ItemCollector).
        for stack in game::merge_stacks(host, raw_drops) {
            let _ = level.pop_resource(host, origin, stack);
        }
        if total_xp > 0 {
            let [x, y, z] = origin.map(|v| f64::from(v) + 0.5);
            level.award_experience(host, x, y, z, total_xp);
        }

        if !is_creative && broken > 0 {
            let extra = broken.saturating_sub(1);
            let xp_cost = self.update_player_state(uuid, |s| {
                s.last_used_tick = Some(now_tick);
                s.cached_positions.clear();
                rules::consume_pending_xp_cost(extra, cfg.experience_per_block, &mut s.xp_remainder)
            });
            if xp_cost > 0
                && let Some(cur_xp) = player.experience(host)
            {
                let next_total = (cur_xp.total - xp_cost).max(0);
                player.set_experience_points(host, next_total);
            }
            if cfg.ultimine_cooldown > 0 {
                self.send_cooldown_sync(host, player, cfg.ultimine_cooldown, now_tick);
            }
        } else {
            self.update_player_state(uuid, |s| s.cached_positions.clear());
        }
        self.send_shape_sync(host, player, shape, 0);

        // Origin was already broken by the loop.
        Flow::Cancel
    }

    fn block_drops(&self, _level: &dyn LevelHost, event: &mut BlockDropsEvent<'_>) -> Flow {
        let mut active = self.active_break.lock().unwrap();
        if !active.busy {
            return Flow::Continue;
        }
        if active.breaker != event.breaker {
            return Flow::Continue;
        }
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        if active.positions.contains(&pos) {
            active.drops.extend(event.drops.drain(..).map(|d| d.stack));
            active.experience = active
                .experience
                .saturating_add(std::mem::take(&mut event.experience));
        }
        Flow::Continue
    }

    fn right_click_block(
        &self,
        host: HostSide,
        event: &mut RightClickBlockEvent<'_>,
    ) -> Flow {
        let HostSide::Server(server) = host else {
            return Flow::Continue;
        };
        let Some(player) = server.player(event.click.player) else {
            return Flow::Continue;
        };
        let Some(level) = player.level(server) else {
            return Flow::Continue;
        };
        let origin = event.click.pos;
        let Some(origin_id) = block_id_at(server, level, origin) else {
            return Flow::Continue;
        };
        let uuid = player.uuid();
        let (pressed, shape, last_used_tick) =
            self.update_player_state(uuid, |s| (s.pressed, s.shape, s.last_used_tick));
        let cfg = self.current_config();
        let is_creative = player.is_creative(server).unwrap_or(false);
        let now_tick = level.game_time(server).unwrap_or(0).max(0) as u64;
        let face = Face::from_step(event.click.hit.face);
        let hand = event.click.hand;

        // 1. Single-crop harvesting works without the Ultimine key held (and without hunger gate).
        if rules::crop_max_age(&origin_id).is_some() && !pressed {
            if cfg.single_crop_harvesting
                && !game::block_in_tag(
                    server,
                    &origin_id,
                    "ftbultimine:single_crop_harvesting_blacklist",
                )
                && harvest_single_crop(server, level, origin, &origin_id, origin)
            {
                swing_hand(server, player, hand);
                *event.cancellation_result = InteractionResult::SuccessServer;
                return Flow::Cancel;
            }
            return Flow::Continue;
        }

        // Only multi-block right-click actions below require the Ultimine key held.
        if !pressed {
            return Flow::Continue;
        }
        if !is_creative && rules::is_on_cooldown(now_tick, last_used_tick, cfg.ultimine_cooldown) {
            return Flow::Continue;
        }
        if !is_creative
            && let Some(food) = player.food(server)
            && !rules::can_start_with_food(false, food.level, food.saturation, food.exhaustion)
        {
            return Flow::Continue;
        }

        let main_hand = main_hand_stack(server, player);
        let off_hand = off_hand_stack(server, player);
        if !is_creative && !game::is_allowed_tool(server, main_hand.as_ref(), off_hand.as_ref(), &cfg)
        {
            return Flow::Continue;
        }

        let mut changed = 0usize;

        // 2. Multi-crop harvesting (drop at origin adjacent to hit face, matching CropHarvesting).
        if rules::crop_max_age(&origin_id).is_some() {
            if cfg.right_click_harvesting {
                let drop_at = rules::offset(origin, face.step());
                let crops = find_mature_crops(
                    server, level, player, origin, &origin_id, face, shape, &cfg,
                );
                for pos in crops {
                    if harvest_single_crop(server, level, pos, &origin_id, drop_at) {
                        changed += 1;
                    }
                }
            }
        } else if let Some(stack) = event.click.stack.as_ref() {
            let item_id = stack.item().id(server);

            // 3. Axe stripping / copper scraping & unwaxing.
            if cfg.right_click_axe
                && rules::is_axe_item(&item_id)
                && rules::axe_transform_target(&origin_id).is_some()
            {
                let positions = find_matching_blocks(
                    server, level, player, origin, &origin_id, face, shape, &cfg,
                );
                changed = game::apply_right_click_transform(
                    server,
                    level,
                    player,
                    &positions,
                    false,
                    &cfg,
                    rules::axe_transform_target,
                );
            }
            // 4. Shovel flattening to dirt path.
            else if cfg.right_click_shovel
                && rules::is_shovel_item(&item_id)
                && (rules::shovel_flatten_target(&origin_id).is_some()
                    || game::block_in_tag(server, &origin_id, "ftbultimine:shovel_flattenable"))
            {
                let positions = find_matching_blocks(
                    server, level, player, origin, &origin_id, face, shape, &cfg,
                );
                changed = game::apply_right_click_transform(
                    server,
                    level,
                    player,
                    &positions,
                    true,
                    &cfg,
                    rules::shovel_flatten_target,
                );
            }
            // 5. Hoe tilling to farmland.
            else if cfg.right_click_hoe
                && rules::is_hoe_item(&item_id)
                && (rules::hoe_till_target(&origin_id).is_some()
                    || game::block_in_tag(server, &origin_id, "ftbultimine:farmland_tillable"))
            {
                let positions = find_matching_blocks(
                    server, level, player, origin, &origin_id, face, shape, &cfg,
                );
                changed = game::apply_right_click_transform(
                    server,
                    level,
                    player,
                    &positions,
                    true,
                    &cfg,
                    rules::hoe_till_target,
                );
            }
        }

        if changed > 0 {
            swing_hand(server, player, hand);
            if !is_creative {
                let extra = changed.saturating_sub(1);
                let xp_cost = self.update_player_state(uuid, |s| {
                    s.last_used_tick = Some(now_tick);
                    s.cached_positions.clear();
                    rules::consume_pending_xp_cost(
                        extra,
                        cfg.experience_per_block,
                        &mut s.xp_remainder,
                    )
                });
                if xp_cost > 0
                    && let Some(cur_xp) = player.experience(server)
                {
                    player.set_experience_points(server, (cur_xp.total - xp_cost).max(0));
                }
                if cfg.ultimine_cooldown > 0 {
                    self.send_cooldown_sync(server, player, cfg.ultimine_cooldown, now_tick);
                }
            } else {
                self.update_player_state(uuid, |s| s.cached_positions.clear());
            }
            *event.cancellation_result = InteractionResult::SuccessServer;
            return Flow::Cancel;
        }

        Flow::Continue
    }

    fn client_tick_pre(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPreEvent) {
        let mut cs = client_state().lock().unwrap();
        cs.current_tick = cs.current_tick.saturating_add(1);
        if !cs.key_held {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(level) = player.level(host) else {
            return;
        };
        if let Some(CrosshairTarget::Block { pos, hit, .. }) = host.crosshair_target() {
            let origin = [pos.x, pos.y, pos.z];
            if cs.preview_origin != Some(origin) || cs.preview_shape != cs.shape {
                if let Some(origin_id) = block_id_at(host, level, origin) {
                    let face = Face::from_step(hit.face);
                    let cfg = self.current_config();
                    cs.preview_positions = find_matching_blocks(
                        host, level, player, origin, &origin_id, face, cs.shape, &cfg,
                    );
                    cs.preview_origin = Some(origin);
                    cs.preview_shape = cs.shape;
                }
            }
        } else {
            cs.preview_positions.clear();
            cs.preview_origin = None;
        }
    }

    fn render_level_stage(&self, _host: &dyn ClientHost, event: &mut RenderLevelStageEvent<'_>) {
        if event.stage != RenderLevelStage::AfterTranslucentBlocks {
            return;
        }
        let cc = self.client_config.lock().unwrap().clone();
        if !cc.render_outline {
            return;
        }
        let positions = {
            let cs = client_state().lock().unwrap();
            if !cs.key_held || cs.preview_positions.is_empty() {
                return;
            }
            cs.preview_positions.clone()
        };
        let lines = game::build_outline_lines(&positions, cc.outline_color, cc.max_outline_blocks);
        if !lines.is_empty() {
            let _ = event.draw.lines(&lines);
        }
    }

    fn render_gui_post(&self, _host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        let cc = self.client_config.lock().unwrap().clone();
        if !cc.overlay_enabled {
            return;
        }
        let (active, shape, count, cooldown_frac) = {
            let cs = client_state().lock().unwrap();
            let count = if !cs.preview_positions.is_empty() {
                cs.preview_positions.len()
            } else {
                cs.server_block_count
            };
            let frac = rules::cooldown_ready_fraction(
                cs.current_tick,
                cs.last_used_tick,
                cs.cooldown_ticks,
            );
            (cs.key_held, cs.shape, count, frac)
        };
        game::draw_hud_badge(
            event.draw,
            active,
            shape,
            count,
            cooldown_frac,
            cc.overlay_x as f32,
            cc.overlay_y as f32,
        );
    }

    fn player_leaving(&self, _host: &mut dyn ServerHost, event: &mut PlayerLeavingEvent<'_>) {
        server_players().lock().unwrap().remove(&event.player);
    }

    fn server_stopping(&self, _host: &mut dyn ServerHost, _event: &mut ServerStoppingEvent) {
        server_players().lock().unwrap().clear();
        let mut active = self.active_break.lock().unwrap();
        let _ = active.finish();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new("ftbultimine", Box::new(Ftbultimine::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn command_status_toggle_shape_cycle_config() {
        let mod_impl = Ftbultimine::default();
        let mut host = FakeHost::new();
        let player = 0x1234_u128;

        let status = mod_impl
            .handle_command_line(&mut host, Some(player), "/ftbultimine status", false)
            .unwrap();
        assert!(status.contains("active=false"));
        assert!(status.contains("Shapeless"));

        let toggled = mod_impl
            .handle_command_line(&mut host, Some(player), "/ftbultimine toggle", false)
            .unwrap();
        assert!(toggled.contains("ENABLED"));

        let set_shape = mod_impl
            .handle_command_line(
                &mut host,
                Some(player),
                "/ftbultimine shape small_tunnel",
                false,
            )
            .unwrap();
        assert!(set_shape.contains("Small Tunnel"));

        let next = mod_impl
            .handle_command_line(&mut host, Some(player), "/ftbultimine next", false)
            .unwrap();
        assert!(next.contains("Small Square"));

        let prev = mod_impl
            .handle_command_line(&mut host, Some(player), "/ftbultimine prev", false)
            .unwrap();
        assert!(prev.contains("Small Tunnel"));

        let denied = mod_impl
            .handle_command_line(
                &mut host,
                Some(player),
                "/ftbultimine set_max_blocks 128",
                false,
            )
            .unwrap();
        assert!(denied.contains("operator permission"));

        let allowed = mod_impl
            .handle_command_line(
                &mut host,
                Some(player),
                "/ftbultimine set_max_blocks 128",
                true,
            )
            .unwrap();
        assert!(allowed.contains("128"));
        assert_eq!(mod_impl.current_config().max_blocks, 128);

        let cfg = mod_impl
            .handle_command_line(&mut host, Some(player), "/ftbultimine config", false)
            .unwrap();
        assert!(cfg.contains("max_blocks=128"));

        // Unknown command passes through as None
        assert!(mod_impl
            .handle_command_line(&mut host, Some(player), "/say hello", false)
            .is_none());
    }

    #[test]
    fn outline_builder_emits_merged_edges() {
        let lines = game::build_outline_lines(&[[0, 0, 0], [1, 0, 0]], 0xCCFFFFFF, 64);
        // Two adjacent cubes share a flat face: 4 flat seams removed -> 16 unit silhouette edges.
        assert_eq!(lines.len(), 16);
    }

    #[test]
    fn server_config_roundtrip_via_hooks() {
        let mod_impl = Ftbultimine::default();
        let custom = ServerConfig {
            max_blocks: 32,
            exhaustion_per_block: 10.0,
            experience_per_block: 0.5,
            ultimine_cooldown: 40,
            prevent_tool_break: 5,
            right_click_axe: false,
            ..ServerConfig::default()
        };
        mod_impl.set_config(ServerConfig::from_toml(&custom.to_toml()));
        assert_eq!(mod_impl.current_config().max_blocks, 32);
        assert_eq!(mod_impl.current_config().ultimine_cooldown, 40);
        assert_eq!(mod_impl.current_config().prevent_tool_break, 5);
        assert!(!mod_impl.current_config().right_click_axe);
    }

    #[test]
    fn command_accepts_brigadier_minecraft_prefix_and_config_aliases() {
        let mod_impl = Ftbultimine::default();
        let mut host = FakeHost::new();
        let player = 0x5678_u128;

        let set_mc = mod_impl
            .handle_command_line(
                &mut host,
                Some(player),
                "/ftbultimine shape minecraft:mining_tunnel",
                false,
            )
            .unwrap();
        assert!(set_mc.contains("Mining Tunnel"));
        assert!(set_mc.contains("ftbultimine:mining_tunnel"));

        let bad_shape = mod_impl
            .handle_command_line(&mut host, Some(player), "/ftbultimine shape invalid", false)
            .unwrap();
        assert!(bad_shape.contains("Unknown shape"));

        let sc = mod_impl
            .handle_command_line(&mut host, Some(player), "/ftbultimine serverconfig", false)
            .unwrap();
        assert!(sc.contains("max_blocks=64"));
        assert!(sc.contains("cancel_on_fail=false"));

        let cc = mod_impl
            .handle_command_line(&mut host, Some(player), "/ftbultimine clientconfig", false)
            .unwrap();
        assert!(cc.contains("render_outline=true"));
        assert!(cc.contains("overlay_enabled=true"));

        let bad_num = mod_impl
            .handle_command_line(
                &mut host,
                Some(player),
                "/ftbultimine set_max_blocks abc",
                true,
            )
            .unwrap();
        assert!(bad_num.contains("Usage:"));

        let warned = mod_impl
            .handle_command_line(
                &mut host,
                Some(player),
                "/ftbultimine set_max_blocks 10000",
                true,
            )
            .unwrap();
        assert!(warned.contains("warning:"));
        assert_eq!(mod_impl.current_config().max_blocks, 10_000);
    }

    #[test]
    fn active_break_and_merge_stacks_and_tool_checks() {
        let mut active = ActiveBreak::default();
        active.begin(0xAA_u128, &[[0, 0, 0], [1, 0, 0]]);
        assert!(active.busy);
        assert_eq!(active.breaker, Some(0xAA_u128));
        assert!(active.positions.contains(&[1, 0, 0]));
        let (drops, xp) = active.finish();
        assert!(!active.busy);
        assert!(drops.is_empty());
        assert_eq!(xp, 0);

        let host = FakeHost::new();
        let cfg = ServerConfig::default();
        assert!(game::is_allowed_tool(&host, None, None, &cfg));
        let req_cfg = ServerConfig {
            require_tool: true,
            ..ServerConfig::default()
        };
        assert!(!game::is_allowed_tool(&host, None, None, &req_cfg));
        assert!(rules::blocks_match_for_shape(
            "minecraft:iron_ore",
            "minecraft:deepslate_iron_ore",
            ShapeKind::Shapeless,
            false,
            &cfg
        ));
    }

    #[test]
    fn outline_builder_handles_empty_single_and_cap() {
        let lines = game::build_outline_lines(&[], 0xCCFFFFFF, 64);
        assert!(lines.is_empty());
        let single = game::build_outline_lines(&[[1, 2, 3]], 0xCCFFFFFF, 64);
        assert_eq!(single.len(), 12);
        let capped = game::build_outline_lines(&[[0, 0, 0], [1, 0, 0], [2, 0, 0]], 0xCCFFFFFF, 1);
        assert_eq!(capped.len(), 12);
    }

    #[test]
    fn hooks_register_commands_and_config_loading_work() {
        let mod_impl = Ftbultimine::default();
        let mut host = FakeHost::new();
        let mut commands = Vec::new();
        let mut cmd_ev = RegisterCommandsEvent {
            commands: &mut commands,
        };
        mod_impl.register_commands(&mut host, &mut cmd_ev);
        assert_eq!(commands.len(), 10);

        let mut configs = Vec::new();
        let mut cfg_ev = RegisterConfigsEvent {
            configs: &mut configs,
        };
        mod_impl.register_configs(HostSide::Server(&mut host), &mut cfg_ev);
        assert_eq!(configs.len(), 1);
        assert_eq!(configs[0].mod_id, rules::MOD_ID);
        assert!(configs[0].default.contains("max_blocks = 64"));
        assert!(configs[0].default.contains("cancel_on_block_break_fail = false"));

        let parsed = ServerConfig::from_toml(
            "max_blocks = 48\ncancel_on_block_break_fail = true\n",
        );
        mod_impl.set_config(parsed);
        assert_eq!(mod_impl.current_config().max_blocks, 48);
        assert!(mod_impl.current_config().cancel_on_block_break_fail);
    }
}
