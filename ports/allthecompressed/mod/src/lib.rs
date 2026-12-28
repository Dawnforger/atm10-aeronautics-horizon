//! Horizon port of AllTheCompressed (`allthecompressed`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//! All 1,794 blocks, items, item definitions, recipes, loot tables, tags, advancements, and
//! creative tab entries are generated declaratively by `tools/build_content.py`.
//!
//! Native hooks implement:
//! - `item_tooltip`: `OverlayBlock.appendHoverText` showing `Total blocks: <9^tier>`.
//! - `register_commands` / `run_mod_command`: `/atc info <item>` inspection helper.

pub mod rules;
mod game;

use mod_api::*;

/// ARGB gray matching vanilla tooltip metadata lines.
const TOOLTIP_COLOR_GRAY: u32 = 0xFFAAAAAA;

/// Commands registered by AllTheCompressed.
const COMMANDS: &[&str] = &["atc info <target:word>"];

#[derive(Default)]
pub struct Allthecompressed;

impl Allthecompressed {
    /// Handle `/atc` command invocations. Returns `Some(reply)` when handled.
    fn handle_command(command: &CommandInvocation) -> Option<Text> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        if words.first() != Some(&"atc") {
            return None;
        }
        let reply = match words.as_slice() {
            ["atc", "info"] => {
                let target = match command.argument("target") {
                    Some(CommandArgumentValue::String(s)) => s.as_str(),
                    _ => "",
                };
                match rules::compression_summary(target) {
                    Some(summary) => Text::literal(summary),
                    None => Text::literal(format!("Unknown AllTheCompressed block: {target}")),
                }
            }
            _ => Text::literal("Usage: /atc info <block_id>"),
        };
        Some(reply)
    }

    /// Build the tooltip line for an item id, if it is a compressed block (`_1x`..`_9x`).
    fn tooltip_for_id(id: &str) -> Option<(Text, u32)> {
        let parsed = rules::parse_compressed_id(id)?;
        let formatted = rules::formatted_quantity(parsed.tier)?;
        Some((
            game::translate(rules::QUANTITY_TOOLTIP_KEY, &[&formatted]),
            TOOLTIP_COLOR_GRAY,
        ))
    }
}

#[mod_api::horizon_mod]
impl Hooks for Allthecompressed {
    fn register(&self, _r: &mut dyn Registrar, _ctx: &RegistrationContext) {}

    /// Mirrors `OverlayBlock.appendHoverText`: appends the translated total base-block count
    /// (`9^tier`, comma-formatted) for compressed blocks (`_1x`..`_9x`).
    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = event.stack.item().id(host);
        if let Some(line) = Self::tooltip_for_id(&id) {
            event.lines.push(line);
        }
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        for usage in COMMANDS {
            event.commands.push(Command::new(*usage));
        }
    }

    fn run_mod_command(
        &self,
        host: &mut dyn ServerHost,
        event: &mut RunModCommandEvent<'_>,
    ) -> Flow {
        match Self::handle_command(event.command) {
            None => Flow::Continue,
            Some(line) => {
                let _ = host.commands().feedback(line);
                Flow::Cancel
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    fn make_cmd(literals: &[&str], args: Vec<CommandArgument>) -> CommandInvocation {
        CommandInvocation::new(
            literals.iter().map(|s| (*s).to_owned()).collect(),
            args,
            DimensionKey::OVERWORLD,
            [0.0, 64.0, 0.0],
        )
    }

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "allthecompressed",
            Box::new(Allthecompressed::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id("allthecompressed"));
            assert_eq!(rules::total_blocks(9), Some(387_420_489));
        });
    }

    #[test]
    fn registers_atc_command_on_fake_host() {
        let mut host = FakeHost::new();
        let mut commands = Vec::new();
        let mut event = RegisterCommandsEvent {
            commands: &mut commands,
        };
        Allthecompressed.register_commands(&mut host, &mut event);
        assert_eq!(commands.len(), 1);
        assert_eq!(commands[0].usage, "atc info <target:word>");
    }

    #[test]
    fn tooltip_for_compressed_vs_base_and_vanilla() {
        let (line, color) =
            Allthecompressed::tooltip_for_id("allthecompressed:cobblestone_9x").expect("9x line");
        assert_eq!(color, TOOLTIP_COLOR_GRAY);
        let rendered = format!("{line:?}");
        assert!(
            rendered.contains("tooltip.allthecompressed.quantity"),
            "got: {rendered}"
        );
        assert!(rendered.contains("387,420,489"), "got: {rendered}");

        assert!(Allthecompressed::tooltip_for_id("allthecompressed:flint_block").is_none());
        assert!(Allthecompressed::tooltip_for_id("minecraft:cobblestone").is_none());
        assert!(Allthecompressed::tooltip_for_id("allthecompressed:blaze_rod_block_1x").is_some());
    }

    #[test]
    fn handle_command_reports_tier_count_and_burn_time() {
        let cmd = make_cmd(
            &["atc", "info"],
            vec![CommandArgument::new(
                "target".to_string(),
                CommandArgumentValue::String("blaze_rod_block_5x".into()),
            )],
        );
        let reply = Allthecompressed::handle_command(&cmd).expect("should handle /atc info");
        let rendered = format!("{reply:?}");
        assert!(rendered.contains("blaze_rod_block_5x"), "got: {rendered}");
        assert!(rendered.contains("59,049"), "got: {rendered}");
        assert!(rendered.contains("1,417,176,000"), "got: {rendered}");
    }

    #[test]
    fn handle_command_handles_base_and_unknown_blocks() {
        let base_cmd = make_cmd(
            &["atc", "info"],
            vec![CommandArgument::new(
                "target".to_string(),
                CommandArgumentValue::String("flint_block".into()),
            )],
        );
        let base_reply = format!("{:?}", Allthecompressed::handle_command(&base_cmd));
        assert!(base_reply.contains("base block"), "got: {base_reply}");
        assert!(base_reply.contains("flint_block_1x"), "got: {base_reply}");

        let unknown_cmd = make_cmd(
            &["atc", "info"],
            vec![CommandArgument::new(
                "target".to_string(),
                CommandArgumentValue::String("minecraft:stone".into()),
            )],
        );
        let unknown_reply = format!("{:?}", Allthecompressed::handle_command(&unknown_cmd));
        assert!(
            unknown_reply.contains("Unknown AllTheCompressed block"),
            "got: {unknown_reply}"
        );
    }

    #[test]
    fn handle_command_ignores_other_roots() {
        let other = make_cmd(&["other", "info"], vec![]);
        assert!(Allthecompressed::handle_command(&other).is_none());
    }
}
