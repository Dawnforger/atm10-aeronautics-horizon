//! Thin helpers bridging Retro Factory Manager rules and Horizon host traits.

use mod_api::*;

/// Resolves a deterministic session key for a `CommandSource`.
///
/// Server console / non-player sources share key `0` so headless automation and ops
/// can inspect and manipulate the console workspace cleanly.
pub fn session_key(source: &CommandSource) -> u128 {
    match source {
        CommandSource::Player { player, .. } => player.uuid(),
        _ => 0,
    }
}

/// Formats a human-readable connection error matching upstream `en_us.json`.
pub fn format_connect_error(key: &str) -> &'static str {
    match key {
        "error.retrofactorymanager.node_missing" => "Node no longer exists",
        "error.retrofactorymanager.self_connect" => "Cannot connect a node to itself",
        "error.retrofactorymanager.invalid_source" => "Invalid source pin",
        "error.retrofactorymanager.no_input_pin" => "Target node has no input pin",
        "error.retrofactorymanager.cycle" => "Connection would create a loop",
        _ => "Connection failed",
    }
}
