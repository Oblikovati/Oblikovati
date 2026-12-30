// SPDX-License-Identifier: GPL-2.0-only
//! Match an edge of a freeform body with an edge of the part (#4405).
use super::{
    edge_match::{EdgeTarget, match_edge},
    flatten::VertexMoves,
};
use crate::{
    EvaluatedPart, PartDocument,
    feature::FeatureId,
    kernel::NamedSolid,
    surfacing::{NurbsCurve3D, primary_surfaces::NurbsSurfacePatch},
};

/// A length of the kernel is in cm.
const MM: f64 = 10.0;
/// The levels that the evaluation of a changed form accepts.
const LEVELS: [i64; 2] = [1, 3];

impl PartDocument {
    /// The moves in cm that put cage `edge` of the freeform `feature` on the part edge with the
    /// text `target`, and the largest distance that stays between them, in mm.
    ///
    /// `continuity` is `Position`, or `Tangent` for a smooth joint with a face of the target.
    ///
    /// # Example
    /// ```ignore
    /// let (moves, gap_mm) = part.cage_edge_match(&evaluated, (3, [0, 1]), "edge:4f..", "Tangent")?;
    /// ```
    pub fn cage_edge_match(
        &self,
        evaluated: &EvaluatedPart,
        (feature, edge): (u64, [usize; 2]),
        target: &str,
        continuity: &str,
    ) -> Result<(VertexMoves, f64), String> {
        let cage = self.edited_cage(feature)?;
        let level = self.freeform_cage(feature).map_or(0, |edits| edits.level);
        let level = level.clamp(LEVELS[0], LEVELS[1]) as usize;
        let target = edge_target(evaluated, FeatureId(feature), target, continuity)?;
        let found = match_edge(&cage, level, edge, &target)?;
        Ok((found.moves, found.gap * MM))
    }
}

fn edge_target(
    evaluated: &EvaluatedPart,
    form: FeatureId,
    target: &str,
    continuity: &str,
) -> Result<EdgeTarget, String> {
    let is_smooth = is_smooth(continuity)?;
    let (body, key) = target_edge(evaluated, form, target)?;
    let faces = match is_smooth {
        true => faces_of(evaluated, body, key)?,
        false => Vec::new(),
    };
    let curve = curve_of(evaluated, body, key)?;
    Ok(EdgeTarget { curve, faces })
}

fn is_smooth(continuity: &str) -> Result<bool, String> {
    match continuity {
        "Position" => Ok(false),
        "Tangent" => Ok(true),
        other => Err(format!(
            "continuity {other:?} is not available for a freeform edge: expected Position or Tangent"
        )),
    }
}

/// The body with the edge, and the key of the edge. An edge of the form would move with it.
fn target_edge<'a>(
    evaluated: &'a EvaluatedPart,
    form: FeatureId,
    target: &'a str,
) -> Result<(&'a NamedSolid, &'a str), String> {
    let expected = || format!("target {target:?}: expected an edge of the part");
    let key = target.strip_prefix("edge:").ok_or_else(expected)?;
    let (scope, document) = (evaluated.scope(), evaluated.document_guid());
    let has_edge = |body: &&NamedSolid| body.resolve_edge_by_wire_key(scope, document, key).is_ok();
    let evaluation = evaluated.evaluation();
    if evaluation.bodies_for_feature(form).any(|it| has_edge(&it)) {
        return Err("the target is an edge of the same form: expected another body".into());
    }
    let body = evaluation.ordered_bodies().find(has_edge);
    Ok((body.ok_or_else(expected)?, key))
}

fn curve_of(
    evaluated: &EvaluatedPart,
    body: &NamedSolid,
    key: &str,
) -> Result<NurbsCurve3D, String> {
    let read = body.body_edge_geometry(evaluated.scope(), evaluated.document_guid(), key, true)?;
    let spline = read.curve.bspline;
    let spline = spline.ok_or_else(|| format!("edge {key}: expected a curve"))?;
    let degree = usize::try_from(spline.degree).map_err(|cause| cause.to_string())?;
    let points = spline.poles.iter().map(|at| [at.x, at.y, at.z]).collect();
    NurbsCurve3D::from_explicit(degree, points, spline.weights, spline.knots)
}

fn faces_of(
    evaluated: &EvaluatedPart,
    body: &NamedSolid,
    key: &str,
) -> Result<Vec<NurbsSurfacePatch>, String> {
    let (scope, document) = (evaluated.scope(), evaluated.document_guid());
    let faces = body.incident_face_keys_for_edge(scope, document, key)?;
    if faces.is_empty() {
        return Err("the target edge has no face: expected Position for a free curve".into());
    }
    let patch = |face: &String| patch_of(evaluated, body, face);
    faces.iter().map(patch).collect()
}

fn patch_of(
    evaluated: &EvaluatedPart,
    body: &NamedSolid,
    face: &str,
) -> Result<NurbsSurfacePatch, String> {
    let read = body.body_face_geometry(evaluated.scope(), evaluated.document_guid(), face, true)?;
    let spline = read.surface.bspline;
    let spline = spline.ok_or_else(|| format!("face {face}: expected a surface"))?;
    let patch = NurbsSurfacePatch::from_bspline_surface_model(&spline);
    patch.map_err(|cause| cause.to_string())
}
