// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch driving and driven dimensions (length, angle, radius) and solver math.
use std::collections::BTreeSet;

use super::{
    SpatialSketch, SpatialSketchArc, SpatialSketchCoincident, SpatialSketchLengthAnnotation,
    SpatialSketchLine, SpatialSketchPoint,
};
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// Kind of 3D sketch dimension annotation and constraint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum SpatialSketchDimensionKind {
    /// Segment length in millimeters.
    Length { line: SketchEntityId },
    /// Included angle in degrees between two connected straight segments.
    Angle {
        first_line: SketchEntityId,
        second_line: SketchEntityId,
    },
    /// Arc radius in millimeters.
    Radius { arc: SketchEntityId },
}

/// A 3D sketch driving or driven dimension with parameter name, value, and label location.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchDimension {
    pub id: SketchEntityId,
    pub name: String,
    pub kind: SpatialSketchDimensionKind,
    /// Value in millimeters (for `Length` / `Radius`) or degrees (for `Angle`).
    pub value: f64,
    /// True for reference (driven) dimensions displayed in green parentheses.
    #[serde(default, skip_serializing_if = "is_false")]
    pub driven: bool,
    /// 3D model position of the annotation label in document working units (cm).
    pub text_position: [f64; 3],
}

impl SpatialSketchDimension {
    /// Compare authored dimension values by exact bits.
    pub fn same_recipe(&self, other: &Self) -> bool {
        self.id == other.id
            && self.name == other.name
            && self.kind == other.kind
            && self.value.to_bits() == other.value.to_bits()
            && self.driven == other.driven
            && self
                .text_position
                .iter()
                .zip(other.text_position)
                .all(|(a, b)| a.to_bits() == b.to_bits())
    }

    /// Formatted viewport annotation text (e.g. `"33.166"`, `"10"`, `"90.00"`, `"5"`, or `"(30)"`).
    pub fn display_label(&self) -> String {
        let base = match self.kind {
            SpatialSketchDimensionKind::Length { .. }
            | SpatialSketchDimensionKind::Radius { .. } => format_rounded_mm(self.value),
            SpatialSketchDimensionKind::Angle { .. } => format!("{:.2}", self.value),
        };
        if self.driven {
            format!("({base})")
        } else {
            base
        }
    }

    /// Formatted value shown in the inline editor when reopening an existing dimension.
    pub fn editor_text(&self) -> String {
        match self.kind {
            SpatialSketchDimensionKind::Length { .. }
            | SpatialSketchDimensionKind::Radius { .. } => {
                format!("{} mm", format_rounded_mm(self.value))
            }
            SpatialSketchDimensionKind::Angle { .. } => {
                if (self.value - self.value.round()).abs()
                    < crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
                {
                    format!("{} deg", self.value.round() as i64)
                } else {
                    format!("{:.2} deg", self.value)
                }
            }
        }
    }

    /// Formatted generated value shown in the inline editor on initial placement.
    pub fn generated_editor_text(&self) -> String {
        match self.kind {
            SpatialSketchDimensionKind::Length { .. }
            | SpatialSketchDimensionKind::Radius { .. } => format!("{:.6} mm", self.value),
            SpatialSketchDimensionKind::Angle { .. } => format!("{:.2} deg", self.value),
        }
    }
}

/// Format a millimeter value rounded to 3 decimal places without trailing zeros.
pub fn format_rounded_mm(value_mm: f64) -> String {
    let rounded = (value_mm * 1_000.0).round() / 1_000.0;
    if (rounded - rounded.round()).abs() < crate::tolerances::DIRECTION_TOL {
        format!("{}", rounded.round() as i64)
    } else {
        let s = format!("{rounded:.3}");
        s.trim_end_matches('0').trim_end_matches('.').to_owned()
    }
}

/// Parse a user-entered length/radius string into millimeters (`"10 mm"`, `"5"`, `"1 cm"`, `"2 in"`).
pub fn parse_spatial_dimension_length_mm(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim().replace(',', ".");
    if trimmed.is_empty() {
        return Err("3D dimension: length value cannot be empty".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    let (num_str, factor) = if let Some(s) = lower.strip_suffix("mm") {
        (s.trim(), 1.0)
    } else if let Some(s) = lower.strip_suffix("cm") {
        (s.trim(), 10.0)
    } else if let Some(s) = lower.strip_suffix("in") {
        (s.trim(), 25.4)
    } else if let Some(s) = lower.strip_suffix('m') {
        (s.trim(), 1000.0)
    } else {
        (lower.as_str(), 1.0)
    };
    let parsed: f64 = num_str
        .parse()
        .map_err(|_| format!("3D dimension: invalid length expression {raw:?}"))?;
    let mm = parsed * factor;
    if !mm.is_finite() || mm <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "3D dimension: length {raw:?} must be finite and positive"
        ));
    }
    Ok(mm)
}

/// Parse a user-entered angle string into degrees (`"90 deg"`, `"90"`, `"90°"`, `"1.57 rad"`).
pub fn parse_spatial_dimension_angle_deg(raw: &str) -> Result<f64, String> {
    let trimmed = raw.trim().replace(',', ".");
    if trimmed.is_empty() {
        return Err("3D dimension: angle value cannot be empty".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    let (num_str, is_rad) = if let Some(s) = lower.strip_suffix("deg") {
        (s.trim(), false)
    } else if let Some(s) = lower.strip_suffix('°') {
        (s.trim(), false)
    } else if let Some(s) = lower.strip_suffix("rad") {
        (s.trim(), true)
    } else {
        (lower.as_str(), false)
    };
    let parsed: f64 = num_str
        .parse()
        .map_err(|_| format!("3D dimension: invalid angle expression {raw:?}"))?;
    let deg = if is_rad { parsed.to_degrees() } else { parsed };
    if !deg.is_finite() || deg <= 1e-4 || deg >= 180.0 - 1e-4 {
        return Err(format!(
            "3D dimension: angle {raw:?} must be strictly between 0 and 180 degrees"
        ));
    }
    Ok(deg)
}

/// Find the shared vertex between two connected spatial lines.
/// Returns `Some((shared_vertex, first_other, second_other))`.
pub fn connected_lines_shared_vertex(
    first: SpatialSketchLine,
    second: SpatialSketchLine,
) -> Option<(SketchEntityId, SketchEntityId, SketchEntityId)> {
    let [a0, a1] = first.endpoints;
    let [b0, b1] = second.endpoints;
    if a0 == b0 {
        Some((a0, a1, b1))
    } else if a0 == b1 {
        Some((a0, a1, b0))
    } else if a1 == b0 {
        Some((a1, a0, b1))
    } else if a1 == b1 {
        Some((a1, a0, b0))
    } else {
        None
    }
}

/// Compute the included angle in degrees between rays `vertex -> p1` and `vertex -> p2`.
pub fn included_angle_deg(vertex: [f64; 3], p1: [f64; 3], p2: [f64; 3]) -> Result<f64, String> {
    let v1 = [p1[0] - vertex[0], p1[1] - vertex[1], p1[2] - vertex[2]];
    let v2 = [p2[0] - vertex[0], p2[1] - vertex[1], p2[2] - vertex[2]];
    let l1 = (v1[0] * v1[0] + v1[1] * v1[1] + v1[2] * v1[2]).sqrt();
    let l2 = (v2[0] * v2[0] + v2[1] * v2[1] + v2[2] * v2[2]).sqrt();
    if !l1.is_finite()
        || !l2.is_finite()
        || l1 < crate::tolerances::DIRECTION_TOL
        || l2 < crate::tolerances::DIRECTION_TOL
    {
        return Err("3D angle dimension: degenerate segment length".into());
    }
    let dot = (v1[0] * v2[0] + v1[1] * v2[1] + v1[2] * v2[2]) / (l1 * l2);
    Ok(dot.clamp(-1.0, 1.0).acos().to_degrees())
}

/// Rotate `p2` around `vertex` in the plane of `(p1 - vertex, p2 - vertex)` so that
/// the included angle between `p1 - vertex` and `new_p2 - vertex` equals `target_deg`,
/// preserving `|p2 - vertex|`.
pub fn rotate_connected_endpoint_to_angle(
    vertex: [f64; 3],
    p1: [f64; 3],
    p2: [f64; 3],
    target_deg: f64,
) -> Result<[f64; 3], String> {
    if !target_deg.is_finite() || target_deg <= 1e-4 || target_deg >= 180.0 - 1e-4 {
        return Err(format!(
            "3D angle dimension: target angle {target_deg:?} must be in (0, 180)"
        ));
    }
    let v1 = [p1[0] - vertex[0], p1[1] - vertex[1], p1[2] - vertex[2]];
    let v2 = [p2[0] - vertex[0], p2[1] - vertex[1], p2[2] - vertex[2]];
    let l1 = (v1[0] * v1[0] + v1[1] * v1[1] + v1[2] * v1[2]).sqrt();
    let l2 = (v2[0] * v2[0] + v2[1] * v2[1] + v2[2] * v2[2]).sqrt();
    if !l1.is_finite()
        || !l2.is_finite()
        || l1 < crate::tolerances::DIRECTION_TOL
        || l2 < crate::tolerances::DIRECTION_TOL
    {
        return Err("3D angle dimension: degenerate segment length".into());
    }
    let u1 = [v1[0] / l1, v1[1] / l1, v1[2] / l1];
    let u2 = [v2[0] / l2, v2[1] / l2, v2[2] / l2];
    let dot = u1[0] * u2[0] + u1[1] * u2[1] + u1[2] * u2[2];
    let perp = [
        u2[0] - u1[0] * dot,
        u2[1] - u1[1] * dot,
        u2[2] - u1[2] * dot,
    ];
    let perp_len = (perp[0] * perp[0] + perp[1] * perp[1] + perp[2] * perp[2]).sqrt();
    let w = if perp_len > crate::tolerances::DIRECTION_TOL {
        [perp[0] / perp_len, perp[1] / perp_len, perp[2] / perp_len]
    } else {
        let fallback = if u1[2].abs() < 0.9 {
            [0.0, 0.0, 1.0]
        } else {
            [1.0, 0.0, 0.0]
        };
        let c = [
            u1[1] * fallback[2] - u1[2] * fallback[1],
            u1[2] * fallback[0] - u1[0] * fallback[2],
            u1[0] * fallback[1] - u1[1] * fallback[0],
        ];
        let cl = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
        [c[0] / cl, c[1] / cl, c[2] / cl]
    };
    let rad = target_deg.to_radians();
    let (cos_a, sin_a) = (rad.cos(), rad.sin());
    Ok([
        vertex[0] + l2 * (u1[0] * cos_a + w[0] * sin_a),
        vertex[1] + l2 * (u1[1] * cos_a + w[1] * sin_a),
        vertex[2] + l2 * (u1[2] * cos_a + w[2] * sin_a),
    ])
}

/// Validate 3D sketch dimensions: unique nonzero IDs, finite positive values, and valid references.
pub(super) fn validate_dimensions(
    dimensions: &[SpatialSketchDimension],
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for dim in dimensions {
        if dim.id.0 == 0 || !identities.insert(dim.id) {
            return Err(format!(
                "spatial dimension {:?}: expected a unique nonzero identity",
                dim.id
            ));
        }
        if dim.name.trim().is_empty() {
            return Err(format!(
                "spatial dimension {:?}: expected a non-empty parameter name",
                dim.id
            ));
        }
        if !dim.value.is_finite() || dim.value <= 0.0 {
            return Err(format!(
                "spatial dimension {:?}: expected a finite positive value, got {:?}",
                dim.id, dim.value
            ));
        }
        if !dim.text_position.iter().all(|c| c.is_finite()) {
            return Err(format!(
                "spatial dimension {:?}: expected finite text position",
                dim.id
            ));
        }
        match dim.kind {
            SpatialSketchDimensionKind::Length { line } => {
                if !line_ids.contains(&line) {
                    return Err(format!(
                        "spatial dimension {:?}: line {line:?} not in sketch",
                        dim.id
                    ));
                }
            }
            SpatialSketchDimensionKind::Angle {
                first_line,
                second_line,
            } => {
                if first_line == second_line
                    || !line_ids.contains(&first_line)
                    || !line_ids.contains(&second_line)
                {
                    return Err(format!(
                        "spatial dimension {:?}: expected two distinct lines in sketch",
                        dim.id
                    ));
                }
                if dim.value >= 180.0 {
                    return Err(format!(
                        "spatial dimension {:?}: angle {:?} must be < 180 deg",
                        dim.id, dim.value
                    ));
                }
            }
            SpatialSketchDimensionKind::Radius { arc } => {
                if !arc_ids.contains(&arc) {
                    return Err(format!(
                        "spatial dimension {:?}: arc {arc:?} not in sketch",
                        dim.id
                    ));
                }
            }
        }
    }
    Ok(())
}

impl SpatialSketch {
    /// Replace points, lines, constraints, and length annotations while preserving arcs, splines, helices, bend data, and dimensions.
    pub fn with_lines_and_constraints(
        mut self,
        points: Vec<SpatialSketchPoint>,
        lines: Vec<SpatialSketchLine>,
        constraints: Vec<SpatialSketchCoincident>,
        length_annotations: Vec<SpatialSketchLengthAnnotation>,
    ) -> Result<Self, String> {
        self.points = points;
        self.lines = lines;
        self.constraints = constraints;
        self.length_annotations = length_annotations;
        self.rebuild_validated()
    }

    /// Return all 3D dimensions in this sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.dimensions(); }
    /// ```
    pub fn dimensions(&self) -> &[SpatialSketchDimension] {
        &self.extended.dimensions
    }

    /// Look up a 3D dimension by entity identity.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.dimension(oblikovati_sketch::SketchEntityId(1)); }
    /// ```
    pub fn dimension(&self, id: SketchEntityId) -> Option<&SpatialSketchDimension> {
        self.extended.dimensions.iter().find(|d| d.id == id)
    }

    /// Next unused parameter name (`"d0"`, `"d1"`, ...) in this 3D sketch.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: &oblikovati_sketch::Sketch3D) { let _ = s.next_dimension_name(); }
    /// ```
    pub fn next_dimension_name(&self) -> String {
        let mut idx = 0usize;
        loop {
            let candidate = format!("d{idx}");
            if !self.extended.dimensions.iter().any(|d| d.name == candidate) {
                return candidate;
            }
            idx += 1;
        }
    }

    /// Replace points, arcs, and dimensions while preserving all other sketch geometry.
    ///
    /// # Example
    /// ```no_run
    /// fn f(s: oblikovati_sketch::Sketch3D) { let _ = s.with_points_arcs_and_dimensions(vec![], vec![], vec![]); }
    /// ```
    pub fn with_points_arcs_and_dimensions(
        mut self,
        points: Vec<SpatialSketchPoint>,
        arcs: Vec<SpatialSketchArc>,
        dimensions: Vec<SpatialSketchDimension>,
    ) -> Result<Self, String> {
        self.points = points;
        self.arcs = arcs;
        self.extended.dimensions = dimensions;
        self.rebuild_validated()
    }

    pub(super) fn set_validated_dimensions(
        &mut self,
        dimensions: Vec<SpatialSketchDimension>,
    ) -> Result<(), String> {
        let mut identities = self.collect_entity_identities();
        let line_ids: BTreeSet<_> = self.lines.iter().map(|l| l.id).collect();
        let arc_ids: BTreeSet<_> = self
            .arcs
            .iter()
            .map(|a| a.id)
            .chain(self.extended.circles.iter().map(|c| c.id))
            .collect();
        validate_dimensions(&dimensions, &line_ids, &arc_ids, &mut identities)?;
        self.extended.dimensions = dimensions;
        Ok(())
    }

    fn collect_entity_identities(&self) -> BTreeSet<SketchEntityId> {
        let mut ids = BTreeSet::new();
        ids.extend(self.points.iter().map(|p| p.id));
        ids.extend(self.lines.iter().map(|l| l.id));
        ids.extend(self.arcs.iter().map(|a| a.id));
        ids.extend(self.extended.circles.iter().map(|c| c.id));
        ids.extend(self.splines.iter().map(|s| s.id));
        ids.extend(self.helices.iter().map(|h| h.id));
        ids.extend(self.constraints.iter().map(|c| c.id));
        ids.extend(self.axis_constraints.iter().map(|c| c.id));
        self.extend_extra_constraint_ids(&mut ids);
        ids.extend(self.radius_annotations.iter().map(|r| r.id));
        ids
    }

    fn extend_extra_constraint_ids(&self, ids: &mut BTreeSet<SketchEntityId>) {
        let extra = &self.extra_constraints;
        ids.extend(extra.fix_constraints.iter().map(|c| c.id));
        ids.extend(extra.colinear_constraints.iter().map(|c| c.id));
        ids.extend(extra.equal_constraints.iter().map(|c| c.id));
        ids.extend(extra.parallel_constraints.iter().map(|c| c.id));
        ids.extend(extra.perpendicular_constraints.iter().map(|c| c.id));
        ids.extend(extra.tangent_constraints.iter().map(|c| c.id));
    }
}
