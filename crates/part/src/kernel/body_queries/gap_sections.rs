// SPDX-License-Identifier: GPL-2.0-only
//! The gap between two sets of faces, in planes square to the border of the first set (#4405).
//!
//! The search for a place in a plane divides exact pieces and starts with the one that can be
//! nearest. The first small piece that it reaches is thus the nearest place, and no sample can miss it.

use super::{
    bezier_pieces::{Piece, edge_pieces, face_pieces},
    border_edges::{BorderEdge, border_edges},
    deviation_range::Deviation,
    edge_stations::{EdgeStation, edge_stations},
    locator_geometry::nearest_place,
};
use crate::{
    tolerances::{CONFUSION_TOL, GEOMETRIC_COINCIDENCE_TOL, PICK_HIT_TOL_CM},
    vec3::{dist, dot, sub},
};
use martensite_tkbrep::topods::Shape;

type Vec3 = [f64; 3];

/// The size in cm of the last piece of a face. A piece of a border is smaller, because only one place
/// of a border is in the plane.
const FACE_PIECE_CM: f64 = 1.0e-4; // tol:display — 1 um, the last digit of a label in mm
/// How many places of each border tell which one is nearest to the other side.
const PROBES: usize = 9;

/// What the user chose for the measurement, in centimeters.
pub(crate) struct GapSearch<'a> {
    /// A place of the other side that is farther away does not count.
    pub(crate) radius: f64,
    /// The number of places on the full measured border.
    pub(crate) samples: usize,
    /// The part (0 to 1) of the length of the border.
    pub(crate) range: [f64; 2],
    /// Only the part of the border beside this curve is measured.
    pub(crate) guide: Option<&'a Shape>,
}

/// The gap at each place of the border of side A that is nearest to side B. A place without a gap in
/// the radius gives `None`. The gap is negative where side B starts before the border of side A.
pub(crate) fn gap_sections(
    [side_a, side_b]: [&[Shape]; 2],
    search: &GapSearch<'_>,
) -> Result<Vec<Option<Deviation>>, String> {
    let borders = [border_edges(side_a)?, border_edges(side_b)?];
    let start = nearest_border(&borders)?;
    let other = OtherSide::new(side_b, &borders[1])?;
    let stations = edge_stations(&start.edge, search.range, search.samples, search.guide)?;
    let stations = stations.iter();
    stations
        .map(|station| other.gap(start, station, search.radius))
        .collect()
}

/// The border of side A with the smallest mean distance to side B. Two borders that meet in a corner
/// frequently have the same smallest distance, thus that one does not decide.
fn nearest_border([from, to]: &[Vec<BorderEdge>; 2]) -> Result<&BorderEdge, String> {
    let mut best: Option<(f64, &BorderEdge)> = None;
    for border in from {
        let mean = mean_distance(&border.edge, to)?;
        if best.is_none_or(|(least, _)| mean < least) {
            best = Some((mean, border));
        }
    }
    let (_, border) = best.ok_or("side A has no border: expected an open surface")?;
    Ok(border)
}

fn mean_distance(edge: &Shape, to: &[BorderEdge]) -> Result<f64, String> {
    let mut sum = 0.0;
    for station in edge_stations(edge, [0.0, 1.0], PROBES, None)? {
        let mut least = f64::INFINITY;
        for other in to {
            least = least.min(dist(nearest_place(&other.edge, station.at)?, station.at));
        }
        sum += least;
    }
    Ok(sum / PROBES as f64)
}

/// The exact pieces of side B.
struct OtherSide<'a> {
    border: Vec<Piece>,
    faces: Vec<(&'a Shape, Vec<Piece>)>,
}

impl<'a> OtherSide<'a> {
    fn new(faces: &'a [Shape], borders: &[BorderEdge]) -> Result<Self, String> {
        let mut border = Vec::new();
        for it in borders {
            border.extend(edge_pieces(&it.edge, [0.0, 1.0])?);
        }
        let faces = faces.iter().map(|face| Ok((face, face_pieces(face)?)));
        Ok(Self {
            border,
            faces: faces.collect::<Result<_, String>>()?,
        })
    }

    fn gap(
        &self,
        start: &BorderEdge,
        station: &EdgeStation,
        radius: f64,
    ) -> Result<Option<Deviation>, String> {
        // A border in the plane is only a side of the section. Its two ends are on other borders.
        let crossing = self.border.iter().filter(|it| !is_in_plane(it, station));
        let border = nearest_in_plane(crossing, station, radius, None)?;
        if let Some(foot) = border
            && start.is_behind(station, foot)?
        {
            return Ok(Some(deviation(station.at, foot, -1.0)));
        }
        let limit = border.map_or(radius, |foot| dist(foot, station.at));
        let inside = self.nearest_inside(station, limit)?;
        Ok(inside
            .or(border)
            .map(|foot| deviation(station.at, foot, 1.0)))
    }

    /// The nearest place of the faces that is nearer than `limit`.
    fn nearest_inside(&self, station: &EdgeStation, limit: f64) -> Result<Option<Vec3>, String> {
        let mut best = (limit, None);
        for (face, pieces) in &self.faces {
            // The nearest place in all directions is not farther than the one in the plane.
            let least = dist(nearest_place(face, station.at)?, station.at);
            if least >= best.0 - FACE_PIECE_CM {
                continue;
            }
            if let Some(foot) = nearest_in_plane(pieces, station, best.0, Some(face))? {
                best = (dist(foot, station.at), Some(foot));
            }
        }
        Ok(best.1)
    }
}

fn deviation(at: Vec3, foot: Vec3, sign: f64) -> Deviation {
    Deviation {
        distance: sign * dist(at, foot),
        at,
        foot,
    }
}

/// A piece that the plane can cut, and the limits of its places.
struct Open {
    piece: Piece,
    middle: Vec3,
    reach: f64,
    least: f64,
}

/// How far the control points are from the plane of `station`: the smallest and the largest value.
fn sides_of_plane(piece: &Piece, station: &EdgeStation) -> [f64; 2] {
    let side = |at: Vec3| dot(sub(at, station.at), station.along);
    let start = [f64::INFINITY, f64::NEG_INFINITY];
    let sides = piece.control_points().map(side);
    sides.fold(start, |[low, high], it| [low.min(it), high.max(it)])
}

fn is_in_plane(piece: &Piece, station: &EdgeStation) -> bool {
    let [low, high] = sides_of_plane(piece, station);
    low >= -CONFUSION_TOL && high <= CONFUSION_TOL
}

impl Open {
    fn new(piece: Piece, station: &EdgeStation) -> Option<Self> {
        let [low, high] = sides_of_plane(&piece, station);
        if low > CONFUSION_TOL || high < -CONFUSION_TOL {
            return None;
        }
        let middle = piece.middle();
        let far = piece.control_points().map(|at| dist(at, middle));
        let reach = far.fold(0.0, f64::max);
        Some(Self {
            least: (dist(middle, station.at) - reach).max(0.0),
            piece,
            middle,
            reach,
        })
    }

    /// The borders of `face` cut the full piece off.
    fn is_outside(&self, face: &Shape) -> Result<bool, String> {
        // A smaller piece of a larger one on the face is on it also, up to the error of a label.
        if self.reach < PICK_HIT_TOL_CM {
            return Ok(false);
        }
        Ok(dist(nearest_place(face, self.middle)?, self.middle) > self.reach)
    }
}

/// The nearest place of the pieces in the plane of `station` that is nearer than `limit`. A piece of
/// a face counts only inside the borders of `face`.
fn nearest_in_plane<'a>(
    pieces: impl IntoIterator<Item = &'a Piece>,
    station: &EdgeStation,
    limit: f64,
    face: Option<&Shape>,
) -> Result<Option<Vec3>, String> {
    let smallest = face.map_or(GEOMETRIC_COINCIDENCE_TOL, |_| FACE_PIECE_CM);
    let mut open = Vec::new();
    insert_all(&mut open, pieces.into_iter().cloned(), station);
    while let Some(nearest) = open.pop().filter(|it| it.least < limit) {
        if face.map_or(Ok(false), |face| nearest.is_outside(face))? {
            continue;
        }
        if nearest.reach <= smallest {
            return Ok(Some(nearest.middle));
        }
        insert_all(&mut open, nearest.piece.split(), station);
    }
    Ok(None)
}

/// Keep the pieces that the plane can cut, with the nearest one at the end of the list.
fn insert_all(
    open: &mut Vec<Open>,
    pieces: impl IntoIterator<Item = Piece>,
    station: &EdgeStation,
) {
    let pieces = pieces.into_iter();
    for new in pieces.filter_map(|piece| Open::new(piece, station)) {
        let at = open.partition_point(|it| it.least > new.least);
        open.insert(at, new);
    }
}
