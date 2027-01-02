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

/// Find the shared vertex between two connected spatial lines, matching either by shared
/// point identity or by coincident 3D endpoint coordinates within tolerance.
///
/// # Examples
/// ```ignore
/// let shared = connected_lines_shared_vertex_in(&recipe, first_line, second_line);
/// assert!(shared.is_some());
/// ```
pub fn connected_lines_shared_vertex_in(
    recipe: &super::SpatialSketchRecipe,
    first: SpatialSketchLine,
    second: SpatialSketchLine,
) -> Option<(SketchEntityId, SketchEntityId, SketchEntityId)> {
    if let Some(found) = connected_lines_shared_vertex(first, second) {
        return Some(found);
    }
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    for (i, &a_id) in first.endpoints.iter().enumerate() {
        let a_pos = super::solve::get_pt(recipe, a_id)?;
        for (j, &b_id) in second.endpoints.iter().enumerate() {
            let b_pos = super::solve::get_pt(recipe, b_id)?;
            if crate::vec3::dist(a_pos, b_pos) <= tol {
                return Some((a_id, first.endpoints[1 - i], second.endpoints[1 - j]));
            }
        }
    }
    None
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
    let ((u1, _), (u2, l2)) = angle_unit_rays(vertex, p1, p2)?;
    let w = in_plane_perp_axis(u1, u2);
    let (sin_a, cos_a) = target_deg.to_radians().sin_cos();
    Ok([
        vertex[0] + l2 * (u1[0] * cos_a + w[0] * sin_a),
        vertex[1] + l2 * (u1[1] * cos_a + w[1] * sin_a),
        vertex[2] + l2 * (u1[2] * cos_a + w[2] * sin_a),
    ])
}

type UnitRay = ([f64; 3], f64);

fn angle_unit_rays(
    vertex: [f64; 3],
    p1: [f64; 3],
    p2: [f64; 3],
) -> Result<(UnitRay, UnitRay), String> {
    let v1 = [p1[0] - vertex[0], p1[1] - vertex[1], p1[2] - vertex[2]];
    let v2 = [p2[0] - vertex[0], p2[1] - vertex[1], p2[2] - vertex[2]];
    let l1 = (v1[0] * v1[0] + v1[1] * v1[1] + v1[2] * v1[2]).sqrt();
    let l2 = (v2[0] * v2[0] + v2[1] * v2[1] + v2[2] * v2[2]).sqrt();
    let tol = crate::tolerances::DIRECTION_TOL;
    if !l1.is_finite() || !l2.is_finite() || l1 < tol || l2 < tol {
        return Err("3D angle dimension: degenerate segment length".into());
    }
    Ok((
        ([v1[0] / l1, v1[1] / l1, v1[2] / l1], l1),
        ([v2[0] / l2, v2[1] / l2, v2[2] / l2], l2),
    ))
}

fn in_plane_perp_axis(u1: [f64; 3], u2: [f64; 3]) -> [f64; 3] {
    let perp = crate::vec3::sub(u2, crate::vec3::scale(u1, crate::vec3::dot(u1, u2)));
    let perp_len = crate::vec3::norm(perp);
    if perp_len > crate::tolerances::DIRECTION_TOL {
        return crate::vec3::scale(perp, 1.0 / perp_len);
    }
    let fb = if u1[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    let c = crate::vec3::cross(u1, fb);
    crate::vec3::scale(c, 1.0 / crate::vec3::norm(c))
}

/// Validate 3D sketch dimensions: unique nonzero IDs, finite positive values, and valid references.
pub(super) fn validate_dimensions(
    dimensions: &[SpatialSketchDimension],
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    for dim in dimensions {
        validate_dimension_header(dim, identities)?;
        validate_dimension_values(dim)?;
        validate_dimension_kind(dim, line_ids, arc_ids)?;
    }
    Ok(())
}

fn validate_dimension_header(
    dim: &SpatialSketchDimension,
    identities: &mut BTreeSet<SketchEntityId>,
) -> Result<(), String> {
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
    Ok(())
}

fn validate_dimension_values(dim: &SpatialSketchDimension) -> Result<(), String> {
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
    Ok(())
}

fn validate_dimension_kind(
    dim: &SpatialSketchDimension,
    line_ids: &BTreeSet<SketchEntityId>,
    arc_ids: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    use SpatialSketchDimensionKind as K;
    let id = dim.id;
    match dim.kind {
        K::Length { line } if !line_ids.contains(&line) => {
            Err(missing_dim_entity(id, "line", line))
        }
        K::Angle {
            first_line,
            second_line,
        } => validate_angle_dimension(dim, first_line, second_line, line_ids),
        K::Radius { arc } if !arc_ids.contains(&arc) => Err(missing_dim_entity(id, "arc", arc)),
        _ => Ok(()),
    }
}

fn missing_dim_entity(id: SketchEntityId, kind: &str, entity: SketchEntityId) -> String {
    format!("spatial dimension {id:?}: {kind} {entity:?} not in sketch")
}

fn validate_angle_dimension(
    dim: &SpatialSketchDimension,
    first: SketchEntityId,
    second: SketchEntityId,
    lines: &BTreeSet<SketchEntityId>,
) -> Result<(), String> {
    if first == second || !lines.contains(&first) || !lines.contains(&second) {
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
    Ok(())
}

pub(super) fn solve_angle_dim(
    recipe: &mut super::SpatialSketchRecipe,
    fixed: &BTreeSet<SketchEntityId>,
    l1_id: SketchEntityId,
    l2_id: SketchEntityId,
    deg: f64,
) -> f64 {
    let Some((free_id, [shared, first, second])) = angle_vertex_positions(recipe, l1_id, l2_id)
    else {
        return 0.0;
    };
    let Ok(np2) = rotate_connected_endpoint_to_angle(shared, first, second, deg) else {
        return f64::INFINITY;
    };
    super::solve::set_pt_if_free(recipe, fixed, free_id, np2);
    crate::vec3::dist(second, np2)
}

fn angle_vertex_positions(
    recipe: &super::SpatialSketchRecipe,
    l1_id: SketchEntityId,
    l2_id: SketchEntityId,
) -> Option<(SketchEntityId, [[f64; 3]; 3])> {
    let l1 = *recipe.lines.iter().find(|l| l.id == l1_id)?;
    let l2 = *recipe.lines.iter().find(|l| l.id == l2_id)?;
    let (shared, other1, other2) = connected_lines_shared_vertex_in(recipe, l1, l2)?;
    Some((
        other2,
        [
            super::solve::get_pt(recipe, shared)?,
            super::solve::get_pt(recipe, other1)?,
            super::solve::get_pt(recipe, other2)?,
        ],
    ))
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
