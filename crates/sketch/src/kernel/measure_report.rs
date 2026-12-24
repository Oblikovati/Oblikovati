// SPDX-License-Identifier: GPL-2.0-only
//! What the Measure command picks in a sketch, and the lines that it reports (#4430).

use super::SketchKernelService;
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
/// ```
/// use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchMeasurePick};
/// let mut sketch = Sketch2D::default();
/// sketch.add_point(SketchEntityId(1), [2.0, 3.0]).unwrap();
/// let pick = SketchMeasurePick::at(&sketch, [2.0, 3.1], 0.5);
/// assert_eq!(pick, Some(SketchMeasurePick::Point(SketchEntityId(1))));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SketchMeasurePick {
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
        let mut rows = Vec::new();
        if let [
            SketchMeasurePick::Curve(first),
            SketchMeasurePick::Curve(second),
        ] = picks
        {
            if let Some(angle) = lines_angle(self.sketch, [first, second])? {
                rows.push(format!("Angle {}", self.angle(angle)?));
            }
            let conics = [self.measure(first)?.conic, self.measure(second)?.conic];
            if let [Some(a), Some(b)] = conics {
                let distance = self.length(gap([a.center, b.center]))?;
                rows.push(format!("Center Distance {distance}"));
            }
        }
        let places = self.nearest(picks)?;
        rows.push(format!("Minimum Distance {}", self.length(gap(places))?));
        if matches!(picks[1], SketchMeasurePick::Curve(_)) {
            rows.push(format!("Measure Point {}", self.model_place(places[1])?));
        }
        rows.push(format!("Delta {}", self.model_delta(places)?));
        rows.extend(self.greatest_row(picks)?);
        Ok(rows)
    }

    /// The greatest distance between two straight items is between two of their ends. Two points
    /// have one distance only, and a round curve has no row.
    fn greatest_row(&self, picks: [SketchMeasurePick; 2]) -> Result<Option<String>, String> {
        let [Some(first), Some(second)] = [self.extremes(picks[0])?, self.extremes(picks[1])?]
        else {
            return Ok(None);
        };
        if first.len() + second.len() == 2 {
            return Ok(None);
        }
        let pairs = first
            .iter()
            .flat_map(|a| second.iter().map(|b| gap([*a, *b])));
        let greatest = self.length(pairs.fold(0.0, f64::max))?;
        Ok(Some(format!("Maximum Distance {greatest}")))
    }

    /// The place of a point, or both ends of a line; `None` for a round curve.
    fn extremes(&self, pick: SketchMeasurePick) -> Result<Option<Vec<[f64; 2]>>, String> {
        if let Some(place) = pick.place(self.sketch)? {
            return Ok(Some(vec![place]));
        }
        let Ok(line) = self.sketch.line(pick.entity()) else {
            return Ok(None);
        };
        let place = |id| self.sketch.point(id).map(|point| point.position);
        let ends = line.endpoints.into_iter().map(place);
        let ends = ends.collect::<Result<_, _>>();
        ends.map(Some).map_err(|cause| cause.to_string())
    }

    fn nearest(&self, [first, second]: [SketchMeasurePick; 2]) -> Result<NearestPlaces, String> {
        let places = [first.place(self.sketch)?, second.place(self.sketch)?];
        let on_curve = |pick: SketchMeasurePick, from| {
            let near = SketchKernelService::pick_entity(self.sketch, pick.entity(), from);
            near.map(|near| near.position)
                .map_err(|cause| cause.to_string())
        };
        match places {
            [Some(a), Some(b)] => Ok([a, b]),
            [Some(a), None] => Ok([a, on_curve(second, a)?]),
            [None, Some(b)] => Ok([on_curve(first, b)?, b]),
            [None, None] => nearest_places(self.sketch, [first.entity(), second.entity()])
                .map_err(|cause| cause.to_string()),
        }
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

/// The angle that a dimension holds, the inner angle of a corner, or the acute angle between two
/// lines without a common end. `None` when an item is not a line.
fn lines_angle(sketch: &Sketch2D, lines: [SketchEntityId; 2]) -> Result<Option<f64>, String> {
    let ends = lines.map(|id| sketch.line(id).map(|line| line.endpoints));
    let [Ok(first), Ok(second)] = ends else {
        return Ok(None);
    };
    if let Some(angle) = dimension_angle(sketch, lines)? {
        return Ok(Some(angle));
    }
    let at = |id| {
        sketch
            .point(id)
            .map(|point| point.position)
            .map_err(|cause| cause.to_string())
    };
    if let Some([corner, a, b]) = corner(sketch, first, second)? {
        let corner = at(corner)?;
        return Ok(Some(angle_between(
            ray(corner, at(a)?),
            ray(corner, at(b)?),
        )));
    }
    let along = |ends: [SketchEntityId; 2]| Ok::<_, String>(ray(at(ends[0])?, at(ends[1])?));
    let angle = angle_between(along(first)?, along(second)?);
    Ok(Some(angle.min(std::f64::consts::PI - angle)))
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
