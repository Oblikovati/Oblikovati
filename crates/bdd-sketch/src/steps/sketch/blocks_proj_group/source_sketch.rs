// SPDX-License-Identifier: GPL-2.0-only
//! Edit the source sketch of a projection in the live window (#4430).

use super::{new_sketch_tool, ops, projection_tool};
use crate::{
    steps::{
        expect,
        shell::browser_tree::tree,
        sketch::{
            assertions,
            dimensions_group::annotation,
            model_checks,
            pick::{self, Target},
            primitives_group::line_draw,
            trace,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::wire::SketchEntityInfo;
use oblikovati_bdd_core::steps::sketch::pick::framing;
use std::time::Duration;

const FOLLOW_TIME: Duration = Duration::from_secs(5);
/// A length that the solver gives differs less than this, in centimeters.
const SAME_LENGTH: f64 = 1.0e-5; // tol:test
/// A click is at a whole pixel, thus the ends of a drawn line have this error, in centimeters.
const ON_PIXEL: f64 = 0.05; // tol:test
/// The new line is below the other geometry at this part of its size.
const BELOW: f64 = 0.6;

/// A click on a line can be at these parts of its length, not at its middle.
const LINE_PARTS: [f64; 4] = [0.2, 0.3, 0.7, 0.8];

type Place = [f64; 2];

/// Open `sketch` with the menu of its browser row. The row is not available while a different sketch
/// is open, thus the step first leaves that sketch.
///
/// # Example
/// `source_sketch::open(world, "Sketch2")`
pub(super) fn open(world: &mut BddWorld, sketch: &str) {
    if world.find_widget("Finish Sketch").is_ok() {
        new_sketch_tool::finish(world);
    }
    tree::choose_in_menu(world, sketch, "Edit Sketch");
    model_checks::edited_sketch_is(world, sketch);
    world.sketch.active_sketch_index = Some(ops::sketch_index_named(world, sketch));
}

/// Open `sketch`, double-click its dimension `from`, and type the value `to`.
///
/// # Example
/// `source_sketch::set_dimension(world, "Sketch2", ["10", "20"])`
pub(super) fn set_dimension(world: &mut BddWorld, sketch: &str, [from, to]: [&str; 2]) {
    open(world, sketch);
    pick::look_at_sketch(world);
    annotation::shown(world, &[from]);
    pick::double_click(world, Target::DimensionText);
    annotation::type_value(world, to);
    annotation::shown(world, &[to]);
}

/// The only line of `sketch` that a dimension drives has this length, in centimeters.
///
/// # Example
/// `source_sketch::line_is_long(world, "Sketch2", 2.0)`
pub(super) fn line_is_long(world: &BddWorld, sketch: &str, wanted: f64) {
    let index = ops::sketch_index_named(world, sketch);
    let lengths = || -> Vec<f64> {
        let rows = assertions::sketch_entities(world, index);
        let lines = rows.iter().filter(|row| row.kind == "line");
        lines.map(|row| length(ends(row))).collect()
    };
    let is_right = |found: &[f64]| found.len() == 1 && (found[0] - wanted).abs() < SAME_LENGTH;
    let seen = wait_for(FOLLOW_TIME, || is_right(&lengths()).then_some(()));
    assert!(
        seen.is_some(),
        "{sketch}: expected one line of {wanted} cm, got {:?}",
        lengths()
    );
}

/// Draw a line in `sketch` that is horizontal on the screen, away from the other geometry. The X
/// axis of a sketch on the YZ plane goes up, thus the ends have the same X.
///
/// # Example
/// `source_sketch::draw_horizontal(world, "Sketch2")`
pub(super) fn draw_horizontal(world: &mut BddWorld, sketch: &str) {
    open(world, sketch);
    let rows = ops::active_sketch_entities(world);
    let (middle, size) = framing::extent(&rows).expect("the size of the source");
    pick::look_at_area(world, middle, size * 2.0);
    let height = middle[0] - BELOW * size;
    let places = [-0.3, 0.3].map(|part| [height, middle[1] + part * size]);
    line_draw::start(world);
    for place in places {
        pick::click(world, Target::At(place));
    }
    ops::tap_key(world, "Escape");
    expect::status(world, &["Ready"]);
    let line = horizontal_line(world, sketch);
    assert!(
        (length(ends(&line)) - 0.6 * size).abs() < 4.0 * ON_PIXEL,
        "{line:?}"
    );
    new_sketch_tool::finish(world);
}

/// The line of `sketch` that is horizontal on the screen.
fn horizontal_line(world: &BddWorld, sketch: &str) -> SketchEntityInfo {
    let rows = assertions::sketch_entities(world, ops::sketch_index_named(world, sketch));
    let is_level = |row: &&SketchEntityInfo| {
        let [from, to] = ends(row);
        (from[0] - to[0]).abs() < ON_PIXEL
    };
    let mut lines = rows.iter().filter(|row| row.kind == "line");
    let found = lines.find(is_level).cloned();
    found.unwrap_or_else(|| panic!("{sketch}: expected a horizontal line, got {rows:?}"))
}

/// Click the horizontal line of `sketch` away from its ends and its middle.
///
/// # Example
/// `source_sketch::click_horizontal(world, "Sketch2")`
pub(super) fn click_horizontal(world: &mut BddWorld, sketch: &str) {
    let [from, to] = ends(&horizontal_line(world, sketch));
    pick::click(world, Target::At(trace::place_on([from, to])));
}

/// Open the menu of the last linked line of the open sketch.
///
/// # Example
/// `source_sketch::open_link_menu(world)`
pub(super) fn open_link_menu(world: &mut BddWorld) {
    let mut lines = projection_tool::links(world);
    lines.retain(|row| row.kind == "line");
    let line = lines.last().expect("a linked line");
    let at = free_place(world, line);
    pick::look_at_sketch(world);
    pick::right_click(world, Target::At(at));
    expect::text_shown(world, &["Break Link", "Replace Reference"]);
}

/// The place on the line that is farthest from all points of the open sketch: a click near a point
/// takes the point.
fn free_place(world: &BddWorld, line: &SketchEntityInfo) -> Place {
    let rows = ops::active_sketch_entities(world);
    let points: Vec<Place> = rows
        .iter()
        .flat_map(|row| row.points.iter().flatten().flatten())
        .map(|at| [at[0], at[1]])
        .collect();
    let [from, to] = ends(line);
    let on_line = LINE_PARTS.map(|part| [0, 1].map(|i| from[i] + part * (to[i] - from[i])));
    let gap = |at: &Place| {
        let gaps = points.iter().map(|point| length([*point, *at]));
        gaps.fold(f64::MAX, f64::min)
    };
    let best = on_line.into_iter().max_by(|a, b| gap(a).total_cmp(&gap(b)));
    best.expect("a place on the line")
}

fn ends(row: &SketchEntityInfo) -> [Place; 2] {
    let places: Vec<Place> = row
        .points
        .iter()
        .flatten()
        .flatten()
        .map(|at| [at[0], at[1]])
        .collect();
    <[Place; 2]>::try_from(places)
        .unwrap_or_else(|got| panic!("a line: expected 2 ends, got {got:?}"))
}

fn length([from, to]: [Place; 2]) -> f64 {
    (to[0] - from[0]).hypot(to[1] - from[1])
}
