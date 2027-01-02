// SPDX-License-Identifier: GPL-2.0-only
//! The references of features from files before #4405 that named one face and used another.
//!
//! The number in the key of a face is its place in the evaluated body. Earlier versions read it as
//! the number in the definition, or as the number of a profile curve. A feature that used the
//! correct face stays as it is. For another feature neither face is clearly the one that the user
//! wants, thus it fails with a message, and no geometry changes without one.
use super::{
    LiveInputs, OutputRole, SurfacingFeatureDefinition, SurfacingGeometryRef,
    inputs_face_key::{base_face_place, producer_of_key},
    inputs_resolve::resolve_surface_body_ref_before,
    live_inputs::face_identity,
};
use crate::{
    feature::{FeatureId, work_geometry::WorkGeometryDefinition},
    history::DocumentSnapshot,
    kernel::body_queries::decode_hex_key,
    surfacing::{primary_surfaces::NurbsSurfacePatch, trim_extend::cos::closest_point_on_patch},
    tolerances::COARSE_SOLVER_TOL,
    vec3,
};

impl SurfacingFeatureDefinition {
    /// Refuse a feature of an earlier version that used another face than the one that its
    /// reference names. `snapshot` has the evaluated inputs of `reader`.
    ///
    /// # Example
    /// ```ignore
    /// definition.require_named_faces(&snapshot, feature)?;
    /// ```
    pub(crate) fn require_named_faces(
        &self,
        snapshot: &DocumentSnapshot,
        reader: FeatureId,
    ) -> Result<(), String> {
        if self.recipe.named_faces {
            return Ok(());
        }
        let mut references = self.references();
        let other = references.find(|reference| uses_other_face(snapshot, reader, reference));
        other.map_or(Ok(()), |reference| Err(other_face_cause(reference)))
    }
}

fn other_face_cause(reference: &SurfacingGeometryRef) -> String {
    let source = reference.body_feature_name().unwrap_or_default();
    let key = reference.model_key().unwrap_or_default();
    format!(
        "an earlier version used another face of {source:?} than the one with the key {key:?}: \
         expected a face that is selected again"
    )
}

/// An additional body of a feature has one face, thus its key had no wrong number.
fn uses_other_face(
    snapshot: &DocumentSnapshot,
    reader: FeatureId,
    reference: &SurfacingGeometryRef,
) -> bool {
    let Some((feature, key)) = face_identity(reference) else {
        return false;
    };
    if OutputRole::of_key(&key).is_some() {
        return false;
    }
    let bytes = decode_hex_key(&key).unwrap_or_default();
    match base_face_place(&bytes) {
        Some(place) => has_other_number(&snapshot.live_inputs, &key, place),
        None => is_other_profile_face(snapshot, reader, (reference, feature)),
    }
}

fn has_other_number(live: &LiveInputs, key: &str, place: usize) -> bool {
    let order = producer_of_key(key).and_then(|made_by| live.face_order(made_by));
    order.is_some_and(|order| order.number_at(place) != Some(place))
}

/// An extrusion and a ruled surface always found the face with the key. The other sketch features
/// read the number of a profile curve.
fn is_other_profile_face(
    snapshot: &DocumentSnapshot,
    reader: FeatureId,
    (reference, feature): (&SurfacingGeometryRef, FeatureId),
) -> bool {
    use WorkGeometryDefinition::{RuledSurface, SketchPrism};
    let made_by = snapshot.work_geometry.get(feature);
    if made_by.is_ok_and(|it| matches!(it.definition(), SketchPrism(_) | RuledSurface(_))) {
        return false;
    }
    let read = |reference| resolve_surface_body_ref_before(snapshot, reference, Some(reader));
    match (read(reference), read(&reference.with_number_only())) {
        (Ok((named, _)), Ok((used, _))) => !is_on(&used, &named),
        // The earlier version gave no surface for this reference, thus it used no other face.
        _ => false,
    }
}

/// Whether the middle of `named` is on `used`.
fn is_on(used: &NurbsSurfacePatch, named: &NurbsSurfacePatch) -> bool {
    let ((u0, u1), (v0, v1)) = (named.u_domain(), named.v_domain());
    let middle = named.eval(u0.midpoint(u1), v0.midpoint(v1));
    let [u, v] = closest_point_on_patch(used, middle, None);
    vec3::dist(used.eval(u, v), middle) <= COARSE_SOLVER_TOL
}

impl SurfacingGeometryRef {
    /// The same reference without its key.
    fn with_number_only(&self) -> Self {
        let mut numbered = self.clone();
        if let Self::SurfaceBody { reference_key, .. } = &mut numbered {
            *reference_key = None;
        }
        numbered
    }
}

#[cfg(test)]
#[path = "face_names_tests.rs"]
mod tests;
