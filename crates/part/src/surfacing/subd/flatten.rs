// SPDX-License-Identifier: GPL-2.0-only
//! Put vertices of a control cage on one plane (#4405).
use crate::{
    PartDocument,
    document::FreeformCageEdits,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingOperation, freeform_to_subd_cage},
    },
    surfacing::{
        curve_tools::{best_fit_plane, plane_with_locked_ends},
        subd::{SubdCage, canonical_edge},
    },
    vec3,
};

/// Vertices of a cage with their moves in cm.
pub(super) type VertexMoves = Vec<(usize, [f64; 3])>;

fn has_cage(definition: &PartFeatureDefinition) -> bool {
    match definition {
        PartFeatureDefinition::Freeform(_) => true,
        PartFeatureDefinition::Surfacing(made) => {
            matches!(made.operation(), SurfacingOperation::SubdSurface { .. })
        }
        _ => false,
    }
}

impl PartDocument {
    /// The features with a control cage whose body is in the part, in the order of the features.
    /// A form that a later tool replaced is not one of them.
    ///
    /// # Example
    /// ```ignore
    /// let newest = part.shown_forms().pop();
    /// ```
    pub fn shown_forms(&self) -> Vec<u64> {
        let features = self.features().features().iter();
        let mut shown = Vec::new();
        for feature in features.filter(|feature| !feature.suppressed()) {
            if let PartFeatureDefinition::Surfacing(made) = feature.definition() {
                let replaced = made.replacements();
                let replaced = replaced.filter_map(|(_, source)| source.bound_feature_id());
                let replaced: Vec<FeatureId> = replaced.collect();
                shown.retain(|form| !replaced.contains(&FeatureId(*form)));
            }
            if has_cage(feature.definition()) {
                shown.push(feature.id().0);
            }
        }
        shown
    }

    /// The moves that put cage `vertices` of the freeform `feature` on one plane, in cm.
    ///
    /// The plane has the smallest distance to the vertices, or it goes through their middle with
    /// the given `normal`. `locks_ends` keeps the first and the last vertex where they are.
    ///
    /// # Example
    /// ```ignore
    /// let moves = part.cage_flattening(3, &[0, 1, 2, 5], None, false)?;
    /// ```
    pub fn cage_flattening(
        &self,
        feature: u64,
        vertices: &[usize],
        normal: Option<[f64; 3]>,
        locks_ends: bool,
    ) -> Result<VertexMoves, String> {
        let cage = self.edited_cage(feature)?.vertices;
        let place = |vertex: &usize| {
            let at = cage.get(*vertex).copied();
            at.ok_or_else(|| format!("vertex {vertex}: expected less than {}", cage.len()))
        };
        let points: Vec<[f64; 3]> = vertices.iter().map(place).collect::<Result<_, _>>()?;
        let shifts = flattening(&points, normal, locks_ends)?;
        let moves = vertices.iter().copied().zip(shifts);
        Ok(moves.filter(|(_, shift)| *shift != [0.0; 3]).collect())
    }

    /// The cage of a freeform body with the changes of the user.
    pub(super) fn edited_cage(&self, feature: u64) -> Result<SubdCage, String> {
        let found = self.features().get(FeatureId(feature));
        let found = found.map_err(|cause| cause.to_string())?;
        let PartFeatureDefinition::Freeform(body) = found.definition() else {
            let kind = found.definition().kind();
            return Err(format!(
                "feature {feature} has kind {kind:?}: expected a freeform body"
            ));
        };
        let mut cage = freeform_to_subd_cage(&self.to_eval_snapshot(), body)?;
        if let Some(edits) = self.freeform_cage(feature) {
            apply_edits(&mut cage, edits);
        }
        Ok(cage)
    }
}

fn apply_edits(cage: &mut SubdCage, edits: &FreeformCageEdits) {
    for (index, offset) in &edits.vertex_offsets {
        if let Some(vertex) = cage.vertices.get_mut(*index) {
            *vertex = vec3::add(*vertex, *offset);
        }
    }
    for (&[a, b], sharpness) in &edits.edge_creases {
        cage.edge_creases.insert(canonical_edge(a, b), *sharpness);
    }
}

/// The shift of each point to the common plane.
fn flattening(
    points: &[[f64; 3]],
    normal: Option<[f64; 3]>,
    locks_ends: bool,
) -> Result<Vec<[f64; 3]>, String> {
    let (origin, normal) = common_plane(points, normal, locks_ends)?;
    let last = points.len().saturating_sub(1);
    let shift = |(index, point): (usize, &[f64; 3])| {
        if locks_ends && (index == 0 || index == last) {
            return [0.0; 3];
        }
        vec3::scale(normal, -vec3::dot(vec3::sub(*point, origin), normal))
    };
    Ok(points.iter().enumerate().map(shift).collect())
}

/// The place and the normal of the plane that takes all points.
fn common_plane(
    points: &[[f64; 3]],
    normal: Option<[f64; 3]>,
    locks_ends: bool,
) -> Result<([f64; 3], [f64; 3]), String> {
    match (normal, locks_ends) {
        (Some(_), true) => {
            Err("Lock Ends with a parallel plane: expected the direction Fit".into())
        }
        (Some(normal), false) => Ok((best_fit_plane(points)?.0, normal)),
        (None, true) => plane_with_locked_ends(points),
        (None, false) => best_fit_plane(points),
    }
}

#[cfg(test)]
#[path = "flatten_tests.rs"]
mod tests;
