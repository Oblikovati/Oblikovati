// SPDX-License-Identifier: GPL-2.0-only
//! Analytic cylindrical support coordinates and seam-continuous ray hits (#4187, #4189).
use crate::feature::sketch_prism::WrappedCylinderExtrudeKind;
use martensite_tksketch::surface_sketch::NormalSense;

/// Analytic cylindrical face support in developed `(arc_length, axial)` coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WrappedCylinderSupportInfo {
    pub origin: [f64; 3],
    pub axis: [f64; 3],
    pub radial: [f64; 3],
    pub radius: f64,
    pub seam_angle: f64,
    pub v_bounds: [f64; 2],
    pub outward_normal_forward: bool,
}

impl WrappedCylinderSupportInfo {
    /// Evaluate a developed `(s, z)` point onto `(world_point, outward_normal)`.
    /// Example: `let (pt, normal) = info.evaluate_developed(1.5, 2.0);`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn evaluate_developed(&self, s: f64, z: f64) -> ([f64; 3], [f64; 3]) {
        let tangent = cross(self.axis, self.radial);
        let angle = self.seam_angle + s / self.radius;
        let (sin_a, cos_a) = angle.sin_cos();
        let radial_dir = [
            self.radial[0] * cos_a + tangent[0] * sin_a,
            self.radial[1] * cos_a + tangent[1] * sin_a,
            self.radial[2] * cos_a + tangent[2] * sin_a,
        ];
        let point = [
            self.origin[0] + radial_dir[0] * self.radius + self.axis[0] * z,
            self.origin[1] + radial_dir[1] * self.radius + self.axis[1] * z,
            self.origin[2] + radial_dir[2] * self.radius + self.axis[2] * z,
        ];
        let normal = if self.outward_normal_forward {
            radial_dir
        } else {
            [-radial_dir[0], -radial_dir[1], -radial_dir[2]]
        };
        (point, normal)
    }

    /// Intersect a 3D view ray `[origin, direction]` with this cylinder in developed `(s, z)`.
    /// When `reference_s` is provided, the angular coordinate is unwrapped continuously across the seam.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn ray_hit_developed(
        &self,
        ray: [[f64; 3]; 2],
        reference_s: Option<f64>,
    ) -> Option<[f64; 2]> {
        let [ray_origin, ray_dir] = ray;
        let d_len = norm(ray_dir);
        if !d_len.is_finite() || d_len <= crate::tolerances::SINGULARITY_TOL {
            return None;
        }
        let d = scale(ray_dir, 1.0 / d_len);
        let oc = sub(ray_origin, self.origin);
        let d_axis = dot(d, self.axis);
        let oc_axis = dot(oc, self.axis);
        let d_perp = sub(d, scale(self.axis, d_axis));
        let oc_perp = sub(oc, scale(self.axis, oc_axis));
        let a = dot(d_perp, d_perp);
        if a <= crate::tolerances::SINGULARITY_TOL {
            return None;
        }
        let b = 2.0 * dot(oc_perp, d_perp);
        let c = dot(oc_perp, oc_perp) - self.radius * self.radius;
        let disc = b * b - 4.0 * a * c;
        if disc < 0.0 {
            return None;
        }
        let root = disc.sqrt();
        let candidates = [(-b - root) / (2.0 * a), (-b + root) / (2.0 * a)];
        let mut best: Option<(f64, [f64; 2])> = None;
        let v_margin = (self.v_bounds[1] - self.v_bounds[0]).abs() * 0.25 + 1.0;
        for t in candidates {
            if !t.is_finite() {
                continue;
            }
            let hit = add(ray_origin, scale(d, t));
            let rel = sub(hit, self.origin);
            let z = dot(rel, self.axis);
            if z < self.v_bounds[0] - v_margin || z > self.v_bounds[1] + v_margin {
                continue;
            }
            let tangent = cross(self.axis, self.radial);
            let x = dot(rel, self.radial);
            let y = dot(rel, tangent);
            let angle = y.atan2(x);
            let mut s = self.radius * (angle - self.seam_angle);
            let period = std::f64::consts::TAU * self.radius;
            if let Some(ref_s) = reference_s {
                let turns = ((ref_s - s) / period).round();
                s += turns * period;
            }
            if best.is_none_or(|(best_t, _)| t < best_t) {
                best = Some((t, [s, z]));
            }
        }
        best.map(|(_, sz)| sz)
    }

    pub(crate) fn normal_sense(&self, kind: WrappedCylinderExtrudeKind) -> NormalSense {
        match (kind, self.outward_normal_forward) {
            (WrappedCylinderExtrudeKind::Boss, true)
            | (WrappedCylinderExtrudeKind::Pocket, false) => NormalSense::Outward,
            (WrappedCylinderExtrudeKind::Pocket, true)
            | (WrappedCylinderExtrudeKind::Boss, false) => NormalSense::Inward,
        }
    }
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn norm(a: [f64; 3]) -> f64 {
    dot(a, a).sqrt()
}
