// SPDX-License-Identifier: GPL-2.0-only
//! Bridge Curve in the live window (#4430): clicks on the curves of the open fixture, and the
//! connector that the command makes. All places come from the live sketch.

use super::ops::{self, active_sketch_entities, distance, entity_points_cm};
use crate::{
    steps::{
        expect,
        sketch::{
            assertions,
            pick::{self, Target},
            trace,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::wire::SketchEntityInfo;
use oblikovati_bdd_core::steps::sketch::{
    pick::framing, splines_ellipse_group::spline_math::curve_samples,
};
use std::time::Duration;

type Place = [f64; 2];

pub(super) const COMMAND: &str = "Sketch.BridgeCurve";
const TOOL: &str = "Bridge Curve";
const FIRST: &str = "Select first curve";
const SECOND: &str = "Select second curve";
const CONTROL: &str = "controlPointSpline";
/// The place in the scenario state for the number of the newest connector.
const CONNECTOR: &str = "bridge.connector";
const COMMIT_TIME: Duration = Duration::from_secs(5);
/// A click is at this part of a line from its near end, away from the marks of the end.
const NEAR_END: f64 = 0.3;
/// A click on an arc is this angle away from its end.
const FROM_END: f64 = 0.6;
const SAMPLES: usize = 21;
/// The view is this number of times as large as the sources of a projection.
const SOURCE_VIEW: f64 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    Left,
    Right,
}

impl End {
    /// The outer one of two places, in the direction of this end.
    fn choose(self, places: [Place; 2]) -> Place {
        let [first, last] = places;
        match (first[0] < last[0]) == (self == Self::Left) {
            true => first,
            false => last,
        }
    }
}

/// A source curve of a fixture: the kind, and the number of the curve from left to right.
pub(super) type Source = (&'static str, usize);
pub(super) const LEFT_LINE: Source = ("line", 0);
pub(super) const RIGHT_LINE: Source = ("line", 1);
pub(super) const LOWER_ARC: Source = ("arc", 0);
pub(super) const UPPER_ARC: Source = ("arc", 1);
pub(super) const FIT_SPLINE: Source = ("spline", 0);
pub(super) const CONTROL_SPLINE: Source = (CONTROL, 0);

/// The two ends that a connector joins.
pub(super) type Joins = [(Source, End); 2];
/// The sources of each fixture, at the ends that its scenario connects first.
pub(super) const ARCS: Joins = [(LOWER_ARC, End::Left), (UPPER_ARC, End::Left)];
pub(super) const SPLINES: Joins = [(FIT_SPLINE, End::Right), (CONTROL_SPLINE, End::Left)];
pub(super) const LINES: Joins = [(LEFT_LINE, End::Right), (RIGHT_LINE, End::Left)];
pub(super) const RIGHT_ARCS: Joins = [(LOWER_ARC, End::Right), (UPPER_ARC, End::Right)];

/// Start the command and look at all curves.
pub(super) fn start(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    ops::invoke_tool(world, COMMAND);
    asks_for_first(world);
}

/// Start the command with its row in the list beside Line.
pub(super) fn start_from_list(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    trace::note_start(world);
    super::super::primitives_group::rect_tool::choose_beside(world, "Line", TOOL);
}

pub(super) fn asks_for_first(world: &BddWorld) {
    expect::status(world, &[FIRST]);
}

pub(super) fn asks_for_second(world: &BddWorld) {
    expect::status(world, &[SECOND]);
}

fn source(world: &BddWorld, from: Source) -> SketchEntityInfo {
    source_in(active_sketch_entities(world), from)
}

fn source_in(mut rows: Vec<SketchEntityInfo>, (kind, number): Source) -> SketchEntityInfo {
    rows.retain(|row| row.kind == kind);
    let left = |row: &SketchEntityInfo| {
        let points = entity_points_cm(row).into_iter();
        points.map(|at| at[0]).fold(f64::INFINITY, f64::min)
    };
    rows.sort_by(|first, second| left(first).total_cmp(&left(second)));
    let found = rows.get(number).cloned();
    found.unwrap_or_else(|| panic!("{kind} {number}: expected in the sketch, got {rows:?}"))
}

/// The two ends of an open curve.
fn ends_of(row: &SketchEntityInfo) -> [Place; 2] {
    let points = entity_points_cm(row);
    let first = if row.kind == "arc" { 1 } else { 0 };
    [points[first], points[points.len() - 1]]
}

/// The end of the source, in centimeters.
pub(super) fn end_place(world: &BddWorld, from: Source, end: End) -> Place {
    end.choose(ends_of(&source(world, from)))
}

/// Click the source beside one of its ends.
pub(super) fn click(world: &mut BddWorld, from: Source, end: End) {
    let at = place_near(world, from, end);
    pick::click(world, Target::At(at));
}

/// A place on the source beside one of its ends.
pub(super) fn place_near(world: &BddWorld, from: Source, end: End) -> Place {
    place_on(&source(world, from), end)
}

fn place_on(row: &SketchEntityInfo, end: End) -> Place {
    let mut points = entity_points_cm(row);
    let near = end.choose(ends_of(row));
    if row.kind == "arc" {
        return arc_place(points[0], near, end);
    }
    if points[0] != near {
        points.reverse();
    }
    match row.kind.as_str() {
        "line" => [0, 1].map(|axis| near[axis] + NEAR_END * (points[1][axis] - near[axis])),
        CONTROL => curve_samples(&points, SAMPLES)[2],
        _ => fit_place([points[0], points[1], points[2]]),
    }
}

/// The arcs of the fixtures are the upper halves of their circles.
fn arc_place(center: Place, near: Place, end: End) -> Place {
    let start = (near[1] - center[1]).atan2(near[0] - center[0]);
    let turn = if end == End::Left {
        -FROM_END
    } else {
        FROM_END
    };
    let radius = distance(center, near);
    let (sin, cos) = (start + turn).sin_cos();
    [center[0] + radius * cos, center[1] + radius * sin]
}

/// The middle of the first part of a curve through three points: a parabola whose parameter is the
/// length of the chords, as the spline of the application has it.
fn fit_place([first, second, third]: [Place; 3]) -> Place {
    let near = distance(first, second);
    let middle = near / (near + distance(second, third));
    let at = middle / 2.0;
    let shares = [
        (at - middle) * (at - 1.0) / middle,
        at * (1.0 - at) / (middle * (1.0 - middle)),
        at * (at - middle) / (1.0 - middle),
    ];
    [0, 1].map(|axis| first[axis] * shares[0] + second[axis] * shares[1] + third[axis] * shares[2])
}

/// The command made one connector between these ends, with a Smooth relation at each of them, and
/// it ended. The step after it can ask for this connector.
pub(super) fn connects(world: &mut BddWorld, joins: Joins) {
    trace::has_more(world, CONTROL, 1);
    expect::status(world, &["Ready"]);
    let rows = active_sketch_entities(world);
    let newest = rows.iter().filter(|row| row.kind == CONTROL);
    let row = newest.max_by_key(|row| row.id).expect("a connector");
    let made = ends_of(row);
    let wanted = joins.map(|(from, end)| end_place(world, from, end));
    let is_there = |at: &Place| made.iter().any(|end| distance(*end, *at) < trace::SAME_CM);
    assert!(
        wanted.iter().all(is_there),
        "connector: expected the ends {wanted:?}, got {made:?}"
    );
    has_smooth_joins(world, row.id, joins.map(|(from, _)| source(world, from).id));
    world.sketch.kv.insert(CONNECTOR.into(), row.id.to_string());
}

fn has_smooth_joins(world: &BddWorld, connector: u64, sources: [u64; 2]) {
    let relations = assertions::sketch_constraints(world, ops::active_sketch_index(world));
    let joins = |from: u64| {
        relations.iter().any(|relation| {
            let curves = relation.entities.as_deref().unwrap_or_default();
            relation.kind == "smooth" && [from, connector].iter().all(|id| curves.contains(id))
        })
    };
    assert!(
        sources.into_iter().all(joins),
        "connector {connector}: expected a smooth relation to each of {sources:?}, got {relations:?}"
    );
}

/// Make a connector between two sources of the fixture.
pub(super) fn draw(world: &mut BddWorld, joins: Joins) {
    start(world);
    let [first, second] = joins;
    click(world, first.0, first.1);
    asks_for_second(world);
    click(world, second.0, second.1);
    connects(world, joins);
}

/// Project the arc and the fit spline of `Sketch1` into the open sketch, and end the command.
pub(super) fn project_sources(world: &mut BddWorld) {
    let from = ops::sketch_index_named(world, "Sketch1");
    let rows = assertions::sketch_entities(world, from);
    if let Some((middle, size)) = framing::extent(&rows) {
        pick::look_at_area(world, middle, size * SOURCE_VIEW);
    }
    ops::invoke_tool(world, "Sketch.ProjectGeometry");
    for source in [LOWER_ARC, FIT_SPLINE] {
        let at = place_on(&source_in(rows.clone(), source), End::Left);
        pick::click(world, Target::At(at));
        trace::has_more(world, source.0, 1);
    }
    ops::tap_key(world, "Escape");
    expect::status(world, &["Ready"]);
}

/// True when a scenario made a connector.
pub(in crate::steps::sketch) fn has_noted_connector(world: &BddWorld) -> bool {
    world.sketch.kv.contains_key(CONNECTOR)
}

fn noted_connector(world: &BddWorld) -> Option<SketchEntityInfo> {
    let noted = world.sketch.kv.get(CONNECTOR).expect("a connector");
    let mut rows = active_sketch_entities(world).into_iter();
    rows.find(|row| row.id.to_string() == *noted)
}

/// Places on the noted connector, from one end to the other.
pub(in crate::steps::sketch) fn connector_places(world: &BddWorld) -> Vec<Place> {
    let row = noted_connector(world).expect("the connector in the sketch");
    curve_samples(&entity_points_cm(&row), SAMPLES)
}

/// The noted connector is in the sketch, or it is away.
pub(super) fn is_there(world: &BddWorld, there: bool) {
    let settled = wait_for(COMMIT_TIME, || {
        (noted_connector(world).is_some() == there).then_some(())
    });
    assert!(
        settled.is_some(),
        "connector: expected in the sketch = {there}, got {:?}",
        active_sketch_entities(world)
    );
}

/// The sources have the places that they had before the command.
pub(super) fn keeps_sources(world: &BddWorld, kind: &str) {
    let of_kind = |shapes: Vec<trace::Shape>| -> Vec<trace::Shape> {
        shapes
            .into_iter()
            .filter(|shape| shape.kind == kind)
            .collect()
    };
    let (now, start) = (of_kind(trace::shapes(world)), of_kind(trace::start(world)));
    let is_kept = |old: &trace::Shape| now.iter().any(|shape| shape.is_same(old));
    assert!(
        !start.is_empty() && start.iter().all(is_kept),
        "{kind}: expected {start:?}, got {now:?}"
    );
}

/// The fit spline has a different shape than before the command, but the same two ends.
pub(super) fn fit_spline_is_changed(world: &BddWorld) {
    let find = |shapes: Vec<trace::Shape>| {
        let mut shapes = shapes.into_iter();
        shapes.find(|shape| shape.kind == FIT_SPLINE.0)
    };
    let now = find(trace::shapes(world)).expect("a fit spline");
    let start = find(trace::start(world)).expect("a fit spline before the command");
    assert!(
        !now.is_same(&start),
        "fit spline: expected a change of {start:?}"
    );
    let ends = |shape: &trace::Shape| [shape.points[0], shape.points[shape.points.len() - 1]];
    let moved = ends(&now).into_iter().zip(ends(&start));
    for (now, before) in moved {
        assert!(
            distance(now, before) < trace::SAME_CM,
            "end {before:?}, got {now:?}"
        );
    }
}
