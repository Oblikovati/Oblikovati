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
        let ab = sub(through_pos, start_pos);
        let ac = sub(end_pos, start_pos);
        let cross_ab_ac = cross(ab, ac);
        let denom = 2.0 * dot(cross_ab_ac, cross_ab_ac);
        if !denom.is_finite() || denom < 1e-12 {
            return Err("3D three-point arc: points must not be collinear or coincident".into());
        }
        let ab_len_sq = dot(ab, ab);
        let ac_len_sq = dot(ac, ac);
        let term1 = scale(cross(cross_ab_ac, ab), ac_len_sq);
        let term2 = scale(cross(ac, cross_ab_ac), ab_len_sq);
        let offset = scale(add(term1, term2), 1.0 / denom);
        let center_pos = add(start_pos, offset);
        let radius = norm(sub(start_pos, center_pos));
        if !radius.is_finite() || radius < 1e-6 {
            return Err("3D three-point arc: computed radius is too small".into());
        }
        let mut normal = normalize(cross_ab_ac)
            .ok_or_else(|| "3D three-point arc: degenerate plane normal".to_owned())?;
        let u = normalize(sub(start_pos, center_pos))
            .ok_or_else(|| "3D three-point arc: degenerate start vector".to_owned())?;
        let mut v = cross(normal, u);
        let mut ang_through = positive_angle(sub(through_pos, center_pos), u, v);
        let mut ang_end = positive_angle(sub(end_pos, center_pos), u, v);
        // Flip normal if the CCW arc from start to end does not pass through `through_pos`.
        if ang_through > ang_end {
            normal = scale(normal, -1.0);
            v = cross(normal, u);
            ang_through = positive_angle(sub(through_pos, center_pos), u, v);
            ang_end = positive_angle(sub(end_pos, center_pos), u, v);
        }
        if !(ang_through > 1e-6 && ang_end > ang_through && ang_end < std::f64::consts::TAU - 1e-6)
        {
            return Err("3D three-point arc: sweep angle is degenerate".into());
        }
        let arc = Self {
            id,
            center,
            start,
            end,
            normal,
            radius,
            sweep_radians: ang_end,
            construction: false,
        };
        Ok((arc, center_pos))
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
        let start_vec = sub(start_pos, center_pos);
        let radius = norm(start_vec);
        if !radius.is_finite() || radius < 1e-6 {
            return Err("3D center-point arc: start point must be distinct from center".into());
        }
        let u = scale(start_vec, 1.0 / radius);
        let end_vec = sub(end_hint, center_pos);
        if norm(end_vec) < 1e-6 {
            return Err("3D center-point arc: end point must be distinct from center".into());
        }
        let fallback_normal = normalize(plane_normal_hint).unwrap_or([0.0, 0.0, 1.0]);
        let normal = normalize(cross(start_vec, end_vec)).unwrap_or_else(|| {
            if dot(u, fallback_normal).abs() < 0.99 {
                normalize(sub(fallback_normal, scale(u, dot(u, fallback_normal))))
                    .unwrap_or([0.0, 0.0, 1.0])
            } else {
                let alt = if u[2].abs() < 0.9 {
                    [0.0, 0.0, 1.0]
                } else {
                    [1.0, 0.0, 0.0]
                };
                normalize(cross(u, alt)).unwrap_or([0.0, 0.0, 1.0])
            }
        });
        let v = cross(normal, u);
        let sweep = positive_angle(end_vec, u, v);
        if !(sweep > 1e-4 && sweep < std::f64::consts::TAU - 1e-4) {
            return Err(
                "3D center-point arc: sweep angle must be strictly between 0 and 360°".into(),
            );
        }
        let end_pos = add(
            center_pos,
            add(
                scale(u, radius * sweep.cos()),
                scale(v, radius * sweep.sin()),
            ),
        );
        let arc = Self {
            id,
            center,
            start,
            end,
            normal,
            radius,
            sweep_radians: sweep,
            construction: false,
        };
        Ok((arc, end_pos))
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

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}

fn normalize(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = norm(v);
    (len.is_finite() && len > 1e-12).then(|| scale(v, 1.0 / len))
}

impl super::SpatialSketch {
    pub fn arc(&self, id: SketchEntityId) -> Option<&SpatialSketchArc> {
        self.arcs.iter().find(|arc| arc.id == id)
    }

    pub fn arc_points(&self, arc: &SpatialSketchArc) -> Option<([f64; 3], [f64; 3], [f64; 3])> {
        let c = self.point(arc.center)?.position;
        let s = self.point(arc.start)?.position;
        let e = self.point(arc.end)?.position;
        Some((c, s, e))
    }

    /// Replace points, arcs, and center-point flags while preserving lines, splines, helices, and constraints.
    pub fn with_arcs_and_points(
        self,
        points: Vec<super::SpatialSketchPoint>,
        arcs: Vec<SpatialSketchArc>,
        center_points: Vec<SketchEntityId>,
    ) -> Result<Self, String> {
        let mut built = Self::build_validated(
            self.id,
            self.name,
            points,
            self.lines,
            arcs,
            self.splines,
            center_points,
            self.helices,
            self.constraints,
            self.axis_constraints,
            self.fix_constraints,
            self.colinear_constraints,
            self.equal_constraints,
            self.parallel_constraints,
            self.perpendicular_constraints,
            self.tangent_constraints,
            self.length_annotations,
            self.radius_annotations,
            self.visible,
        )?;
        built.set_validated_dimensions(self.dimensions)?;
        Ok(built)
    }
}
