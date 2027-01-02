// SPDX-License-Identifier: GPL-2.0-only
//! What the curves of a feature come from, which gives their reference keys (#4405).
//!
//! A section or a projection can have many curves, and an edit adds or removes some of them. A key
//! from the order of the curves then names another curve, thus the parents give the key.
use super::{SurfacingGeometryRef, SurfacingOperation};
use crate::feature::{FeatureId, part::PartFeatureDefinition};
use serde::{Deserialize, Serialize};

/// The surface of a curve, and its place on that surface.
///
/// # Example
/// `CurveParents { feature: 7, surface: None, place: -2 }` is the second plane before the origin.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CurveParents {
    /// The feature that made the surface.
    pub feature: u64,
    /// The reference key of the surface (hexadecimal digits), when the source names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub surface: Option<String>,
    /// The number of the plane from the fixed origin. A projection has 0 where it comes
    /// in through the face, and 1 where it leaves. A piece of a curve has its number from the start.
    #[serde(default)]
    pub place: i64,
}

impl CurveParents {
    /// The parents of a curve on the surface that `source` names.
    pub(crate) fn on_source(source: &SurfacingGeometryRef, place: i64) -> Self {
        let surface = match source {
            SurfacingGeometryRef::SurfaceBody { reference_key, .. } => reference_key.clone(),
            _ => None,
        };
        Self {
            feature: source.bound_feature_id().map_or(0, |made_by| made_by.0),
            surface: surface.filter(|key| !key.is_empty()),
            place,
        }
    }

    /// The parents of a curve on a body without a known face.
    pub(crate) fn on_body(made_by: FeatureId, place: i64) -> Self {
        Self {
            feature: made_by.0,
            surface: None,
            place,
        }
    }

    /// The parents of a curve on the face `key` of a body.
    pub(crate) fn on_face(made_by: FeatureId, key: String, place: i64) -> Self {
        Self {
            feature: made_by.0,
            surface: Some(key),
            place,
        }
    }
}

impl SurfacingOperation {
    /// The parents of each curve, in the order of the edges of the body. A feature from before
    /// #4405 has none, and its keys stay the numbers of its edges.
    pub(crate) fn curve_parents(&self) -> Option<Vec<&CurveParents>> {
        match self {
            Self::ContourSections { curves, .. } => {
                curves.iter().map(|curve| curve.parents.as_ref()).collect()
            }
            Self::ProjectedCurves {
                curves, parents, ..
            }
            | Self::CurvePieces {
                curves, parents, ..
            } if parents.len() == curves.len() => Some(parents.iter().collect()),
            _ => None,
        }
    }

    /// Give the curves the same type of keys as those of `before`, thus an old file keeps its keys.
    pub(crate) fn keep_key_type_of(&mut self, before: &Self) {
        let is_same_kind = std::mem::discriminant(self) == std::mem::discriminant(before);
        if is_same_kind && before.curve_parents().is_none() {
            self.drop_curve_parents();
        }
    }

    /// Name the curves by their order, as a feature from before #4405 does.
    pub(super) fn drop_curve_parents(&mut self) {
        match self {
            Self::ContourSections { curves, .. } => {
                curves.iter_mut().for_each(|curve| curve.parents = None);
            }
            Self::ProjectedCurves { parents, .. } => parents.clear(),
            _ => {}
        }
    }
}

impl PartFeatureDefinition {
    /// [`SurfacingOperation::keep_key_type_of`] for the definition that replaces `before`.
    pub(crate) fn with_curve_key_type_of(mut self, before: &Self) -> Self {
        if let (Self::Surfacing(made), Self::Surfacing(before)) = (&mut self, before) {
            made.keep_curve_key_type_of(before);
        }
        self
    }
}

#[cfg(test)]
#[path = "curve_parents_tests.rs"]
mod tests;
