//! Horizon port of Silent Gear Metalworks (`sgearmetalworks`).
//!
//! Pure domain rules live in `rules.rs` (zero Horizon types); Horizon host glue lives here.
//! Asset policy: `CLEAN_ROOM_ORIGINAL` — 100% standalone clean-room assets bundled in `.hmod`;
//! clean-room Rust behavior plus MC 26.4.1 `items/*.json` and molten fluid sprite fallbacks.

pub mod rules;
mod game;

use mod_api::*;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Command usages registered under `/sgmw`.
pub const COMMANDS: &[&str] = &[
    "sgmw",
    "sgmw info",
    "sgmw help",
    "sgmw fluid <fluid:id>",
    "sgmw cast <cast:id>",
    "sgmw alloy <alloy:id>",
    "sgmw recipe <cast:id> <fluid:id> <amount:integer>",
    "sgmw material <material:id>",
];

/// Armor defense state tracked per living entity (`entity_id -> slot -> (sting_resist_level, fireproof)`).
#[derive(Default)]
struct ArmorState {
    by_entity: HashMap<u32, HashMap<String, (u8, bool)>>,
}

impl ArmorState {
    fn set_slot(&mut self, entity: u32, slot: &str, level: u8, fireproof: bool) {
        if !matches!(slot, "head" | "chest" | "legs" | "feet") {
            return;
        }
        if level == 0 && !fireproof {
            if let Some(slots) = self.by_entity.get_mut(&entity) {
                slots.remove(slot);
                if slots.is_empty() {
                    self.by_entity.remove(&entity);
                }
            }
        } else {
            self.by_entity
                .entry(entity)
                .or_default()
                .insert(slot.to_owned(), (level, fireproof));
        }
    }

    fn clear_entity(&mut self, entity: u32) {
        self.by_entity.remove(&entity);
    }

    fn total_defense(&self, entity: u32) -> (u8, bool) {
        let Some(slots) = self.by_entity.get(&entity) else {
            return (0, false);
        };
        let mut total_level: u8 = 0;
        let mut fireproof = false;
        for (lvl, fp) in slots.values() {
            total_level = total_level.saturating_add(*lvl);
            fireproof |= *fp;
        }
        (total_level.min(rules::STING_RESIST_MAX_LEVEL), fireproof)
    }
}

/// Shared runtime state for Silent Gear Metalworks hooks.
#[derive(Default)]
pub struct State {
    armor: Mutex<ArmorState>,
    fluid_lookup: Mutex<Vec<(FluidKey, &'static rules::MoltenFluidDef)>>,
}

/// `ItemPart` attached to each molten bucket so `neoforge:fluid_container` models tint the fluid.
#[derive(Clone, Copy)]
struct MoltenBucketPart {
    fluid: FluidKey,
}

#[mod_api::horizon_part]
impl ItemPart for MoltenBucketPart {
    fn contained_fluid(&self, _: &dyn ClientHost, event: &mut ContainedFluidEvent<'_>) {
        *event.fluid = Some(self.fluid);
    }
}

/// Main mod struct implementing Horizon [`Hooks`].
#[derive(Default)]
pub struct Sgearmetalworks {
    state: Arc<State>,
}

impl Sgearmetalworks {
    /// Handle a `/sgmw` command invocation, returning `None` if it is not our command.
    fn handle_command(command: &CommandInvocation) -> Option<String> {
        let words: Vec<&str> = command.literals.iter().map(String::as_str).collect();
        Self::handle_command_parts(
            &words,
            |name| game::arg_id(command, name),
            |name| game::arg_int(command, name),
        )
    }

    fn handle_command_parts(
        words: &[&str],
        get_id: impl Fn(&str) -> Option<String>,
        get_int: impl Fn(&str) -> Option<i32>,
    ) -> Option<String> {
        if words.first() != Some(&"sgmw") {
            return None;
        }
        let line = match words {
            ["sgmw"] | ["sgmw", "info"] => format!(
                "Silent Gear Metalworks {} | {} molten fluids (7 metals + 21 gems), {} casts, {} alloys, {} blueprint overrides, {} material categories",
                rules::MOD_VERSION,
                rules::MOLTEN_FLUIDS.len(),
                rules::GEAR_CASTS.iter().filter(|c| c.is_mod_cast).count(),
                rules::ALLOY_RECIPES.len(),
                rules::BLUEPRINT_OVERRIDES.len(),
                rules::MATERIAL_CATEGORIES.len(),
            ),
            ["sgmw", "help"] => {
                "Commands: /sgmw info | fluid <id> | cast <id> | alloy <id> | recipe <cast:id> <fluid:id> <amount:integer> | material <id>".to_owned()
            }
            ["sgmw", "fluid"] => {
                let Some(id) = get_id("fluid") else {
                    return Some("Usage: /sgmw fluid <fluid:id>".to_owned());
                };
                match rules::find_fluid(&id) {
                    Some(f) => {
                        let temp = if f.max_temp == 0 {
                            format!("{}+ C", f.min_temp)
                        } else {
                            format!("{}-{} C", f.min_temp, f.max_temp)
                        };
                        let nugget = f
                            .kind
                            .nugget_mb()
                            .map_or_else(|| "none".to_owned(), |n| format!("{n} mB"));
                        format!(
                            "{} ({}) | kind={} | color={} | temp={} | nugget={} unit={} mB block={} mB | infusing_only={}",
                            f.full_id(),
                            f.name,
                            f.kind.label(),
                            rules::format_argb(f.color),
                            temp,
                            nugget,
                            f.kind.unit_mb(),
                            f.kind.block_mb(),
                            f.infusing_only,
                        )
                    }
                    None => format!("Unknown molten fluid: {id}"),
                }
            }
            ["sgmw", "cast"] => {
                let Some(id) = get_id("cast") else {
                    return Some("Usage: /sgmw cast <cast:id>".to_owned());
                };
                match rules::find_cast(&id) {
                    Some(c) => format!(
                        "{} -> {} | count={} ({} mB metal / {} mB gem) | gear={} | part={} | consume_cast={} | uru_override={}",
                        c.cast_id,
                        c.result_part,
                        c.material_count,
                        c.fluid_required_mb(rules::FluidKind::Metal),
                        c.fluid_required_mb(rules::FluidKind::Gem),
                        c.gear_type,
                        c.part_type,
                        c.consume_cast,
                        c.has_uru_override,
                    ),
                    None => format!("Unknown cast: {id}"),
                }
            }
            ["sgmw", "alloy"] => {
                let Some(id) = get_id("alloy") else {
                    return Some("Usage: /sgmw alloy <alloy:id>".to_owned());
                };
                match rules::find_alloy(&id) {
                    Some(a) => {
                        let inputs: Vec<String> = a
                            .inputs
                            .iter()
                            .map(|i| format!("{} mB {}", i.amount_mb, i.id))
                            .collect();
                        let gate = match a.requires_allthemodium {
                            None => "always",
                            Some(true) => "allthemodium loaded",
                            Some(false) => "without allthemodium",
                        };
                        format!(
                            "{}: {} -> {} mB {} (speed={}, {})",
                            a.id,
                            inputs.join(" + "),
                            a.result_mb,
                            a.result_fluid,
                            a.speed,
                            gate,
                        )
                    }
                    None => format!("Unknown alloy recipe: {id}"),
                }
            }
            ["sgmw", "recipe"] => {
                let (Some(cast_id), Some(fluid_id), Some(amount)) =
                    (get_id("cast"), get_id("fluid"), get_int("amount"))
                else {
                    return Some("Usage: /sgmw recipe <cast:id> <fluid:id> <amount:integer>".to_owned());
                };
                match rules::match_casting_recipe(&cast_id, &fluid_id, amount, true) {
                    Ok(out) => format!(
                        "MATCH: {} (consumes {} mB, {}x units, consume_cast={})",
                        out.result_item, out.fluid_consumed_mb, out.material_count, out.consume_cast,
                    ),
                    Err(rules::CastingError::NotCastingTable) => {
                        "NO MATCH: requires a casting table".to_owned()
                    }
                    Err(rules::CastingError::UnknownCast) => {
                        format!("NO MATCH: unknown cast {cast_id}")
                    }
                    Err(rules::CastingError::UnknownFluid) => {
                        format!("NO MATCH: unknown molten fluid {fluid_id}")
                    }
                    Err(rules::CastingError::RequiresInfusingCast) => {
                        "NO MATCH: infusing-only fluid requires a Tyrian Steel part cast".to_owned()
                    }
                    Err(rules::CastingError::InsufficientFluid { required_mb, provided_mb }) => {
                        format!(
                            "NO MATCH: insufficient fluid (need {required_mb} mB, have {provided_mb} mB)"
                        )
                    }
                }
            }
            ["sgmw", "material"] => {
                let Some(id) = get_id("material") else {
                    return Some("Usage: /sgmw material <material:id>".to_owned());
                };
                let cat = rules::material_category(&id);
                format!(
                    "Material {id}: category={} ({})",
                    cat.as_str(),
                    match cat {
                        rules::CastingMaterialCategory::Casting => "requires foundry casting",
                        rules::CastingMaterialCategory::Infusing => {
                            "requires foundry infusing onto Tyrian Steel cast"
                        }
                        rules::CastingMaterialCategory::Crude => "crude hand-craftable tier",
                        rules::CastingMaterialCategory::Standard => "standard crafting allowed",
                    }
                )
            }
            _ => return None,
        };
        Some(line)
    }
    fn build_fluid_models() -> Vec<FluidModel> {
        rules::MOLTEN_FLUIDS
            .iter()
            .map(|fluid| {
                let mut model = FluidModel::default();
                model.fluid = fluid.full_id();
                model.still = Some("sgearmetalworks:block/molten_metal_still".to_owned());
                model.flowing = Some("sgearmetalworks:block/molten_metal_flow".to_owned());
                model
            })
            .collect()
    }

    fn apply_entity_defense(
        &self,
        entity: i32,
        damage_type: &str,
        container: &mut DamageContainer,
    ) -> Flow {
        let Ok(entity_id) = u32::try_from(entity) else {
            return Flow::Continue;
        };
        let (sting_level, fireproof) = self
            .state
            .armor
            .lock()
            .ok()
            .map(|a| a.total_defense(entity_id))
            .unwrap_or((0, false));
        if sting_level == 0 && !fireproof {
            return Flow::Continue;
        }
        let incoming = container.new_damage();
        let after = rules::evaluate_uru_defense(damage_type, incoming, sting_level, fireproof);
        if after <= 0.0 {
            container.set_new_damage(0.0);
            return Flow::Cancel;
        }
        if (after - incoming).abs() > f32::EPSILON {
            container.set_new_damage(after);
        }
        Flow::Continue
    }
}

#[mod_api::horizon_mod]
impl Hooks for Sgearmetalworks {
    fn register(&self, r: &mut dyn Registrar, _ctx: &RegistrationContext) {
        // Reserve core block and items.
        let _uru_block = r.block_key("sgearmetalworks:uru_metal_block");
        let _uru_block_item = r.item_key("sgearmetalworks:uru_metal_block");
        let _uru_ingot = r.item_key("sgearmetalworks:uru_metal_ingot");
        let _uru_nugget = r.item_key("sgearmetalworks:uru_metal_nugget");

        // Reserve all 34 Silent Gear cast items.
        for cast in rules::GEAR_CASTS {
            if cast.is_mod_cast {
                let _ = r.item_key(cast.cast_id);
            }
        }

        // Attach contained_fluid part to all 28 molten buckets and index fluid keys for tooltips.
        let mut lookup = Vec::with_capacity(rules::MOLTEN_FLUIDS.len());
        for fluid in rules::MOLTEN_FLUIDS {
            let fluid_key = r.fluid_key(&fluid.full_id());
            let bucket_key = r.item_key(&fluid.bucket_id());
            r.item_part(bucket_key, MoltenBucketPart { fluid: fluid_key });
            lookup.push((fluid_key, fluid));
        }
        if let Ok(mut guard) = self.state.fluid_lookup.lock() {
            *guard = lookup;
        }
    }

    fn register_fluid_models(
        &self,
        _context: &RegistrationContext,
        event: &mut RegisterFluidModelsEvent<'_>,
    ) {
        event.models.extend(Self::build_fluid_models());
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        let id = event.stack.item().id(host);
        if !id.is_empty() {
            game::append_item_tooltip(&id, event.lines);
        }
    }

    fn fluid_tooltip(&self, _host: &dyn ClientHost, event: &mut FluidTooltipEvent<'_>) {
        let Some(key) = event.stack.key() else {
            return;
        };
        let fluid = self
            .state
            .fluid_lookup
            .lock()
            .ok()
            .and_then(|list| list.iter().find(|(k, _)| *k == key).map(|(_, f)| *f));
        if let Some(fluid) = fluid {
            game::append_fluid_tooltip(fluid, event.lines);
        }
    }

    fn living_equipment_change(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut LivingEquipmentChangeEvent<'_>,
    ) {
        let (level, fireproof) = event
            .to
            .map(game::read_uru_defense_tag)
            .unwrap_or((0, false));
        if let Ok(mut armor) = self.state.armor.lock() {
            armor.set_slot(event.entity, event.slot, level, fireproof);
        }
    }

    fn entity_leave_level(
        &self,
        _host: &mut dyn ServerHost,
        event: &mut EntityLeaveLevelEvent<'_>,
    ) {
        if let Ok(mut armor) = self.state.armor.lock() {
            armor.clear_entity(event.entity);
        }
    }

    fn living_incoming_damage(
        &self,
        _level: &mut dyn LevelRandomHost,
        event: &mut LivingIncomingDamageEvent<'_>,
    ) -> Flow {
        self.apply_entity_defense(event.entity, event.source.damage_type, event.container)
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
        let Some(line) = Self::handle_command(event.command) else {
            return Flow::Continue;
        };
        let _ = host.commands().feedback(Text::literal(line));
        Flow::Cancel
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mod_api::testing::{self, FakeHost};

    #[test]
    fn registers_cleanly_on_fake_host() {
        let entries = vec![ModEntry::new(
            "sgearmetalworks",
            Box::new(Sgearmetalworks::default()),
        )];
        testing::with_mods(entries.into(), || {
            let _host = FakeHost::new();
            assert!(rules::is_valid_id(rules::MOD_ID));
        });
    }

    #[test]
    fn command_handlers_report_exact_mod_data() {
        let no_id = |_: &str| None;
        let no_int = |_: &str| None;

        let info = Sgearmetalworks::handle_command_parts(&["sgmw", "info"], no_id, no_int).unwrap();
        assert!(info.contains("28 molten fluids"));
        assert!(info.contains("34 casts"));
        assert!(info.contains("6 alloys"));

        let fluid = Sgearmetalworks::handle_command_parts(
            &["sgmw", "fluid"],
            |k| (k == "fluid").then(|| "sgearmetalworks:molten_uru_metal".to_owned()),
            no_int,
        )
        .unwrap();
        assert!(fluid.contains("#FF0B2037"));
        assert!(fluid.contains("3000-30000 C"));
        assert!(fluid.contains("infusing_only=true"));

        let cast = Sgearmetalworks::handle_command_parts(
            &["sgmw", "cast"],
            |k| (k == "cast").then(|| "sgearmetalworks:pickaxe_cast".to_owned()),
            no_int,
        )
        .unwrap();
        assert!(cast.contains("silentgear:pickaxe_head"));
        assert!(cast.contains("270 mB metal"));
        assert!(cast.contains("300 mB gem"));

        let alloy = Sgearmetalworks::handle_command_parts(
            &["sgmw", "alloy"],
            |k| (k == "alloy").then(|| "sgearmetalworks:molten_tyrian_steel".to_owned()),
            no_int,
        )
        .unwrap();
        assert!(alloy.contains("360 mB sgearmetalworks:molten_tyrian_steel"));

        let recipe_ok = Sgearmetalworks::handle_command_parts(
            &["sgmw", "recipe"],
            |k| match k {
                "cast" => Some("sgearmetalworks:sword_cast".to_owned()),
                "fluid" => Some("sgearmetalworks:molten_blaze_gold".to_owned()),
                _ => None,
            },
            |k| (k == "amount").then_some(180),
        )
        .unwrap();
        assert!(recipe_ok.starts_with("MATCH: silentgear:sword_blade"));

        let recipe_uru = Sgearmetalworks::handle_command_parts(
            &["sgmw", "recipe"],
            |k| match k {
                "cast" => Some("sgearmetalworks:sword_cast".to_owned()),
                "fluid" => Some("sgearmetalworks:molten_uru_metal".to_owned()),
                _ => None,
            },
            |k| (k == "amount").then_some(500),
        )
        .unwrap();
        assert!(recipe_uru.contains("infusing-only"));

        let mat = Sgearmetalworks::handle_command_parts(
            &["sgmw", "material"],
            |k| (k == "material").then(|| "sgearmetalworks:uru_metal".to_owned()),
            no_int,
        )
        .unwrap();
        assert!(mat.contains("category=infusing"));

        let ring_cast = Sgearmetalworks::handle_command_parts(
            &["sgmw", "cast"],
            |k| (k == "cast").then(|| "sgearmetalworks:ring_cast".to_owned()),
            no_int,
        )
        .unwrap();
        assert!(ring_cast.contains("silentgear:ring_shank"));
        assert!(ring_cast.contains("uru_override=true"));

        // Non-owned command returns None.
        assert!(Sgearmetalworks::handle_command_parts(&["other"], no_id, no_int).is_none());
    }

    #[test]
    fn fluid_tooltip_reports_temp_color_and_infusing_warning() {
        let mut lines = Vec::new();
        let uru = rules::find_fluid("molten_uru_metal").unwrap();
        assert_eq!(game::append_fluid_tooltip(uru, &mut lines), 2);
        assert_eq!(lines[0].1, 0xFFFF_AA00);
        assert_eq!(lines[1].1, 0xFFAA_00FF);

        lines.clear();
        let ruby = rules::find_fluid("molten_ruby").unwrap();
        assert_eq!(game::append_fluid_tooltip(ruby, &mut lines), 1);
        assert_eq!(lines[0].1, 0xFFFF_AA00);
    }

    #[test]
    fn tooltip_helper_handles_blueprints_casts_buckets_and_uru() {
        let mut lines = Vec::new();
        assert_eq!(game::append_item_tooltip("silentgear:pickaxe_blueprint", &mut lines), 1);
        assert_eq!(lines[0].1, 0xFFFF_5555);

        lines.clear();
        assert_eq!(game::append_item_tooltip("sgearmetalworks:sword_cast", &mut lines), 2);
        lines.clear();
        assert_eq!(
            game::append_item_tooltip("sgearmetalworks:molten_uru_metal_bucket", &mut lines),
            2
        );
        lines.clear();
        assert_eq!(game::append_item_tooltip("sgearmetalworks:uru_metal_ingot", &mut lines), 1);
        lines.clear();
        assert_eq!(game::append_item_tooltip("minecraft:stone", &mut lines), 0);
    }

    #[test]
    fn armor_state_and_uru_defense_tracking() {
        let mut armor = ArmorState::default();
        armor.set_slot(7, "head", 1, false);
        armor.set_slot(7, "chest", 2, true);
        assert_eq!(armor.total_defense(7), (3, true));
        armor.set_slot(7, "legs", 3, false); // capped at STING_RESIST_MAX_LEVEL (4)
        assert_eq!(armor.total_defense(7), (4, true));
        // Non-armor slot ignored
        armor.set_slot(7, "mainhand", 4, true);
        armor.clear_entity(7);
        assert_eq!(armor.total_defense(7), (0, false));
    }

    #[test]
    fn register_commands_uses_valid_id_and_integer_kinds() {
        let mut commands = Vec::new();
        for usage in COMMANDS {
            assert!(!usage.contains(":int>"), "use :integer, not :int in {usage}");
            assert!(!usage.contains(":word>"), "use :id, not :word in {usage}");
            commands.push(Command::new(*usage));
        }
        assert_eq!(commands.len(), 8);
    }

    #[test]
    fn fluid_models_registered_for_all_28_molten_fluids() {
        let models = Sgearmetalworks::build_fluid_models();
        assert_eq!(models.len(), 28);
        assert!(models.iter().any(|m| m.fluid == "sgearmetalworks:molten_uru_metal"));
        assert!(models.iter().any(|m| m.fluid == "sgearmetalworks:molten_ruby"));
        assert!(models.iter().all(|m| m.still.as_deref() == Some("sgearmetalworks:block/molten_metal_still")));
        assert!(models.iter().all(|m| m.flowing.as_deref() == Some("sgearmetalworks:block/molten_metal_flow")));
    }

    #[test]
    fn living_incoming_damage_negates_sting_and_fire_damage() {
        let s = Sgearmetalworks::default();
        if let Ok(mut armor) = s.state.armor.lock() {
            armor.set_slot(42, "chest", 2, true);
        }
        // Level 2 sting_resist reduces 10.0 sting damage by 50% -> 5.0
        let mut container = DamageContainer::new(10.0);
        assert!(matches!(
            s.apply_entity_defense(42, "minecraft:sting", &mut container),
            Flow::Continue
        ));
        assert!((container.new_damage() - 5.0).abs() < 1e-5);

        // Fireproof cancels lava damage completely
        let mut lava_container = DamageContainer::new(4.0);
        assert!(matches!(
            s.apply_entity_defense(42, "minecraft:lava", &mut lava_container),
            Flow::Cancel
        ));
        assert_eq!(lava_container.new_damage(), 0.0);

        // Unarmored entity passes through unchanged
        let mut other = DamageContainer::new(8.0);
        assert!(matches!(
            s.apply_entity_defense(99, "minecraft:sting", &mut other),
            Flow::Continue
        ));
        assert_eq!(other.new_damage(), 8.0);
    }
}
