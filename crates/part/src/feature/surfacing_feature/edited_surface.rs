// SPDX-License-Identifier: GPL-2.0-only
//! The faces of a live body that an edit of one surface replaces (#4405).
use super::{
    SurfacingGeometryRef,
    inputs_face_key::{FACE_KIND, base_face_keys},
};
use crate::{
    feature::{
        FeatureId,
        non_parametric_base::{BrepFaceModel, BsplineSurfaceModel},
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, ReferenceEnvelope},
    kernel::{
        NamedSolid,
        body_queries::{decode_hex_key, hex_key},
        transient_brep::FaceOrder,
    },
    surfacing::advanced_ops::is_trimmed,
};

type Place<'a> = (&'a DocumentEditHistory, DocumentGuid);

impl SurfacingGeometryRef {
    /// The keys of the faces of `solid` that are the surface of this reference. The parts of one
    /// divided surface go together. The list is empty when the body has no other surface.
    ///
    /// # Example
    /// ```ignore
    /// let faces = source.surface_faces(&body, (history, document), made_by)?;
    /// ```
    pub(crate) fn surface_faces(
        &self,
        solid: &NamedSolid,
        (history, document): Place<'_>,
        made_by: FeatureId,
    ) -> Result<Vec<Vec<u8>>, String> {
        let faces = solid.face_reference_keys(history, document)?;
        if faces.len() < 2 {
            return Ok(Vec::new());
        }
        let order = solid.face_order().cloned().unwrap_or_default();
        let selected = self.selected_face((&faces, &order), document, made_by)?;
        let parts = parts_of_surface(solid, (history, document), &faces, selected)?;
        match parts.len() == faces.len() {
            true => Ok(Vec::new()),
            false => Ok(parts),
        }
    }

    fn selected_face<'k>(
        &self,
        (faces, order): (&'k [Vec<u8>], &FaceOrder),
        document: DocumentGuid,
        made_by: FeatureId,
    ) -> Result<&'k Vec<u8>, String> {
        let selection = self.face_selection();
        let (index, key) =
            selection.ok_or_else(|| format!("{self:?}: expected a surface of a body"))?;
        let wanted: Vec<_> = match key.and_then(face_key) {
            Some(key) => vec![key],
            None => named_face_keys(order.place_of(index), document, made_by),
        };
        let mut found = faces.iter().filter(|face| wanted.contains(face));
        found.next().ok_or_else(|| {
            let count = faces.len();
            format!("{self:?}: expected one of the {count} faces that the body has now")
        })
    }
}

/// The keys that the face at this place of a body from a definition can have.
fn named_face_keys(
    place: Option<usize>,
    document: DocumentGuid,
    made_by: FeatureId,
) -> Vec<Vec<u8>> {
    let keys = place.map(|place| base_face_keys(document, made_by, place));
    keys.into_iter().flatten().collect()
}

/// The bytes of a key that names a face; a key of a body gives nothing.
fn face_key(key: &str) -> Option<Vec<u8>> {
    let bytes = decode_hex_key(key).ok()?;
    let kind = ReferenceEnvelope::decode(&bytes).ok()?.kind;
    (kind == FACE_KIND).then_some(bytes)
}

fn parts_of_surface(
    solid: &NamedSolid,
    place: Place<'_>,
    faces: &[Vec<u8>],
    selected: &[u8],
) -> Result<Vec<Vec<u8>>, String> {
    let Some(surface) = trimmed_surface(solid, place, selected)? else {
        return Ok(vec![selected.to_owned()]);
    };
    let mut parts = Vec::new();
    for face in faces {
        if trimmed_surface(solid, place, face)?.as_ref() == Some(&surface) {
            parts.push(face.clone());
        }
    }
    Ok(parts)
}

/// The NURBS surface of a face with a trim. Two faces without a trim are two surfaces, also when
/// they have the same shape.
fn trimmed_surface(
    solid: &NamedSolid,
    (history, document): Place<'_>,
    face: &[u8],
) -> Result<Option<BsplineSurfaceModel>, String> {
    let face = solid.body_face_geometry(history, document, &hex_key(face), false)?;
    let face = BrepFaceModel {
        surface: face.surface,
        loops: face.loops.unwrap_or_default(),
        ..Default::default()
    };
    // A plane or a cylinder is one face of a solid, thus it has no other parts.
    let has_parts = face.surface.bspline.is_some() && is_trimmed(&face)?;
    Ok(face.surface.bspline.filter(|_| has_parts))
}
