//! Pure-Rust Aether floating-island worldgen math and Aether time / eternal day state.
//! Zero Horizon types — fully deterministic from `(seed, x, y, z)`.

use std::collections::BTreeSet;

pub const MIN_Y: i32 = 0;
pub const HEIGHT: i32 = 256;
pub const LOGICAL_HEIGHT: i32 = 256;

/// The four Aether biomes from `data/aether/dimension/the_aether.json`.
pub const BIOMES: &[&str] = &[
    "aether:skyroot_meadow",
    "aether:skyroot_grove",
    "aether:skyroot_forest",
    "aether:skyroot_woodland",
];

/// Splitmix64-based deterministic hash for worldgen.
pub fn hash3(seed: i64, x: i32, y: i32, z: i32) -> u64 {
    let mut h = (seed as u64)
        .wrapping_add((x as i64 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
        .wrapping_add((y as i64 as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9))
        .wrapping_add((z as i64 as u64).wrapping_mul(0x94D0_49BB_1331_11EB));
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    h ^ (h >> 31)
}

fn hash_unit(seed: i64, x: i32, y: i32, z: i32) -> f64 {
    (hash3(seed, x, y, z) >> 11) as f64 / ((1u64 << 53) as f64)
}

fn fade(t: f64) -> f64 {
    t * t * (3.0 - 2.0 * t)
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// Smooth 2D value noise in `[0.0, 1.0]`.
pub fn value_noise_2d(seed: i64, x: f64, z: f64, scale: f64) -> f64 {
    let sx = x / scale;
    let sz = z / scale;
    let ix = sx.floor() as i32;
    let iz = sz.floor() as i32;
    let fx = fade(sx - f64::from(ix));
    let fz = fade(sz - f64::from(iz));

    let v00 = hash_unit(seed, ix, 0, iz);
    let v10 = hash_unit(seed, ix + 1, 0, iz);
    let v01 = hash_unit(seed, ix, 0, iz + 1);
    let v11 = hash_unit(seed, ix + 1, 0, iz + 1);
    lerp(lerp(v00, v10, fx), lerp(v01, v11, fx), fz)
}

/// Select one of the four Aether biomes deterministically.
pub fn biome_at(seed: i64, x: i32, z: i32) -> &'static str {
    let temp = value_noise_2d(seed ^ 0x1111, f64::from(x), f64::from(z), 256.0);
    let hum = value_noise_2d(seed ^ 0x2222, f64::from(x), f64::from(z), 256.0);
    if temp < 0.35 {
        "aether:skyroot_meadow"
    } else if hum < 0.42 {
        "aether:skyroot_grove"
    } else if hum < 0.72 {
        "aether:skyroot_forest"
    } else {
        "aether:skyroot_woodland"
    }
}

/// Column profile for a floating island at `(x, z)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IslandColumn {
    /// Bottom Y of the floating island (inclusive), if present.
    pub bottom_y: i32,
    /// Top Y of the floating island (inclusive), if present.
    pub top_y: i32,
    /// Whether this column has a Quicksoil lip along the outer rim.
    pub quicksoil_rim: bool,
}

/// Compute whether `(x, z)` lies on a floating Aether island and its vertical span.
pub fn island_column(seed: i64, x: i32, z: i32) -> Option<IslandColumn> {
    // Broad island mask + detail noise, guaranteeing a central spawn island around (0, 0).
    let macro_n = value_noise_2d(seed, f64::from(x), f64::from(z), 96.0);
    let detail_n = value_noise_2d(seed ^ 0x5A5A, f64::from(x), f64::from(z), 28.0);
    let dist_origin = ((x as f64).hypot(z as f64) / 56.0).clamp(0.0, 1.0);
    let spawn_boost = (1.0 - dist_origin) * 0.55;
    let density = (macro_n * 0.72 + detail_n * 0.28) + spawn_boost;

    if density < 0.46 {
        return None;
    }
    let normalized = ((density - 0.46) / 0.54).clamp(0.0, 1.0);
    let base_elev = 88.0 + (value_noise_2d(seed ^ 0x9999, f64::from(x), f64::from(z), 120.0) - 0.5) * 32.0;
    let thickness = (6.0 + normalized * 34.0) as i32;
    let top_y = (base_elev + normalized * 20.0).round() as i32;
    let top_y = top_y.clamp(40, 200);
    let bottom_y = (top_y - thickness).max(16);

    Some(IslandColumn {
        bottom_y,
        top_y,
        quicksoil_rim: normalized < 0.16 && top_y <= 104,
    })
}

/// Pick the terrain block id for an island cell `(x, y, z)`.
pub fn island_block(seed: i64, col: IslandColumn, x: i32, y: i32, z: i32) -> &'static str {
    if y == col.top_y {
        if col.quicksoil_rim {
            return "aether:quicksoil";
        }
        return "aether:aether_grass_block";
    }
    let depth = col.top_y - y;
    if depth <= 3 {
        if col.quicksoil_rim && depth == 1 {
            return "aether:quicksoil";
        }
        return "aether:aether_dirt";
    }
    // Deterministic ore distribution inside holystone.
    let roll = hash3(seed ^ 0x0FE0, x, y, z) % 1000;
    if roll < 18 {
        "aether:ambrosium_ore"
    } else if roll < 27 {
        "aether:zanite_ore"
    } else if roll < 31 && y < 110 {
        "aether:gravitite_ore"
    } else if roll < 38 && y > col.bottom_y + 2 {
        "aether:icestone"
    } else {
        "aether:holystone"
    }
}

/// Optional aercloud block at `(x, y, z)` in sky strata.
pub fn aercloud_block(seed: i64, x: i32, y: i32, z: i32) -> Option<&'static str> {
    if (56..=60).contains(&y) {
        let n = value_noise_2d(seed ^ 0xC10D, f64::from(x), f64::from(z), 24.0);
        if n > 0.72 && (y - 58).abs() <= ((n - 0.72) * 8.0) as i32 {
            return Some("aether:cold_aercloud");
        }
    }
    if (142..=144).contains(&y) {
        let n = value_noise_2d(seed ^ 0xB10E, f64::from(x), f64::from(z), 36.0);
        if n > 0.80 && y == 143 {
            return Some("aether:blue_aercloud");
        }
    }
    if (184..=186).contains(&y) {
        let n = value_noise_2d(seed ^ 0x601D, f64::from(x), f64::from(z), 48.0);
        if n > 0.86 && y == 185 {
            return Some("aether:golden_aercloud");
        }
    }
    None
}

/// Whether a tree should root at `(x, z)` on top of `col` (keeps clear of chunk edges for clean local placement).
pub fn tree_at(seed: i64, col: IslandColumn, x: i32, z: i32) -> Option<TreeKind> {
    if col.quicksoil_rim {
        return None;
    }
    let lx = x.rem_euclid(16);
    let lz = z.rem_euclid(16);
    if !(2..=13).contains(&lx) || !(2..=13).contains(&lz) {
        return None;
    }
    let biome = biome_at(seed, x, z);
    let chance = match biome {
        "aether:skyroot_woodland" => 12,
        "aether:skyroot_forest" => 8,
        "aether:skyroot_grove" => 5,
        _ => 3,
    };
    let h = hash3(seed ^ 0x77EE, x, col.top_y, z) % 1000;
    if h >= chance {
        return None;
    }
    if hash3(seed ^ 0x60AD, x, col.top_y, z) % 12 == 0 {
        Some(TreeKind::GoldenOak)
    } else {
        Some(TreeKind::Skyroot)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TreeKind {
    Skyroot,
    GoldenOak,
}

/// Aether eternal-day & Sun Altar whitelist state.
#[derive(Clone, Debug)]
pub struct AetherTimeState {
    pub day_time: i64,
    pub eternal_day: bool,
    pub sun_altar_whitelist_enabled: bool,
    pub whitelist: BTreeSet<String>,
}

impl Default for AetherTimeState {
    fn default() -> Self {
        Self {
            day_time: 6000, // Noon by default in The Aether (eternal day until Sun Spirit defeated)
            eternal_day: true,
            sun_altar_whitelist_enabled: false,
            whitelist: BTreeSet::new(),
        }
    }
}

impl AetherTimeState {
    pub fn tick(&mut self) {
        if !self.eternal_day {
            self.day_time = (self.day_time + 1).rem_euclid(24000);
        }
    }

    pub fn set_time(&mut self, ticks: i64) {
        self.day_time = ticks.rem_euclid(24000);
    }

    pub fn add_time(&mut self, delta: i64) {
        self.day_time = (self.day_time + delta).rem_euclid(24000);
    }

    pub fn daytime(&self) -> i64 {
        self.day_time.rem_euclid(24000)
    }

    pub fn day_count(&self) -> i64 {
        self.day_time.div_euclid(24000)
    }

    pub fn can_use_sun_altar(&self, player_name: &str, is_op: bool) -> bool {
        if self.eternal_day {
            return false;
        }
        if !self.sun_altar_whitelist_enabled || is_op {
            return true;
        }
        self.whitelist.contains(&player_name.to_ascii_lowercase())
    }

    pub fn add_whitelist(&mut self, name: &str) -> bool {
        self.whitelist.insert(name.to_ascii_lowercase())
    }

    pub fn remove_whitelist(&mut self, name: &str) -> bool {
        self.whitelist.remove(&name.to_ascii_lowercase())
    }
}
