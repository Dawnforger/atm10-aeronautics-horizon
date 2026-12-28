//! Runtime state & atomic world persistence for Create: Numismatics.

use crate::game::lock;
use crate::rules::BankLedger;
use mod_api::ServerHost;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

#[derive(Default)]
pub struct RuntimeState {
    ledger: Mutex<BankLedger>,
    loaded_dir: Mutex<Option<PathBuf>>,
    dirty: Mutex<bool>,
}

impl RuntimeState {
    fn ledger_path(world_dir: &Path) -> PathBuf {
        world_dir.join("numismatics").join("bank.txt")
    }

    /// Ensure the ledger has been loaded for the active world directory.
    pub fn ensure_loaded(&self, host: &dyn ServerHost) {
        let Some(world_dir) = host.world_dir() else {
            return;
        };
        let mut loaded = lock(&self.loaded_dir);
        if loaded.as_ref() == Some(&world_dir) {
            return;
        }
        let path = Self::ledger_path(&world_dir);
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(parsed) = BankLedger::deserialize(&raw)
        {
            *lock(&self.ledger) = parsed;
        } else {
            *lock(&self.ledger) = BankLedger::new();
        }
        *lock(&self.dirty) = false;
        *loaded = Some(world_dir);
    }

    /// Run a read-only closure against the ledger (auto-loading from `world_dir` if needed).
    pub fn read<R>(&self, host: &dyn ServerHost, f: impl FnOnce(&BankLedger) -> R) -> R {
        self.ensure_loaded(host);
        let guard = lock(&self.ledger);
        f(&guard)
    }

    /// Run a mutating closure against the ledger and mark it dirty for saving.
    pub fn write<R>(&self, host: &dyn ServerHost, f: impl FnOnce(&mut BankLedger) -> R) -> R {
        self.ensure_loaded(host);
        let out = {
            let mut guard = lock(&self.ledger);
            f(&mut guard)
        };
        *lock(&self.dirty) = true;
        out
    }

    /// Atomically flush the ledger to `<world_dir>/numismatics/bank.txt` if dirty.
    pub fn save(&self, host: &dyn ServerHost) {
        let Some(world_dir) = host.world_dir() else {
            return;
        };
        if !*lock(&self.dirty) {
            return;
        }
        let path = Self::ledger_path(&world_dir);
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let data = lock(&self.ledger).serialize();
        let tmp = path.with_extension("tmp");
        if fs::write(&tmp, data).is_ok() && fs::rename(&tmp, &path).is_ok() {
            *lock(&self.dirty) = false;
        }
    }

    /// Save on world close and reset loaded marker so the next world loads cleanly.
    pub fn close(&self, host: &dyn ServerHost, save: bool) {
        if save {
            self.save(host);
        }
        *lock(&self.loaded_dir) = None;
        *lock(&self.dirty) = false;
    }
}
