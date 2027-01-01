// SPDX-License-Identifier: GPL-2.0-only
//! The smallest and the largest distance from each place of an edge or a face to a target (#4405).
//!
//! The search divides the source in pieces. The control points of a piece limit the distances on it,
//! thus only the pieces that can have a better value are divided again. The result has the largest
//! error that is still possible.

use super::{
    bezier_pieces::{Piece, edge_pieces, face_pieces},
    collect_unique_shapes,
    deviation_target::DeviationTarget,
    locator_geometry::nearest_place,
};
use crate::{tolerances::CONFUSION_TOL, vec3::dist};
use martensite_tkbrep::{
    brep::BRepTool,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;

type Vec3 = [f64; 3];

/// A search stops at this error in cm, which is the last digit that a label shows.
pub(super) const ENOUGH_CM: f64 = 1.0e-4; // tol:display — 1 um, the last digit of a label in mm
/// A search stops after this number of samples also with a larger error, and it tells the error.
const MOST_SAMPLES: usize = 3000;
/// The first pieces of a source. Their middles are also the needles of the comb.
const COMB: usize = 32;

/// A distance in cm, the place on the source, and the nearest place of the target.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Deviation {
    pub(crate) distance: f64,
    pub(crate) at: Vec3,
    pub(crate) foot: Vec3,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DeviationRange {
    pub(crate) least: Deviation,
    pub(crate) most: Deviation,
    pub(crate) mean: f64,
    /// No place of the source is farther outside the two limits than this, in cm.
    pub(crate) tolerance: f64,
    pub(crate) comb: Vec<Deviation>,
}

/// Measure from the part `range` (0 to 1) of an edge, or from a face, which has no range.
pub(crate) fn deviation_range(
    source: &Shape,
    range: [f64; 2],
    target: &DeviationTarget,
) -> Result<DeviationRange, String> {
    let face = topods::face(source).is_ok().then_some(source);
    let pieces = divided(source_pieces(source, range, face.is_some())?, COMB);
    let border = face.map_or(Ok(Vec::new()), border_pieces)?;
    let mut search = RangeSearch::new(target, face);
    search.start(&pieces, &border)?;
    search.run()
}

/// Measure from the parts (0 to 1) of a chain of edges.
pub(crate) fn chain_deviation_range(
    parts: &[(Shape, [f64; 2])],
    target: &DeviationTarget,
) -> Result<DeviationRange, String> {
    let mut search = RangeSearch::new(target, None);
    search.start(&divided(chain_pieces(parts)?, COMB), &[])?;
    search.run()
}

/// At least `count` needles from an edge or a face.
pub(crate) fn deviation_comb(
    source: &Shape,
    target: &DeviationTarget,
    count: usize,
) -> Result<Vec<Deviation>, String> {
    let face = topods::face(source).is_ok().then_some(source);
    let pieces = source_pieces(source, [0.0, 1.0], face.is_some())?;
    needles_on(divided(pieces, count), target, face)
}

/// At least `count` needles from the parts (0 to 1) of a chain of edges.
pub(crate) fn chain_deviation_comb(
    parts: &[(Shape, [f64; 2])],
    target: &DeviationTarget,
    count: usize,
) -> Result<Vec<Deviation>, String> {
    needles_on(divided(chain_pieces(parts)?, count), target, None)
}

/// A needle from the middle of each piece that is on the source.
fn needles_on(
    pieces: Vec<Piece>,
    target: &DeviationTarget,
    face: Option<&Shape>,
) -> Result<Vec<Deviation>, String> {
    let search = RangeSearch::new(target, face);
    let mut needles = Vec::new();
    for piece in &pieces {
        let found = target.measure(piece.middle())?;
        if search.distance_outside(piece, found.at)? <= CONFUSION_TOL {
            needles.push(target.on_model(found)?);
        }
    }
    Ok(needles)
}

fn chain_pieces(parts: &[(Shape, [f64; 2])]) -> Result<Vec<Piece>, String> {
    let mut pieces = Vec::new();
    for (edge, range) in parts {
        pieces.extend(edge_pieces(edge, *range)?);
    }
    Ok(pieces)
}

fn source_pieces(source: &Shape, range: [f64; 2], is_face: bool) -> Result<Vec<Piece>, String> {
    match is_face {
        true => face_pieces(source),
        false => edge_pieces(source, range),
    }
}

/// At least `count` pieces.
fn divided(mut pieces: Vec<Piece>, count: usize) -> Vec<Piece> {
    while !pieces.is_empty() && pieces.len() < count {
        pieces = pieces.iter().flat_map(Piece::split).collect();
    }
    pieces
}

/// Two edges, or two faces with their borders, that have exactly the same control points and side. A
/// shape without control points is not the same as another one.
pub(crate) fn has_same_geometry(a: &Shape, b: &Shape) -> bool {
    let pieces = |shape: &Shape| -> Result<_, String> {
        let is_face = topods::face(shape).is_ok();
        let border = is_face.then(|| border_pieces(shape)).transpose()?;
        let inside = match is_face {
            true => face_pieces(shape)?,
            false => edge_pieces(shape, [0.0, 1.0])?,
        };
        Ok((inside, border))
    };
    let is_same = |(a, b)| a == b;
    a.orientation() == b.orientation()
        && pieces(a)
            .and_then(|a| Ok((a, pieces(b)?)))
            .is_ok_and(is_same)
}

/// The borders of a face. A search in the inside comes near to them but not on them.
fn border_pieces(face: &Shape) -> Result<Vec<Piece>, String> {
    let mut pieces = Vec::new();
    for edge in collect_unique_shapes(face, ShapeEnum::Edge, ShapeEnum::Shape)? {
        let native = topods::edge(&edge).map_err(|cause| cause.to_string())?;
        if !BRepTool::degenerated(&native).map_err(|cause| cause.to_string())? {
            pieces.extend(edge_pieces(&edge, [0.0, 1.0])?);
        }
    }
    Ok(pieces)
}

/// A piece, and the limits of the distance on it.
struct Limited {
    piece: Piece,
    distance: f64,
    limits: [f64; 2],
    is_on_source: bool,
}

struct RangeSearch<'a> {
    target: &'a DeviationTarget,
    /// The source, when it has borders inside of its surface.
    face: Option<&'a Shape>,
    open: Vec<Limited>,
    best: Option<[Deviation; 2]>,
    samples: usize,
    /// The sum of distance times size, and the sum of the sizes, of the closed pieces.
    closed: [f64; 2],
    /// The largest distance of a closed piece outside the limits.
    missed: f64,
}

impl<'a> RangeSearch<'a> {
    fn new(target: &'a DeviationTarget, face: Option<&'a Shape>) -> Self {
        Self {
            target,
            face,
            open: Vec::new(),
            best: None,
            samples: 0,
            closed: [0.0; 2],
            missed: 0.0,
        }
    }

    fn start(&mut self, pieces: &[Piece], border: &[Piece]) -> Result<(), String> {
        for piece in pieces.iter().chain(border) {
            self.open(piece.clone())?;
        }
        // The ends of a curve are frequently the best places, and no middle is on them.
        let curves = pieces
            .iter()
            .chain(border)
            .filter(|piece| !piece.is_patch());
        for piece in curves {
            let ends = [piece.control_points().next(), piece.control_points().last()];
            for at in ends.into_iter().flatten() {
                let found = self.target.measure(at)?;
                self.take(found);
            }
        }
        Ok(())
    }

    fn open(&mut self, piece: Piece) -> Result<(), String> {
        let found = self.target.measure(piece.middle())?;
        self.samples += 1;
        let reach = piece.reach(found.at);
        let outside = self.distance_outside(&piece, found.at)?;
        if outside > reach {
            return Ok(());
        }
        let is_on_source = outside <= CONFUSION_TOL;
        if is_on_source {
            self.take(found);
        }
        self.open.push(Limited {
            limits: self.target.limits(&piece, &found, reach),
            distance: found.distance,
            piece,
            is_on_source,
        });
        Ok(())
    }

    /// How far a place of the surface is from the face inside its borders.
    fn distance_outside(&self, piece: &Piece, at: Vec3) -> Result<f64, String> {
        match self.face.filter(|_| piece.is_patch()) {
            Some(face) => Ok(dist(nearest_place(face, at)?, at)),
            None => Ok(0.0),
        }
    }

    fn take(&mut self, found: Deviation) {
        let [least, most] = self.best.get_or_insert([found; 2]);
        if found.distance < least.distance {
            *least = found;
        }
        if found.distance > most.distance {
            *most = found;
        }
    }

    /// How much better than the best values the values on a piece can be.
    fn gap(&self, limited: &Limited) -> f64 {
        let [low, high] = limited.limits;
        self.best.map_or(f64::INFINITY, |[least, most]| {
            (least.distance - low).max(high - most.distance)
        })
    }

    fn run(mut self) -> Result<DeviationRange, String> {
        let comb = self.comb()?;
        loop {
            let open = std::mem::take(&mut self.open);
            let (wanted, done): (Vec<_>, Vec<_>) =
                open.into_iter().partition(|it| self.gap(it) > ENOUGH_CM);
            self.close(&done);
            if wanted.is_empty() || self.samples + 2 * wanted.len() > MOST_SAMPLES {
                self.close(&wanted);
                return self.result(comb);
            }
            for half in wanted.iter().flat_map(|it| it.piece.split()) {
                self.open(half)?;
            }
        }
    }

    fn close(&mut self, pieces: &[Limited]) {
        for limited in pieces {
            self.missed = self.missed.max(self.gap(limited));
            if limited.is_on_source && limited.piece.is_patch() == self.face.is_some() {
                let size = limited.piece.size();
                self.closed[0] += limited.distance * size;
                self.closed[1] += size;
            }
        }
    }

    fn comb(&self) -> Result<Vec<Deviation>, String> {
        let of_source =
            |it: &&Limited| it.is_on_source && it.piece.is_patch() == self.face.is_some();
        let needles = self.open.iter().filter(of_source);
        needles
            .map(|it| self.target.measure(it.piece.middle()))
            .collect()
    }

    fn result(self, comb: Vec<Deviation>) -> Result<DeviationRange, String> {
        let [least, most] = self.best.ok_or("the source of a deviation has no size")?;
        let mean = match self.closed {
            [_, 0.0] => 0.5 * (least.distance + most.distance),
            [sum, size] => sum / size,
        };
        let comb = comb.into_iter().map(|it| self.target.on_model(it));
        Ok(DeviationRange {
            least: self.target.on_model(least)?,
            most: self.target.on_model(most)?,
            mean,
            tolerance: self.missed,
            comb: comb.collect::<Result<_, _>>()?,
        })
    }
}

#[cfg(test)]
#[path = "deviation_range_tests.rs"]
mod tests;
