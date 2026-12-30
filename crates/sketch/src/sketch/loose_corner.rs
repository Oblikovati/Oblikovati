// SPDX-License-Identifier: GPL-2.0-only
//! Ends of curves that are at one place, but do not stay together (#4430).

use super::{Sketch2D, SketchEntityId, smooth::curve_endpoints};
use crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;

impl Sketch2D {
    /// The pairs of ends of `curves` that are at one place and have no relation. The order is that
    /// of the curves.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId};
    /// assert!(Sketch2D::default().loose_corners(&[SketchEntityId(1)]).is_empty());
    /// ```
    pub fn loose_corners(&self, curves: &[SketchEntityId]) -> Vec<[SketchEntityId; 2]> {
        let ends = curves.iter().filter_map(|id| curve_endpoints(self, *id));
        let ends: Vec<SketchEntityId> = ends.flatten().collect();
        let mut pairs = Vec::new();
        for (index, first) in ends.iter().enumerate() {
            let later = ends[index + 1..].iter();
            let loose = later.filter(|second| self.is_loose_corner(*first, **second));
            pairs.extend(loose.map(|second| [*first, *second]));
        }
        pairs
    }

    fn is_loose_corner(&self, first: SketchEntityId, second: SketchEntityId) -> bool {
        let places = [first, second].map(|id| self.point(id).map(|point| point.position));
        let [Ok(a), Ok(b)] = places else {
            return false;
        };
        first != second
            && (a[0] - b[0]).hypot(a[1] - b[1]) <= GEOMETRIC_COINCIDENCE_TOL
            && !self.coincidence_path(first, second, &Default::default())
    }
}
