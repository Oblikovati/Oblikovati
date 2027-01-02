// SPDX-License-Identifier: GPL-2.0-only
//! What the Measure command picks in a sketch, and the lines that it reports (#4430).

use super::SketchKernelService;
use super::measure_extent::Extent;
use super::planar_curve::sketch::{
    NearestPlaces, SketchConicMeasure, SketchCurveMeasure, measure_sketch_curve, nearest_places,
    sketch_curve_middle,
};
use crate::sketch::{PlanarConstraint, Sketch2D, SketchEntityId, SketchPlane};
use crate::tolerances::DIRECTION_TOL;
use oblikovati_api::types::{ELLIPSE_FULL_CURVE2D, ELLIPTICAL_ARC_CURVE2D};
use oblikovati_foundation::{Dimension, Quantity, UnitsOfMeasure};

type Rows = Result<Vec<String>, String>;

/// One item that Measure reads. It names the geometry, thus an edit or an undo changes the report.
///
/// # Example
/// `SketchMeasurePick::at(&sketch, [2.0, 3.1], 0.5)` is `Point` for a point at (2, 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SketchMeasurePick {
    Point(SketchEntityId),
    /// The middle of the line or of the arc with this number.
    Middle(SketchEntityId),
    Curve(SketchEntityId),
}

impl SketchMeasurePick {
    /// The item at `query`, at most `radius` away: a point, then the middle of a curve, and then
    /// the curve itself, because the curve covers the places on it.
    ///
    /// # Example
    /// `SketchMeasurePick::at(&sketch, [1.0, 0.0], 0.1)` is `Middle` for a line from 0 to 2.
    pub fn at(sketch: &Sketch2D, query: [f64; 2], radius: f64) -> Option<Self> {
        let near = SketchKernelService::pick_all_near(sketch, query, radius);
        let first = near.first()?;
        if first.curve.is_none() {
            return Some(Self::Point(first.entity));
        }
        let is_near = |middle: [f64; 2]| gap([middle, query]) <= radius;
        let with_middle = near.iter().map(|found| found.entity);
        let middle = with_middle
            .filter(
                |curve| matches!(sketch_curve_middle(sketch, *curve), Ok(Some(at)) if is_near(at)),
            )
            .map(Self::Middle)
            .next();
        Some(middle.unwrap_or(Self::Curve(first.entity)))
    }

    /// The pick of a selected entity; example: `Curve` for the number of a line.
    pub fn of_entity(sketch: &Sketch2D, entity: SketchEntityId) -> Self {
        match sketch.point(entity) {
            Ok(_) => Self::Point(entity),
            Err(_) => Self::Curve(entity),
        }
    }

    /// The entity that the pick reads; example: the line of a `Middle`.
    pub fn entity(self) -> SketchEntityId {
        match self {
            Self::Point(id) | Self::Middle(id) | Self::Curve(id) => id,
        }
    }

    /// The same kind of pick on another entity; example: the copy of a line in a placed block.
    pub(crate) fn with_entity(self, entity: SketchEntityId) -> Self {
        match self {
            Self::Point(_) => Self::Point(entity),
            Self::Middle(_) => Self::Middle(entity),
            Self::Curve(_) => Self::Curve(entity),
        }
    }

    /// The lines of the report: each item by itself, and then what two items measure together.
    ///
    /// # Example
    /// A line of 8 mm gives `["Selection 1: Curve", "Length 8.000 mm"]`.
    pub fn report(
        picks: &[Self],
        sketch: &Sketch2D,
        (plane, units): (SketchPlane, &UnitsOfMeasure),
    ) -> Rows {
        let reader = Reader {
            sketch,
            plane,
            units,
        };
        let mut rows = Vec::new();
        for (number, pick) in (1..).zip(picks) {
            rows.extend(reader.item_rows(number, *pick)?);
        }
        if let [first, second] = picks {
            rows.extend(reader.pair_rows([*first, *second])?);
        }
        Ok(rows)
    }

    /// The place of a point item; `None` for a curve.
    fn place(self, sketch: &Sketch2D) -> Result<Option<[f64; 2]>, String> {
        match self {
            Self::Point(id) => {
                let point = sketch.point(id).map_err(|cause| cause.to_string())?;
                Ok(Some(point.position))
            }
            Self::Middle(id) => sketch_curve_middle(sketch, id).map_err(|cause| cause.to_string()),
            Self::Curve(_) => Ok(None),
        }
    }
}

struct Reader<'a> {
    sketch: &'a Sketch2D,
    plane: SketchPlane,
    units: &'a UnitsOfMeasure,
}

impl Reader<'_> {
    fn item_rows(&self, number: usize, pick: SketchMeasurePick) -> Rows {
        let name = match pick {
            SketchMeasurePick::Point(_) => "Point",
            SketchMeasurePick::Middle(_) => "Middle Point",
            SketchMeasurePick::Curve(id) => return self.curve_rows(number, id),
        };
        let place = pick.place(self.sketch)?;
        let place = place.ok_or_else(|| format!("{pick:?}: expected a line or an arc"))?;
        Ok(vec![
            format!("Selection {number}: {name}"),
            format!("Point {}", self.model_place(place)?),
        ])
    }

    fn curve_rows(&self, number: usize, id: SketchEntityId) -> Rows {
        let measure = self.measure(id)?;
        let is_ellipse = |conic: &SketchConicMeasure| {
            [ELLIPSE_FULL_CURVE2D, ELLIPTICAL_ARC_CURVE2D].contains(&conic.curve_type)
        };
        let ellipse = measure.conic.as_ref().is_some_and(is_ellipse);
        let name = if ellipse { "Ellipse" } else { "Curve" };
        let mut rows = vec![format!("Selection {number}: {name}")];
        if let Some(conic) = measure.conic {
            rows.extend(self.size_rows(&conic, ellipse)?);
        }
        rows.push(format!("Length {}", self.length(measure.length)?));
        if let Some(conic) = measure.conic {
            rows.push(format!("Angle {}", self.angle(conic.sweep.abs())?));
            rows.push(format!("Center Point {}", self.model_place(conic.center)?));
        }
        Ok(rows)
    }

    fn size_rows(&self, conic: &SketchConicMeasure, ellipse: bool) -> Rows {
        let [major, minor] = conic.radii;
        let round = [("Radius", major), ("Diameter", 2.0 * major)];
        let oval = [
            ("Major Radius", major),
            ("Minor Radius", minor),
            ("Major Diameter", 2.0 * major),
            ("Minor Diameter", 2.0 * minor),
        ];
        let sizes: &[_] = if ellipse { &oval } else { &round };
        let row = |(name, size): &(&str, f64)| Ok(format!("{name} {}", self.length(*size)?));
        sizes.iter().map(row).collect()
    }

    fn pair_rows(&self, picks: [SketchMeasurePick; 2]) -> Rows {
        let mut rows = self.curve_pair_rows(picks)?;
        let places = self.nearest(picks)?;
        rows.extend(self.center_row(picks)?);
        rows.push(format!("Minimum Distance {}", self.length(gap(places))?));
        if matches!(picks[1], SketchMeasurePick::Curve(_)) {
            rows.push(format!("Measure Point {}", self.model_place(places[1])?));
        }
        rows.push(format!("Delta {}", self.model_delta(places)?));
        rows.extend(self.greatest_row(picks)?);
        Ok(rows)
    }

    fn curve_pair_rows(&self, picks: [SketchMeasurePick; 2]) -> Rows {
        let mut rows = Vec::new();
        let [
            SketchMeasurePick::Curve(first),
            SketchMeasurePick::Curve(second),
        ] = picks
        else {
            return Ok(rows);
        };
        if let Some(angle) = lines_angle(self.sketch, [first, second])? {
            rows.push(format!("Angle {}", self.angle(angle)?));
        }
        Ok(rows)
    }

    /// The distance between two centers, or between a center and a point (pattern-rectangular-11).
    fn center_row(&self, picks: [SketchMeasurePick; 2]) -> Result<Option<String>, String> {
        let is_curve = |pick: &SketchMeasurePick| matches!(pick, SketchMeasurePick::Curve(_));
        let [first, second] = [self.center_of(picks[0])?, self.center_of(picks[1])?];
        let (Some(first), Some(second)) = (first, second) else {
            return Ok(None);
        };
        if !picks.iter().any(is_curve) {
            return Ok(None);
        }
        let distance = self.length(gap([first, second]))?;
        Ok(Some(format!("Center Distance {distance}")))
    }

    /// The center of a round curve, or the place of a point.
    fn center_of(&self, pick: SketchMeasurePick) -> Result<Option<[f64; 2]>, String> {
        match pick {
            SketchMeasurePick::Curve(id) => Ok(self.measure(id)?.conic.map(|conic| conic.center)),
            _ => pick.place(self.sketch),
        }
    }

    /// Two points have one distance only, thus they have no row.
    fn greatest_row(&self, picks: [SketchMeasurePick; 2]) -> Result<Option<String>, String> {
        let [Some(first), Some(second)] = [self.extent(picks[0])?, self.extent(picks[1])?] else {
            return Ok(None);
        };
        if first.is_point() && second.is_point() {
            return Ok(None);
        }
        let greatest = self.length(first.farthest_gap(&second))?;
        Ok(Some(format!("Maximum Distance {greatest}")))
    }

    /// The outline of a point, a line, a circle, or an arc; `None` for the other curves.
    fn extent(&self, pick: SketchMeasurePick) -> Result<Option<Extent>, String> {
        if let Some(place) = pick.place(self.sketch)? {
            return Ok(Some(Extent::straight(vec![place])));
        }
        let extent = Extent::of_curve(self.sketch, pick.entity());
        extent.map_err(|cause| cause.to_string())
    }

    fn nearest(&self, [first, second]: [SketchMeasurePick; 2]) -> Result<NearestPlaces, String> {
        let places = [first.place(self.sketch)?, second.place(self.sketch)?];
        match places {
            [Some(a), Some(b)] => Ok([a, b]),
            [Some(a), None] => Ok([a, self.nearest_to_point(second.entity(), a)?]),
            [None, Some(b)] => Ok([self.nearest_to_point(first.entity(), b)?, b]),
            [None, None] => nearest_places(self.sketch, [first.entity(), second.entity()])
                .map_err(|cause| cause.to_string()),
        }
    }

    /// The place on a curve that is nearest to a point. A line is measured along its full straight
    /// line, thus a point beyond its end but in its direction is at distance zero (coincident-06).
    fn nearest_to_point(&self, curve: SketchEntityId, point: [f64; 2]) -> Result<[f64; 2], String> {
        if let Ok(line) = self.sketch.line(curve) {
            let [a, b] = line.endpoints;
            let ends = [point_pos(self.sketch, a)?, point_pos(self.sketch, b)?];
            return Ok(foot_on_line(ends, point));
        }
        SketchKernelService::pick_entity(self.sketch, curve, point)
            .map(|near| near.position)
            .map_err(|cause| cause.to_string())
    }

    fn measure(&self, id: SketchEntityId) -> Result<SketchCurveMeasure, String> {
        measure_sketch_curve(self.sketch, id).map_err(|cause| cause.to_string())
    }

    fn length(&self, value: f64) -> Result<String, String> {
        let shown = self
            .units
            .format_display(Quantity::new(value, Dimension::Length));
        shown.map_err(|cause| cause.to_string())
    }

    fn angle(&self, value: f64) -> Result<String, String> {
        let shown = self
            .units
            .format_display(Quantity::new(value, Dimension::Angle));
        shown.map_err(|cause| cause.to_string())
    }

    fn model_place(&self, place: [f64; 2]) -> Result<String, String> {
        let model = self.plane.to_model(place);
        self.triple(model.map_err(|cause| cause.to_string())?)
    }

    fn model_delta(&self, [first, second]: NearestPlaces) -> Result<String, String> {
        let [first, second] = [first, second].map(|place| self.plane.to_model(place));
        let first = first.map_err(|cause| cause.to_string())?;
        let second = second.map_err(|cause| cause.to_string())?;
        self.triple(std::array::from_fn(|axis| {
            (second[axis] - first[axis]).abs()
        }))
    }

    /// Three lengths with one unit, for example `(0.000, 12.500, -3.000) mm`.
    fn triple(&self, lengths: [f64; 3]) -> Result<String, String> {
        let number = |value: f64| {
            let shown = Quantity::new(value, Dimension::Length);
            let shown = self.units.format_value_display(shown);
            shown
                .map(without_negative_zero)
                .map_err(|cause| cause.to_string())
        };
        let [x, y, z] = lengths.map(number);
        let unit = self.units.preferred_name(Dimension::Length);
        Ok(format!("({}, {}, {}) {unit}", x?, y?, z?))
    }
}

/// A value that the display rounds to zero has no sign.
fn without_negative_zero(shown: String) -> String {
    match shown.strip_prefix('-') {
        Some(rest) if rest.chars().all(|digit| matches!(digit, '0' | '.')) => rest.to_owned(),
        _ => shown,
    }
}

fn gap([a, b]: NearestPlaces) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

/// The foot of the perpendicular from `point` to the straight line through two ends. A line without
/// a length is one place.
fn foot_on_line([a, b]: [[f64; 2]; 2], point: [f64; 2]) -> [f64; 2] {
    let [along, offset] = [ray(a, b), ray(a, point)];
    let square = along[0] * along[0] + along[1] * along[1];
    if square == 0.0 {
        return a;
    }
    let part = (along[0] * offset[0] + along[1] * offset[1]) / square;
    [a[0] + part * along[0], a[1] + part * along[1]]
}

/// The angle that a dimension holds, the inner angle of a corner, or the acute angle between two
/// lines without a common end. `None` when an item is not a line.
fn lines_angle(sketch: &Sketch2D, lines: [SketchEntityId; 2]) -> Result<Option<f64>, String> {
    let [Ok(first), Ok(second)] = lines.map(|id| sketch.line(id).map(|line| line.endpoints)) else {
        return Ok(None);
    };
    if let Some(angle) = dimension_angle(sketch, lines)? {
        return Ok(Some(angle));
    }
    if let Some([c, a, b]) = corner(sketch, first, second)? {
        let c = point_pos(sketch, c)?;
        return Ok(Some(angle_between(
            ray(c, point_pos(sketch, a)?),
            ray(c, point_pos(sketch, b)?),
        )));
    }
    let r1 = ray(point_pos(sketch, first[0])?, point_pos(sketch, first[1])?);
    let r2 = ray(point_pos(sketch, second[0])?, point_pos(sketch, second[1])?);
    let angle = angle_between(r1, r2);
    Ok(Some(angle.min(std::f64::consts::PI - angle)))
}

fn point_pos(sketch: &Sketch2D, id: SketchEntityId) -> Result<[f64; 2], String> {
    sketch
        .point(id)
        .map(|p| p.position)
        .map_err(|e| e.to_string())
}

fn dimension_angle(sketch: &Sketch2D, wanted: [SketchEntityId; 2]) -> Result<Option<f64>, String> {
    let holds = |relation: &PlanarConstraint| match relation {
        PlanarConstraint::Angle { lines: [a, b], .. } => [*a, *b] == wanted || [*b, *a] == wanted,
        _ => false,
    };
    let dimension = sketch.constraints().iter().find(|row| holds(&row.relation));
    let size = dimension
        .map(|row| sketch.measure_dimension(row.id))
        .transpose();
    let size = size.map_err(|cause| cause.to_string())?;
    Ok(size.map(|size| size.value))
}

/// The common end of two lines, and the other end of each line.
fn corner(
    sketch: &Sketch2D,
    first: [SketchEntityId; 2],
    second: [SketchEntityId; 2],
) -> Result<Option<[SketchEntityId; 3]>, String> {
    for [a, far_a] in [first, [first[1], first[0]]] {
        for [b, far_b] in [second, [second[1], second[0]]] {
            let same = sketch
                .points_coincident(a, b)
                .map_err(|cause| cause.to_string())?;
            if same {
                return Ok(Some([a, far_a, far_b]));
            }
        }
    }
    Ok(None)
}

fn ray(from: [f64; 2], to: [f64; 2]) -> [f64; 2] {
    [to[0] - from[0], to[1] - from[1]]
}

/// The angle from 0 to 180 degrees. Two lines on one straight line have the angle 0.
fn angle_between(a: [f64; 2], b: [f64; 2]) -> f64 {
    let cross = (a[0] * b[1] - a[1] * b[0]).abs();
    let dot = a[0] * b[0] + a[1] * b[1];
    if cross <= DIRECTION_TOL * dot.abs() {
        return 0.0;
    }
    cross.atan2(dot)
}

#[cfg(test)]
#[path = "measure_report_tests.rs"]
mod tests;
