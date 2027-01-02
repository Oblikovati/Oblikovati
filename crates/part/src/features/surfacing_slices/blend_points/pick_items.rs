// SPDX-License-Identifier: GPL-2.0-only
//! A blend point as a selected item. Its text is `blendPoint:<feature>:<index>` (#4405).

use super::{BlendCurves, BlendPoints, CONFUSION_TOL, dist, refused};
use crate::document::PartDocument;
use oblikovati_foundation::DomainError;

const PREFIX: &str = "blendPoint:";

fn item(feature: u64, index: usize) -> String {
    format!("{PREFIX}{feature}:{index}")
}

impl BlendCurves {
    /// The blend points that a user can pick, as item texts with their places (cm). Curves that
    /// share a point give it once: the point that the other curves follow.
    ///
    /// # Example
    /// `let all = part.blend_curves(&shown)?.pick_items();`
    pub fn pick_items(&self) -> Vec<(String, [f64; 3])> {
        let mut kept: Vec<(String, [f64; 3])> = Vec::new();
        for attached in [false, true] {
            for (feature, curve) in &self.0 {
                for (index, at) in curve.points().iter().enumerate() {
                    let is_new = || {
                        kept.iter()
                            .all(|(_, other)| dist(*other, *at) > CONFUSION_TOL)
                    };
                    if curve.is_attached_at(index) == attached && is_new() {
                        kept.push((item(*feature, index), *at));
                    }
                }
            }
        }
        kept
    }
}

impl BlendPoints {
    fn is_attached_at(&self, index: usize) -> bool {
        let [start, end] = self.is_attached;
        (index == 0 && start) || (index + 1 == self.points.len() && end)
    }
}

impl PartDocument {
    /// The feature and the number of the blend point that `item` names. `None` for other items.
    ///
    /// # Example
    /// `assert_eq!(part.blend_point_of("blendPoint:7:2"), Some((7, 2)));`
    pub fn blend_point_of(&self, item: &str) -> Option<(u64, usize)> {
        let (feature, index) = item.strip_prefix(PREFIX)?.split_once(':')?;
        Some((feature.parse().ok()?, index.parse().ok()?))
    }

    /// The place (cm) of the blend point that `item` names. `None` for other items.
    pub(crate) fn blend_point_place(&self, item: &str) -> Result<Option<[f64; 3]>, DomainError> {
        let Some((feature, index)) = self.blend_point_of(item) else {
            return Ok(None);
        };
        let curve = self.blend_points(feature)?;
        let place = curve.and_then(|curve| curve.points().get(index).copied());
        let missing = || refused(&format!("expected a blend point for {item:?}"));
        place.ok_or_else(missing).map(Some)
    }
}

#[cfg(test)]
#[path = "pick_items_tests.rs"]
mod tests;
