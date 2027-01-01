// SPDX-License-Identifier: GPL-2.0-only
//! The pivots of the objects: a transform of an object without a picked pivot uses them (#4405).
use super::PartDocument;
use crate::feature::FeatureId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The places in cm about which an object turns and changes its size, and where its handle is.
///
/// # Example
/// ```ignore
/// assert_eq!(ObjectPivots::at([1.0, 0.0, 0.0]).scale, [1.0, 0.0, 0.0]);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(from = "StoredPivots", into = "StoredPivots")]
pub(crate) struct ObjectPivots {
    pub rotate: [f64; 3],
    pub scale: [f64; 3],
    /// The start of the line that the user drags.
    pub handle: [f64; 3],
}

impl ObjectPivots {
    /// All of them at one place.
    ///
    /// # Example
    /// `assert_eq!(ObjectPivots::at([0.0; 3]), Default::default());`
    pub(crate) fn at(place: [f64; 3]) -> Self {
        Self {
            rotate: place,
            scale: place,
            handle: place,
        }
    }

    pub(crate) fn map(self, change: impl Fn([f64; 3]) -> [f64; 3]) -> Self {
        Self {
            rotate: change(self.rotate),
            scale: change(self.scale),
            handle: change(self.handle),
        }
    }

    pub(crate) fn is_finite(&self) -> bool {
        let all = [self.rotate, self.scale, self.handle];
        all.iter().flatten().all(|value| value.is_finite())
    }
}

/// The form in the file. The first files had one place for each object, and it is for all pivots.
#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum StoredPivots {
    One([f64; 3]),
    Each {
        rotate: [f64; 3],
        scale: [f64; 3],
        handle: [f64; 3],
    },
}

impl From<StoredPivots> for ObjectPivots {
    fn from(stored: StoredPivots) -> Self {
        match stored {
            StoredPivots::One(place) => Self::at(place),
            StoredPivots::Each {
                rotate,
                scale,
                handle,
            } => Self {
                rotate,
                scale,
                handle,
            },
        }
    }
}

impl From<ObjectPivots> for StoredPivots {
    fn from(pivots: ObjectPivots) -> Self {
        let ObjectPivots {
            rotate,
            scale,
            handle,
        } = pivots;
        match pivots == ObjectPivots::at(rotate) {
            true => Self::One(rotate),
            false => Self::Each {
                rotate,
                scale,
                handle,
            },
        }
    }
}

impl PartDocument {
    /// The pivots that the user gave to the object of the feature `id`. They are in the axes of the
    /// object, thus a later move takes them along.
    pub(crate) fn stored_object_pivots(&self, id: FeatureId) -> Option<ObjectPivots> {
        self.extras.object_pivots.get(&id.0).copied()
    }

    /// Give the object of the feature `id` its pivots, in its own axes. Its geometry stays.
    pub(crate) fn store_object_pivots(&mut self, id: FeatureId, pivots: ObjectPivots) {
        self.extras.object_pivots.insert(id.0, pivots);
        self.bump_generation();
    }

    /// The pivots for the file, without those of the objects that the user deleted.
    pub(crate) fn saved_object_pivots(&self) -> BTreeMap<u64, ObjectPivots> {
        let pivots = &self.extras.object_pivots;
        let features = self.features.features().iter().map(|it| it.id().0);
        features
            .filter_map(|id| Some((id, *pivots.get(&id)?)))
            .collect()
    }
}
