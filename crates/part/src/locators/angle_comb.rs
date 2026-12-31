// SPDX-License-Identifier: GPL-2.0-only
//! The comb with the angle between two surfaces along their shared edges (#4405).

use super::{Locator, number_field::COMB_SCALE};
use crate::{
    eval::EvaluatedPart,
    features::wire_continuity::shared::{EdgeStation, SharedEdge},
    kernel::body_queries::locator_geometry::face_normal_near,
    vec3::{add, dist, scale},
};

/// The longest needle is a tenth of the size of the edges.
pub(super) const AUTO_SCALE: &str = "Auto Scale";
const LONGEST_PART: f64 = 0.1;
/// The length in cm of a needle of 1 degree at the scale 1.
const CM_PER_DEGREE: f64 = 0.1;
/// Two surfaces with a smaller angle have no comb, because an automatic scale would show only the
/// rounding errors.
const LEAST_DEGREES: f64 = 1.0e-6; // tol:display — angle without a needle

impl EvaluatedPart {
    /// One needle for each station, square to the first surface. Its length shows the angle.
    pub(super) fn angle_comb(
        &self,
        locator: &Locator,
        edges: &[SharedEdge],
    ) -> Result<Vec<Vec<[f64; 3]>>, String> {
        let per_degree = match locator.kind.shows(&locator.options, AUTO_SCALE) {
            true => automatic_scale(edges, |it| it.angle_deg.max(LEAST_DEGREES)),
            false => CM_PER_DEGREE * COMB_SCALE.of(&locator.options),
        };
        let needles = edges.iter().map(|edge| self.needles(edge, per_degree));
        Ok(needles.collect::<Result<Vec<_>, _>>()?.concat())
    }

    /// A place without a tangent plane has no needle.
    fn needles(&self, edge: &SharedEdge, per_degree: f64) -> Result<Vec<Vec<[f64; 3]>>, String> {
        let face = self.locator_face(&edge.face)?;
        let stations = edge.stations.iter();
        let mut needles = Vec::new();
        for it in stations.filter(|it| it.angle_deg > LEAST_DEGREES) {
            let normal = face_normal_near(&face, it.at)?;
            let end = normal.map(|normal| add(it.at, scale(normal, per_degree * it.angle_deg)));
            needles.extend(end.map(|end| vec![it.at, end]));
        }
        Ok(needles)
    }
}

/// The length in cm for each unit of `value` that gives the longest needle. 0 without a value.
pub(super) fn automatic_scale(edges: &[SharedEdge], value: impl Fn(&EdgeStation) -> f64) -> f64 {
    let stations = || edges.iter().flat_map(|edge| &edge.stations);
    match stations().map(value).fold(0.0, f64::max) {
        0.0 => 0.0,
        largest => longest_needle(stations().map(|it| it.at)) / largest,
    }
}

/// The length of the longest needle of an automatic comb at the `places`.
pub(super) fn longest_needle(mut places: impl Iterator<Item = [f64; 3]>) -> f64 {
    let Some(first) = places.next() else {
        return 0.0;
    };
    LONGEST_PART * places.map(|at| dist(at, first)).fold(0.0, f64::max)
}
