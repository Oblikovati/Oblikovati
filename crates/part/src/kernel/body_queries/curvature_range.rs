// SPDX-License-Identifier: GPL-2.0-only
//! The places of the smallest and the largest curvature on a set of faces (#4405).
//!
//! The search divides the patches in pieces, and only the pieces whose limits permit a better value
//! are divided again. Thus a narrow bend between two samples cannot stay hidden.

#[path = "curvature_forms.rs"]
mod curvature_forms;

use super::{
    bezier_pieces::{bernstein_net::Along, face_strips},
    locator_geometry::{face_place, nearest_place},
};
use crate::{
    tolerances::{CONFUSION_TOL, PICK_HIT_TOL_CM},
    vec3::dist,
};
use curvature_forms::CurvatureForms;
pub(crate) use curvature_forms::CurvatureType;
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::Orientation;

use std::collections::BTreeMap;

type Vec3 = [f64; 3];

/// A search stops at this part of the largest curvature.
const ENOUGH: f64 = 1.0e-4; // tol:display — the last digit of a label
/// A search stops after this number of pieces also with a larger error, and it tells the error.
const MOST_PIECES: usize = 4000;
/// Values that are nearer than this part are the same, and then the lowest `u` and `v` count.
const TIE: f64 = 1.0e-7; // tol:display — part of a curvature
/// A curvature in 1/cm that does not change more than this is constant (1e-6 per mm).
const CONSTANT: f64 = 1.0e-5; // tol:constant-curvature

/// A curvature in 1/cm (1/cm² for the Gaussian one), or -1 times it for a reversed face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CurvaturePlace {
    pub(crate) value: f64,
    pub(crate) at: Vec3,
    /// The index of the face, then the span and the part of the span along `u` and along `v`.
    order: (usize, [f64; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CurvatureRange {
    pub(crate) least: CurvaturePlace,
    pub(crate) most: CurvaturePlace,
    /// No place has a curvature farther outside the two limits than this.
    pub(crate) tolerance: f64,
    /// The surface has a place without a tangent plane, and there it has no curvature.
    pub(crate) has_singular_place: bool,
}

/// The smallest and the largest curvature of all `faces` inside their borders.
pub(crate) fn curvature_range(
    faces: &[Shape],
    kind: CurvatureType,
) -> Result<CurvatureRange, String> {
    CurvatureSearch::new(faces, kind, &mut BorderDistances::default())?.run()
}

/// The ranges of more than one `kinds`. They ask for the same places, thus this is faster than
/// [`curvature_range`] for each kind.
pub(crate) fn curvature_ranges<const N: usize>(
    faces: &[Shape],
    kinds: [CurvatureType; N],
) -> Result<Vec<CurvatureRange>, String> {
    let mut distances = BorderDistances::default();
    let range = |kind| CurvatureSearch::new(faces, kind, &mut distances)?.run();
    kinds.into_iter().map(range).collect()
}

/// The distances from the corners of the pieces to their faces with the borders.
///
/// The closest point on a face is slow, and the pieces beside each other have the same corners. A
/// face and the exact parameters of a corner are its identity (#4405).
#[derive(Default)]
struct BorderDistances {
    known: BTreeMap<(usize, [u64; 2]), f64>,
}

impl BorderDistances {
    fn of(
        &mut self,
        faces: &[Shape],
        (face, corner): (usize, [f64; 2]),
        at: Vec3,
    ) -> Result<f64, String> {
        let key = (face, corner.map(f64::to_bits));
        if let Some(known) = self.known.get(&key) {
            return Ok(*known);
        }
        let distance = dist(nearest_place(&faces[face], at)?, at);
        self.known.insert(key, distance);
        Ok(distance)
    }
}

/// The place of a constant curvature: the middle of the parameters of the first face, or the place
/// inside its borders that is nearest to it.
pub(crate) fn constant_place(
    faces: &[Shape],
    range: &CurvatureRange,
) -> Result<Option<Vec3>, String> {
    if range.most.value - range.least.value > CONSTANT {
        return Ok(None);
    }
    let face = faces.first().ok_or("expected a surface")?;
    nearest_place(face, face_place(face, [0.5; 2])?).map(Some)
}

/// The first corner and the last corner of a piece: the span and the part of it along `u` and `v`.
type Parameters = [[f64; 2]; 2];

/// Each patch of a face with its corners.
fn start_pieces(face: &Shape) -> Result<Vec<(CurvatureForms, Parameters)>, String> {
    let mut pieces = Vec::new();
    for (v, strip) in face_strips(face)?.iter().enumerate() {
        for (u, piece) in strip.iter().enumerate() {
            let first = [u as f64, v as f64];
            pieces.push((
                CurvatureForms::new(piece),
                [first, first.map(|it| it + 1.0)],
            ));
        }
    }
    Ok(pieces)
}

struct OpenPiece {
    face: usize,
    forms: CurvatureForms,
    limits: [f64; 2],
    parameters: Parameters,
}

struct CurvatureSearch<'a> {
    faces: &'a [Shape],
    kind: CurvatureType,
    open: Vec<OpenPiece>,
    best: Option<[CurvaturePlace; 2]>,
    count: usize,
    distances: &'a mut BorderDistances,
}

impl<'a> CurvatureSearch<'a> {
    fn new(
        faces: &'a [Shape],
        kind: CurvatureType,
        distances: &'a mut BorderDistances,
    ) -> Result<Self, String> {
        let mut search = Self {
            faces,
            kind,
            open: Vec::new(),
            best: None,
            count: 0,
            distances,
        };
        for (index, face) in faces.iter().enumerate() {
            search.start(index, face)?;
        }
        Ok(search)
    }

    fn start(&mut self, face: usize, shape: &Shape) -> Result<(), String> {
        let pieces = start_pieces(shape)?;
        // The two principal curvatures of a sphere are the same, and there the limits are not near.
        let first = pieces.first();
        let sphere = first.and_then(|(forms, _)| forms.touching_sphere());
        let is_sphere =
            sphere.is_some_and(|it| pieces.iter().all(|(forms, _)| forms.is_on_sphere(it)));
        for (forms, parameters) in pieces {
            match is_sphere {
                true => self.take_corners(face, &forms, parameters)?,
                false => self.open(face, forms, parameters)?,
            }
        }
        Ok(())
    }

    fn side(&self, face: usize) -> f64 {
        if self.is_turned(face) { -1.0 } else { 1.0 }
    }

    fn is_turned(&self, face: usize) -> bool {
        self.kind != CurvatureType::Gaussian
            && self.faces[face].orientation() == Orientation::Reversed
    }

    fn open(
        &mut self,
        face: usize,
        forms: CurvatureForms,
        parameters: Parameters,
    ) -> Result<(), String> {
        self.count += 1;
        self.take_corners(face, &forms, parameters)?;
        let mut limits = forms.limits(self.kind).map(|it| self.side(face) * it);
        limits.sort_by(f64::total_cmp);
        self.open.push(OpenPiece {
            face,
            forms,
            limits,
            parameters,
        });
        Ok(())
    }

    fn take_corners(
        &mut self,
        face: usize,
        forms: &CurvatureForms,
        parameters: Parameters,
    ) -> Result<(), String> {
        let [first, last] = parameters;
        let corners = [first, [last[0], first[1]], [first[0], last[1]], last];
        let values = forms.corner_values(self.kind).into_iter();
        for ((value, at), corner) in values.zip(forms.corner_places()).zip(corners) {
            if let Some(value) = value.map(|value| self.side(face) * value) {
                self.take(CurvaturePlace {
                    value,
                    at,
                    order: (face, corner),
                })?;
            }
        }
        Ok(())
    }

    /// The question whether a place is inside the borders is slow, thus only a better one asks it.
    fn take(&mut self, place: CurvaturePlace) -> Result<(), String> {
        let is_better = self.best.map_or([true; 2], |[least, most]| {
            [
                is_before(-place.value, -least.value, (&place, &least)),
                is_before(place.value, most.value, (&place, &most)),
            ]
        });
        if is_better == [false; 2] || !self.is_inside(&place)? {
            return Ok(());
        }
        let best = self.best.get_or_insert([place; 2]);
        for (best, is_better) in best.iter_mut().zip(is_better) {
            if is_better {
                *best = place;
            }
        }
        Ok(())
    }

    fn is_inside(&mut self, place: &CurvaturePlace) -> Result<bool, String> {
        let distance = self.distances.of(self.faces, place.order, place.at)?;
        Ok(distance <= CONFUSION_TOL)
    }

    /// How much better than the best values the values on a piece can be.
    fn gap(&self, piece: &OpenPiece) -> f64 {
        let [low, high] = piece.limits;
        self.best.map_or(f64::INFINITY, |[least, most]| {
            (least.value - low).max(high - most.value)
        })
    }

    fn enough(&self) -> f64 {
        let size = |[least, most]: [CurvaturePlace; 2]| least.value.abs().max(most.value.abs());
        CONSTANT.max(ENOUGH * self.best.map_or(0.0, size))
    }

    fn run(mut self) -> Result<CurvatureRange, String> {
        let (mut missed, mut has_singular_place) = (0.0_f64, false);
        loop {
            let enough = self.enough();
            let open = std::mem::take(&mut self.open);
            let (wanted, done): (Vec<_>, Vec<_>) =
                open.into_iter().partition(|it| self.gap(it) > enough);
            missed = done.iter().map(|it| self.gap(it)).fold(missed, f64::max);
            let (small, wanted): (Vec<_>, Vec<_>) =
                wanted.into_iter().partition(OpenPiece::is_small);
            has_singular_place |= !small.is_empty();
            if wanted.is_empty() || self.count + 2 * wanted.len() > MOST_PIECES {
                missed = wanted.iter().map(|it| self.gap(it)).fold(missed, f64::max);
                return self.result(missed, has_singular_place);
            }
            for piece in &wanted {
                self.split(piece)?;
            }
        }
    }

    fn split(&mut self, piece: &OpenPiece) -> Result<(), String> {
        let along = piece.longer_side();
        let axis = usize::from(along == Along::V);
        let [first, last] = piece.parameters;
        let middle = 0.5 * (first[axis] + last[axis]);
        let (mut low_end, mut high_start) = (last, first);
        (low_end[axis], high_start[axis]) = (middle, middle);
        let [low, high] = piece.forms.split(along);
        for (forms, parameters) in [(low, [first, low_end]), (high, [high_start, last])] {
            if self.can_be_inside((piece.face, parameters[0]), &forms)? {
                self.open(piece.face, forms, parameters)?;
            }
        }
        Ok(())
    }

    /// Whether a part of the piece can be inside the borders of its face.
    fn can_be_inside(
        &mut self,
        corner: (usize, [f64; 2]),
        forms: &CurvatureForms,
    ) -> Result<bool, String> {
        let [first, ..] = forms.corner_places();
        let outside = self.distances.of(self.faces, corner, first)?;
        Ok(outside <= forms.reach() + CONFUSION_TOL)
    }

    fn result(self, tolerance: f64, has_singular_place: bool) -> Result<CurvatureRange, String> {
        let [least, most] = self
            .best
            .ok_or("the surface has no place with a curvature")?;
        Ok(CurvatureRange {
            least,
            most,
            tolerance,
            has_singular_place,
        })
    }
}

/// A larger value, or the same value at a lower place.
fn is_before(value: f64, best: f64, (place, known): (&CurvaturePlace, &CurvaturePlace)) -> bool {
    let tie = TIE * value.abs().max(best.abs());
    match (value - best).abs() <= tie {
        true => place.order < known.order,
        false => value > best,
    }
}

impl OpenPiece {
    fn sides(&self) -> [f64; 2] {
        let [a, b, c, d] = self.forms.corner_places();
        [dist(a, b).max(dist(c, d)), dist(a, c).max(dist(b, d))]
    }

    fn longer_side(&self) -> Along {
        let [u, v] = self.sides();
        if u >= v { Along::U } else { Along::V }
    }

    /// The limits of a piece at a place without a tangent plane stay open at each size.
    fn is_small(&self) -> bool {
        self.sides().into_iter().fold(0.0, f64::max) <= PICK_HIT_TOL_CM
    }
}
