//! Thin helpers bridging `rules` and Horizon host traits.

use mod_api::*;

/// Emit feedback to the active command source.
pub fn feedback(host: &mut dyn ServerHost, text: impl Into<String>) {
    let _ = host.commands().feedback(Text::literal(text.into()));
}
