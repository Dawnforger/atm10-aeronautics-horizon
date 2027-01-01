//! Horizon port of Macaw's Windows (`mcwwindows`).
//!
//! Pure domain rules live in [`rules`] (zero Horizon types), the generated
//! block/item registry index lives in [`catalog`], and Horizon host glue lives
//! in [`game`] and here.

pub mod catalog;
pub mod rules;
mod game;

use catalog::BlockKind;
use mod_api::*;

const INFO_COMMAND: &str = "mcwwindows info";

fn info_message() -> String {
    format!(
        "Macaw's Windows (mcwwindows): {} blocks, {} items ({} fuel blocks), CLEAN_ROOM_ORIGINAL",
        catalog::BLOCK_COUNT,
        catalog::ITEM_COUNT,
        catalog::FUEL_BLOCK_COUNT,
    )
}

fn match_info_command(literals: &[String]) -> bool {
    literals.len() == 2 && literals[0] == "mcwwindows" && literals[1] == "info"
}

/// Root mod entry point implementing Horizon `Hooks`.
#[derive(Default)]
pub struct Mcwwindows;

#[mod_api::horizon_mod]
impl Hooks for Mcwwindows {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        for &(id, kind, _fuel) in catalog::BLOCKS {
            let key = r.block_key(id);
            match kind {
                BlockKind::WindowBarred => r.block_part(key, game::WindowBarredPart),
                BlockKind::WindowPane => r.block_part(key, game::WindowPanePart),
                BlockKind::ConnectedWindow => r.block_part(key, game::ConnectedWindowPart),
                BlockKind::Blinds => r.block_part(key, game::BlindsPart),
                BlockKind::Shutter => r.block_part(key, game::ShutterPart),
                BlockKind::Curtain => r.block_part(key, game::CurtainPart),
                BlockKind::CurtainRod => r.block_part(key, game::OppositeFacingPart),
                BlockKind::OneWayGlass => r.block_part(key, game::CounterClockwiseFacingPart),
                BlockKind::OneWayPane => r.block_part(key, game::HorizontalFacingPart),
                BlockKind::ArrowSill => r.block_part(key, game::ArrowSillPart),
                BlockKind::GothicWindow => r.block_part(key, game::GothicWindowPart),
                BlockKind::MosaicBlock => r.block_part(key, game::MosaicBlockPart),
                BlockKind::Parapet => r.block_part(key, game::ParapetPart),
                // Vanilla stained_glass_pane template handles full pane behavior natively.
                BlockKind::StainedGlassPane => {}
            }
        }

        // Attach upstream tooltips on utility & crafting base items.
        let hammer_key = r.item_key(rules::HAMMER_ITEM);
        r.item_part(
            hammer_key,
            game::DescriptionTooltipPart {
                key: rules::TOOLTIP_HAMMER_KEY,
                fallback: "Use a window to switch its style",
            },
        );
        let key_item_key = r.item_key(rules::KEY_ITEM);
        r.item_part(
            key_item_key,
            game::DescriptionTooltipPart {
                key: rules::TOOLTIP_KEY_KEY,
                fallback: "Use a window to toggle its lock",
            },
        );
        for crafting_id in [
            rules::WINDOW_BASE_ITEM,
            rules::WINDOW_HALF_BAR_BASE_ITEM,
            rules::WINDOW_CENTRE_BAR_BASE_ITEM,
        ] {
            let k = r.item_key(crafting_id);
            r.item_part(
                k,
                game::DescriptionTooltipPart {
                    key: rules::TOOLTIP_CRAFTING_KEY,
                    fallback: "Crafting ingredient",
                },
            );
        }
    }

    /// Ends the click on the client where a block takes it. A part's `use_item_on` runs on the
    /// server alone: the client went on to the off hand, whose click closed the window again.
    fn right_click_block(&self, host: HostSide, event: &mut RightClickBlockEvent<'_>) -> Flow {
        let HostSide::Client(host) = host else {
            return Flow::Continue;
        };
        if !game::block_takes_click(&*host, event.click) {
            return Flow::Continue;
        }
        *event.cancellation_result = InteractionResult::Success;
        Flow::Cancel
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.push(Command::new(INFO_COMMAND));
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        if !match_info_command(&event.command.literals) {
            return Flow::Continue;
        }
        let _ = host.commands().feedback(Text::literal(info_message()));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_all_blocks_items_and_command_on_fake_host() {
        let entries = vec![ModEntry::new("mcwwindows", Box::new(Mcwwindows))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let mut cmds = Vec::new();
            let mut reg_ev = RegisterCommandsEvent {
                commands: &mut cmds,
            };
            Mcwwindows.register_commands(&mut host, &mut reg_ev);
            assert_eq!(cmds.len(), 1);
            assert!(match_info_command(&["mcwwindows".into(), "info".into()]));
            assert!(!match_info_command(&["other".into()]));
            assert!(!match_info_command(&["mcwwindows".into()]));
            assert!(info_message().contains("310 blocks"));
            assert!(info_message().contains("315 items"));
            assert!(info_message().contains("170 fuel blocks"));
            assert!(info_message().contains("CLEAN_ROOM_ORIGINAL"));

            assert_eq!(catalog::BLOCK_COUNT, 310);
            assert_eq!(catalog::ITEM_COUNT, 315);
            assert_eq!(catalog::FUEL_BLOCK_COUNT, 170);
            assert_eq!(
                catalog::block_kind("mcwwindows:oak_window"),
                Some(BlockKind::ConnectedWindow)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:oak_pane_window"),
                Some(BlockKind::WindowPane)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:oak_four_window"),
                Some(BlockKind::WindowBarred)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:iron_shutter"),
                Some(BlockKind::Shutter)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:oak_curtain_rod"),
                Some(BlockKind::CurtainRod)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:one_way_glass"),
                Some(BlockKind::OneWayGlass)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:one_way_glass_pane"),
                Some(BlockKind::OneWayPane)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:stone_brick_gothic"),
                Some(BlockKind::GothicWindow)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:stone_brick_arrow_slit"),
                Some(BlockKind::ArrowSill)
            );
            assert_eq!(
                catalog::block_kind("mcwwindows:oak_plank_parapet"),
                Some(BlockKind::Parapet)
            );
            assert!(catalog::is_fuel_block("mcwwindows:oak_window"));
            assert!(!catalog::is_fuel_block("mcwwindows:iron_shutter"));
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn run_mod_command_handles_info_and_ignores_others() {
        let entries = vec![ModEntry::new("mcwwindows", Box::new(Mcwwindows))];
        testing::with_mods(entries.into(), || {
            let mut host = FakeHost::new();
            let dim = DimensionKey::OVERWORLD;
            let source = CommandSource::Console {
                permission: PermissionLevel::Gamemasters,
            };
            let ok_cmd = CommandInvocation::new(
                vec!["mcwwindows".into(), "info".into()],
                Vec::new(),
                dim,
                [0.0, 100.0, 0.0],
            );
            let mut ok_ev = RunModCommandEvent {
                source: &source,
                command: &ok_cmd,
                cancelled: false,
            };
            assert!(matches!(
                Mcwwindows.run_mod_command(&mut host, &mut ok_ev),
                Flow::Cancel
            ));
            let other_cmd = CommandInvocation::new(
                vec!["other".into(), "info".into()],
                Vec::new(),
                dim,
                [0.0, 100.0, 0.0],
            );
            let mut other_ev = RunModCommandEvent {
                source: &source,
                command: &other_cmd,
                cancelled: false,
            };
            assert!(matches!(
                Mcwwindows.run_mod_command(&mut host, &mut other_ev),
                Flow::Continue
            ));
        });
    }

    #[test]
    fn tooltip_parts_define_upstream_keys_and_fallbacks() {
        let hammer = game::DescriptionTooltipPart {
            key: rules::TOOLTIP_HAMMER_KEY,
            fallback: "Use a window to switch its style",
        };
        let key_item = game::DescriptionTooltipPart {
            key: rules::TOOLTIP_KEY_KEY,
            fallback: "Use a window to toggle its lock",
        };
        let crafting = game::DescriptionTooltipPart {
            key: rules::TOOLTIP_CRAFTING_KEY,
            fallback: "Crafting ingredient",
        };
        assert_eq!(hammer.key, "mcwwindows.hammer.desc");
        assert!(!hammer.fallback.is_empty());
        assert_eq!(key_item.key, "mcwwindows.key.desc");
        assert!(!key_item.fallback.is_empty());
        assert_eq!(crafting.key, "mcwwindows.crafting.desc");
        assert!(!crafting.fallback.is_empty());
    }
}
