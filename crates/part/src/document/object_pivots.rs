// SPDX-License-Identifier: GPL-2.0-only
//! The pivots of the objects: a transform of an object without a picked pivot uses them (#4405).
use super::PartDocument;
use crate::feature::{
    FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation,
};
use std::collections::BTreeMap;

impl PartDocument {
    /// The pivot in centimeters of the object that the feature `id` makes. An object without one
    /// has it at the origin. A change of the size does not move its pivot.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{FeatureId, PartDocument};
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(doc.object_pivot(FeatureId(7)), [0.0; 3]);
    /// ```
    pub fn object_pivot(&self, id: FeatureId) -> [f64; 3] {
        let own = self.extras.object_pivots.get(&id.0).copied();
        own.or_else(|| self.scale_pivot(id)).unwrap_or_default()
    }

    fn scale_pivot(&self, id: FeatureId) -> Option<[f64; 3]> {
        let feature = self.features.get(id).ok()?;
        let PartFeatureDefinition::Surfacing(object) = feature.definition() else {
            return None;
        };
        match object.operation() {
            SurfacingOperation::ScaledObject { pivot, .. } => Some(*pivot),
            _ => None,
        }
    }

    /// Give the object of the feature `id` a pivot, in centimeters. Its geometry stays.
    pub(crate) fn set_object_pivot(&mut self, id: FeatureId, pivot: [f64; 3]) {
        self.extras.object_pivots.insert(id.0, pivot);
        self.bump_generation();
    }

    /// The pivots for the file, without those of the objects that the user deleted.
    pub(crate) fn saved_object_pivots(&self) -> BTreeMap<u64, [f64; 3]> {
        let pivots = &self.extras.object_pivots;
        let features = self.features.features().iter().map(|it| it.id().0);
        features
            .filter_map(|id| Some((id, *pivots.get(&id)?)))
            .collect()
    }
}
