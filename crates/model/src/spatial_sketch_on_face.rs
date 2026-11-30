// SPDX-License-Identifier: GPL-2.0-only
//! 3D spatial sketch On Face point constraint tying a sketch point to a model face.
use std::collections::BTreeSet;

use super::SpatialSketch;
use crate::sketch::SketchEntityId;

fn is_false(value: &bool) -> bool {
    !*value
}

/// A 3D On Face relation constraining a spatial sketch point to lie on a solid model face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSketchOnFaceConstraint {
    pub id: SketchEntityId,
    pub point: SketchEntityId,
    pub face_index: usize,
    #[serde(default, skip_serializing_if = "is_false")]
    pub hidden: bool,
}

impl SpatialSketch {
    /// Return all 3D On Face constraints in this sketch.
    pub fn on_face_constraints(&self) -> &[SpatialSketchOnFaceConstraint] {
        &self.on_face_constraints
    }

    /// Replace On Face constraints while preserving all other sketch geometry.
    pub fn with_on_face_constraints(
        mut self,
        on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    ) -> Result<Self, String> {
        self.set_validated_on_face_constraints(on_face_constraints)?;
        Ok(self)
    }

    pub(super) fn set_validated_on_face_constraints(
        &mut self,
        on_face_constraints: Vec<SpatialSketchOnFaceConstraint>,
    ) -> Result<(), String> {
        let point_ids: BTreeSet<SketchEntityId> = self.points.iter().map(|p| p.id).collect();
        let mut ids: BTreeSet<SketchEntityId> = BTreeSet::new();
        for c in &on_face_constraints {
            if c.id.0 == 0 || !ids.insert(c.id) {
                return Err(format!(
                    "spatial on-face constraint {:?}: expected a unique nonzero identity",
                    c.id
                ));
            }
            if !point_ids.contains(&c.point) {
                return Err(format!(
                    "spatial on-face constraint {:?} point {:?}: expected a point in the same sketch",
                    c.id, c.point
                ));
            }
        }
        self.on_face_constraints = on_face_constraints;
        Ok(())
    }
}
