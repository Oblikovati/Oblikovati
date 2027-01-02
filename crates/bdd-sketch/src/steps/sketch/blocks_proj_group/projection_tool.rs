// SPDX-License-Identifier: GPL-2.0-only
//! Project Geometry in the live window: pick a source in the view, and look at the links (#4430).

use super::{new_sketch_tool, ops};
use crate::{
    steps::{
        drawing::frame_probe::colors_at,
        expect,
        shell::browser_tree::tree,
        sketch::{
            assertions, model_checks,
            pick::{self, Target},
            trace, view_colors,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::wire::{BodyRangeBoxArgs, SketchEntityInfo};
use oblikovati_bdd_core::steps::sketch::pick::framing;
use std::time::Duration;

const COMMAND: &str = "Sketch.ProjectGeometry";
const PROJECT_TIME: Duration = Duration::from_secs(5);
/// A click on a curve is at this part of its length, away from its ends, its middle, and
/// the marks of its relations.
const CURVE_PART: f64 = 0.7;

/// Sizes nearer than this are equal: the box of a body has a small margin.
const SAME_SIZE: f64 = 1.0e-5;

/// The view is this number of times as large as the source.
const SOURCE_VIEW: f64 = 2.0;

/// A dimension of a different sketch can hide a part of a curve, thus the check looks at more parts.
const SEEN_PARTS: [f64; 3] = [0.2, 0.5, CURVE_PART];
/// The stroke of a curve is in this distance of its place, in pixels.
const NEAR_CURVE: i16 = 3;

type Place = [f64; 2];

/// Start the command and wait until it asks for a source.
///
/// # Example
/// `projection_tool::start(world)`
pub(super) fn start(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    trace::note_start(world);
    ops::invoke_tool(world, COMMAND);
    assertions::assert_sketch_tool_active(world);
}

/// End the command with Escape.
///
/// # Example
/// `projection_tool::leave(world)`
pub(super) fn leave(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    expect::status(world, &["Ready"]);
    trace::note_start(world);
}

/// The entities of the open sketch that follow a source.
///
/// # Example
/// `projection_tool::links(world)`
pub(super) fn links(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let rows = ops::active_sketch_entities(world);
    rows.into_iter().filter(|row| row.reference).collect()
}

/// The open sketch has exactly this number of linked curves of the wire kind `kind`.
///
/// # Example
/// `projection_tool::has_links(world, "circle", 1)`
pub(super) fn has_links(world: &BddWorld, kind: &str, wanted: usize) {
    let count = || links(world).iter().filter(|row| row.kind == kind).count();
    let reached = wait_for(PROJECT_TIME, || (count() == wanted).then_some(()));
    let rows = || ops::active_sketch_entities(world);
    assert!(
        reached.is_some(),
        "links of kind {kind:?}: expected {wanted}, got {:?}",
        rows()
    );
}

/// Each linked curve is yellow at a place on it. The center point of the sketch is always yellow,
/// thus it is not sufficient.
///
/// # Example
/// `projection_tool::is_yellow(world)`
pub(super) fn is_yellow(world: &mut BddWorld) {
    let mut curves = links(world);
    curves.retain(|row| row.kind != "point");
    assert!(!curves.is_empty(), "expected a linked curve in the sketch");
    for row in curves {
        has_color(world, &row, view_colors::YELLOW);
    }
}

/// A line without a link has the color of a usual curve.
///
/// # Example
/// `projection_tool::free_line_is_purple(world)`
pub(super) fn free_line_is_purple(world: &mut BddWorld) {
    let rows = ops::active_sketch_entities(world);
    let line = rows.iter().find(|row| row.kind == "line" && !row.reference);
    let line = line.unwrap_or_else(|| panic!("expected a line without a link, got {rows:?}"));
    has_color(world, line, view_colors::PURPLE);
}

fn has_color(world: &mut BddWorld, row: &SketchEntityInfo, color: view_colors::Color) {
    let places = SEEN_PARTS.map(|part| place_at(row, part));
    let seen = wait_for(PROJECT_TIME, || {
        let mut places = places.iter();
        places.any(|at| shows_near(world, *at, color)).then_some(())
    });
    assert!(seen.is_some(), "expected the color {color:?} on {row:?}");
}

fn shows_near(world: &mut BddWorld, at: Place, wanted: view_colors::Color) -> bool {
    let [x, y] = pick::locate(world, Target::At(at));
    let near = [
        x - NEAR_CURVE,
        y - NEAR_CURVE,
        2 * NEAR_CURVE,
        2 * NEAR_CURVE,
    ];
    let colors = colors_at(world, near);
    colors
        .iter()
        .any(|color| view_colors::is_near(*color, wanted))
}

/// Click the first curve of `kind` in the sketch `source`, which is on the same plane.
///
/// # Example
/// `projection_tool::click_curve(world, "Sketch1", "circle")`
pub(super) fn click_curve(world: &mut BddWorld, source: &str, kind: &str) {
    let rows = assertions::sketch_entities(world, ops::sketch_index_named(world, source));
    let row = rows.iter().find(|row| row.kind == kind && !row.reference);
    let row = row.unwrap_or_else(|| panic!("{source}: expected a {kind:?}, got {rows:?}"));
    look_at_source(world, &rows);
    pick::click(world, Target::At(place_on(row)));
}

/// Click the curve and wait for its projection.
///
/// # Example
/// `projection_tool::project_curve(world, "Sketch2", "arc")`
pub(super) fn project_curve(world: &mut BddWorld, source: &str, kind: &str) {
    let before = links(world).iter().filter(|row| row.kind == kind).count();
    click_curve(world, source, kind);
    has_links(world, kind, before + 1);
}

/// The open sketch can be empty, thus the view goes to the source, away from the open panel.
fn look_at_source(world: &BddWorld, rows: &[SketchEntityInfo]) {
    if let Some((middle, size)) = framing::extent(rows) {
        pick::look_at_area(world, middle, size * SOURCE_VIEW);
    }
}

fn place_on(row: &SketchEntityInfo) -> Place {
    place_at(row, CURVE_PART)
}

/// The place at this part of the length of the curve.
fn place_at(row: &SketchEntityInfo, part: f64) -> Place {
    let points: Vec<Place> = row
        .points
        .iter()
        .flatten()
        .flatten()
        .map(|at| [at[0], at[1]])
        .collect();
    match row.kind.as_str() {
        "line" => [0, 1].map(|i| points[0][i] + part * (points[1][i] - points[0][i])),
        "circle" => {
            let turn = part * std::f64::consts::TAU;
            let [x, y] = points[0];
            [x + row.radius * turn.cos(), y + row.radius * turn.sin()]
        }
        "arc" => place_on_arc(&points, row.radius, part),
        kind => panic!("source of kind {kind:?}: expected a line, a circle, or an arc"),
    }
}

/// The points of an arc are its center, its start, and its end. The wire does not tell the direction;
/// the arc of `project-geometry/arc-line.opd` goes clockwise.
fn place_on_arc(points: &[Place], radius: f64, part: f64) -> Place {
    let center = points[0];
    let angle = |at: Place| (at[1] - center[1]).atan2(at[0] - center[0]);
    let (start, end) = (angle(points[1]), angle(points[2]));
    let sweep = (start - end).rem_euclid(std::f64::consts::TAU);
    let at = start - part * sweep;
    [center[0] + radius * at.cos(), center[1] + radius * at.sin()]
}

/// Hide the sketch with the menu of its browser row.
///
/// # Example
/// `projection_tool::hide(world, "Sketch1")`
pub(super) fn hide(world: &mut BddWorld, sketch: &str) {
    tree::choose_in_menu(world, sketch, "Visibility");
    model_checks::sketch_is_shown(world, sketch, false);
}

/// Project the arc and the line of `Sketch2`, end the command, and hide `Sketch2`.
///
/// # Example
/// `projection_tool::isolate_arc_and_line(world)`
pub(super) fn isolate_arc_and_line(world: &mut BddWorld) {
    start(world);
    for kind in ["arc", "line"] {
        project_curve(world, "Sketch2", kind);
    }
    leave(world);
    hide(world, "Sketch2");
}

/// The lowest and the highest corner of the first body, in centimeters.
fn body_box(world: &BddWorld) -> [[f64; 3]; 2] {
    let client = world.client().expect("wire client");
    let range = client.body().range_box(&BodyRangeBoxArgs::default());
    let range = range.expect("body.rangeBox");
    [range.min, range.max].map(|corner| corner.unwrap_or_default().try_into().expect("a corner"))
}

/// Click a place of the front side of the body: 0 is its lowest part along an axis, and 1 its
/// highest.
///
/// # Example
/// `projection_tool::click_front(world, [0.0, 0.5])` clicks the left edge
pub(super) fn click_front(world: &mut BddWorld, [x, y]: Place) {
    let [low, high] = body_box(world);
    let middle = [0, 1].map(|axis| (low[axis] + high[axis]) / 2.0);
    let size = (high[0] - low[0]).max(high[1] - low[1]);
    pick::look_at_area(world, middle, size * SOURCE_VIEW);
    let part = |axis: usize, part: f64| low[axis] + part * (high[axis] - low[axis]);
    let pixel = new_sketch_tool::model_pixel(world, [part(0, x), part(1, y), high[2]]);
    world.click_at(pixel).expect("click the body");
}

/// The steps of the other tools then look at the sketch that is open in the window.
fn use_edited_sketch(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let mut rows = listed.sketches.unwrap_or_default().into_iter();
    let edited = rows.find(|row| row.editing).expect("a sketch in edit");
    world.sketch.active_sketch_index = Some(edited.index);
}

/// Break the link of the first linked line with the menu of the line.
///
/// # Example
/// `projection_tool::break_line(world)`
pub(super) fn break_line(world: &mut BddWorld) {
    let line = links(world).into_iter().find(|row| row.kind == "line");
    let at = place_on(&line.expect("a linked line"));
    pick::look_at_sketch(world);
    pick::right_click(world, Target::At(at));
    ops::click_ui(world, "Break Link");
    has_links(world, "line", 0);
    // The line stays selected, and the color of a selection hides its own color.
    ops::tap_key(world, "Escape");
}

/// Start a sketch on the front face of the body and project the four edges of the face.
///
/// # Example
/// `projection_tool::project_front_face(world)`
pub(super) fn project_front_face(world: &mut BddWorld) {
    let front = new_sketch_tool::front_of_body(world);
    new_sketch_tool::start_on_place(world, front);
    use_edited_sketch(world);
    start(world);
    for (number, edge) in [[0.0, 0.4], [1.0, 0.4], [0.4, 0.0], [0.4, 1.0]]
        .into_iter()
        .enumerate()
    {
        click_front(world, edge);
        has_links(world, "line", number + 1);
    }
    leave(world);
}

/// The first body has this size along Z, in centimeters.
///
/// # Example
/// `projection_tool::body_is_high(world, 1.0)`
pub(super) fn body_is_high(world: &BddWorld, height: f64) {
    let [low, high] = body_box(world);
    let found = high[2] - low[2];
    assert!(
        (found - height).abs() < SAME_SIZE,
        "body: expected {height} cm along Z, got {found}"
    );
}

/// A linked line lies on the Z axis and goes through the origin. The X axis of a sketch on the YZ plane
/// goes up, thus the horizontal Z axis is the Y axis of the sketch.
///
/// # Example
/// `projection_tool::has_horizontal_line_through_origin(world)`
pub(super) fn has_horizontal_line_through_origin(world: &BddWorld) {
    let rows = links(world);
    let is_axis = |row: &&SketchEntityInfo| {
        let ends: Vec<_> = row.points.iter().flatten().flatten().collect();
        row.kind == "line"
            && ends.iter().all(|end| end[0].abs() < SAME_SIZE)
            && ends[0][1] * ends[1][1] < 0.0
    };
    assert!(
        rows.iter().any(|row| is_axis(&row)),
        "expected a horizontal axis in {rows:?}"
    );
}

/// The sketch is on the YZ plane.
///
/// # Example
/// `projection_tool::is_on_yz(world, "Sketch3")`
pub(super) fn is_on_yz(world: &BddWorld, sketch: &str) {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let rows = listed.sketches.unwrap_or_default();
    let row = rows.iter().find(|row| row.name == sketch);
    let plane = row.map(|row| row.plane.to_uppercase()).unwrap_or_default();
    assert!(
        plane.contains("YZ"),
        "{sketch}: expected the YZ plane, got {rows:?}"
    );
}
