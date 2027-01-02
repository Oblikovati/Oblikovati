// SPDX-License-Identifier: GPL-2.0-only
//! Put the curves of a drawing into a sketch, join their ends, and relate the joined curves (#4430).

use super::{
    drawing_file::{DrawingCurve, has_constraints, read_curves, read_unit},
    tool_slice::SketchToolSlice,
};
use crate::{
    sketch::{Sketch2D, SketchEntityId, SketchError, relate_joined_curves},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use std::collections::HashMap;

type NextId<'a> = &'a mut dyn FnMut() -> Result<SketchEntityId, SketchError>;

impl SketchToolSlice {
    /// The length unit that a DXF drawing has in its header.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchToolSlice;
    /// assert_eq!(SketchToolSlice::drawing_unit(b"9\n$INSUNITS\n70\n4\n"), Some("mm"));
    /// ```
    pub fn drawing_unit(raw: &[u8]) -> Option<&'static str> {
        read_unit(raw)
    }

    /// The DXF drawing has parametric constraints.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchToolSlice;
    /// assert!(!SketchToolSlice::drawing_has_constraints(b"0\nEOF\n"));
    /// ```
    pub fn drawing_has_constraints(raw: &[u8]) -> bool {
        has_constraints(raw)
    }

    /// Add the curves of a DXF drawing to `geometry`, and give their number. One unit of the
    /// drawing is `unit` centimeters. `join` gives one point to the ends at the same place, and
    /// `relate` keeps the right angles and the tangencies of the joined curves.
    ///
    /// # Errors
    /// Refuses a file without a curve that a sketch can have.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchToolSlice};
    /// let mut ids = (1..).map(SketchEntityId);
    /// let mut next = || Ok(ids.next().unwrap());
    /// let drawing = b"0\nCIRCLE\n10\n5\n20\n5\n40\n3\n0\nEOF\n";
    /// let mut sketch = Sketch2D::default();
    /// let added = SketchToolSlice::insert_drawing(&mut sketch, (drawing, 0.1), [false; 2], &mut next);
    /// assert_eq!(added.unwrap(), 1);
    /// ```
    pub fn insert_drawing(
        geometry: &mut Sketch2D,
        (raw, unit): (&[u8], f64),
        [join, relate]: [bool; 2],
        next: NextId<'_>,
    ) -> Result<usize, SketchError> {
        let (curves, _) = read_curves(raw);
        if curves.is_empty() {
            return Err(SketchError::Definition(
                "drawing: expected at least one LINE, LWPOLYLINE, CIRCLE, ARC, or POINT entity in an ASCII DXF file".into(),
            ));
        }
        let curves: Vec<_> = curves.into_iter().map(|curve| curve.scaled(unit)).collect();
        let ids = insert_curves(geometry, &curves, join, next)?;
        if join && relate {
            relate_joined_curves(geometry, &ids, next)?;
        }
        Ok(ids.len())
    }
}

/// Add `curves` in their order and give their identities. With `join`, the ends at the same place
/// are one point.
///
/// # Example
/// `let ids = insert_curves(&mut geometry, &curves, false, &mut next)?;`
pub(super) fn insert_curves(
    geometry: &mut Sketch2D,
    curves: &[DrawingCurve],
    join: bool,
    next: NextId<'_>,
) -> Result<Vec<SketchEntityId>, SketchError> {
    let mut ends = EndPoints {
        cells: HashMap::new(),
        join,
    };
    let mut ids = Vec::with_capacity(curves.len());
    for curve in curves {
        ids.push(insert_curve(geometry, *curve, &mut ends, next)?);
    }
    Ok(ids)
}

fn insert_curve(
    geometry: &mut Sketch2D,
    curve: DrawingCurve,
    ends: &mut EndPoints,
    next: NextId<'_>,
) -> Result<SketchEntityId, SketchError> {
    match curve {
        DrawingCurve::Line(from, to) => insert_line(geometry, [from, to], ends, next),
        DrawingCurve::Arc { center, start, end } => {
            insert_arc(geometry, (center, [start, end]), ends, next)
        }
        DrawingCurve::Circle(center, radius) => insert_circle(geometry, center, radius, next),
        DrawingCurve::Point(place) => {
            let id = next()?;
            geometry.add_point(id, place).map(|()| id)
        }
    }
}

fn insert_circle(
    geometry: &mut Sketch2D,
    center: [f64; 2],
    radius: f64,
    next: NextId<'_>,
) -> Result<SketchEntityId, SketchError> {
    let (center_id, id) = (next()?, next()?);
    geometry.add_defining_point(center_id, center)?;
    geometry.add_circle(id, center_id, radius).map(|()| id)
}

fn insert_line(
    geometry: &mut Sketch2D,
    places: [[f64; 2]; 2],
    ends: &mut EndPoints,
    next: NextId<'_>,
) -> Result<SketchEntityId, SketchError> {
    let pair = ends.pair_at(geometry, places, next)?;
    let id = next()?;
    geometry.add_line(id, pair).map(|()| id)
}

fn insert_arc(
    geometry: &mut Sketch2D,
    (center, places): ([f64; 2], [[f64; 2]; 2]),
    ends: &mut EndPoints,
    next: NextId<'_>,
) -> Result<SketchEntityId, SketchError> {
    let center_id = next()?;
    geometry.add_defining_point(center_id, center)?;
    let pair = ends.pair_at(geometry, places, next)?;
    let id = next()?;
    geometry.add_arc(id, center_id, pair, true).map(|()| id)
}

/// The ends of the inserted curves. A grid finds an end at a place without a search of all ends.
struct EndPoints {
    cells: HashMap<[i64; 2], Vec<(SketchEntityId, [f64; 2])>>,
    join: bool,
}

impl EndPoints {
    fn pair_at(
        &mut self,
        geometry: &mut Sketch2D,
        [from, to]: [[f64; 2]; 2],
        next: NextId<'_>,
    ) -> Result<[SketchEntityId; 2], SketchError> {
        let from = self.point_at(geometry, from, next)?;
        Ok([from, self.point_at(geometry, to, next)?])
    }

    fn point_at(
        &mut self,
        geometry: &mut Sketch2D,
        place: [f64; 2],
        next: NextId<'_>,
    ) -> Result<SketchEntityId, SketchError> {
        if let Some(shared) = self.join.then(|| self.near(place)).flatten() {
            return Ok(shared);
        }
        let id = next()?;
        geometry.add_defining_point(id, place)?;
        self.cells.entry(cell(place)).or_default().push((id, place));
        Ok(id)
    }

    /// An end at `place` can be in the next cell, because the border of a cell can be between them.
    fn near(&self, place: [f64; 2]) -> Option<SketchEntityId> {
        let [x, y] = cell(place);
        let around = (-1..=1).flat_map(|dx| (-1..=1).map(move |dy| [x + dx, y + dy]));
        let mut ends = around.filter_map(|key| self.cells.get(&key)).flatten();
        let is_here =
            |at: [f64; 2]| (at[0] - place[0]).hypot(at[1] - place[1]) <= GEOMETRIC_COINCIDENCE_TOL;
        ends.find(|(_, at)| is_here(*at)).map(|(id, _)| *id)
    }
}

fn cell(place: [f64; 2]) -> [i64; 2] {
    place.map(|value| (value / GEOMETRIC_COINCIDENCE_TOL).round() as i64)
}

#[cfg(test)]
#[path = "drawing_insert_tests.rs"]
mod tests;
