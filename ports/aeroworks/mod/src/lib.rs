//! Horizon port of Create: Aeroworks (`aeroworks`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//! Asset policy: `CLEAN_ROOM_ORIGINAL` (100% standalone clean-room client assets).

pub mod rules;
mod game;

use mod_api::*;
use rules::{
    AeroworksConfig, BlockStateEntry, WorldState, ALL_BLOCKS, ALL_MODULES, BLOCK_CONTROL_DESK,
    BLOCK_CONTROL_STAND, BLOCK_COPYCAT_CONTROL_DESK, BLOCK_COPYCAT_CONTROL_STAND, BLOCK_GYROSCOPE,
    BLOCK_JOYSTICK, BLOCK_MECHANICAL_SERVO, BLOCK_STEPPER_SERVO, CONSOLE_BLOCKS,
    COMPONENT_CONTROLLER_CONTENTS, COMPONENT_MODULE_CONFIG, COMPONENT_SUBMODULES, MOD_ID,
    RECIPE_RESET_MODULE, RECIPE_TRANSFORM_MODULE,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

const STATE_FILE_NAME: &str = "aeroworks_state.txt";

/// Commands registered with Horizon's Brigadier tree.
/// Note: `<name:id>` for namespaced IDs and `<name:integer>` for integers.
const COMMANDS: &[&str] = &[
    "aeroworks status",
    "aeroworks version",
    "aeroworks modules",
    "aeroworks inspect <x:integer> <y:integer> <z:integer>",
    "aeroworks gyro <x:integer> <y:integer> <z:integer> <rpm:integer>",
    "aeroworks servo <x:integer> <y:integer> <z:integer> <angle:integer>",
    "aeroworks servo_rpm <x:integer> <y:integer> <z:integer> <rpm:integer>",
    "aeroworks servo_signal <x:integer> <y:integer> <z:integer> <strength:integer>",
    "aeroworks mount <x:integer> <y:integer> <z:integer> <module:id>",
    "aeroworks unmount <x:integer> <y:integer> <z:integer> <socket:integer>",
    "aeroworks console_channel <x:integer> <y:integer> <z:integer> <socket:integer> <value:integer>",
    "aeroworks transform <base:id> <modifier:id>",
];

#[derive(Default)]
struct SharedState {
    world: Mutex<WorldState>,
    loaded: Mutex<bool>,
}

impl SharedState {
    fn state_path(host: &dyn ServerHost) -> Option<PathBuf> {
        host.world_dir().map(|d| d.join(STATE_FILE_NAME))
    }

    fn ensure_loaded(&self, host: &dyn ServerHost) {
        let mut loaded = self.loaded.lock().unwrap_or_else(|e| e.into_inner());
        if *loaded {
            return;
        }
        *loaded = true;
        if let Some(path) = Self::state_path(host) {
            if let Ok(text) = std::fs::read_to_string(&path) {
                let mut ws = self.world.lock().unwrap_or_else(|e| e.into_inner());
                *ws = WorldState::decode(&text);
            }
        }
    }

    fn save(&self, host: &dyn ServerHost) {
        let Some(path) = Self::state_path(host) else { return };
        let encoded = {
            let ws = self.world.lock().unwrap_or_else(|e| e.into_inner());
            ws.encode()
        };
        let _ = std::fs::write(&path, encoded);
    }

    fn ensure_entry(&self, dim: &str, pos: [i32; 3], block_id: &str) {
        let mut ws = self.world.lock().unwrap_or_else(|e| e.into_inner());
        let key = (dim.to_string(), pos);
        ws.blocks.entry(key).or_insert_with(|| {
            BlockStateEntry::for_block(block_id)
                .unwrap_or_else(|| BlockStateEntry::Gyroscope(rules::GyroscopeState::default()))
        });
    }

    /// Lazy-track an Aeroworks block placed via `/setblock` (which skips `on_place`).
    fn ensure_entry_from_world(&self, host: &dyn ServerHost, dim: &str, pos: [i32; 3]) {
        if let Some(level) = host.level(dim).or_else(|| host.level(host.dimension())) {
            if let Some(b) = game::block_name(host, level.block(host, pos)) {
                if rules::is_aeroworks_block(b) {
                    self.ensure_entry(dim, pos, b);
                }
            }
        }
    }
}

/// Which block-entity family an `AeroworksBlockPart` is attached to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum PartKind {
    Console,
    Gyroscope,
    Joystick,
    MechanicalServo,
    StepperServo,
}

impl PartKind {
    fn default_block_id(self) -> &'static str {
        match self {
            Self::Console => BLOCK_CONTROL_DESK,
            Self::Gyroscope => BLOCK_GYROSCOPE,
            Self::Joystick => BLOCK_JOYSTICK,
            Self::MechanicalServo => BLOCK_MECHANICAL_SERVO,
            Self::StepperServo => BLOCK_STEPPER_SERVO,
        }
    }

    fn emits_redstone(self) -> bool {
        matches!(self, Self::Console | Self::Joystick)
    }
}

/// Combined `BlockPart` + `BlockEntityPart` attached ONLY via `r.block_entity_part(&be, part)`.
struct AeroworksBlockPart {
    state: Arc<SharedState>,
    kind: PartKind,
}

fn direction_name(dir: Direction) -> &'static str {
    match dir {
        Direction::Down => "down",
        Direction::Up => "up",
        Direction::North => "north",
        Direction::South => "south",
        Direction::West => "west",
        Direction::East => "east",
    }
}

#[mod_api::horizon_part]
impl BlockPart for AeroworksBlockPart {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let mut st = event.state;
        let face = direction_name(event.context.face);
        let yaw = event.context.yaw;
        match self.kind {
            PartKind::Console | PartKind::Joystick => {
                let facing = rules::horizontal_facing_from_yaw(yaw);
                let ceiling = if event.context.face == Direction::Down {
                    "true"
                } else {
                    "false"
                };
                st = level.state_with_property(st, "facing", facing).unwrap_or(st);
                st = level.state_with_property(st, "ceiling", ceiling).unwrap_or(st);
            }
            PartKind::Gyroscope => {
                let facing = if event.context.face == Direction::Down {
                    "down"
                } else {
                    "up"
                };
                st = level.state_with_property(st, "facing", facing).unwrap_or(st);
            }
            PartKind::MechanicalServo => {
                let axis = rules::axis_from_direction(face);
                st = level.state_with_property(st, "axis", axis).unwrap_or(st);
            }
            PartKind::StepperServo => {
                let orientation = rules::stepper_orientation(face, yaw);
                st = level.state_with_property(st, "facing", face).unwrap_or(st);
                st = level
                    .state_with_property(st, "orientation", orientation)
                    .unwrap_or(st);
            }
        }
        Some(Some(st))
    }

    fn on_place(&self, _level: &mut dyn LevelWriteHost, event: &mut OnPlaceEvent) -> Flow {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = event.dimension.key().id().to_string();
        self.state.ensure_entry(&dim, pos, self.kind.default_block_id());
        Flow::Continue
    }

    fn has_analog_output(&self, _level: &dyn LevelHost, event: &mut HasAnalogOutputEvent) {
        event.output = true;
    }

    fn analog_output(&self, _level: &dyn LevelHost, event: &mut AnalogOutputEvent) {
        let key = (
            event.dimension.key().id().to_string(),
            [event.pos.x, event.pos.y, event.pos.z],
        );
        let ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = ws.blocks.get(&key) {
            event.output = i32::from(entry.analog_output());
        }
    }

    fn is_signal_source(&self, _level: &dyn LevelHost, event: &mut IsSignalSourceEvent) {
        if self.kind.emits_redstone() {
            event.source = true;
        }
    }

    fn block_signal(&self, _level: &dyn LevelHost, event: &mut BlockSignalEvent) {
        if !self.kind.emits_redstone() {
            return;
        }
        let key = (
            event.dimension.key().id().to_string(),
            [event.pos.x, event.pos.y, event.pos.z],
        );
        let ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = ws.blocks.get(&key) {
            event.signal = i32::from(entry.analog_output());
        }
    }

    fn neighbor_changed(&self, level: &mut dyn LevelTicksHost, event: &mut NeighborChangedEvent) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let dim = event.dimension.key().id().to_string();
        match self.kind {
            PartKind::MechanicalServo => {
                let sig = level.best_neighbor_signal(pos).clamp(0, 15) as u8;
                let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                let entry = ws
                    .blocks
                    .entry((dim, pos))
                    .or_insert_with(|| BlockStateEntry::MechanicalServo(rules::MechanicalServoState::default()));
                if let BlockStateEntry::MechanicalServo(s) = entry {
                    s.set_redstone_signal(sig);
                }
            }
            PartKind::StepperServo => {
                let left = level.signal([pos[0] - 1, pos[1], pos[2]], Direction::East).clamp(0, 15) as u8;
                let right = level.signal([pos[0] + 1, pos[1], pos[2]], Direction::West).clamp(0, 15) as u8;
                let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                let entry = ws
                    .blocks
                    .entry((dim, pos))
                    .or_insert_with(|| BlockStateEntry::StepperServo(rules::StepperServoState::default()));
                if let BlockStateEntry::StepperServo(s) = entry {
                    s.set_signals(left, right);
                }
            }
            _ => {}
        }
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for AeroworksBlockPart {
    fn block_entity_collect_components(
        &self,
        event: &mut BlockEntityCollectComponentsEvent<'_>,
    ) -> Option<Compound> {
        if !matches!(self.kind, PartKind::Console | PartKind::Joystick) {
            return None;
        }
        let ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
        let entry = ws
            .blocks
            .iter()
            .find(|((_, p), _)| *p == event.pos)
            .map(|(_, e)| e)?;
        let encoded = match entry {
            BlockStateEntry::Console(c) if !c.mounted.is_empty() => rules::encode_console_contents(c),
            BlockStateEntry::Joystick(j) if j.x != 0 || j.y != 0 || !j.spring_back => {
                format!("joy:{}:{}:{}", j.x, j.y, u8::from(j.spring_back))
            }
            _ => return None,
        };
        let mut out = Compound::new();
        out.insert(COMPONENT_CONTROLLER_CONTENTS.into(), Tag::String(encoded.as_str().into()));
        Some(out)
    }
}

/// Lookup table shared by `TransformModuleKind` and `ResetModuleKind` crafting serializers.
struct ItemCatalog {
    by_id: HashMap<&'static str, ItemKey>,
    wheel_keys: Vec<ItemKey>,
    by_key_is_module: HashMap<ItemKey, &'static str>,
}

impl ItemCatalog {
    fn build(r: &mut dyn Registrar) -> Self {
        let mut by_id = HashMap::new();
        let mut wheel_keys = Vec::new();
        let mut by_key_is_module = HashMap::new();

        for spec in rules::ALL_MODULES {
            let key = r.item_key(spec.id);
            by_id.insert(spec.id, key);
            by_key_is_module.insert(key, spec.id);
            if spec.kind == rules::ModuleKind::Wheel {
                wheel_keys.push(key);
            }
        }
        for vanilla in [
            "minecraft:copper_ingot",
            "minecraft:dried_kelp",
            "minecraft:white_dye",
            "minecraft:orange_dye",
            "minecraft:magenta_dye",
            "minecraft:light_blue_dye",
            "minecraft:yellow_dye",
            "minecraft:lime_dye",
            "minecraft:pink_dye",
            "minecraft:gray_dye",
            "minecraft:light_gray_dye",
            "minecraft:cyan_dye",
            "minecraft:purple_dye",
            "minecraft:blue_dye",
            "minecraft:brown_dye",
            "minecraft:green_dye",
            "minecraft:red_dye",
            "minecraft:black_dye",
        ] {
            by_id.insert(vanilla, r.item_key(vanilla));
        }
        Self {
            by_id,
            wheel_keys,
            by_key_is_module,
        }
    }

    fn ingredient_matches(&self, ing: &str, key: ItemKey) -> bool {
        if ing == "#aeroworks:wheel_modules" {
            self.wheel_keys.contains(&key)
        } else {
            self.by_id.get(ing).copied() == Some(key)
        }
    }

    fn is_module(&self, key: ItemKey) -> bool {
        self.by_key_is_module.contains_key(&key)
    }
}

/// Crafting-grid serializer for the 34 `aeroworks:transform_module` recipes.
/// Preserves `aeroworks:module_config` and `aeroworks:submodules` onto the output module.
struct TransformModuleKind(Arc<ItemCatalog>);

impl CraftingRecipeKind for TransformModuleKind {
    type Value = String;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        let _ = rules::parse_transform_recipe(json)?;
        Ok(json.to_owned())
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        Ok(value.clone())
    }

    fn matches(&self, value: &Self::Value, grid: CraftingGrid) -> bool {
        let Ok(recipe) = rules::parse_transform_recipe(value) else {
            return false;
        };
        let cells: Vec<ItemKey> = grid.cells.iter().filter_map(|s| s.as_ref().map(ItemStack::item)).collect();
        if cells.len() != recipe.ingredients.len() {
            return false;
        }
        let mut used = vec![false; recipe.ingredients.len()];
        fn assign(
            cells: &[ItemKey],
            used: &mut [bool],
            ingredients: &[String],
            catalog: &ItemCatalog,
        ) -> bool {
            let Some((&head, rest)) = cells.split_first() else {
                return true;
            };
            for (idx, ing) in ingredients.iter().enumerate() {
                if !used[idx] && catalog.ingredient_matches(ing, head) {
                    used[idx] = true;
                    if assign(rest, used, ingredients, catalog) {
                        return true;
                    }
                    used[idx] = false;
                }
            }
            false
        }
        assign(&cells, &mut used, &recipe.ingredients, &self.0)
    }

    fn assemble(&self, value: &Self::Value, grid: CraftingGrid) -> Option<ItemStack> {
        let recipe = rules::parse_transform_recipe(value).ok()?;
        let out_key = self.0.by_id.get(recipe.result_id.as_str()).copied()?;
        let mut result = ItemStack::new(out_key, recipe.result_count.clamp(1, 99))?;
        // Preserve module config & submodules from the input module (matches TransformModuleRecipe.java).
        for stack in grid.cells.iter().flatten() {
            if self.0.is_module(stack.item()) {
                game::copy_module_components(stack, &mut result);
                break;
            }
        }
        Some(result)
    }
}

/// Crafting-grid serializer for `aeroworks:reset_module`.
/// Clears `aeroworks:module_config` from a single configured module in the grid.
struct ResetModuleKind(Arc<ItemCatalog>);

impl CraftingRecipeKind for ResetModuleKind {
    type Value = String;

    fn codec(&self) -> Option<CraftingRecipeCodec<Self::Value>> {
        Some(CraftingRecipeCodec::wire())
    }

    fn decode(&self, json: &str) -> Result<Self::Value, String> {
        Ok(json.to_owned())
    }

    fn write(&self, value: &Self::Value) -> Result<String, String> {
        Ok(value.clone())
    }

    fn matches(&self, _value: &Self::Value, grid: CraftingGrid) -> bool {
        let mut found: Option<&ItemStack> = None;
        for stack in grid.cells.iter().flatten() {
            if found.is_some() || !self.0.is_module(stack.item()) {
                return false;
            }
            found = Some(stack);
        }
        let Some(target) = found else { return false };
        target.get(&game::NbtComponent(COMPONENT_MODULE_CONFIG)).is_some()
            || target.get(&game::NbtComponent(COMPONENT_SUBMODULES)).is_some()
    }

    fn assemble(&self, _value: &Self::Value, grid: CraftingGrid) -> Option<ItemStack> {
        let target = grid.cells.iter().flatten().find(|s| self.0.is_module(s.item()))?;
        let mut clean = ItemStack::new(target.item(), 1)?;
        if let Some(subs) = target.get(&game::NbtComponent(COMPONENT_SUBMODULES)) {
            let _ = clean.set(&game::NbtComponent(COMPONENT_SUBMODULES), subs);
        }
        Some(clean)
    }
}

#[derive(Default)]
pub struct Aeroworks {
    state: Arc<SharedState>,
}

impl Aeroworks {
    fn handle_right_click(
        &self,
        host: &mut dyn ServerHost,
        dim: &str,
        pos: [i32; 3],
        player: u128,
        block_id: &str,
        held_item: Option<&str>,
        sneaking: bool,
    ) -> Option<String> {
        self.state.ensure_loaded(host);
        self.state.ensure_entry(dim, pos, block_id);
        let key = (dim.to_string(), pos);

        let mut should_notify = false;
        let msg = {
            let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
            let cfg = ws.config;
            let entry = ws.blocks.get_mut(&key)?;
            match entry {
                BlockStateEntry::Console(console) => {
                    if sneaking {
                        game::format_block_status(&BlockStateEntry::Console(console.clone()), &cfg)
                    } else if let Some(item) = held_item.filter(|i| rules::lookup_module(i).is_some()) {
                        match console.try_mount(item) {
                            Some(idx) => {
                                should_notify = true;
                                format!(
                                    "Mounted {item} into socket {idx} of {}",
                                    rules::block_display_name(&console.block_id)
                                )
                            }
                            None => format!(
                                "No free compatible socket on {} for {item}",
                                rules::block_display_name(&console.block_id)
                            ),
                        }
                    } else if console.active_player == Some(player) {
                        console.exit_session(player);
                        format!("Stopped controlling {}", rules::block_display_name(&console.block_id))
                    } else {
                        match console.enter_session(player) {
                            Ok(()) => format!("Now controlling {}", rules::block_display_name(&console.block_id)),
                            Err(reason) => reason.to_string(),
                        }
                    }
                }
                BlockStateEntry::Gyroscope(gyro) => {
                    if sneaking {
                        game::format_block_status(&BlockStateEntry::Gyroscope(gyro.clone()), &cfg)
                    } else {
                        let next = match gyro.target_rpm.round() as i32 {
                            0 => 64.0,
                            64 => 128.0,
                            128 => 256.0,
                            _ => 0.0,
                        };
                        gyro.target_rpm = next;
                        gyro.tick(&cfg);
                        should_notify = true;
                        format!(
                            "Gyroscope target RPM set to {:.0} (status: {})",
                            gyro.target_rpm,
                            gyro.status().format()
                        )
                    }
                }
                BlockStateEntry::MechanicalServo(servo) => {
                    if sneaking {
                        game::format_block_status(&BlockStateEntry::MechanicalServo(servo.clone()), &cfg)
                    } else {
                        let next_dir = servo.direction.toggle();
                        let next_end = match servo.end_angle.round() as i32 {
                            90 => 180.0,
                            180 => 270.0,
                            _ => 90.0,
                        };
                        servo.apply_config(servo.start_angle, next_end, next_dir);
                        should_notify = true;
                        format!(
                            "Mechanical Servo sweep: {:.0}° -> {:.0}° ({})",
                            servo.start_angle,
                            servo.end_angle,
                            servo.direction.label()
                        )
                    }
                }
                BlockStateEntry::StepperServo(servo) => {
                    if sneaking {
                        game::format_block_status(&BlockStateEntry::StepperServo(servo.clone()), &cfg)
                    } else {
                        let next_step = match servo.step_degrees {
                            1 => 5,
                            5 => 15,
                            15 => 30,
                            30 => 45,
                            45 => 90,
                            90 => 180,
                            _ => 1,
                        };
                        servo.set_step_degrees(next_step);
                        should_notify = true;
                        format!("Stepper Servo step size set to {}°", servo.step_degrees)
                    }
                }
                BlockStateEntry::Joystick(joy) => {
                    if sneaking {
                        game::format_block_status(&BlockStateEntry::Joystick(joy.clone()), &cfg)
                    } else if joy.active_player == Some(player) {
                        joy.active_player = None;
                        "Stopped controlling Joystick".to_string()
                    } else {
                        joy.active_player = Some(player);
                        let next_x = if joy.x == 0 {
                            8
                        } else if joy.x == 8 {
                            -8
                        } else {
                            0
                        };
                        joy.set_axes(next_x, joy.y);
                        should_notify = true;
                        format!("Now controlling Joystick (X={} Y={})", joy.x, joy.y)
                    }
                }
            }
        };

        if should_notify {
            game::notify_output_signal(host, dim, pos);
        }
        Some(msg)
    }

    fn run_command(&self, host: &mut dyn ServerHost, command: &CommandInvocation) -> Option<String> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if words.first() != Some(&"aeroworks") {
            return None;
        }
        self.state.ensure_loaded(host);
        let dim = match command.dimension {
            DimensionKey::OVERWORLD => "minecraft:overworld".to_string(),
            DimensionKey::NETHER => "minecraft:the_nether".to_string(),
            DimensionKey::END => "minecraft:the_end".to_string(),
            _ => host.dimension().to_string(),
        };

        let int_arg = |key: &str| -> Option<i32> {
            match command.argument(key)? {
                CommandArgumentValue::Integer(v) => Some(*v),
                _ => None,
            }
        };
        let str_arg = |key: &str| -> Option<String> {
            match command.argument(key)? {
                CommandArgumentValue::Id(id) => Some(id.to_string()),
                CommandArgumentValue::String(s) => Some(s.clone()),
                CommandArgumentValue::Custom { value, .. } => Some(value.clone()),
                _ => None,
            }
        };

        match words.as_slice() {
            ["aeroworks", "version"] => Some(format!(
                "Create: Aeroworks Horizon port v0.1.0-alpha.1 (mod_id={MOD_ID}, asset_policy=CLEAN_ROOM_ORIGINAL, blocks={}, modules={})",
                ALL_BLOCKS.len(),
                ALL_MODULES.len()
            )),
            ["aeroworks", "status"] => {
                let ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                let gyro_count = ws
                    .blocks
                    .values()
                    .filter(|b| matches!(b, BlockStateEntry::Gyroscope(_)))
                    .count();
                let servo_count = ws
                    .blocks
                    .values()
                    .filter(|b| matches!(b, BlockStateEntry::MechanicalServo(_) | BlockStateEntry::StepperServo(_)))
                    .count();
                let console_count = ws
                    .blocks
                    .values()
                    .filter(|b| matches!(b, BlockStateEntry::Console(_)))
                    .count();
                let active_sessions = ws
                    .blocks
                    .values()
                    .filter(|b| match b {
                        BlockStateEntry::Console(c) => c.active_player.is_some(),
                        BlockStateEntry::Joystick(j) => j.active_player.is_some(),
                        _ => false,
                    })
                    .count();
                Some(format!(
                    "aeroworks status: tracked={} (consoles={console_count}, gyros={gyro_count}, servos={servo_count}, active_sessions={active_sessions}, ref_rpm={:.0}, omega_target={:.1})",
                    ws.blocks.len(),
                    ws.config.gyro_reference_rpm,
                    ws.config.gyro_omega_target
                ))
            }
            ["aeroworks", "modules"] => {
                let names: Vec<&str> = ALL_MODULES.iter().take(9).map(|m| m.id).collect();
                Some(format!(
                    "aeroworks modules: {} total (9 standard, 9 copper, 16 dyed wheels). Base: {}",
                    ALL_MODULES.len(),
                    names.join(", ")
                ))
            }
            ["aeroworks", "inspect"] => {
                let pos = [int_arg("x")?, int_arg("y")?, int_arg("z")?];
                self.state.ensure_entry_from_world(host, &dim, pos);
                let ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                match ws.blocks.get(&(dim, pos)) {
                    Some(entry) => Some(game::format_block_status(entry, &ws.config)),
                    None => Some(format!("No Aeroworks block tracked at {pos:?}")),
                }
            }
            ["aeroworks", "gyro"] => {
                let pos = [int_arg("x")?, int_arg("y")?, int_arg("z")?];
                let rpm = int_arg("rpm")?.clamp(-4096, 4096) as f32;
                self.state.ensure_entry_from_world(host, &dim, pos);
                let msg = {
                    let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                    let cfg = ws.config;
                    let entry = ws
                        .blocks
                        .entry((dim.clone(), pos))
                        .or_insert_with(|| BlockStateEntry::Gyroscope(rules::GyroscopeState::default()));
                    match entry {
                        BlockStateEntry::Gyroscope(g) => {
                            g.target_rpm = rpm;
                            g.effective_rpm = rpm;
                            g.tick(&cfg);
                            game::format_block_status(&BlockStateEntry::Gyroscope(g.clone()), &cfg)
                        }
                        _ => format!("Block at {pos:?} is not a gyroscope"),
                    }
                };
                game::notify_output_signal(host, &dim, pos);
                Some(msg)
            }
            ["aeroworks", "servo"] => {
                let pos = [int_arg("x")?, int_arg("y")?, int_arg("z")?];
                let angle = int_arg("angle")?;
                self.state.ensure_entry_from_world(host, &dim, pos);
                let msg = {
                    let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                    let cfg = ws.config;
                    match ws.blocks.get_mut(&(dim.clone(), pos)) {
                        Some(BlockStateEntry::MechanicalServo(s)) => {
                            s.apply_config(s.start_angle, angle as f32, s.direction);
                            game::format_block_status(&BlockStateEntry::MechanicalServo(s.clone()), &cfg)
                        }
                        Some(BlockStateEntry::StepperServo(s)) => {
                            s.set_step_degrees(angle);
                            game::format_block_status(&BlockStateEntry::StepperServo(s.clone()), &cfg)
                        }
                        _ => format!("No servo tracked at {pos:?}"),
                    }
                };
                game::notify_output_signal(host, &dim, pos);
                Some(msg)
            }
            ["aeroworks", "servo_rpm"] => {
                let pos = [int_arg("x")?, int_arg("y")?, int_arg("z")?];
                let rpm = int_arg("rpm")?.clamp(-256, 256) as f32;
                self.state.ensure_entry_from_world(host, &dim, pos);
                let ws_msg = {
                    let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                    let cfg = ws.config;
                    match ws.blocks.get_mut(&(dim, pos)) {
                        Some(BlockStateEntry::MechanicalServo(s)) => {
                            s.input_rpm = rpm;
                            game::format_block_status(&BlockStateEntry::MechanicalServo(s.clone()), &cfg)
                        }
                        Some(BlockStateEntry::StepperServo(s)) => {
                            s.input_rpm = rpm;
                            game::format_block_status(&BlockStateEntry::StepperServo(s.clone()), &cfg)
                        }
                        _ => format!("No servo tracked at {pos:?}"),
                    }
                };
                Some(ws_msg)
            }
            ["aeroworks", "servo_signal"] => {
                let pos = [int_arg("x")?, int_arg("y")?, int_arg("z")?];
                let strength = int_arg("strength")?.clamp(0, 15) as u8;
                self.state.ensure_entry_from_world(host, &dim, pos);
                let msg = {
                    let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                    let cfg = ws.config;
                    match ws.blocks.get_mut(&(dim.clone(), pos)) {
                        Some(BlockStateEntry::MechanicalServo(s)) => {
                            s.set_redstone_signal(strength);
                            game::format_block_status(&BlockStateEntry::MechanicalServo(s.clone()), &cfg)
                        }
                        Some(BlockStateEntry::StepperServo(s)) => {
                            s.set_signals(0, strength);
                            game::format_block_status(&BlockStateEntry::StepperServo(s.clone()), &cfg)
                        }
                        _ => format!("No servo tracked at {pos:?}"),
                    }
                };
                game::notify_output_signal(host, &dim, pos);
                Some(msg)
            }
            ["aeroworks", "mount"] => {
                let pos = [int_arg("x")?, int_arg("y")?, int_arg("z")?];
                let module = str_arg("module")?;
                self.state.ensure_entry_from_world(host, &dim, pos);
                let msg = {
                    let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                    let cfg = ws.config;
                    match ws.blocks.get_mut(&(dim.clone(), pos)) {
                        Some(BlockStateEntry::Console(c)) => match c.try_mount(&module) {
                            Some(idx) => format!(
                                "Mounted {module} at socket {idx} | {}",
                                game::format_block_status(&BlockStateEntry::Console(c.clone()), &cfg)
                            ),
                            None => format!("Cannot mount {module} on {}", rules::block_display_name(&c.block_id)),
                        },
                        _ => format!("No console tracked at {pos:?}"),
                    }
                };
                game::notify_output_signal(host, &dim, pos);
                Some(msg)
            }
            ["aeroworks", "unmount"] => {
                let pos = [int_arg("x")?, int_arg("y")?, int_arg("z")?];
                let socket = int_arg("socket")?.max(0) as usize;
                self.state.ensure_entry_from_world(host, &dim, pos);
                let msg = {
                    let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                    let cfg = ws.config;
                    match ws.blocks.get_mut(&(dim.clone(), pos)) {
                        Some(BlockStateEntry::Console(c)) => match c.unmount(socket) {
                            Some(m) => format!(
                                "Unmounted {} from socket {socket} | {}",
                                m.module_id,
                                game::format_block_status(&BlockStateEntry::Console(c.clone()), &cfg)
                            ),
                            None => format!("No module mounted at socket {socket}"),
                        },
                        _ => format!("No console tracked at {pos:?}"),
                    }
                };
                game::notify_output_signal(host, &dim, pos);
                Some(msg)
            }
            ["aeroworks", "console_channel"] => {
                let pos = [int_arg("x")?, int_arg("y")?, int_arg("z")?];
                let socket = int_arg("socket")?.max(0) as usize;
                let value = int_arg("value")?.clamp(-15, 15) as i8;
                self.state.ensure_entry_from_world(host, &dim, pos);
                let msg = {
                    let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
                    let cfg = ws.config;
                    match ws.blocks.get_mut(&(dim.clone(), pos)) {
                        Some(BlockStateEntry::Console(c)) => match c.set_primary_channel(socket, value) {
                            Some(clamped) => format!(
                                "Console socket {socket} set to {clamped} | {}",
                                game::format_block_status(&BlockStateEntry::Console(c.clone()), &cfg)
                            ),
                            None => format!("No module mounted at socket {socket}"),
                        },
                        _ => format!("No console tracked at {pos:?}"),
                    }
                };
                game::notify_output_signal(host, &dim, pos);
                Some(msg)
            }
            ["aeroworks", "transform"] => {
                let base = str_arg("base")?;
                let modifier = str_arg("modifier")?;
                match rules::transform_module_result(&base, &modifier) {
                    Some(res) => Some(format!("transform({base} + {modifier}) => {res}")),
                    None => Some(format!("transform({base} + {modifier}) => no matching recipe")),
                }
            }
            _ => None,
        }
    }
}

#[mod_api::horizon_mod]
impl Hooks for Aeroworks {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Register Aeroworks custom crafting serializers so the 34 module transform recipes
        // and the module reset recipe work directly in a vanilla crafting table.
        let catalog = Arc::new(ItemCatalog::build(r));
        r.register_crafting_recipe_serializer(RECIPE_TRANSFORM_MODULE, TransformModuleKind(catalog.clone()));
        r.register_crafting_recipe_serializer(RECIPE_RESET_MODULE, ResetModuleKind(catalog));

        // Register block entity types for all 8 Aeroworks blocks and attach the combined
        // BlockPart + BlockEntityPart ONLY via `r.block_entity_part` (never also `r.block_part`).
        let families: [(&str, &[&str], PartKind); 5] = [
            ("console", CONSOLE_BLOCKS, PartKind::Console),
            ("gyroscope", &[BLOCK_GYROSCOPE], PartKind::Gyroscope),
            ("joystick", &[BLOCK_JOYSTICK], PartKind::Joystick),
            ("mechanical_servo", &[BLOCK_MECHANICAL_SERVO], PartKind::MechanicalServo),
            ("stepper_servo", &[BLOCK_STEPPER_SERVO], PartKind::StepperServo),
        ];
        for (name, blocks, kind) in families {
            let be = r.block_entity_type(name).blocks(blocks).build();
            let _ = r.block_entity_part(
                &be,
                AeroworksBlockPart {
                    state: self.state.clone(),
                    kind,
                },
            );
        }
    }

    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            self.state.ensure_loaded(host);
            let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
            ws.tick_all();
        }
    }

    fn world_saved(&self, host: &mut dyn ServerHost, _event: &mut WorldSavedEvent) {
        self.state.save(host);
    }

    fn world_lifecycle(&self, host: &mut dyn ServerHost, event: &mut WorldLifecycleEvent<'_>) {
        if matches!(event.phase, WorldPhase::WorldCloseFinal) {
            self.state.save(host);
        }
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        let mut ws = self.state.world.lock().unwrap_or_else(|e| e.into_inner());
        ws.release_player(event.player);
    }

    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Server(host) = host else {
            return Flow::Continue;
        };
        let click = event.click;
        if click.hand != Hand::Main {
            return Flow::Continue;
        }
        let dim = click.dimension.key().id().to_string();
        let block_id = {
            let Some(level) = host.level(&dim).or_else(|| host.level(host.dimension())) else {
                return Flow::Continue;
            };
            let Some(name) = game::block_name(&*host, level.block(&*host, click.pos)) else {
                return Flow::Continue;
            };
            if !rules::is_aeroworks_block(name) {
                return Flow::Continue;
            }
            name.to_string()
        };
        let held = game::item_id(&*host, click.stack);
        let sneaking = game::is_sneaking(&*host, click.player);
        if let Some(msg) = self.handle_right_click(
            host,
            &dim,
            click.pos,
            click.player,
            &block_id,
            held.as_deref(),
            sneaking,
        ) {
            game::tell(host, click.player, msg);
            *event.cancellation_result = InteractionResult::Success;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(usage));
        }
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        match self.run_command(host, event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(Text::literal(line));
                Flow::Cancel
            }
        }
    }
}

/// Re-export default config helper for host diagnostics.
pub fn default_config() -> AeroworksConfig {
    AeroworksConfig::default()
}

/// Ensure all block ID constants remain linked cleanly.
pub fn block_ids() -> [&'static str; 8] {
    [
        BLOCK_CONTROL_DESK,
        BLOCK_CONTROL_STAND,
        BLOCK_COPYCAT_CONTROL_DESK,
        BLOCK_COPYCAT_CONTROL_STAND,
        BLOCK_GYROSCOPE,
        BLOCK_JOYSTICK,
        BLOCK_MECHANICAL_SERVO,
        BLOCK_STEPPER_SERVO,
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_cmd(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_string()).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(MOD_ID, Box::new(Aeroworks::default()))];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert_eq!(block_ids().len(), 8);
            assert_eq!(ALL_BLOCKS.len(), 8);
            assert!(rules::is_valid_id(MOD_ID));
            assert_eq!(COMMANDS.len(), 12);
        });
    }

    #[test]
    fn commands_and_block_interactions_work_on_fake_host() {
        let mod_inst = Aeroworks::default();
        let mut host = FakeHost::new();

        // Version & modules commands
        let ver_out = mod_inst.run_command(&mut host, &make_cmd(&["aeroworks", "version"], vec![])).unwrap();
        assert!(ver_out.contains("CLEAN_ROOM_ORIGINAL"));
        assert!(ver_out.contains("blocks=8"));

        let mods_out = mod_inst.run_command(&mut host, &make_cmd(&["aeroworks", "modules"], vec![])).unwrap();
        assert!(mods_out.contains("34 total"));

        // Transform command (CommandArgumentValue::Id as sent by Horizon's <name:id> parser)
        let cmd_tx = make_cmd(
            &["aeroworks", "transform"],
            vec![
                CommandArgument::new(
                    "base".to_string(),
                    CommandArgumentValue::Id(Identifier::parse("aeroworks:red_wheel_module").unwrap()),
                ),
                CommandArgument::new(
                    "modifier".to_string(),
                    CommandArgumentValue::Id(Identifier::parse("minecraft:copper_ingot").unwrap()),
                ),
            ],
        );
        let tx_out = mod_inst.run_command(&mut host, &cmd_tx).unwrap();
        assert!(tx_out.contains("aeroworks:copper_wheel_module"));

        // Mount module on control desk, set channel, check session locking
        let dim = "minecraft:overworld".to_string();
        let desk_pos = [10, 64, 10];
        let m1 = mod_inst
            .handle_right_click(&mut host, &dim, desk_pos, 1, BLOCK_CONTROL_DESK, Some("aeroworks:wheel_module"), false)
            .unwrap();
        assert!(m1.contains("Mounted"));

        let s1 = mod_inst
            .handle_right_click(&mut host, &dim, desk_pos, 1, BLOCK_CONTROL_DESK, None, false)
            .unwrap();
        assert!(s1.contains("Now controlling Control Desk"));

        let busy = mod_inst
            .handle_right_click(&mut host, &dim, desk_pos, 2, BLOCK_CONTROL_DESK, None, false)
            .unwrap();
        assert_eq!(busy, "Console is already in use");

        let ch_cmd = make_cmd(
            &["aeroworks", "console_channel"],
            vec![
                CommandArgument::new("x".to_string(), CommandArgumentValue::Integer(10)),
                CommandArgument::new("y".to_string(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".to_string(), CommandArgumentValue::Integer(10)),
                CommandArgument::new("socket".to_string(), CommandArgumentValue::Integer(0)),
                CommandArgument::new("value".to_string(), CommandArgumentValue::Integer(12)),
            ],
        );
        let ch_out = mod_inst.run_command(&mut host, &ch_cmd).unwrap();
        assert!(ch_out.contains("output=12"));

        // Mount/unmount commands on a second console (control stand)
        let stand_pos = [12, 64, 10];
        mod_inst.state.ensure_entry(&dim, stand_pos, BLOCK_CONTROL_STAND);
        let mount_cmd = make_cmd(
            &["aeroworks", "mount"],
            vec![
                CommandArgument::new("x".to_string(), CommandArgumentValue::Integer(12)),
                CommandArgument::new("y".to_string(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".to_string(), CommandArgumentValue::Integer(10)),
                CommandArgument::new(
                    "module".to_string(),
                    CommandArgumentValue::Id(Identifier::parse("aeroworks:button_module").unwrap()),
                ),
            ],
        );
        let mount_out = mod_inst.run_command(&mut host, &mount_cmd).unwrap();
        assert!(mount_out.contains("Mounted aeroworks:button_module at socket 0"));

        let unmount_cmd = make_cmd(
            &["aeroworks", "unmount"],
            vec![
                CommandArgument::new("x".to_string(), CommandArgumentValue::Integer(12)),
                CommandArgument::new("y".to_string(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".to_string(), CommandArgumentValue::Integer(10)),
                CommandArgument::new("socket".to_string(), CommandArgumentValue::Integer(0)),
            ],
        );
        let unmount_out = mod_inst.run_command(&mut host, &unmount_cmd).unwrap();
        assert!(unmount_out.contains("Unmounted aeroworks:button_module from socket 0"));

        // Gyroscope RPM command + inspect
        let gyro_cmd = make_cmd(
            &["aeroworks", "gyro"],
            vec![
                CommandArgument::new("x".to_string(), CommandArgumentValue::Integer(0)),
                CommandArgument::new("y".to_string(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".to_string(), CommandArgumentValue::Integer(0)),
                CommandArgument::new("rpm".to_string(), CommandArgumentValue::Integer(256)),
            ],
        );
        let gyro_out = mod_inst.run_command(&mut host, &gyro_cmd).unwrap();
        assert!(gyro_out.contains("Level"));
        assert!(gyro_out.contains("output=15"));

        let inspect_cmd = make_cmd(
            &["aeroworks", "inspect"],
            vec![
                CommandArgument::new("x".to_string(), CommandArgumentValue::Integer(0)),
                CommandArgument::new("y".to_string(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".to_string(), CommandArgumentValue::Integer(0)),
            ],
        );
        let inspect_out = mod_inst.run_command(&mut host, &inspect_cmd).unwrap();
        assert!(inspect_out.contains("Gyroscope status: Level"));

        // Mechanical servo interaction + signal + rpm
        let _ = mod_inst.handle_right_click(&mut host, &dim, [2, 64, 2], 1, BLOCK_MECHANICAL_SERVO, None, false);
        let sig_cmd = make_cmd(
            &["aeroworks", "servo_signal"],
            vec![
                CommandArgument::new("x".to_string(), CommandArgumentValue::Integer(2)),
                CommandArgument::new("y".to_string(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".to_string(), CommandArgumentValue::Integer(2)),
                CommandArgument::new("strength".to_string(), CommandArgumentValue::Integer(15)),
            ],
        );
        let sig_out = mod_inst.run_command(&mut host, &sig_cmd).unwrap();
        assert!(sig_out.contains("target=180.0"));

        let rpm_cmd = make_cmd(
            &["aeroworks", "servo_rpm"],
            vec![
                CommandArgument::new("x".to_string(), CommandArgumentValue::Integer(2)),
                CommandArgument::new("y".to_string(), CommandArgumentValue::Integer(64)),
                CommandArgument::new("z".to_string(), CommandArgumentValue::Integer(2)),
                CommandArgument::new("rpm".to_string(), CommandArgumentValue::Integer(128)),
            ],
        );
        let rpm_out = mod_inst.run_command(&mut host, &rpm_cmd).unwrap();
        assert!(rpm_out.contains("WARNING: >96 RPM"));

        // Status summary
        let status_out = mod_inst.run_command(&mut host, &make_cmd(&["aeroworks", "status"], vec![])).unwrap();
        assert!(status_out.contains("tracked=4"));
        assert!(status_out.contains("active_sessions=1"));

        // Logout releases console session
        {
            let mut ws = mod_inst.state.world.lock().unwrap();
            assert_eq!(ws.release_player(1), 1);
        }
    }

    #[test]
    fn world_persistence_saves_and_reloads_across_instances() {
        let dir = std::env::temp_dir().join(format!("aeroworks_test_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let encoded = {
            let mut ws = WorldState::default();
            ws.blocks.insert(
                ("minecraft:overworld".to_string(), [4, 65, 6]),
                BlockStateEntry::Gyroscope(rules::GyroscopeState {
                    target_rpm: 128.0,
                    effective_rpm: 128.0,
                    ..Default::default()
                }),
            );
            ws.encode()
        };
        let file = dir.join(STATE_FILE_NAME);
        std::fs::write(&file, encoded).unwrap();
        let reloaded = WorldState::decode(&std::fs::read_to_string(&file).unwrap());
        assert!(reloaded.blocks.contains_key(&("minecraft:overworld".to_string(), [4, 65, 6])));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn foreign_commands_are_ignored() {
        let mod_inst = Aeroworks::default();
        let mut host = FakeHost::new();
        assert!(mod_inst.run_command(&mut host, &make_cmd(&["other", "status"], vec![])).is_none());
    }
}
