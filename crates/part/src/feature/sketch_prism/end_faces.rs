// SPDX-License-Identifier: GPL-2.0-only
//! How an extrusion uses the faces where it starts and ends (#4432).
use super::*;

/// The side of a curved face where an extrusion that crosses the face two times ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum CurvedEnd {
    Nearer,
    Farther,
}

/// The options for the faces of an extent. The default is a face that continues past its border
/// and an end at the first side of a curved face.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EndFaceUse {
    /// The face stops at its border, thus it must cover all of the profile.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub own_border: bool,
    /// The choice of the user for a curved face; nothing for a flat one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub curved: Option<CurvedEnd>,
}

impl EndFaceUse {
    /// True when the recipe needs no record; example: `EndFaceUse::default().is_default()`.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl SketchPrismDefinition {
    /// Set how the extrusion uses the faces of its extent.
    ///
    /// # Example
    /// ```ignore
    /// # use oblikovati_part::feature::sketch_prism::{EndFaceUse, SketchPrismDefinition};
    /// # fn clipped(def: SketchPrismDefinition) {
    /// let _ = def.with_end_faces(EndFaceUse { own_border: true, curved: None });
    /// # }
    /// ```
    pub fn with_end_faces(mut self, end_faces: EndFaceUse) -> Result<Self, SketchPrismError> {
        if !end_faces.is_default() && !self.ends_at_a_face() {
            let message = format!("extrude {end_faces:?}: expected an extent with a face");
            return Err(self.decline(SketchPrismCause::Definition(message)));
        }
        self.end_faces = end_faces;
        Ok(self)
    }

    /// Inspect how the extrusion uses the faces of its extent; example: `def.end_faces()`.
    pub fn end_faces(&self) -> EndFaceUse {
        self.end_faces
    }

    fn ends_at_a_face(&self) -> bool {
        use SketchPrismExtent as X;
        let at_face = |end: &ExtrudeEndCondition| match end {
            ExtrudeEndCondition::UpToSurface { target }
            | ExtrudeEndCondition::OffsetFromSurface { target, .. } => is_face(target),
            _ => false,
        };
        match &self.extent {
            Some(X::ToFace { to }) => is_face(to),
            Some(X::FromTo { from, to }) => is_face(from) || is_face(to),
            Some(X::Directional { first, second }) => {
                at_face(first) || second.as_ref().is_some_and(at_face)
            }
            _ => false,
        }
    }
}

fn is_face(reference: &crate::feature::work_plane::WorkPlaneReference) -> bool {
    use crate::feature::work_plane::WorkPlaneReference as R;
    matches!(reference, R::Face(_) | R::GoPrismFace(_))
}
