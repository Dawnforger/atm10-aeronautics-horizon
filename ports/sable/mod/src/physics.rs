//! Pure-Rust deterministic 3D rigid-body physics engine for Sable (`sable`).
//!
//! Zero Horizon types; unit-tested standalone in `tests/logic`. Uses `BTreeMap` everywhere
//! so iteration order and simulation results are fully deterministic.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::rules::{
    self, BlockPhysicsProps, DimensionPhysics, ForceGroup, SableConfig, SubLevelSelector,
};

/// 3D vector in double precision.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0, z: 0.0 };
    pub const UNIT_Y: Self = Self { x: 0.0, y: 1.0, z: 0.0 };

    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub const fn from_array(a: [f64; 3]) -> Self {
        Self { x: a[0], y: a[1], z: a[2] }
    }

    pub const fn to_array(self) -> [f64; 3] {
        [self.x, self.y, self.z]
    }

    pub const fn to_f32_array(self) -> [f32; 3] {
        [self.x as f32, self.y as f32, self.z as f32]
    }

    pub fn add(self, o: Self) -> Self {
        Self::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Self) -> Self {
        Self::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, s: f64) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    pub fn dot(self, o: Self) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Self) -> Self {
        Self::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn length_sq(self) -> f64 {
        self.dot(self)
    }

    pub fn length(self) -> f64 {
        self.length_sq().sqrt()
    }

    pub fn normalized(self) -> Self {
        let len = self.length();
        if len > 1e-12 {
            self.scale(1.0 / len)
        } else {
            Self::ZERO
        }
    }

    pub fn distance(self, o: Self) -> f64 {
        self.sub(o).length()
    }

    pub fn distance_sq(self, o: Self) -> f64 {
        self.sub(o).length_sq()
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.z.is_finite()
    }

    pub fn clamp_length(self, max_len: f64) -> Self {
        let len = self.length();
        if len > max_len && len > 1e-12 {
            self.scale(max_len / len)
        } else {
            self
        }
    }
}

/// Unit quaternion `[x, y, z, w]`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Default for Quat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl Quat {
    pub const IDENTITY: Self = Self { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    pub const fn new(x: f64, y: f64, z: f64, w: f64) -> Self {
        Self { x, y, z, w }
    }

    pub const fn to_f32_array(self) -> [f32; 4] {
        [self.x as f32, self.y as f32, self.z as f32, self.w as f32]
    }

    pub const fn to_array(self) -> [f64; 4] {
        [self.x, self.y, self.z, self.w]
    }

    pub fn from_axis_angle(axis: Vec3, angle_rad: f64) -> Self {
        let n = axis.normalized();
        if n.length_sq() < 1e-12 || !angle_rad.is_finite() {
            return Self::IDENTITY;
        }
        let half = angle_rad * 0.5;
        let (s, c) = half.sin_cos();
        Self::new(n.x * s, n.y * s, n.z * s, c).normalized()
    }

    /// Creates a quaternion from Euler angles `(pitch_x, yaw_y, roll_z)` in degrees.
    pub fn from_euler_deg(euler_deg: Vec3) -> Self {
        let rx = euler_deg.x.to_radians();
        let ry = euler_deg.y.to_radians();
        let rz = euler_deg.z.to_radians();
        let qy = Self::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), ry);
        let qx = Self::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), rx);
        let qz = Self::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), rz);
        qy.mul(qx).mul(qz).normalized()
    }

    pub fn normalized(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if len > 1e-12 && len.is_finite() {
            Self::new(self.x / len, self.y / len, self.z / len, self.w / len)
        } else {
            Self::IDENTITY
        }
    }

    pub fn conjugate(self) -> Self {
        Self::new(-self.x, -self.y, -self.z, self.w)
    }

    pub fn mul(self, r: Self) -> Self {
        Self::new(
            self.w * r.x + self.x * r.w + self.y * r.z - self.z * r.y,
            self.w * r.y - self.x * r.z + self.y * r.w + self.z * r.x,
            self.w * r.z + self.x * r.y - self.y * r.x + self.z * r.w,
            self.w * r.w - self.x * r.x - self.y * r.y - self.z * r.z,
        )
    }

    pub fn rotate_vec(self, v: Vec3) -> Vec3 {
        let qv = Vec3::new(self.x, self.y, self.z);
        let t = qv.cross(v).scale(2.0);
        v.add(t.scale(self.w)).add(qv.cross(t))
    }

    /// Integrates world-space angular velocity `omega` (rad/s) over `dt` seconds.
    pub fn integrate(self, omega: Vec3, dt: f64) -> Self {
        if omega.length_sq() < 1e-18 || dt == 0.0 {
            return self;
        }
        let dq = Self::new(omega.x, omega.y, omega.z, 0.0).mul(self);
        Self::new(
            self.x + 0.5 * dt * dq.x,
            self.y + 0.5 * dt * dq.y,
            self.z + 0.5 * dt * dq.z,
            self.w + 0.5 * dt * dq.w,
        )
        .normalized()
    }
}

/// 3x3 symmetric matrix stored in row-major order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mat3 {
    pub m: [[f64; 3]; 3],
}

impl Mat3 {
    pub const ZERO: Self = Self { m: [[0.0; 3]; 3] };

    pub fn diagonal(x: f64, y: f64, z: f64) -> Self {
        Self {
            m: [[x, 0.0, 0.0], [0.0, y, 0.0], [0.0, 0.0, z]],
        }
    }

    pub fn from_quat(q: Quat) -> Self {
        let x = q.rotate_vec(Vec3::new(1.0, 0.0, 0.0));
        let y = q.rotate_vec(Vec3::new(0.0, 1.0, 0.0));
        let z = q.rotate_vec(Vec3::new(0.0, 0.0, 1.0));
        Self {
            m: [[x.x, y.x, z.x], [x.y, y.y, z.y], [x.z, y.z, z.z]],
        }
    }

    pub fn transpose(self) -> Self {
        let m = self.m;
        Self {
            m: [
                [m[0][0], m[1][0], m[2][0]],
                [m[0][1], m[1][1], m[2][1]],
                [m[0][2], m[1][2], m[2][2]],
            ],
        }
    }

    pub fn mul_mat(self, o: Self) -> Self {
        let mut out = [[0.0; 3]; 3];
        for r in 0..3 {
            for c in 0..3 {
                out[r][c] = self.m[r][0] * o.m[0][c]
                    + self.m[r][1] * o.m[1][c]
                    + self.m[r][2] * o.m[2][c];
            }
        }
        Self { m: out }
    }

    pub fn mul_vec(self, v: Vec3) -> Vec3 {
        Vec3::new(
            self.m[0][0] * v.x + self.m[0][1] * v.y + self.m[0][2] * v.z,
            self.m[1][0] * v.x + self.m[1][1] * v.y + self.m[1][2] * v.z,
            self.m[2][0] * v.x + self.m[2][1] * v.y + self.m[2][2] * v.z,
        )
    }

    pub fn inverse(self) -> Option<Self> {
        let m = self.m;
        let c00 = m[1][1] * m[2][2] - m[1][2] * m[2][1];
        let c01 = m[1][2] * m[2][0] - m[1][0] * m[2][2];
        let c02 = m[1][0] * m[2][1] - m[1][1] * m[2][0];
        let det = m[0][0] * c00 + m[0][1] * c01 + m[0][2] * c02;
        if det.abs() < 1e-12 || !det.is_finite() {
            return None;
        }
        let inv = 1.0 / det;
        Some(Self {
            m: [
                [c00 * inv, (m[0][2] * m[2][1] - m[0][1] * m[2][2]) * inv, (m[0][1] * m[1][2] - m[0][2] * m[1][1]) * inv],
                [c01 * inv, (m[0][0] * m[2][2] - m[0][2] * m[2][0]) * inv, (m[0][2] * m[1][0] - m[0][0] * m[1][2]) * inv],
                [c02 * inv, (m[0][1] * m[2][0] - m[0][0] * m[2][1]) * inv, (m[0][0] * m[1][1] - m[0][1] * m[1][0]) * inv],
            ],
        })
    }
}

/// Axis-aligned bounding box in double precision.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds3d {
    pub min: Vec3,
    pub max: Vec3,
}

impl Bounds3d {
    pub fn size(self) -> Vec3 {
        self.max.sub(self.min)
    }

    pub fn volume(self) -> f64 {
        let s = self.size();
        (s.x.max(0.0)) * (s.y.max(0.0)) * (s.z.max(0.0))
    }
}

/// Rigid-body mass, center of mass, and inertia tensor (mirrors Sable `MassData`).
#[derive(Clone, Debug, PartialEq)]
pub struct MassData {
    pub mass: f64,
    pub inv_mass: f64,
    pub center_of_mass: Vec3,
    pub inertia: Mat3,
    pub inv_inertia: Mat3,
}

impl MassData {
    pub fn is_invalid(&self) -> bool {
        !self.mass.is_finite() || self.mass <= 0.0 || !self.inv_mass.is_finite()
    }

    /// Transforms the local inverse inertia tensor into world space (`R * I^-1 * R^T`).
    pub fn world_inv_inertia(&self, orientation: Quat) -> Mat3 {
        if self.is_invalid() {
            return Mat3::ZERO;
        }
        let r = Mat3::from_quat(orientation);
        r.mul_mat(self.inv_inertia).mul_mat(r.transpose())
    }
}

/// A single block stored inside a sub-level's local voxel grid.
#[derive(Clone, Debug, PartialEq)]
pub struct SubLevelBlock {
    pub block_id: String,
    pub state_spec: String,
    pub props: BlockPhysicsProps,
}

impl SubLevelBlock {
    pub fn new(state_spec: impl Into<String>) -> Self {
        let spec = state_spec.into();
        let (norm_id, props_vec) = rules::parse_block_state_spec(&spec);
        let props = rules::lookup_block_props(&norm_id, &props_vec);
        let canonical_spec = if spec.contains(':') {
            spec
        } else {
            format!("minecraft:{spec}")
        };
        Self {
            block_id: norm_id,
            state_spec: canonical_spec,
            props,
        }
    }
}

/// Computes exact `MassData` from a voxel map using unit-cube self-inertia + parallel-axis theorem.
pub fn compute_mass_data(blocks: &BTreeMap<[i32; 3], SubLevelBlock>) -> MassData {
    if blocks.is_empty() {
        return MassData {
            mass: 0.0,
            inv_mass: 0.0,
            center_of_mass: Vec3::ZERO,
            inertia: Mat3::ZERO,
            inv_inertia: Mat3::ZERO,
        };
    }

    let mut total_mass = 0.0;
    let mut weighted_pos = Vec3::ZERO;
    for (&pos, blk) in blocks {
        let m = blk.props.mass.max(0.0);
        if m > 0.0 {
            let center = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
            weighted_pos = weighted_pos.add(center.scale(m));
            total_mass += m;
        }
    }

    if total_mass <= 1e-12 {
        return MassData {
            mass: 0.0,
            inv_mass: 0.0,
            center_of_mass: Vec3::ZERO,
            inertia: Mat3::ZERO,
            inv_inertia: Mat3::ZERO,
        };
    }

    let com = weighted_pos.scale(1.0 / total_mass);
    let mut ixx = 0.0;
    let mut iyy = 0.0;
    let mut izz = 0.0;
    let mut ixy = 0.0;
    let mut ixz = 0.0;
    let mut iyz = 0.0;

    for (&pos, blk) in blocks {
        let m = blk.props.mass.max(0.0);
        if m <= 0.0 {
            continue;
        }
        let center = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        let r = center.sub(com);
        let (sx, sy, sz) = match blk.props.inertia_override {
            Some(ov) => (ov[0], ov[1], ov[2]),
            None => {
                // Solid unit cube self-inertia around its center is m / 6 on each axis
                let self_i = m / 6.0;
                (self_i, self_i, self_i)
            }
        };
        ixx += sx + m * (r.y * r.y + r.z * r.z);
        iyy += sy + m * (r.x * r.x + r.z * r.z);
        izz += sz + m * (r.x * r.x + r.y * r.y);
        ixy -= m * r.x * r.y;
        ixz -= m * r.x * r.z;
        iyz -= m * r.y * r.z;
    }

    let inertia = Mat3 {
        m: [[ixx, ixy, ixz], [ixy, iyy, iyz], [ixz, iyz, izz]],
    };
    let inv_inertia = inertia.inverse().unwrap_or_else(|| {
        Mat3::diagonal(
            if ixx > 1e-12 { 1.0 / ixx } else { 0.0 },
            if iyy > 1e-12 { 1.0 / iyy } else { 0.0 },
            if izz > 1e-12 { 1.0 / izz } else { 0.0 },
        )
    });

    MassData {
        mass: total_mass,
        inv_mass: 1.0 / total_mass,
        center_of_mass: com,
        inertia,
        inv_inertia,
    }
}

/// Kind of physical joint constraint (matching Sable's constraint configurations).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum JointKind {
    Fixed,
    Free,
    Generic,
    Rotary { axis1: Vec3, axis2: Vec3 },
}

/// Joint constraint linking two sub-levels (or anchoring one sub-level to the static world).
#[derive(Clone, Debug, PartialEq)]
pub struct Joint {
    pub id: u64,
    pub body1: u64,
    pub body2: Option<u64>,
    pub pos1: Vec3,
    pub pos2: Vec3,
    pub kind: JointKind,
}

/// A moving voxel structure with rigid-body physics state.
#[derive(Clone, Debug, PartialEq)]
pub struct SubLevel {
    pub id: u64,
    pub name: Option<String>,
    pub dimension: String,
    pub blocks: BTreeMap<[i32; 3], SubLevelBlock>,
    pub position: Vec3,
    pub orientation: Quat,
    pub linear_velocity: Vec3,
    pub angular_velocity: Vec3,
    pub mass_data: MassData,
    pub average_restitution: f64,
    pub average_friction: f64,
    pub floating_lift_force: f64,
    pub floating_material: Option<&'static str>,
    pub total_volume: f64,
    pub floor_y: Option<f64>,
    pub forceloaded: bool,
    pub static_body: bool,
    pub age_ticks: u64,
    pub force_totals: Vec<(ForceGroup, Vec3, Vec3)>,
}

impl SubLevel {
    /// Builds a new sub-level from local voxel coordinates and computes its mass properties.
    pub fn new(
        id: u64,
        dimension: impl Into<String>,
        position: Vec3,
        blocks: BTreeMap<[i32; 3], SubLevelBlock>,
    ) -> Self {
        let mut sl = Self {
            id,
            name: None,
            dimension: dimension.into(),
            blocks,
            position,
            orientation: Quat::IDENTITY,
            linear_velocity: Vec3::ZERO,
            angular_velocity: Vec3::ZERO,
            mass_data: compute_mass_data(&BTreeMap::new()),
            average_restitution: 0.0,
            average_friction: 0.5,
            floating_lift_force: 0.0,
            floating_material: None,
            total_volume: 0.0,
            floor_y: None,
            forceloaded: false,
            static_body: false,
            age_ticks: 0,
            force_totals: Vec::new(),
        };
        sl.recompute_properties();
        sl
    }

    /// Recomputes mass, inertia, restitution, friction, volume, and buoyancy from `self.blocks`.
    pub fn recompute_properties(&mut self) {
        self.mass_data = compute_mass_data(&self.blocks);
        if self.blocks.is_empty() {
            self.average_restitution = 0.0;
            self.average_friction = 0.5;
            self.floating_lift_force = 0.0;
            self.floating_material = None;
            self.total_volume = 0.0;
            return;
        }
        let n = self.blocks.len() as f64;
        let mut rest_sum = 0.0;
        let mut fric_sum = 0.0;
        let mut vol_sum = 0.0;
        let mut lift_sum = 0.0;
        let mut float_mat: Option<&'static str> = None;

        for blk in self.blocks.values() {
            rest_sum += blk.props.restitution;
            fric_sum += blk.props.friction;
            vol_sum += blk.props.volume;
            if let Some(mat_id) = blk.props.floating_material
                && let Some(mat) = rules::lookup_floating_material(mat_id)
            {
                lift_sum += mat.lift_strength * blk.props.floating_scale;
                float_mat = Some(mat.id);
            }
        }
        self.average_restitution = rest_sum / n;
        self.average_friction = fric_sum / n;
        self.total_volume = vol_sum;
        self.floating_lift_force = lift_sum;
        self.floating_material = float_mat;
        self.static_body = self.mass_data.is_invalid();
    }

    /// Transforms a local block coordinate into world space.
    pub fn local_to_world(&self, local: Vec3) -> Vec3 {
        let rel = local.sub(self.mass_data.center_of_mass);
        self.position.add(self.orientation.rotate_vec(rel))
    }

    /// Returns the world-space chunk coordinate containing this sub-level's center.
    pub fn holding_chunk(&self) -> [i32; 2] {
        rules::chunk_of_pos(self.position.x, self.position.z)
    }

    /// Computes the local-space integer bounds `(min, max)` covering all voxels.
    pub fn local_bounds(&self) -> Option<([i32; 3], [i32; 3])> {
        let mut iter = self.blocks.keys();
        let first = *iter.next()?;
        let (mut min, mut max) = (first, first);
        for &p in iter {
            for i in 0..3 {
                min[i] = min[i].min(p[i]);
                max[i] = max[i].max(p[i]);
            }
        }
        Some((min, max))
    }

    /// Computes the rotated world-space axis-aligned bounding box.
    pub fn world_bounds(&self) -> Bounds3d {
        let Some((lmin, lmax)) = self.local_bounds() else {
            return Bounds3d { min: self.position, max: self.position };
        };
        let corners = [
            Vec3::new(lmin[0] as f64, lmin[1] as f64, lmin[2] as f64),
            Vec3::new(lmax[0] as f64 + 1.0, lmin[1] as f64, lmin[2] as f64),
            Vec3::new(lmin[0] as f64, lmax[1] as f64 + 1.0, lmin[2] as f64),
            Vec3::new(lmax[0] as f64 + 1.0, lmax[1] as f64 + 1.0, lmin[2] as f64),
            Vec3::new(lmin[0] as f64, lmin[1] as f64, lmax[2] as f64 + 1.0),
            Vec3::new(lmax[0] as f64 + 1.0, lmin[1] as f64, lmax[2] as f64 + 1.0),
            Vec3::new(lmin[0] as f64, lmax[1] as f64 + 1.0, lmax[2] as f64 + 1.0),
            Vec3::new(lmax[0] as f64 + 1.0, lmax[1] as f64 + 1.0, lmax[2] as f64 + 1.0),
        ];
        let mut wmin = self.local_to_world(corners[0]);
        let mut wmax = wmin;
        for c in &corners[1..] {
            let wc = self.local_to_world(*c);
            wmin = Vec3::new(wmin.x.min(wc.x), wmin.y.min(wc.y), wmin.z.min(wc.z));
            wmax = Vec3::new(wmax.x.max(wc.x), wmax.y.max(wc.y), wmax.z.max(wc.z));
        }
        Bounds3d { min: wmin, max: wmax }
    }

    /// Applies a linear impulse (global or body-local frame).
    pub fn apply_linear_impulse(&mut self, impulse: Vec3, local: bool) {
        if self.static_body || self.mass_data.is_invalid() {
            return;
        }
        let world_imp = if local {
            self.orientation.rotate_vec(impulse)
        } else {
            impulse
        };
        self.linear_velocity = self
            .linear_velocity
            .add(world_imp.scale(self.mass_data.inv_mass));
    }

    /// Applies an angular impulse (global or body-local frame).
    pub fn apply_angular_impulse(&mut self, impulse: Vec3, local: bool) {
        if self.static_body || self.mass_data.is_invalid() {
            return;
        }
        let world_imp = if local {
            self.orientation.rotate_vec(impulse)
        } else {
            impulse
        };
        let inv_i = self.mass_data.world_inv_inertia(self.orientation);
        self.angular_velocity = self.angular_velocity.add(inv_i.mul_vec(world_imp));
    }

    /// Splits the sub-level's voxel map into 6-neighbor connected components.
    pub fn connected_components(&self) -> Vec<BTreeMap<[i32; 3], SubLevelBlock>> {
        let mut visited = BTreeSet::new();
        let mut comps = Vec::new();
        const DIRS: [[i32; 3]; 6] = [
            [1, 0, 0],
            [-1, 0, 0],
            [0, 1, 0],
            [0, -1, 0],
            [0, 0, 1],
            [0, 0, -1],
        ];
        for &start in self.blocks.keys() {
            if !visited.insert(start) {
                continue;
            }
            let mut q = VecDeque::new();
            let mut comp = BTreeMap::new();
            q.push_back(start);
            while let Some(pos) = q.pop_front() {
                if let Some(blk) = self.blocks.get(&pos) {
                    comp.insert(pos, blk.clone());
                }
                for d in DIRS {
                    let nb = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
                    if self.blocks.contains_key(&nb) && visited.insert(nb) {
                        q.push_back(nb);
                    }
                }
            }
            comps.push(comp);
        }
        comps
    }

    /// Returns a readable multi-line info summary (matching Sable's info command output).
    pub fn format_info(&self) -> String {
        let label = self.name.as_deref().unwrap_or("<unnamed>");
        let bounds = self.world_bounds().size();
        format!(
            "Sub-level #{id} ({label}) [{dim}] ({blocks} blocks)\n  Position: {px:.2} {py:.2} {pz:.2}\n  Orientation: {ox:.2} {oy:.2} {oz:.2} {ow:.2}\n  Linear Velocity: {vx:.2} {vy:.2} {vz:.2}\n  Angular Velocity: {ax:.2} {ay:.2} {az:.2}\n  Mass: {mass:.2} | World Bounds: {bx:.2} x {by:.2} x {bz:.2}",
            id = self.id,
            dim = self.dimension,
            blocks = self.blocks.len(),
            px = self.position.x,
            py = self.position.y,
            pz = self.position.z,
            ox = self.orientation.x,
            oy = self.orientation.y,
            oz = self.orientation.z,
            ow = self.orientation.w,
            vx = self.linear_velocity.x,
            vy = self.linear_velocity.y,
            vz = self.linear_velocity.z,
            ax = self.angular_velocity.x,
            ay = self.angular_velocity.y,
            az = self.angular_velocity.z,
            mass = self.mass_data.mass,
            bx = bounds.x,
            by = bounds.y,
            bz = bounds.z,
        )
    }
}

/// Deterministic container for all active sub-levels, joints, and physics configuration.
#[derive(Clone, Debug)]
pub struct SubLevelWorld {
    pub config: SableConfig,
    pub dimension_physics: BTreeMap<String, DimensionPhysics>,
    pub sub_levels: BTreeMap<u64, SubLevel>,
    pub joints: BTreeMap<u64, Joint>,
    pub paused: bool,
    pub tick_count: u64,
    next_id: u64,
    next_joint_id: u64,
}

impl Default for SubLevelWorld {
    fn default() -> Self {
        Self::new()
    }
}

impl SubLevelWorld {
    pub fn new() -> Self {
        Self {
            config: SableConfig::default(),
            dimension_physics: BTreeMap::new(),
            sub_levels: BTreeMap::new(),
            joints: BTreeMap::new(),
            paused: false,
            tick_count: 0,
            next_id: 1,
            next_joint_id: 1,
        }
    }

    /// Returns the dimension physics profile (creating Sable's default if absent).
    pub fn physics_for(&self, dimension: &str) -> DimensionPhysics {
        self.dimension_physics
            .get(dimension)
            .cloned()
            .unwrap_or_else(|| DimensionPhysics::default_for(dimension))
    }

    /// Inserts a newly assembled sub-level and returns its assigned id.
    pub fn insert_sub_level(
        &mut self,
        dimension: impl Into<String>,
        position: Vec3,
        blocks: BTreeMap<[i32; 3], SubLevelBlock>,
    ) -> u64 {
        let id = self.next_id;
        self.next_id += 1;
        let sl = SubLevel::new(id, dimension, position, blocks);
        self.sub_levels.insert(id, sl);
        id
    }

    /// Removes a sub-level and any joints attached to it.
    pub fn remove_sub_level(&mut self, id: u64) -> Option<SubLevel> {
        let removed = self.sub_levels.remove(&id)?;
        self.joints
            .retain(|_, j| j.body1 != id && j.body2 != Some(id));
        Some(removed)
    }

    /// Adds a joint linking two sub-levels (or `body2 = None` for static world anchor).
    pub fn add_joint(
        &mut self,
        body1: u64,
        body2: Option<u64>,
        pos1: Vec3,
        pos2: Vec3,
        kind: JointKind,
    ) -> Result<u64, String> {
        if !self.sub_levels.contains_key(&body1) {
            return Err(format!("Sub-level #{body1} not found"));
        }
        if let Some(b2) = body2 {
            if b2 == body1 {
                return Err("Cannot joint a sub-level to itself".to_owned());
            }
            if !self.sub_levels.contains_key(&b2) {
                return Err(format!("Sub-level #{b2} not found"));
            }
        }
        let id = self.next_joint_id;
        self.next_joint_id += 1;
        self.joints.insert(
            id,
            Joint {
                id,
                body1,
                body2,
                pos1,
                pos2,
                kind,
            },
        );
        Ok(id)
    }

    /// Resolves a selector token against all sub-levels (optionally filtered near `origin`).
    pub fn resolve_selector(&self, raw: &str, origin: Vec3) -> Vec<u64> {
        let Some(sel) = SubLevelSelector::parse(raw) else {
            return Vec::new();
        };
        match sel {
            SubLevelSelector::All => self.sub_levels.keys().copied().collect(),
            SubLevelSelector::Latest => self.sub_levels.keys().next_back().copied().into_iter().collect(),
            SubLevelSelector::Nearest => self
                .sub_levels
                .values()
                .min_by(|a, b| {
                    a.position
                        .distance_sq(origin)
                        .total_cmp(&b.position.distance_sq(origin))
                })
                .map(|s| vec![s.id])
                .unwrap_or_default(),
            SubLevelSelector::Random => {
                let ids: Vec<u64> = self.sub_levels.keys().copied().collect();
                rules::deterministic_index(self.tick_count.wrapping_add(ids.len() as u64), ids.len())
                    .map(|idx| vec![ids[idx]])
                    .unwrap_or_default()
            }
            SubLevelSelector::Id(id) => {
                if self.sub_levels.contains_key(&id) {
                    vec![id]
                } else {
                    Vec::new()
                }
            }
            SubLevelSelector::Name(name) => self
                .sub_levels
                .values()
                .filter(|s| s.name.as_deref() == Some(name.as_str()))
                .map(|s| s.id)
                .collect(),
        }
    }

    /// Removes empty sub-levels and returns how many were pruned.
    pub fn prune_empty(&mut self) -> usize {
        let empty: Vec<u64> = self
            .sub_levels
            .values()
            .filter(|s| s.blocks.is_empty())
            .map(|s| s.id)
            .collect();
        for id in &empty {
            self.remove_sub_level(*id);
        }
        empty.len()
    }

    /// Clones an existing sub-level offset slightly in +Y so the copy doesn't overlap.
    pub fn clone_sub_level(&mut self, id: u64, offset: Vec3) -> Option<u64> {
        let src = self.sub_levels.get(&id)?.clone();
        let new_id = self.insert_sub_level(src.dimension, src.position.add(offset), src.blocks);
        if let Some(dst) = self.sub_levels.get_mut(&new_id) {
            dst.orientation = src.orientation;
            dst.floor_y = src.floor_y;
            dst.name = src.name.map(|n| format!("{n}_clone"));
        }
        Some(new_id)
    }

    /// Shatters a sub-level into connected components, or into single-block bodies if it has
    /// only one connected component with >1 block.
    pub fn shatter_sub_level(&mut self, id: u64) -> Result<Vec<u64>, String> {
        let src = self
            .sub_levels
            .get(&id)
            .cloned()
            .ok_or_else(|| format!("Sub-level #{id} not found"))?;
        if src.blocks.len() <= 1 {
            return Err("Single-block sub-levels cannot be split further".to_owned());
        }
        let comps = src.connected_components();
        let pieces: Vec<BTreeMap<[i32; 3], SubLevelBlock>> = if comps.len() > 1 {
            comps
        } else {
            src.blocks
                .iter()
                .map(|(&p, b)| {
                    let mut m = BTreeMap::new();
                    m.insert(p, b.clone());
                    m
                })
                .collect()
        };

        self.remove_sub_level(id);
        let mut created = Vec::with_capacity(pieces.len());
        for piece in pieces {
            let piece_mass = compute_mass_data(&piece);
            let piece_center_world = src.local_to_world(piece_mass.center_of_mass);
            let new_id = self.insert_sub_level(src.dimension.clone(), piece_center_world, piece);
            if let Some(sl) = self.sub_levels.get_mut(&new_id) {
                sl.orientation = src.orientation;
                sl.linear_velocity = src.linear_velocity;
                sl.angular_velocity = src.angular_velocity;
                sl.floor_y = src.floor_y;
            }
            created.push(new_id);
        }
        Ok(created)
    }

    /// Steps the entire physics simulation by `dt` seconds using `config.substeps_per_tick`.
    pub fn step(&mut self, dt: f64) {
        self.tick_count = self.tick_count.wrapping_add(1);
        if self.paused || !dt.is_finite() || dt <= 0.0 {
            return;
        }
        let substeps = self.config.substeps_per_tick.max(1);
        let sub_dt = dt / (substeps as f64);

        for _ in 0..substeps {
            self.step_single(sub_dt);
        }

        for sl in self.sub_levels.values_mut() {
            sl.age_ticks = sl.age_ticks.wrapping_add(1);
        }
    }

    fn step_single(&mut self, dt: f64) {
        let dim_profiles: BTreeMap<String, DimensionPhysics> = self
            .sub_levels
            .values()
            .map(|s| (s.dimension.clone(), self.physics_for(&s.dimension)))
            .collect();

        // Pre-project angular velocity for world-anchored rotary joints so spin never tilts off axis
        for joint in self.joints.values() {
            if let JointKind::Rotary { axis1, axis2 } = joint.kind
                && let Some(s1) = self.sub_levels.get_mut(&joint.body1)
            {
                let world_axis = if joint.body2.is_none() {
                    axis2.normalized()
                } else {
                    s1.orientation.rotate_vec(axis1).normalized()
                };
                if world_axis.length_sq() > 1e-9 {
                    let spin = s1.angular_velocity.dot(world_axis);
                    s1.angular_velocity = world_axis.scale(spin);
                }
            }
        }

        for sl in self.sub_levels.values_mut() {
            sl.force_totals.clear();
            if sl.static_body || sl.mass_data.is_invalid() {
                continue;
            }
            let dp = dim_profiles
                .get(&sl.dimension)
                .cloned()
                .unwrap_or_else(|| DimensionPhysics::default_for(&sl.dimension));

            let mass = sl.mass_data.mass;
            let gravity = Vec3::from_array(dp.gravity);
            let gravity_force = gravity.scale(mass);
            let mut total_force = gravity_force;
            sl.force_totals
                .push((ForceGroup::Gravity, gravity_force, Vec3::ZERO));

            // Buoyant / floating material lift & velocity-blended friction
            if sl.floating_lift_force > 0.0 {
                let mat = sl
                    .floating_material
                    .and_then(rules::lookup_floating_material)
                    .unwrap_or(&rules::FLOATING_END_STONE);
                let g_mag = gravity.length();
                let raw_lift = sl.floating_lift_force * g_mag;
                // Prevent self-lift: floating stones counteract gravity cleanly without accelerating up forever
                let lift_mag = if mat.prevent_self_lift {
                    raw_lift.min(gravity_force.length())
                } else {
                    raw_lift
                };
                let up = if g_mag > 1e-9 {
                    gravity.scale(-1.0 / g_mag)
                } else {
                    Vec3::UNIT_Y
                };
                let lift_force = up.scale(lift_mag);
                total_force = total_force.add(lift_force);
                sl.force_totals
                    .push((ForceGroup::Levitation, lift_force, Vec3::ZERO));

                let h_speed = (sl.linear_velocity.x.powi(2) + sl.linear_velocity.z.powi(2)).sqrt();
                let v_speed = sl.linear_velocity.y.abs();
                let (hf, vf) = mat.blended_friction(h_speed, v_speed);
                let scale = if mat.scale_friction_with_gravity {
                    (g_mag / 11.0).max(0.1)
                } else {
                    1.0
                };
                let damp_h = (1.0 - hf * scale * dt).clamp(0.0, 1.0);
                let damp_v = (1.0 - vf * scale * dt).clamp(0.0, 1.0);
                sl.linear_velocity.x *= damp_h;
                sl.linear_velocity.z *= damp_h;
                sl.linear_velocity.y *= damp_v;
            }

            // Linear acceleration from accumulated forces
            sl.linear_velocity = sl
                .linear_velocity
                .add(total_force.scale(sl.mass_data.inv_mass * dt));

            // Universal drag damping
            let drag_factor = (-dp.universal_drag * dt).exp();
            let pre_drag = sl.linear_velocity;
            sl.linear_velocity = sl.linear_velocity.scale(drag_factor);
            sl.angular_velocity = sl.angular_velocity.scale(drag_factor);
            let drag_force = sl.linear_velocity.sub(pre_drag).scale(mass / dt.max(1e-9));
            sl.force_totals
                .push((ForceGroup::Drag, drag_force, Vec3::ZERO));

            // Semi-implicit Euler position & quaternion integration
            sl.position = sl.position.add(sl.linear_velocity.scale(dt));
            sl.orientation = sl.orientation.integrate(sl.angular_velocity, dt);

            // Optional horizontal floor contact constraint with restitution & friction
            if let Some(floor_y) = sl.floor_y {
                let bounds = sl.world_bounds();
                if bounds.min.y < floor_y {
                    let penetration = floor_y - bounds.min.y;
                    sl.position.y += penetration;
                    if sl.linear_velocity.y < 0.0 {
                        let e = sl.average_restitution.clamp(0.0, 0.98);
                        if sl.linear_velocity.y.abs() < 0.35 && e < 0.2 {
                            sl.linear_velocity.y = 0.0;
                        } else {
                            sl.linear_velocity.y = -sl.linear_velocity.y * e;
                        }
                        let mu = sl.average_friction.clamp(0.0, 2.0);
                        let fric_damp = (1.0 - mu * dt * 8.0).clamp(0.0, 1.0);
                        sl.linear_velocity.x *= fric_damp;
                        sl.linear_velocity.z *= fric_damp;
                        sl.angular_velocity = sl.angular_velocity.scale(fric_damp);
                    }
                }
            }
        }

        // Iterative joint constraint projection
        let iters = self.config.solver_iterations.max(1);
        let joint_list: Vec<Joint> = self.joints.values().cloned().collect();
        for _ in 0..iters {
            for joint in &joint_list {
                self.solve_joint(joint);
            }
        }
    }

    fn solve_joint(&mut self, joint: &Joint) {
        let Some(b1) = self.sub_levels.get(&joint.body1).cloned() else {
            return;
        };
        let b2_opt = joint.body2.and_then(|id| self.sub_levels.get(&id).cloned());
        if joint.body2.is_some() && b2_opt.is_none() {
            return;
        }
        if matches!(joint.kind, JointKind::Free) {
            return;
        }

        let p1 = b1.local_to_world(joint.pos1);
        let (p2, w2) = match &b2_opt {
            Some(b2) => (b2.local_to_world(joint.pos2), if b2.static_body { 0.0 } else { b2.mass_data.inv_mass }),
            None => (joint.pos2, 0.0),
        };
        let w1 = if b1.static_body { 0.0 } else { b1.mass_data.inv_mass };
        let w_sum = w1 + w2;
        if w_sum <= 1e-12 {
            return;
        }

        let error = p2.sub(p1);
        if error.length_sq() > 1e-12 {
            let corr1 = error.scale(w1 / w_sum);
            let corr2 = error.scale(-w2 / w_sum);
            if let Some(s1) = self.sub_levels.get_mut(&joint.body1) {
                s1.position = s1.position.add(corr1);
            }
            if let (Some(id2), Some(s2)) = (joint.body2, joint.body2.and_then(|id| self.sub_levels.get_mut(&id))) {
                let _ = id2;
                s2.position = s2.position.add(corr2);
            }
        }

        // Fixed joints also match angular velocity; rotary joints preserve shared hinge axis spin
        if matches!(joint.kind, JointKind::Fixed) {
            match b2_opt {
                Some(b2) => {
                    let avg_v = b1
                        .linear_velocity
                        .scale(w2 / w_sum)
                        .add(b2.linear_velocity.scale(w1 / w_sum));
                    if b1.static_body && !b2.static_body {
                        if let Some(s2) = self.sub_levels.get_mut(&b2.id) {
                            s2.linear_velocity = b1.linear_velocity;
                            s2.orientation = b1.orientation;
                            s2.angular_velocity = b1.angular_velocity;
                        }
                    } else if b2.static_body && !b1.static_body {
                        if let Some(s1) = self.sub_levels.get_mut(&joint.body1) {
                            s1.linear_velocity = b2.linear_velocity;
                            s1.orientation = b2.orientation;
                            s1.angular_velocity = b2.angular_velocity;
                        }
                    } else {
                        if let Some(s1) = self.sub_levels.get_mut(&joint.body1) {
                            s1.linear_velocity = avg_v;
                            s1.orientation = b2.orientation;
                            s1.angular_velocity = b2.angular_velocity;
                        }
                        if let Some(s2) = self.sub_levels.get_mut(&b2.id) {
                            s2.linear_velocity = avg_v;
                        }
                    }
                }
                None => {
                    if let Some(s1) = self.sub_levels.get_mut(&joint.body1) {
                        s1.linear_velocity = Vec3::ZERO;
                        s1.angular_velocity = Vec3::ZERO;
                    }
                }
            }
        } else if let JointKind::Rotary { axis1, axis2 } = joint.kind {
            let world_axis = match &b2_opt {
                Some(b2) => b2.orientation.rotate_vec(axis2).normalized(),
                None => axis2.normalized(),
            };
            let _ = axis1;
            if world_axis.length_sq() > 1e-9
                && let Some(s1) = self.sub_levels.get_mut(&joint.body1)
            {
                let spin = s1.angular_velocity.dot(world_axis);
                s1.angular_velocity = world_axis.scale(spin);
            }
        }
    }

    // ---- Spawn generators matching SableSpawnCommands ----

    /// Builds a flat `size x size` platform of `block_id`.
    pub fn spawn_platform(
        &mut self,
        dimension: &str,
        origin: Vec3,
        size: i32,
        block_id: &str,
    ) -> u64 {
        let clamped = size.clamp(1, 32);
        let norm = rules::normalize_block_id(block_id);
        let mut blocks = BTreeMap::new();
        for x in 0..clamped {
            for z in 0..clamped {
                blocks.insert([x, 0, z], SubLevelBlock::new(norm.clone()));
            }
        }
        self.insert_sub_level(dimension, origin, blocks)
    }

    /// Builds a solid `side x side x side` cube of `block_id`.
    pub fn spawn_cube(
        &mut self,
        dimension: &str,
        origin: Vec3,
        side: i32,
        block_id: &str,
    ) -> u64 {
        let clamped = side.clamp(1, 16);
        let norm = rules::normalize_block_id(block_id);
        let mut blocks = BTreeMap::new();
        for x in 0..clamped {
            for y in 0..clamped {
                for z in 0..clamped {
                    blocks.insert([x, y, z], SubLevelBlock::new(norm.clone()));
                }
            }
        }
        self.insert_sub_level(dimension, origin, blocks)
    }

    /// Builds a solid sphere of `radius` filled with `block_id`.
    pub fn spawn_sphere(
        &mut self,
        dimension: &str,
        origin: Vec3,
        radius: i32,
        block_id: &str,
    ) -> u64 {
        let r = radius.clamp(1, 12);
        let r2 = r * r;
        let norm = rules::normalize_block_id(block_id);
        let mut blocks = BTreeMap::new();
        for x in -r..=r {
            for y in -r..=r {
                for z in -r..=r {
                    if x * x + y * y + z * z <= r2 {
                        blocks.insert([x, y, z], SubLevelBlock::new(norm.clone()));
                    }
                }
            }
        }
        self.insert_sub_level(dimension, origin, blocks)
    }

    /// Builds a Jenga-style alternating stack of `height` wooden plank bars.
    pub fn spawn_jenga(&mut self, dimension: &str, origin: Vec3, height: i32) -> Vec<u64> {
        let layers = height.clamp(1, 24);
        let mut ids = Vec::new();
        for y in 0..layers {
            let y_pos = origin.y + y as f64 + 0.5;
            let plank = if y % 2 == 0 {
                "minecraft:oak_planks"
            } else {
                "minecraft:spruce_planks"
            };
            for i in -1..=1 {
                let mut blocks = BTreeMap::new();
                let pos = if y % 2 == 0 {
                    Vec3::new(origin.x + i as f64, y_pos, origin.z)
                } else {
                    Vec3::new(origin.x, y_pos, origin.z + i as f64)
                };
                if y % 2 == 0 {
                    for k in -1..=1 {
                        blocks.insert([0, 0, k], SubLevelBlock::new(plank));
                    }
                } else {
                    for k in -1..=1 {
                        blocks.insert([k, 0, 0], SubLevelBlock::new(plank));
                    }
                }
                let id = self.insert_sub_level(dimension, pos, blocks);
                if let Some(sl) = self.sub_levels.get_mut(&id) {
                    sl.floor_y = Some(origin.y);
                }
                ids.push(id);
            }
        }
        ids
    }

    /// Deterministic text snapshot encoding (`SABLE_STATE_V1`) requiring zero external crates.
    pub fn encode_snapshot(&self) -> String {
        let mut out = String::from("SABLE_STATE_V1\n");
        out.push_str(&format!(
            "META\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
            self.paused as u8,
            self.tick_count,
            self.next_id,
            self.next_joint_id,
            self.config.substeps_per_tick,
            self.config.storage_pruning as u8,
            self.config.min_island_size,
            self.config.solver_iterations,
            self.config.stabilization_iterations,
            self.config.pgs_iterations,
            self.config.contact_spring_natural_frequency,
            self.config.contact_spring_damping_ratio,
        ));
        for sl in self.sub_levels.values() {
            let name = sl.name.as_deref().unwrap_or("");
            let floor = sl.floor_y.map_or(String::new(), |v| v.to_string());
            out.push_str(&format!(
                "SL\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                sl.id,
                escape_tab(name),
                escape_tab(&sl.dimension),
                sl.position.x,
                sl.position.y,
                sl.position.z,
                sl.orientation.x,
                sl.orientation.y,
                sl.orientation.z,
                sl.orientation.w,
                sl.linear_velocity.x,
                sl.linear_velocity.y,
                sl.linear_velocity.z,
                sl.angular_velocity.x,
                sl.angular_velocity.y,
                sl.angular_velocity.z,
                floor,
                sl.forceloaded as u8,
                sl.age_ticks,
                sl.static_body as u8,
            ));
            for (&pos, blk) in &sl.blocks {
                out.push_str(&format!(
                    "BLK\t{}\t{}\t{}\t{}\t{}\n",
                    sl.id,
                    pos[0],
                    pos[1],
                    pos[2],
                    escape_tab(&blk.state_spec),
                ));
            }
        }
        for j in self.joints.values() {
            let b2 = j.body2.map_or(String::new(), |v| v.to_string());
            let (kind, a1, a2) = match j.kind {
                JointKind::Fixed => ("fixed", Vec3::ZERO, Vec3::ZERO),
                JointKind::Free => ("free", Vec3::ZERO, Vec3::ZERO),
                JointKind::Generic => ("generic", Vec3::ZERO, Vec3::ZERO),
                JointKind::Rotary { axis1, axis2 } => ("rotary", axis1, axis2),
            };
            out.push_str(&format!(
                "JNT\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                j.id, j.body1, b2, kind, j.pos1.x, j.pos1.y, j.pos1.z, j.pos2.x, j.pos2.y, j.pos2.z,
                a1.x, a1.y, a1.z, a2.x, a2.y, a2.z,
            ));
        }
        out
    }

    /// Decodes a `SABLE_STATE_V1` snapshot back into a `SubLevelWorld`.
    pub fn decode_snapshot(input: &str) -> Result<Self, String> {
        let mut lines = input.lines();
        if lines.next() != Some("SABLE_STATE_V1") {
            return Err("Invalid Sable snapshot header".to_owned());
        }
        let mut world = Self::new();
        let mut static_overrides = BTreeSet::new();
        for line in lines {
            if line.is_empty() {
                continue;
            }
            let f: Vec<&str> = line.split('\t').collect();
            match f.first().copied() {
                Some("META") if f.len() >= 12 => {
                    world.paused = f[1] == "1";
                    world.tick_count = f[2].parse().map_err(|_| "bad tick_count")?;
                    world.next_id = f[3].parse().map_err(|_| "bad next_id")?;
                    world.next_joint_id = f[4].parse().map_err(|_| "bad next_joint_id")?;
                    world.config.substeps_per_tick = f[5].parse().map_err(|_| "bad substeps")?;
                    world.config.storage_pruning = f[6] == "1";
                    world.config.min_island_size = f[7].parse().map_err(|_| "bad min_island_size")?;
                    world.config.solver_iterations = f[8].parse().map_err(|_| "bad solver_iterations")?;
                    world.config.stabilization_iterations = f[9].parse().map_err(|_| "bad stab_iterations")?;
                    world.config.pgs_iterations = f[10].parse().map_err(|_| "bad pgs_iterations")?;
                    world.config.contact_spring_natural_frequency = f[11].parse().map_err(|_| "bad freq")?;
                    if f.len() >= 13 {
                        world.config.contact_spring_damping_ratio =
                            f[12].parse().map_err(|_| "bad damping_ratio")?;
                    }
                }
                Some("SL") if f.len() >= 20 => {
                    let id: u64 = f[1].parse().map_err(|_| "bad sl id")?;
                    let name = unescape_tab(f[2]);
                    let dim = unescape_tab(f[3]);
                    let p = |i: usize| f[i].parse::<f64>().map_err(|_| format!("bad sl float {i}"));
                    let mut sl = SubLevel::new(
                        id,
                        dim,
                        Vec3::new(p(4)?, p(5)?, p(6)?),
                        BTreeMap::new(),
                    );
                    sl.name = if name.is_empty() { None } else { Some(name) };
                    sl.orientation = Quat::new(p(7)?, p(8)?, p(9)?, p(10)?).normalized();
                    sl.linear_velocity = Vec3::new(p(11)?, p(12)?, p(13)?);
                    sl.angular_velocity = Vec3::new(p(14)?, p(15)?, p(16)?);
                    sl.floor_y = if f[17].is_empty() { None } else { Some(p(17)?) };
                    sl.forceloaded = f[18] == "1";
                    sl.age_ticks = f[19].parse().map_err(|_| "bad age_ticks")?;
                    if f.len() >= 21 && f[20] == "1" {
                        static_overrides.insert(id);
                    }
                    world.sub_levels.insert(id, sl);
                }
                Some("BLK") if f.len() >= 6 => {
                    let id: u64 = f[1].parse().map_err(|_| "bad blk id")?;
                    let x: i32 = f[2].parse().map_err(|_| "bad blk x")?;
                    let y: i32 = f[3].parse().map_err(|_| "bad blk y")?;
                    let z: i32 = f[4].parse().map_err(|_| "bad blk z")?;
                    let spec = unescape_tab(f[5]);
                    if let Some(sl) = world.sub_levels.get_mut(&id) {
                        sl.blocks.insert([x, y, z], SubLevelBlock::new(spec));
                    }
                }
                Some("JNT") if f.len() >= 17 => {
                    let id: u64 = f[1].parse().map_err(|_| "bad jnt id")?;
                    let body1: u64 = f[2].parse().map_err(|_| "bad jnt body1")?;
                    let body2 = if f[3].is_empty() {
                        None
                    } else {
                        Some(f[3].parse().map_err(|_| "bad jnt body2")?)
                    };
                    let p = |i: usize| f[i].parse::<f64>().map_err(|_| format!("bad jnt float {i}"));
                    let kind = match f[4] {
                        "fixed" => JointKind::Fixed,
                        "free" => JointKind::Free,
                        "generic" => JointKind::Generic,
                        "rotary" => JointKind::Rotary {
                            axis1: Vec3::new(p(11)?, p(12)?, p(13)?),
                            axis2: Vec3::new(p(14)?, p(15)?, p(16)?),
                        },
                        other => return Err(format!("unknown joint kind: {other}")),
                    };
                    world.joints.insert(
                        id,
                        Joint {
                            id,
                            body1,
                            body2,
                            pos1: Vec3::new(p(5)?, p(6)?, p(7)?),
                            pos2: Vec3::new(p(8)?, p(9)?, p(10)?),
                            kind,
                        },
                    );
                }
                _ => return Err(format!("Malformed snapshot line: {line}")),
            }
        }
        for sl in world.sub_levels.values_mut() {
            sl.recompute_properties();
            if static_overrides.contains(&sl.id) {
                sl.static_body = true;
            }
        }
        Ok(world)
    }
}

fn escape_tab(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('\t', "\\t")
        .replace('\n', "\\n")
}

fn unescape_tab(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(other) => out.push(other),
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// 6-neighbor BFS flood-fill helper over a caller-provided block lookup closure.
pub fn flood_fill_connected<F>(
    start: [i32; 3],
    capacity: usize,
    mut read_block: F,
) -> BTreeMap<[i32; 3], SubLevelBlock>
where
    F: FnMut([i32; 3]) -> Option<SubLevelBlock>,
{
    let mut out = BTreeMap::new();
    let Some(first) = read_block(start) else {
        return out;
    };
    let cap = capacity.max(1);
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    visited.insert(start);
    queue.push_back((start, first));

    const DIRS: [[i32; 3]; 6] = [
        [1, 0, 0],
        [-1, 0, 0],
        [0, 1, 0],
        [0, -1, 0],
        [0, 0, 1],
        [0, 0, -1],
    ];

    while let Some((pos, blk)) = queue.pop_front() {
        let local = [pos[0] - start[0], pos[1] - start[1], pos[2] - start[2]];
        out.insert(local, blk);
        if out.len() >= cap {
            break;
        }
        for d in DIRS {
            let nb = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
            if visited.contains(&nb) {
                continue;
            }
            visited.insert(nb);
            if let Some(nb_blk) = read_block(nb) {
                queue.push_back((nb, nb_blk));
            }
        }
    }
    out
}
