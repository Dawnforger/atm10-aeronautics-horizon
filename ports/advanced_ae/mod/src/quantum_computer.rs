//! Pure-Rust Quantum Computer multiblock validator and cluster math.
//!
//! Matches `AdvCraftingCPUCalculator`, `AdvCraftingCPUCluster`, and
//! `AAECraftingUnitType` from Advanced AE 1.6.12.

use crate::rules::AaeConfig;

/// One mebibyte in bytes (AE2 crafting storage unit).
pub const ONE_MIB: u64 = 1_048_576;

/// Block unit types that can appear inside a Quantum Computer multiblock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UnitKind {
    QuantumUnit,
    QuantumCore,
    Storage128M,
    Storage256M,
    DataEntangler,
    QuantumAccelerator,
    MultiThreader,
    Structure,
}

impl UnitKind {
    /// Block ID under `advanced_ae:`.
    pub fn block_id(self) -> &'static str {
        match self {
            UnitKind::QuantumUnit => "advanced_ae:quantum_unit",
            UnitKind::QuantumCore => "advanced_ae:quantum_core",
            UnitKind::Storage128M => "advanced_ae:quantum_storage_128",
            UnitKind::Storage256M => "advanced_ae:quantum_storage_256",
            UnitKind::DataEntangler => "advanced_ae:data_entangler",
            UnitKind::QuantumAccelerator => "advanced_ae:quantum_accelerator",
            UnitKind::MultiThreader => "advanced_ae:quantum_multi_threader",
            UnitKind::Structure => "advanced_ae:quantum_structure",
        }
    }

    /// Look up a `UnitKind` from a full or short block ID.
    pub fn from_block_id(id: &str) -> Option<Self> {
        let short = id.strip_prefix("advanced_ae:").unwrap_or(id);
        match short {
            "quantum_unit" => Some(UnitKind::QuantumUnit),
            "quantum_core" => Some(UnitKind::QuantumCore),
            "quantum_storage_128" => Some(UnitKind::Storage128M),
            "quantum_storage_256" => Some(UnitKind::Storage256M),
            "data_entangler" => Some(UnitKind::DataEntangler),
            "quantum_accelerator" => Some(UnitKind::QuantumAccelerator),
            "quantum_multi_threader" => Some(UnitKind::MultiThreader),
            "quantum_structure" => Some(UnitKind::Structure),
            _ => None,
        }
    }

    /// Raw storage bytes contributed by this block before Data Entangler scaling.
    pub fn storage_bytes(self) -> u64 {
        match self {
            UnitKind::QuantumCore | UnitKind::Storage256M => 256 * ONE_MIB,
            UnitKind::Storage128M => 128 * ONE_MIB,
            _ => 0,
        }
    }

    /// Co-processor threads contributed by this block before Multi-Threader scaling.
    pub fn accelerator_threads(self, cfg: &AaeConfig) -> u32 {
        match self {
            UnitKind::QuantumAccelerator => cfg.quantum_computer_accelerator_threads,
            _ => 0,
        }
    }

    /// Storage multiplier added by this block (`data_entangler`).
    pub fn storage_multiplier(self, cfg: &AaeConfig) -> u64 {
        match self {
            UnitKind::DataEntangler => u64::from(cfg.quantum_computer_data_entangler_multiplication),
            _ => 0,
        }
    }

    /// Acceleration multiplier added by this block (`quantum_multi_threader`).
    pub fn acceleration_multiplier(self, cfg: &AaeConfig) -> u32 {
        match self {
            UnitKind::MultiThreader => cfg.quantum_computer_multi_threader_multiplication,
            _ => 0,
        }
    }
}

/// Axis-aligned bounding box of a multiblock candidate (inclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bounds {
    pub min: [i32; 3],
    pub max: [i32; 3],
}

impl Bounds {
    pub fn new(min: [i32; 3], max: [i32; 3]) -> Self {
        Self { min, max }
    }

    pub fn dims(&self) -> [i32; 3] {
        [
            self.max[0] - self.min[0] + 1,
            self.max[1] - self.min[1] + 1,
            self.max[2] - self.min[2] + 1,
        ]
    }

    pub fn is_single_block(&self) -> bool {
        self.min == self.max
    }

    pub fn is_shell(&self, pos: [i32; 3]) -> bool {
        pos[0] == self.min[0]
            || pos[0] == self.max[0]
            || pos[1] == self.min[1]
            || pos[1] == self.max[1]
            || pos[2] == self.min[2]
            || pos[2] == self.max[2]
    }

    pub fn volume(&self) -> usize {
        let d = self.dims();
        if d[0] <= 0 || d[1] <= 0 || d[2] <= 0 {
            return 0;
        }
        (d[0] as usize) * (d[1] as usize) * (d[2] as usize)
    }

    /// Matches `AdvCraftingCPUCalculator.checkMultiblockScale`: each axis span <= maxSize - 1.
    pub fn fits_scale(&self, max_size: i32) -> bool {
        let max_span = max_size - 1;
        self.max[0] >= self.min[0]
            && self.max[1] >= self.min[1]
            && self.max[2] >= self.min[2]
            && (self.max[0] - self.min[0]) <= max_span
            && (self.max[1] - self.min[1]) <= max_span
            && (self.max[2] - self.min[2]) <= max_span
    }
}

/// Reasons a Quantum Computer multiblock candidate can fail validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultiblockError {
    ScaleExceeded { max_size: i32, dims: [i32; 3] },
    WrongBlockCount { expected: usize, actual: usize },
    StructureInside { pos: [i32; 3] },
    CoreOnShell { pos: [i32; 3] },
    MultipleCores { pos: [i32; 3] },
    ComponentOnShell { kind: UnitKind, pos: [i32; 3] },
    TooManyDataEntanglers { max: u32 },
    TooManyMultiThreaders { max: u32 },
    MissingCore,
    MissingStorage,
}

/// Aggregated statistics of a formed Quantum Computer cluster.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClusterStats {
    pub raw_storage_bytes: u64,
    pub storage_multiplier: u64,
    pub total_storage_bytes: u64,
    pub raw_threads: u32,
    pub acceleration_multiplier: u32,
    pub total_threads: u32,
    pub core_count: u32,
    pub entangler_count: u32,
    pub multi_threader_count: u32,
    pub accelerator_count: u32,
    pub structure_count: u32,
}

/// Validate a full bounding box of `(pos, kind)` cells against `AdvCraftingCPUCalculator` rules.
pub fn validate_multiblock(
    bounds: Bounds,
    cells: &[([i32; 3], UnitKind)],
    cfg: &AaeConfig,
) -> Result<ClusterStats, MultiblockError> {
    if !bounds.fits_scale(cfg.quantum_computer_max_size) {
        return Err(MultiblockError::ScaleExceeded {
            max_size: cfg.quantum_computer_max_size,
            dims: bounds.dims(),
        });
    }
    let expected = bounds.volume();
    if cells.len() != expected {
        return Err(MultiblockError::WrongBlockCount {
            expected,
            actual: cells.len(),
        });
    }

    // 1x1x1 standalone Quantum Core fast-path.
    if bounds.is_single_block() {
        let (_, kind) = cells[0];
        if kind == UnitKind::QuantumCore {
            return Ok(compute_cluster_stats(cells, cfg));
        }
        return Err(MultiblockError::MissingCore);
    }

    let mut has_core = false;
    let mut has_storage = false;
    let mut entanglers = 0u32;
    let mut threaders = 0u32;

    for &(pos, kind) in cells {
        let shell = bounds.is_shell(pos);
        match kind {
            UnitKind::QuantumCore => {
                if shell {
                    return Err(MultiblockError::CoreOnShell { pos });
                }
                if has_core {
                    return Err(MultiblockError::MultipleCores { pos });
                }
                has_core = true;
            }
            UnitKind::Structure => {
                if !shell {
                    return Err(MultiblockError::StructureInside { pos });
                }
            }
            UnitKind::DataEntangler => {
                if shell {
                    return Err(MultiblockError::ComponentOnShell { kind, pos });
                }
                if entanglers >= cfg.quantum_computer_max_data_entanglers {
                    return Err(MultiblockError::TooManyDataEntanglers {
                        max: cfg.quantum_computer_max_data_entanglers,
                    });
                }
                entanglers += 1;
            }
            UnitKind::MultiThreader => {
                if shell {
                    return Err(MultiblockError::ComponentOnShell { kind, pos });
                }
                if threaders >= cfg.quantum_computer_max_multi_threaders {
                    return Err(MultiblockError::TooManyMultiThreaders {
                        max: cfg.quantum_computer_max_multi_threaders,
                    });
                }
                threaders += 1;
            }
            other => {
                if shell {
                    return Err(MultiblockError::ComponentOnShell { kind: other, pos });
                }
            }
        }
        if kind.storage_bytes() > 0 {
            has_storage = true;
        }
    }

    if !has_core {
        return Err(MultiblockError::MissingCore);
    }
    if !has_storage {
        return Err(MultiblockError::MissingStorage);
    }

    Ok(compute_cluster_stats(cells, cfg))
}

/// Compute aggregate storage and co-processor stats matching `AdvCraftingCPUCluster`.
pub fn compute_cluster_stats(cells: &[([i32; 3], UnitKind)], cfg: &AaeConfig) -> ClusterStats {
    let mut raw_storage_bytes = 0u64;
    let mut storage_multiplier = 0u64;
    let mut raw_threads = 0u32;
    let mut acceleration_multiplier = 0u32;
    let mut core_count = 0u32;
    let mut entangler_count = 0u32;
    let mut multi_threader_count = 0u32;
    let mut accelerator_count = 0u32;
    let mut structure_count = 0u32;

    for &(_, kind) in cells {
        raw_storage_bytes = raw_storage_bytes.saturating_add(kind.storage_bytes());
        storage_multiplier = storage_multiplier.saturating_add(kind.storage_multiplier(cfg));
        raw_threads = raw_threads.saturating_add(kind.accelerator_threads(cfg));
        acceleration_multiplier =
            acceleration_multiplier.saturating_add(kind.acceleration_multiplier(cfg));
        match kind {
            UnitKind::QuantumCore => core_count += 1,
            UnitKind::DataEntangler => entangler_count += 1,
            UnitKind::MultiThreader => multi_threader_count += 1,
            UnitKind::QuantumAccelerator => accelerator_count += 1,
            UnitKind::Structure => structure_count += 1,
            _ => {}
        }
    }

    let total_storage_bytes = if storage_multiplier > 0 {
        raw_storage_bytes.saturating_mul(storage_multiplier)
    } else {
        raw_storage_bytes
    };
    let total_threads = if acceleration_multiplier > 0 {
        raw_threads.saturating_mul(acceleration_multiplier)
    } else {
        raw_threads
    };

    ClusterStats {
        raw_storage_bytes,
        storage_multiplier,
        total_storage_bytes,
        raw_threads,
        acceleration_multiplier,
        total_threads,
        core_count,
        entangler_count,
        multi_threader_count,
        accelerator_count,
        structure_count,
    }
}

/// Evaluate a summarized multiblock specification (used by `/aae qc check`).
#[allow(clippy::too_many_arguments)]
pub fn evaluate_summary(
    w: i32,
    h: i32,
    d: i32,
    accelerators: u32,
    storage_256_units: u32,
    entanglers: u32,
    multi_threaders: u32,
    cfg: &AaeConfig,
) -> Result<ClusterStats, MultiblockError> {
    if w < 1 || h < 1 || d < 1 || w > cfg.quantum_computer_max_size || h > cfg.quantum_computer_max_size || d > cfg.quantum_computer_max_size {
        return Err(MultiblockError::ScaleExceeded {
            max_size: cfg.quantum_computer_max_size,
            dims: [w, h, d],
        });
    }
    if w == 1 && h == 1 && d == 1 {
        let cells = vec![([0, 0, 0], UnitKind::QuantumCore)];
        return Ok(compute_cluster_stats(&cells, cfg));
    }
    if w < 3 || h < 3 || d < 3 {
        return Err(MultiblockError::MissingCore);
    }
    if entanglers > cfg.quantum_computer_max_data_entanglers {
        return Err(MultiblockError::TooManyDataEntanglers {
            max: cfg.quantum_computer_max_data_entanglers,
        });
    }
    if multi_threaders > cfg.quantum_computer_max_multi_threaders {
        return Err(MultiblockError::TooManyMultiThreaders {
            max: cfg.quantum_computer_max_multi_threaders,
        });
    }
    let interior_vol = ((w - 2) as u64) * ((h - 2) as u64) * ((d - 2) as u64);
    let needed_interior = 1 + u64::from(accelerators) + u64::from(storage_256_units) + u64::from(entanglers) + u64::from(multi_threaders);
    if needed_interior > interior_vol {
        return Err(MultiblockError::WrongBlockCount {
            expected: interior_vol as usize,
            actual: needed_interior as usize,
        });
    }

    let shell_count = ((w as u64) * (h as u64) * (d as u64)) - interior_vol;
    let raw_storage_bytes = (1 + u64::from(storage_256_units)) * 256 * ONE_MIB;
    let storage_multiplier = u64::from(entanglers) * u64::from(cfg.quantum_computer_data_entangler_multiplication);
    let total_storage_bytes = if storage_multiplier > 0 {
        raw_storage_bytes.saturating_mul(storage_multiplier)
    } else {
        raw_storage_bytes
    };
    let raw_threads = accelerators.saturating_mul(cfg.quantum_computer_accelerator_threads);
    let acceleration_multiplier = multi_threaders.saturating_mul(cfg.quantum_computer_multi_threader_multiplication);
    let total_threads = if acceleration_multiplier > 0 {
        raw_threads.saturating_mul(acceleration_multiplier)
    } else {
        raw_threads
    };

    Ok(ClusterStats {
        raw_storage_bytes,
        storage_multiplier,
        total_storage_bytes,
        raw_threads,
        acceleration_multiplier,
        total_threads,
        core_count: 1,
        entangler_count: entanglers,
        multi_threader_count: multi_threaders,
        accelerator_count: accelerators,
        structure_count: shell_count as u32,
    })
}

/// Format bytes concisely as MiB / GiB.
pub fn format_storage(bytes: u64) -> String {
    let mib = bytes / ONE_MIB;
    if mib >= 1024 && mib.is_multiple_of(1024) {
        format!("{} GiB", mib / 1024)
    } else {
        format!("{mib} MiB")
    }
}
