//! Thin helpers bridging pure rules and Horizon host traits.
use mod_api::*;
use std::sync::{Mutex, MutexGuard};

/// Lock a mutex, recovering cleanly if poisoned.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// Send a plain chat message to a player.
pub fn tell(host: &mut dyn ServerHost, player: u128, text: impl Into<String>) {
    if let Some(p) = host.player(player) {
        let _ = p.tell(host, Text::literal(text.into()));
    }
}

/// Extract an identifier/string command argument (`<name:id>`, `<name:word>`, `<name:string>`).
pub fn arg_str(cmd: &CommandInvocation, name: &str) -> Option<String> {
    match cmd.argument(name)? {
        CommandArgumentValue::String(s) => Some(s.clone()),
        CommandArgumentValue::Id(id) => Some(id.to_string()),
        _ => None,
    }
}

/// Extract an integer command argument (`<name:integer>`).
pub fn arg_int(cmd: &CommandInvocation, name: &str) -> Option<i32> {
    match cmd.argument(name)? {
        CommandArgumentValue::Integer(n) => Some(*n),
        CommandArgumentValue::Long(n) => i32::try_from(*n).ok(),
        _ => None,
    }
}

/// Return a block entity's NBT compound serialized from a machine (for persistence/inspection).
pub fn machine_to_nbt(m: &crate::rules::Machine) -> Compound {
    let mut nbt = Compound::new();
    match m {
        crate::rules::Machine::FluidJar(t) => {
            nbt.insert("kind".into(), Tag::String("fluid_jar".into()));
            if let Some(f) = t.fluid() {
                nbt.insert("fluid".into(), Tag::String(f.into()));
                nbt.insert("amount".into(), Tag::Int(t.amount() as i32));
            }
        }
        crate::rules::Machine::FluidSourcelink(s) => {
            nbt.insert("kind".into(), Tag::String("fluid_sourcelink".into()));
            nbt.insert("source".into(), Tag::Int(s.source as i32));
            if let Some(f) = s.tank.fluid() {
                nbt.insert("fluid".into(), Tag::String(f.into()));
                nbt.insert("amount".into(), Tag::Int(s.tank.amount() as i32));
            }
        }
        crate::rules::Machine::SourceCondenser(c) => {
            nbt.insert("kind".into(), Tag::String("source_condenser".into()));
            nbt.insert("disabled".into(), Tag::Byte(i8::from(c.disabled)));
            if let Some(f) = c.tank.fluid() {
                nbt.insert("fluid".into(), Tag::String(f.into()));
                nbt.insert("amount".into(), Tag::Int(c.tank.amount() as i32));
            }
        }
        crate::rules::Machine::Mixer(d) => {
            nbt.insert("kind".into(), Tag::String("mixer_wixie_cauldron".into()));
            nbt.insert("water".into(), Tag::Int(d.water.amount() as i32));
            nbt.insert("milk".into(), Tag::Int(d.milk.amount() as i32));
        }
        crate::rules::Machine::WixieStation(ws) => {
            nbt.insert("kind".into(), Tag::String("wixie_station".into()));
            nbt.insert("station".into(), Tag::String(ws.display_name().into()));
        }
    }
    nbt
}
