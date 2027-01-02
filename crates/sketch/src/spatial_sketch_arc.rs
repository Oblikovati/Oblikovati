// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial circular arc geometry, construction math, and sampling.
use std::collections::BTreeSet;

use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D circular arc defined by center, start, and end points in the same spatial sketch.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchArc {
    pub id: SketchEntityId,
    pub center: SketchEntityId,
    pub start: SketchEntityId,
    pub end: SketchEntityId,
    /// Unit normal of the arc's plane, oriented so CCW sweep goes from `start` to `end`.
    pub normal: [f64; 3],
    /// Positive radius in document working length units (cm).
    pub radius: f64,
    /// Positive sweep angle in radians, strictly in `(0, 2*PI)`.
    pub sweep_radians: f64,
    #[serde(default, skip_serializing_if = "is_false")]
    pub construction: bool,
}

impl SpatialSketchArc {
    /// Construct a 3D circular arc passing through `start_pos`, `through_pos`, and `end_pos`.
    /// Returns the validated arc and the computed 3D circumcenter position.
    pub fn from_three_points(
        id: SketchEntityId,
        center: SketchEntityId,
        start: SketchEntityId,
        end: SketchEntityId,
        start_pos: [f64; 3],
        end_pos: [f64; 3],
        through_pos: [f64; 3],
    ) -> Result<(Self, [f64; 3]), String> {
        let (center_pos, radius, cross_ab_ac) = circumcenter_3d(start_pos, through_pos, end_pos)?;
        let (normal, sweep) =
            three_point_arc_frame(center_pos, start_pos, through_pos, end_pos, cross_ab_ac)?;
        Ok((
            Self::new_arc(id, [center, start, end], normal, radius, sweep),
            center_pos,
        ))
    }

    /// Construct a 3D circular arc from `center_pos`, `start_pos`, and an `end_hint` direction.
    /// Returns the validated arc and the exact projected 3D end point on the circle.
    #[allow(clippy::too_many_arguments)]
    pub fn from_center_start_end(
        id: SketchEntityId,
        center: SketchEntityId,
        start: SketchEntityId,
        end: SketchEntityId,
        center_pos: [f64; 3],
        start_pos: [f64; 3],
        end_hint: [f64; 3],
        plane_normal_hint: [f64; 3],
    ) -> Result<(Self, [f64; 3]), String> {
        let (normal, radius, sweep, end_pos) =
            center_start_end_frame(center_pos, start_pos, end_hint, plane_normal_hint)?;
        Ok((
            Self::new_arc(id, [center, start, end], normal, radius, sweep),
            end_pos,
        ))
    }

    fn new_arc(
        id: SketchEntityId,
        [center, start, end]: [SketchEntityId; 3],
        normal: [f64; 3],
        radius: f64,
        sweep_radians: f64,
    ) -> Self {
        Self {
            id,
            center,
            start,
            end,
            normal,
            radius,
            sweep_radians,
            construction: false,
        }
    }

    /// Evaluate a point on this arc at normalized parameter `t` in `[0.0, 1.0]`.
    pub fn point_at_fraction(&self, center_pos: [f64; 3], start_pos: [f64; 3], t: f64) -> [f64; 3] {
        let u = normalize(sub(start_pos, center_pos)).unwrap_or([1.0, 0.0, 0.0]);
        let v = cross(self.normal, u);
        let theta = self.sweep_radians * t.clamp(0.0, 1.0);
        add(
            center_pos,
            add(
                scale(u, self.radius * theta.cos()),
                scale(v, self.radius * theta.sin()),
            ),
        )
    }

    /// Sample `segments + 1` points evenly along this 3D arc.
    pub fn sample_points(
        &self,
        center_pos: [f64; 3],
        start_pos: [f64; 3],
        segments: usize,
    ) -> Vec<[f64; 3]> {
        let count = segments.max(4);
        (0..=count)
            .map(|idx| self.point_at_fraction(center_pos, start_pos, idx as f64 / count as f64))
            .collect()
    }

    /// Validate references, normal, radius, and sweep angle.
    pub fn validate(&self, points: &BTreeSet<SketchEntityId>) -> Result<(), String> {
        for (role, pt) in [
            ("center", self.center),
            ("start", self.start),
            ("end", self.end),
        ] {
            if !points.contains(&pt) {
                return Err(format!(
                    "spatial arc {:?} {role} {pt:?}: expected a point in the same sketch",
                    self.id
                ));
            }
        }
        self.validate_geometry()
    }

    fn validate_geometry(&self) -> Result<(), String> {
        if !self.normal.iter().all(|v| v.is_finite()) || (norm(self.normal) - 1.0).abs() > 1e-3 {
            return Err(format!(
                "spatial arc {:?} normal {:?}: expected a finite unit normal",
                self.id, self.normal
            ));
        }
        if !self.radius.is_finite() || self.radius <= 0.0 {
            return Err(format!(
                "spatial arc {:?} radius {:?}: expected a finite positive radius",
                self.id, self.radius
            ));
        }
        self.validate_sweep()
    }

    fn validate_sweep(&self) -> Result<(), String> {
        if !self.sweep_radians.is_finite()
            || self.sweep_radians <= 0.0
            || self.sweep_radians >= std::f64::consts::TAU
        {
            return Err(format!(
                "spatial arc {:?} sweep {:?}: expected angle in (0, 2*PI)",
                self.id, self.sweep_radians
            ));
        }
        Ok(())
    }

    /// Exact bitwise comparison for persistence and round-trip tests.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.center == other.center
            && self.start == other.start
            && self.end == other.end
            && self.construction == other.construction
            && self.radius.to_bits() == other.radius.to_bits()
            && self.sweep_radians.to_bits() == other.sweep_radians.to_bits()
            && self
                .normal
                .iter()
                .zip(other.normal)
                .all(|(a, b)| a.to_bits() == b.to_bits())
    }
}

fn positive_angle(vec: [f64; 3], u: [f64; 3], v: [f64; 3]) -> f64 {
    let mut ang = dot(vec, v).atan2(dot(vec, u));
    if ang < 0.0 {
        ang += std::f64::consts::TAU;
    }
    ang
}

use crate::vec3::add;

use crate::vec3::sub;

use crate::vec3::scale;

use crate::vec3::dot;

use crate::vec3::cross;

use crate::vec3::norm;

fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = norm(v);
    (len.is_finite() && len > crate::tolerances::PARAMETRIC_TOL).then(|| scale(v, 1.0 / len))
}

impl super::SpatialSketch {
    /// Look up a 3D sketch arc by its entity identity.
    pub fn arc(&self, id: SketchEntityId) -> Option<&SpatialSketchArc> {
        self.arcs.iter().find(|arc| arc.id == id)
    }

    /// Resolve the center, start, and end 3D point coordinates of `arc`.
    pub fn arc_points(&self, arc: &SpatialSketchArc) -> Option<([f64; 3], [f64; 3], [f64; 3])> {
        let c = self.point(arc.center)?.position;
        let s = self.point(arc.start)?.position;
        let e = self.point(arc.end)?.position;
        Some((c, s, e))
    }

    /// Replace points, arcs, and center-point flags while preserving lines, splines, helices, and constraints.
    pub fn with_arcs_and_points(
        mut self,
        points: Vec<super::SpatialSketchPoint>,
        arcs: Vec<SpatialSketchArc>,
        center_points: Vec<SketchEntityId>,
    ) -> Result<Self, String> {
        self.points = points;
        self.arcs = arcs;
        self.center_points = center_points;
        self.rebuild_validated()
    }
}

fn circumcenter_3d(
    start_pos: [f64; 3],
    through_pos: [f64; 3],
    end_pos: [f64; 3],
) -> Result<([f64; 3], f64, [f64; 3]), String> {
    let (ab, ac) = (sub(through_pos, start_pos), sub(end_pos, start_pos));
    let cross_ab_ac = cross(ab, ac);
    let denom = 2.0 * dot(cross_ab_ac, cross_ab_ac);
    if !denom.is_finite() || denom < crate::tolerances::PARAMETRIC_TOL {
        return Err("3D three-point arc: points must not be collinear or coincident".into());
    }
    let term1 = scale(cross(cross_ab_ac, ab), dot(ac, ac));
    let term2 = scale(cross(ac, cross_ab_ac), dot(ab, ab));
    let center_pos = add(start_pos, scale(add(term1, term2), 1.0 / denom));
    let radius = norm(sub(start_pos, center_pos));
    if !radius.is_finite() || radius < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("3D three-point arc: computed radius is too small".into());
    }
    Ok((center_pos, radius, cross_ab_ac))
}

fn three_point_arc_frame(
    center_pos: [f64; 3],
    start_pos: [f64; 3],
    through_pos: [f64; 3],
    end_pos: [f64; 3],
    cross_ab_ac: [f64; 3],
) -> Result<([f64; 3], f64), String> {
    let normal = normalize(cross_ab_ac)
        .ok_or_else(|| "3D three-point arc: degenerate plane normal".to_owned())?;
    let u = normalize(sub(start_pos, center_pos))
        .ok_or_else(|| "3D three-point arc: degenerate start vector".to_owned())?;
    let t_rel = sub(through_pos, center_pos);
    let e_rel = sub(end_pos, center_pos);
    orient_three_point_sweep(u, normal, t_rel, e_rel)
}

fn orient_three_point_sweep(
    u: [f64; 3],
    mut normal: [f64; 3],
    t_rel: [f64; 3],
    e_rel: [f64; 3],
) -> Result<([f64; 3], f64), String> {
    let mut v = cross(normal, u);
    let (mut ang_t, mut ang_e) = (positive_angle(t_rel, u, v), positive_angle(e_rel, u, v));
    if ang_t > ang_e {
        normal = scale(normal, -1.0);
        v = cross(normal, u);
        (ang_t, ang_e) = (positive_angle(t_rel, u, v), positive_angle(e_rel, u, v));
    }
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    if !(ang_t > tol && ang_e > ang_t && ang_e < std::f64::consts::TAU - tol) {
        return Err("3D three-point arc: sweep angle is degenerate".into());
    }
    Ok((normal, ang_e))
}

fn center_start_end_frame(
    center_pos: [f64; 3],
    start_pos: [f64; 3],
    end_hint: [f64; 3],
    plane_normal_hint: [f64; 3],
) -> Result<([f64; 3], f64, f64, [f64; 3]), String> {
    let (start_vec, end_vec, radius) = validate_center_start_end(center_pos, start_pos, end_hint)?;
    let u = scale(start_vec, 1.0 / radius);
    let normal = resolve_arc_normal(start_vec, end_vec, u, plane_normal_hint);
    let v = cross(normal, u);
    let sweep = positive_angle(end_vec, u, v);
    if !(sweep > 1e-4 && sweep < std::f64::consts::TAU - 1e-4) {
        return Err("3D center-point arc: sweep angle must be strictly between 0 and 360°".into());
    }
    let end_pos = arc_end_position(center_pos, u, v, radius, sweep);
    Ok((normal, radius, sweep, end_pos))
}

fn arc_end_position(
    center: [f64; 3],
    u: [f64; 3],
    v: [f64; 3],
    radius: f64,
    sweep: f64,
) -> [f64; 3] {
    add(
        center,
        add(
            scale(u, radius * sweep.cos()),
            scale(v, radius * sweep.sin()),
        ),
    )
}

fn validate_center_start_end(
    center_pos: [f64; 3],
    start_pos: [f64; 3],
    end_hint: [f64; 3],
) -> Result<([f64; 3], [f64; 3], f64), String> {
    let start_vec = sub(start_pos, center_pos);
    let radius = norm(start_vec);
    if !radius.is_finite() || radius < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("3D center-point arc: start point must be distinct from center".into());
    }
    let end_vec = sub(end_hint, center_pos);
    if norm(end_vec) < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("3D center-point arc: end point must be distinct from center".into());
    }
    Ok((start_vec, end_vec, radius))
}

fn resolve_arc_normal(
    start_vec: [f64; 3],
    end_vec: [f64; 3],
    u: [f64; 3],
    hint: [f64; 3],
) -> [f64; 3] {
    if let Some(n) = normalize(cross(start_vec, end_vec)) {
        return n;
    }
    let fallback = normalize(hint).unwrap_or([0.0, 0.0, 1.0]);
    if dot(u, fallback).abs() < 0.99 {
        return normalize(sub(fallback, scale(u, dot(u, fallback)))).unwrap_or([0.0, 0.0, 1.0]);
    }
    let alt = if u[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    normalize(cross(u, alt)).unwrap_or([0.0, 0.0, 1.0])
}
