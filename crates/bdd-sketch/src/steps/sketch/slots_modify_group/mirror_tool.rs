// SPDX-License-Identifier: GPL-2.0-only
//! The Mirror command in the live window (#4430). The last selected line is the mirror line,
//! because the panel has one list for all its objects.

use super::common;
use crate::{
    steps::{
        expect,
        sketch::{
            dimensions_group::{annotation, line_tool, round_tool},
            measure_tool,
            pick::{self, Target},
            relation_checks, trace,
        },
    },
    world::BddWorld,
};

const TITLE: &str = "Mirror";
/// The numbers of the source line and of the mirror edge in the fixture with separate sources.
const SOURCE: usize = 0;
const EDGE: usize = 1;

/// Start Mirror and wait for its panel.
///
/// # Example
/// `mirror_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    common::invoke_tool(world, "Sketch.Mirror");
    expect::panel_open(world, &[TITLE], true);
}

/// Start Mirror and click `targets` in this order. The last one is the mirror line.
///
/// # Example
/// `mirror_tool::select(world, &[line_tool::curve(world, 0)])`
pub(super) fn select(world: &mut BddWorld, targets: &[Target]) {
    open(world);
    for target in targets {
        pick::click(world, *target);
    }
}

/// The panel has `count` selected objects.
///
/// # Example
/// `mirror_tool::picks_are(world, 2)`
pub(super) fn picks_are(world: &mut BddWorld, count: usize) {
    expect::text_shown(world, &[&format!("Selection: {count} ")]);
}

/// The open panel has no selected object, and Apply is not available.
///
/// # Example
/// `mirror_tool::is_reset(world)`
pub(super) fn is_reset(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    picks_are(world, 0);
    expect::widget_enabled(world, &["Apply"], false);
}

/// The separate line that a scenario mirrors.
///
/// # Example
/// `pick::click(world, mirror_tool::source(world))`
pub(super) fn source(world: &BddWorld) -> Target {
    line_tool::curve(world, SOURCE)
}

/// The rectangle edge that the scenarios use as the mirror line.
///
/// # Example
/// `pick::click(world, mirror_tool::edge(world))`
pub(super) fn edge(world: &BddWorld) -> Target {
    line_tool::curve(world, EDGE)
}

/// Apply the selected objects and close the panel.
///
/// # Example
/// `mirror_tool::apply_and_close(world)`
pub(super) fn apply_and_close(world: &mut BddWorld) {
    common::click_ui(world, "Apply");
    trace::is_changed(world);
    round_tool::leave(world);
    expect::panel_open(world, &[TITLE], false);
}

/// Mirror the separate line at the rectangle edge.
///
/// # Example
/// `mirror_tool::reflect_source(world)`
pub(super) fn reflect_source(world: &mut BddWorld) {
    let targets = [source(world), edge(world)];
    select(world, &targets);
    apply_and_close(world);
    trace::has_new(world, "line", 1);
}

/// Measure the distance between the middles of the source line and the newest line.
///
/// # Example
/// `mirror_tool::measure_middles(world)`
pub(super) fn measure_middles(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
    let newest = line_count(world) - 1;
    let middles = [newest, SOURCE].map(|number| line_tool::middle(world, number));
    measure_tool::select(world, &middles);
}

/// How many lines the sketch has.
///
/// # Example
/// `mirror_tool::line_count(world)`
pub(super) fn line_count(world: &BddWorld) -> usize {
    let rows = common::active_sketch_entities(world);
    rows.iter().filter(|row| row.kind == "line").count()
}

/// The middle fit point of the spline and the line that crosses it.
///
/// # Example
/// `mirror_tool::select(world, &mirror_tool::spline_and_axis(world))`
pub(super) fn spline_and_axis(world: &BddWorld) -> [Target; 2] {
    let rows = common::active_sketch_entities(world);
    let spline = rows.iter().find(|row| row.kind.contains("spline"));
    let points = spline.map(common::entity_points_cm).unwrap_or_default();
    let [first, second, ..] = points.as_slice() else {
        panic!("spline: expected three fit points, got {points:?}");
    };
    // The three fit points of the fixture are on one straight line.
    let on_curve = [0, 1].map(|axis| (first[axis] + second[axis]) / 2.0);
    [Target::At(on_curve), line_tool::curve(world, 0)]
}

/// Give the source circle a diameter dimension.
///
/// # Example
/// `mirror_tool::add_diameter(world)`
pub(super) fn add_diameter(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    round_tool::place_size(world, Target::CirclePerimeter, "Diameter");
}

/// Both circles have this diameter, in millimeters, and the source shows it as `text`.
///
/// # Example
/// `mirror_tool::circles_are(world, "80", 80.0)`
pub(super) fn circles_are(world: &BddWorld, text: &str, millimeters: f64) {
    annotation::shown(world, &[text]);
    let radii = common::active_sketch_entities(world);
    let radii: Vec<f64> = radii
        .iter()
        .filter(|row| row.kind == "circle")
        .map(|row| row.radius * 20.0)
        .collect();
    let is_equal = |size: &f64| (size - millimeters).abs() < relation_checks::SHOWN_MM;
    assert!(
        radii.len() == 2 && radii.iter().all(is_equal),
        "circles: expected two with the diameter {millimeters} mm, got {radii:?} mm"
    );
}

/// The right end of the circle with the number `number`.
///
/// # Example
/// `mirror_tool::rim(world, 1)`
pub(super) fn rim(world: &BddWorld, number: usize) -> Target {
    let ([x, y], radius) = circle(world, number);
    Target::At([x + radius, y])
}

/// The center of the circle with the number `number`, in centimeters.
///
/// # Example
/// `mirror_tool::center(world, 1)`
pub(super) fn center(world: &BddWorld, number: usize) -> [f64; 2] {
    circle(world, number).0
}

fn circle(world: &BddWorld, number: usize) -> ([f64; 2], f64) {
    let rows = common::active_sketch_entities(world);
    let mut circles = rows.iter().filter(|row| row.kind == "circle");
    let found = circles.nth(number);
    let row = found.unwrap_or_else(|| panic!("circle {number}: expected it, got {rows:?}"));
    (common::entity_points_cm(row)[0], row.radius)
}

/// Drag the object at `from` by `pixels` on the screen.
///
/// # Example
/// `mirror_tool::drag(world, [0.0, 0.0], [40, 20])`
pub(super) fn drag(world: &mut BddWorld, from: [f64; 2], pixels: [i16; 2]) {
    trace::note_start(world);
    let start = pick::pixel_at(world, from);
    let end = [0, 1].map(|axis| start[axis] + pixels[axis]);
    world
        .drag_between(start, end, 10)
        .expect("drag in the view");
}
