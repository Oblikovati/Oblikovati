// SPDX-License-Identifier: GPL-2.0-only
//! The outline of a face of the model as the boundary of a pattern (#4430).

use super::{
    SketchToolSlice,
    pattern_picks::{PanelValues, changes, keep_region},
    pattern_region::{area, closed_loops, ring, turned_area},
    pattern_stage::{PatternPick, is_pattern, next_pick},
    tool_recipe::SketchToolRecipe,
};
use crate::{sketch::SketchPatternBoundaryRegion as Region, tolerances::GEOMETRIC_COINCIDENCE_TOL};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::PlanarCurve;

/// tol:approximation — the chord distance of a curved side of the region, in centimeters.
const CHORD: f64 = 1.0e-3;

type Loop = Vec<[f64; 2]>;

impl SketchToolSlice {
    /// The next click of a pattern tool selects a boundary, thus a face can answer it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let tool = SketchToolSlice::new(SketchToolKind::CircularPattern);
    /// assert!(!tool.wants_pattern_boundary(&Default::default()));
    /// ```
    pub fn wants_pattern_boundary(&self, values: &PanelValues) -> bool {
        is_pattern(self.kind())
            && next_pick(&SketchToolRecipe::from_values(self.kind(), values))
                == PatternPick::Boundary
    }

    /// The fields that change when the user selects a face with these border curves, which are in
    /// sketch coordinates and in no order. A border that is not closed changes nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::{SketchToolKind, SketchToolSlice};
    /// let tool = SketchToolSlice::new(SketchToolKind::CircularPattern);
    /// assert!(tool.pattern_face_pick(&Default::default(), Vec::new()).is_empty());
    /// ```
    pub fn pattern_face_pick(
        &self,
        values: &PanelValues,
        border: Vec<PlanarCurve>,
    ) -> Vec<(String, PanelValue)> {
        let mut recipe = SketchToolRecipe::from_values(self.kind(), values);
        let before = recipe.to_values();
        if let Some(region) = face_region(border) {
            keep_region(&mut recipe, region);
        }
        changes(before, recipe.to_values())
    }
}

/// The area in the largest loop, without the areas in the other loops.
fn face_region(border: Vec<PlanarCurve>) -> Option<Region> {
    let (circles, open): (Vec<_>, Vec<_>) = PlanarCurve::join(border, GEOMETRIC_COINCIDENCE_TOL)
        .into_iter()
        .partition(|curve| circle_of(curve).is_some());
    let paths = open.iter().map(|curve| curve.display_points(CHORD));
    let loops = closed_loops(paths.collect()).into_iter();
    let circles = circles.iter().filter_map(circle_of);
    let mut regions: Vec<Region> = circles.chain(loops.map(Region::Polygon)).collect();
    regions.sort_by(|a, b| area(b).total_cmp(&area(a)));
    let mut regions = regions.into_iter();
    let outer = regions.next()?;
    Some(without_holes(outer, &regions.collect::<Vec<_>>()))
}

fn circle_of(curve: &PlanarCurve) -> Option<Region> {
    match curve {
        PlanarCurve::Arc(arc) if arc.is_circular() && arc.is_closed() => Some(Region::Circle {
            center: arc.center,
            radius: arc.radii[0],
        }),
        _ => None,
    }
}

/// A circle with one hole at the same center is a ring. For the other shapes, a line of no width
/// joins each hole to the outline, thus one polygon goes around the area.
fn without_holes(outer: Region, holes: &[Region]) -> Region {
    match (&outer, holes) {
        (_, []) => outer,
        (
            Region::Circle { center, radius },
            [
                Region::Circle {
                    center: hole,
                    radius: inner,
                },
            ],
        ) if (center[0] - hole[0]).hypot(center[1] - hole[1]) <= GEOMETRIC_COINCIDENCE_TOL => {
            ring(*center, [*radius, *inner])
        }
        _ => {
            let outline = corners(&outer);
            Region::Polygon(holes.iter().map(corners).fold(outline, joined))
        }
    }
}

/// Go from the first corner of the outline to the hole, around it, and back. The hole goes the other
/// way around, thus its area is not in the area of the polygon.
fn joined(mut outline: Loop, mut hole: Loop) -> Loop {
    if turned_area(&outline) * turned_area(&hole) > 0.0 {
        hole.reverse();
    }
    let back = [hole.first().copied(), outline.first().copied()];
    outline.splice(1..1, hole.into_iter().chain(back.into_iter().flatten()));
    outline
}

fn corners(region: &Region) -> Loop {
    match region {
        Region::Polygon(corners) => corners.clone(),
        Region::Circle { center, radius }
        | Region::Annulus {
            center,
            outer_radius: radius,
            ..
        } => {
            let turn = [0.0, std::f64::consts::TAU];
            let (u, v) = ([*radius, 0.0], [0.0, *radius]);
            let circle = PlanarCurve::from_conic(*center, u, v, turn, GEOMETRIC_COINCIDENCE_TOL);
            let mut points = circle.display_points(CHORD);
            points.pop();
            points
        }
    }
}

#[cfg(test)]
#[path = "pattern_face_tests.rs"]
mod tests;
