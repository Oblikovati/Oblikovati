// SPDX-License-Identifier: GPL-2.0-only
//! What a click on the sheet selects: a curve, a point of a curve, a view, or a location.

use oblikovati_foundation::{PlanarArc, PlanarCurve, SheetItem, SheetItemKind, SheetScene};
use std::f64::consts::TAU;

/// What a step of a sheet command waits for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Need {
    Geometry,
    /// A second curve, or the location of the result when no curve is under the pointer.
    GeometryOrPlace,
    /// An end of a curve or the centre of a circle.
    Point,
    View,
    ViewOrPlace,
    Place,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Shape {
    Point,
    Line([[f64; 2]; 2]),
    Round { center: [f64; 2], closed: bool },
    View,
    Place,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::runtime) struct SheetPick {
    /// The index of the view in the scene; a location on the sheet has none.
    pub(super) view: Option<usize>,
    /// The nearest point of the selected geometry.
    pub(super) at: [f64; 2],
    pub(super) shape: Shape,
}

impl SheetPick {
    fn place(at: [f64; 2]) -> Self {
        let shape = Shape::Place;
        Self {
            view: None,
            at,
            shape,
        }
    }

    /// A view that the user selected before the command started.
    pub(super) fn of_view(index: usize) -> Self {
        Self {
            view: Some(index),
            at: [0.0; 2],
            shape: Shape::View,
        }
    }

    /// The point that a dimension measures: a circle gives its centre.
    pub(super) fn point(&self) -> [f64; 2] {
        match self.shape {
            Shape::Round { center, .. } => center,
            _ => self.at,
        }
    }
}

/// The points of a straight edge that a click near them selects.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Snaps {
    pub(super) ends: bool,
    pub(super) middles: bool,
}

impl Default for Snaps {
    fn default() -> Self {
        let (ends, middles) = (true, false);
        Self { ends, middles }
    }
}

/// What is at a point of the sheet for a step, not more than `reach` away.
pub(super) fn find(scene: &SheetScene, need: Need, at: [f64; 2], reach: f64) -> Option<SheetPick> {
    find_with(scene, need, (at, reach), Snaps::default())
}

/// As [`find`], with the snap settings of the running command.
pub(super) fn find_with(
    scene: &SheetScene,
    need: Need,
    (at, reach): ([f64; 2], f64),
    snaps: Snaps,
) -> Option<SheetPick> {
    let geom = || geometry_at(scene, at, reach, snaps);
    match need {
        Need::Geometry => geom(),
        Need::GeometryOrPlace => geom().or(Some(SheetPick::place(at))),
        Need::Point => geom().and_then(as_point),
        Need::View => view_pick_at(scene, at),
        Need::ViewOrPlace => view_pick_at(scene, at).or(Some(SheetPick::place(at))),
        Need::Place => Some(SheetPick::place(at)),
    }
}

fn view_pick_at(scene: &SheetScene, at: [f64; 2]) -> Option<SheetPick> {
    view_at(scene, at).map(|view| SheetPick {
        view: Some(view),
        at,
        shape: Shape::View,
    })
}

fn as_point(pick: SheetPick) -> Option<SheetPick> {
    let at = pick.point();
    let shape = Shape::Point;
    let is_line = matches!(pick.shape, Shape::Line(_));
    (!is_line).then_some(SheetPick { at, shape, ..pick })
}

/// The sketch of a view under a point, as its view and its name.
pub(super) fn sketch_at(scene: &SheetScene, at: [f64; 2], reach: f64) -> Option<(String, String)> {
    let gap = |item: &SheetItem| {
        let segments = item.marks.iter().flat_map(|line| line.windows(2));
        let gaps = segments.map(|ends| distance(foot_within([ends[0], ends[1]], at), at));
        gaps.fold(f64::INFINITY, f64::min)
    };
    let sketches = scene.items.iter();
    let sketches = sketches.filter(|item| item.kind == SheetItemKind::Sketch);
    let near = sketches.map(|item| (gap(item), item));
    let nearest = near.min_by(|a, b| a.0.total_cmp(&b.0));
    let (_, item) = nearest.filter(|(gap, _)| *gap <= reach)?;
    Some((item.view.clone(), item.name.clone()))
}

/// The view with the smallest box at a point; a detail view can be on its parent.
fn view_at(scene: &SheetScene, at: [f64; 2]) -> Option<usize> {
    let boxes = scene.views.iter().enumerate();
    let under =
        boxes.filter(|(_, (_, [min, max]))| (0..2).all(|k| (min[k]..=max[k]).contains(&at[k])));
    let area = |[min, max]: [[f64; 2]; 2]| (max[0] - min[0]) * (max[1] - min[1]);
    let smallest = under.min_by(|(_, a), (_, b)| area(a.1).total_cmp(&area(b.1)));
    smallest.map(|(index, _)| index)
}

/// The nearest end of a curve, or else the nearest curve.
fn geometry_at(scene: &SheetScene, at: [f64; 2], reach: f64, snaps: Snaps) -> Option<SheetPick> {
    let near = |(limit, pick): (f64, SheetPick)| {
        let gap = distance(pick.at, at);
        (gap <= limit).then_some((gap, pick))
    };
    let end_hits = snap_point_picks(scene, reach, snaps).filter_map(near);
    let curve_hits = scene
        .curves
        .iter()
        .filter_map(|(view, curve)| Some((reach, nearest_on(*view, curve, at)?)))
        .filter_map(near);
    closest_pick(end_hits).or_else(|| closest_pick(curve_hits))
}

fn snap_point_picks(
    scene: &SheetScene,
    reach: f64,
    snaps: Snaps,
) -> impl Iterator<Item = (f64, SheetPick)> + '_ {
    scene.curves.iter().flat_map(move |(view, curve)| {
        let ends = ends(curve, reach).filter(move |_| snaps.ends);
        ends.chain(middle(curve, reach).filter(move |_| snaps.middles))
            .map(move |(pt, limit)| {
                (
                    limit,
                    SheetPick {
                        view: Some(*view),
                        at: pt,
                        shape: Shape::Point,
                    },
                )
            })
    })
}

fn closest_pick(found: impl Iterator<Item = (f64, SheetPick)>) -> Option<SheetPick> {
    found
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, pick)| pick)
}

/// The ends of a curve with the reach of each. A quarter of a short curve at its end is the end,
/// and its middle stays free to select the curve.
fn ends(curve: &PlanarCurve, reach: f64) -> impl Iterator<Item = ([f64; 2], f64)> {
    let (points, length) = match curve {
        PlanarCurve::Segment { start, end } => (vec![*start, *end], distance(*start, *end)),
        PlanarCurve::Arc(arc) if arc.is_closed() => (Vec::new(), 0.0),
        PlanarCurve::Arc(arc) => (
            vec![arc.point_at(arc.start), arc.point_at(arc.end())],
            arc.radii[0] * arc.sweep.abs(),
        ),
        PlanarCurve::Path(points) => {
            let ends = points.first().into_iter().chain(points.last());
            (ends.copied().collect(), f64::INFINITY)
        }
    };
    let reach = reach.min(0.25 * length);
    points.into_iter().map(move |point| (point, reach))
}

/// The middle of a straight edge, with the same reach as its ends.
fn middle(curve: &PlanarCurve, reach: f64) -> Option<([f64; 2], f64)> {
    let PlanarCurve::Segment { start, end } = curve else {
        return None;
    };
    let reach = reach.min(0.25 * distance(*start, *end));
    Some((at_fraction([*start, *end], 0.5), reach))
}

/// The nearest point of a line or of a circle. A free curve has only its ends to measure.
fn nearest_on(view: usize, curve: &PlanarCurve, at: [f64; 2]) -> Option<SheetPick> {
    let (on, shape) = match curve {
        PlanarCurve::Segment { start, end } => {
            let line = [*start, *end];
            (foot_within(line, at), Shape::Line(line))
        }
        PlanarCurve::Arc(arc) if arc.is_circular() => nearest_on_round(*arc, at)?,
        _ => return None,
    };
    Some(SheetPick {
        view: Some(view),
        at: on,
        shape,
    })
}

fn nearest_on_round(arc: PlanarArc, at: [f64; 2]) -> Option<([f64; 2], Shape)> {
    let shape = Shape::Round {
        center: arc.center,
        closed: arc.is_closed(),
    };
    Some((nearest_on_circle(arc, at)?, shape))
}

fn nearest_on_circle(arc: PlanarArc, at: [f64; 2]) -> Option<[f64; 2]> {
    let [x, y] = [at[0] - arc.center[0], at[1] - arc.center[1]];
    let along = x * arc.axis[0] + y * arc.axis[1];
    let across = y * arc.axis[0] - x * arc.axis[1];
    let angle = across.atan2(along);
    let turned = (angle - arc.start) * arc.sweep.signum();
    let is_on_arc = arc.is_closed() || turned.rem_euclid(TAU) <= arc.sweep.abs();
    is_on_arc.then(|| arc.point_at(angle))
}

/// The point of a segment that is nearest to `at`.
fn foot_within(line: [[f64; 2]; 2], at: [f64; 2]) -> [f64; 2] {
    at_fraction(line, foot_fraction(line, at).clamp(0.0, 1.0))
}

pub(super) fn at_fraction([a, b]: [[f64; 2]; 2], t: f64) -> [f64; 2] {
    [0, 1].map(|k| a[k] + t * (b[k] - a[k]))
}

/// Where the perpendicular from `at` meets a line: 0 at its start and 1 at its end.
pub(super) fn foot_fraction([a, b]: [[f64; 2]; 2], at: [f64; 2]) -> f64 {
    let along = [b[0] - a[0], b[1] - a[1]];
    let length_squared = along[0] * along[0] + along[1] * along[1];
    if length_squared == 0.0 {
        return 0.0;
    }
    ((at[0] - a[0]) * along[0] + (at[1] - a[1]) * along[1]) / length_squared
}

pub(super) fn distance(a: [f64; 2], b: [f64; 2]) -> f64 {
    (b[0] - a[0]).hypot(b[1] - a[1])
}

/// The lines that show a selected edge or a selected circle.
pub(super) fn selected_line(pick: &SheetPick) -> Option<Vec<[f64; 2]>> {
    match pick.shape {
        Shape::Line(line) => Some(line.to_vec()),
        Shape::Round {
            center,
            closed: true,
        } => Some(super::view_panels::fence(center, pick.at, false)),
        _ => None,
    }
}
