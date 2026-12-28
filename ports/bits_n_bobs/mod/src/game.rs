//! Thin helpers bridging pure rules and Horizon host traits.
use mod_api::*;

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Convert a `LevelDimension` into a stable dimension id string when vanilla.
pub fn dim_key(dim: LevelDimension) -> String {
    match dim {
        LevelDimension::Overworld => "minecraft:overworld".to_string(),
        LevelDimension::Nether => "minecraft:the_nether".to_string(),
        LevelDimension::End => "minecraft:the_end".to_string(),
        LevelDimension::Custom(key) => format!("custom:{key:?}"),
    }
}

/// Read an item stack's id string.
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> String {
    stack.item().id(host)
}

/// Lock a mutex while recovering gracefully from poison.
pub fn lock<T>(m: &std::sync::Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Try to set a block state property (`key=value`) on an existing block if the host supports it.
pub fn set_block_prop(
    host: &mut dyn ServerHost,
    dim: LevelDimension,
    pos: [i32; 3],
    block_id: &str,
    prop: &str,
    value: &str,
) -> bool {
    let target = format!("{block_id}[{prop}={value}]");
    let Some(state) = host.block_state_id(&target) else {
        return false;
    };
    let dim_name = match dim {
        LevelDimension::Overworld => "minecraft:overworld",
        LevelDimension::Nether => "minecraft:the_nether",
        LevelDimension::End => "minecraft:the_end",
        LevelDimension::Custom(_) => return false,
    };
    if let Some(level) = host.level(dim_name) {
        return level
            .set_block(host, pos, state, BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS)
            .unwrap_or(false);
    }
    false
}
