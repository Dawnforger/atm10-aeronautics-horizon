//! Thin helpers bridging pure BotanyTrees rules and Horizon host traits.

use mod_api::*;

/// Check whether a sapling/crop block exists in the active game registries
/// (matches upstream `bookshelf:block_exists` load condition).
pub fn block_exists(host: &dyn ServerHost, block_id: &str) -> bool {
    host.block_state_id(block_id).is_some()
}

/// Reply to the active command source via Horizon command feedback.
pub fn reply(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(line.into()));
}

/// Report a command error to the active command source.
pub fn reply_error(host: &mut dyn ServerHost, line: impl Into<String>) {
    let _ = host.commands().failure(Text::literal(line.into()));
}
