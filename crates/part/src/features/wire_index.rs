// SPDX-License-Identifier: GPL-2.0-only
//! The only translation between a work feature and its wire index (#4437).
//!
//! An index of a work plane, axis, or point is the position in the list that the API gives: the
//! origin frame first, then the user features. The identity of a feature stays inside the host
//! and in reference texts such as `plane/7`.

use crate::{document::PartDocument, feature::FeatureId, features::wire_helpers::wire_err};
use oblikovati_foundation::DomainError;

/// One of the three lists of work features.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum WorkList {
    Planes,
    Axes,
    Points,
}

impl PartDocument {
    /// The name of the next work plane, whatever other features exist.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// let part = oblikovati_part::PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert_eq!(part.next_work_plane_name(), "Work Plane1");
    /// ```
    pub fn next_work_plane_name(&self) -> String {
        WorkList::Planes.next_name(self)
    }
}

impl WorkList {
    fn kind(self) -> &'static str {
        match self {
            Self::Planes => "work-plane",
            Self::Axes => "work-axis",
            Self::Points => "work-point",
        }
    }

    /// The number of origin items at the start of the list.
    pub(crate) const fn origin_items(self) -> usize {
        match self {
            Self::Planes | Self::Axes => 3,
            Self::Points => 1,
        }
    }

    /// The name of a new feature: `Work Plane2` after `Work Plane1`, whatever other features exist.
    pub(crate) fn next_name(self, doc: &PartDocument) -> String {
        let label = match self {
            Self::Planes => "Work Plane",
            Self::Axes => "Work Axis",
            Self::Points => "Work Point",
        };
        let number = |name: &str| name.strip_prefix(label)?.trim().parse::<u32>().ok();
        let features = doc.features().features().iter();
        let last = features.filter_map(|feature| number(feature.name())).max();
        format!("{label}{}", last.unwrap_or(0).saturating_add(1))
    }

    fn user_features(self, doc: &PartDocument) -> impl Iterator<Item = FeatureId> + '_ {
        let all = doc.features().features().iter();
        all.filter(move |feature| feature.definition().kind() == self.kind())
            .map(|feature| feature.id())
    }

    pub(crate) fn index_of(self, doc: &PartDocument, id: FeatureId) -> Result<i64, DomainError> {
        let place = self.user_features(doc).position(|known| known == id);
        let index = place.and_then(|place| i64::try_from(place + self.origin_items()).ok());
        index.ok_or_else(|| wire_err(format!("feature {}", id.0), format!("a {}", self.kind())))
    }

    /// The user feature at `index`. An origin item has no feature, thus it is refused.
    pub(crate) fn feature_at(
        self,
        doc: &PartDocument,
        index: i64,
    ) -> Result<FeatureId, DomainError> {
        let first = self.origin_items();
        let place = usize::try_from(index).ok();
        let place = place.and_then(|place| place.checked_sub(first));
        let found = place.and_then(|place| self.user_features(doc).nth(place));
        found.ok_or_else(|| {
            let end = first + self.user_features(doc).count();
            let expected = format!(
                "the index of a user {}, from {first} below {end}",
                self.kind()
            );
            wire_err(format!("{} index {index}", self.kind()), expected)
        })
    }
}
