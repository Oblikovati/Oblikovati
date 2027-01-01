// SPDX-License-Identifier: GPL-2.0-only
//! The borders of a face with the side on which the face is, for the checks of two surfaces (#4405).

use super::{border_edges::edges_of, edge_stations::edge_stations};
use crate::vec3::{dist, scale};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::Orientation;

type Vec3 = [f64; 3];

/// An edge of a face as its border goes along it. Seen from the side of the normal, the face is on the
/// left.
pub(crate) struct FaceBorder {
    /// The start, the middle, and the end in cm.
    pub(crate) places: [Vec3; 3],
    /// The direction at the middle.
    along: Vec3,
    /// The face shows the side of its surface that the parameters do not give.
    is_turned: bool,
}

impl FaceBorder {
    /// Both borders have the same three places, up to the distance `reach` in cm.
    pub(crate) fn is_at(&self, other: &Self, reach: f64) -> bool {
        let near = |a: usize, b: usize| dist(self.places[a], other.places[b]) <= reach;
        near(1, 1) && ((near(0, 0) && near(2, 2)) || (near(0, 2) && near(2, 0)))
    }

    /// The largest distance in cm to the same place of a neighbour, and that place.
    pub(crate) fn gap_to(&self, other: &Self) -> (f64, Vec3) {
        let is_back = dist(self.places[0], other.places[2]) < dist(self.places[0], other.places[0]);
        let gap = |at: usize| {
            let there = if is_back { 2 - at } else { at };
            (dist(self.places[at], other.places[there]), self.places[at])
        };
        let gaps = [gap(0), gap(1), gap(2)].into_iter();
        gaps.fold(
            (0.0, self.places[1]),
            |most, it| if it.0 > most.0 { it } else { most },
        )
    }

    /// The directions of the border for the shown side, and for the side of the surface.
    pub(crate) fn directions(&self) -> [Vec3; 2] {
        let turn = if self.is_turned { -1.0 } else { 1.0 };
        [self.along, scale(self.along, turn)]
    }
}

/// The borders of a face. An edge that is only a point has no direction.
pub(crate) fn face_borders(face: &Shape) -> Result<Vec<FaceBorder>, String> {
    let is_turned = face.orientation() == Orientation::Reversed;
    let border = |edge: &Shape| {
        let stations = edge_stations(edge, [0.0, 1.0], 3, None)?;
        let is_back = edge.orientation() == Orientation::Reversed;
        let turn = if is_back { -1.0 } else { 1.0 };
        Ok(FaceBorder {
            places: [stations[0].at, stations[1].at, stations[2].at],
            along: scale(stations[1].along, turn),
            is_turned,
        })
    };
    edges_of(face)?.iter().map(border).collect()
}
