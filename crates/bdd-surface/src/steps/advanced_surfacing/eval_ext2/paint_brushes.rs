// SPDX-License-Identifier: GPL-2.0-only
//! Paint and brush tool steps (#4304). A stroke goes over the middle of the canvas, in a view from
//! the top, and the check reads the pixels of the exported canvas.

use super::canvas_picture::{make_canvas, read_canvas};
use crate::steps::advanced_surfacing::{
    audit::{
        drawn_panels::{look_down_at, pixel_of},
        notes::{recall, remember},
    },
    eval::blackbox::ensure_part_doc,
    geometry_probe::Point3,
    nav_pick::view_pick::drag_places,
    shared::start_named_tool,
    tool_windows::fill_field,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use std::time::Duration;

const AIR_BRUSH: &str = "Sketch Air Brush";
const BRUSH: &str = "Sketch Brush";
const HARD_ERASER: &str = "Sketch Hard Eraser";
const SOFT_ERASER: &str = "Sketch Soft Eraser";
const PEN: &str = "Sketch Pen";
pub(super) const PENCIL: &str = "Sketch Pencil";
/// Ends in cm of a stroke along the canvas.
const STROKE: [Point3; 2] = [[-3.0, 0.0, 0.0], [3.0, 0.0, 0.0]];
/// Ends in cm of a stroke that goes across `STROKE`.
const CROSSING: [Point3; 2] = [[0.0, -2.0, 0.0], [0.0, 2.0, 0.0]];
/// Ends in cm of a stroke that is neither horizontal nor vertical.
pub(super) const DIAGONAL: [Point3; 2] = [[-2.0, -1.5, 0.0], [2.0, 1.5, 0.0]];
/// A drag has one motion for each 5 ms.
const TWO_SECONDS: usize = 400;

/// Start `tool`, and draw a stroke with the left button.
///
/// # Example
/// `stroke_with(world, PENCIL, [[-3.0, 0.0, 0.0], [3.0, 0.0, 0.0]]);`
fn stroke_with(world: &mut BddWorld, tool: &str, [from, to]: [Point3; 2]) {
    start_named_tool(world, tool);
    look_down_at(world, [0.0; 3]);
    drag_places(world, from, to);
}

/// The input of the test can drag with the left button only.
///
/// # Example
/// `drag_with_button(world, "middle");`
pub(super) fn drag_with_button(world: &BddWorld, button: &str) {
    let [from, to] = DIAGONAL.map(|at| pixel_of(world, at));
    panic!("drag from {from:?} to {to:?}: input_platform.rs has no drag with the {button} button");
}

/// Press the left button at `at` for `motions` times 5 ms.
fn hold_at(world: &mut BddWorld, at: Point3, motions: usize) {
    let place = pixel_of(world, at);
    let held = world.drag_between(place, place, motions);
    held.unwrap_or_else(|e| panic!("hold the pointer at {at:?} cm: {e}"));
    std::thread::sleep(Duration::from_millis(500));
}

#[given(
    regex = r#"^(?:an active sketch canvas(?: and a mouse| over a side view)?|an active canvas(?: layer)?)$"#
)]
fn given_active_sketch_canvas(world: &mut BddWorld) {
    make_canvas(world);
}

#[given("an active canvas and the Air Brush")]
fn given_canvas_and_air_brush(world: &mut BddWorld) {
    make_canvas(world);
    start_named_tool(world, AIR_BRUSH);
}

#[given("an active canvas and the Pen")]
fn given_canvas_and_pen(world: &mut BddWorld) {
    make_canvas(world);
    start_named_tool(world, PEN);
}

#[given("an active sketch canvas and a blue brush colour")]
fn given_canvas_blue_brush(world: &mut BddWorld) {
    make_canvas(world);
    start_named_tool(world, PEN);
    fill_field(world, "Colour", "0 0 255");
}

#[given(regex = r#"^a painted stroke on (?:the active|a transparent) canvas layer$"#)]
fn given_painted_stroke_on_canvas(world: &mut BddWorld) {
    make_canvas(world);
    stroke_with(world, PEN, STROKE);
    remember_middle(world);
}

/// Keep the ends of the stroke in pixels, and the alpha at its middle.
fn remember_middle(world: &mut BddWorld) {
    let picture = read_canvas(world);
    let [left, _, right, _] = picture.bounds();
    let alpha = picture.strongest(middle_of(left, right));
    remember(world, "stroke", &[left as f64, right as f64, alpha.into()]);
}

/// The columns at the middle of a stroke, narrower than each eraser.
fn middle_of(left: usize, right: usize) -> std::ops::Range<usize> {
    let middle = (left + right) / 2;
    middle..middle + 2
}

#[given("the scene has no sketch canvas")]
fn given_no_sketch_canvas(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("a fully transparent area of the active layer")]
fn given_transparent_area(world: &mut BddWorld) {
    make_canvas(world);
}

#[when("I spray the same area three times")]
fn when_spray_three_times(world: &mut BddWorld) {
    let mut alpha = Vec::new();
    for _ in 0..3 {
        stroke_with(world, AIR_BRUSH, STROKE);
        let picture = read_canvas(world);
        let [left, _, right, _] = picture.bounds();
        alpha.push(picture.strongest(middle_of(left, right)).into());
    }
    remember(world, "passes", &alpha);
}

#[when("I hold the pointer still for 2 seconds")]
fn when_hold_airbrush_still(world: &mut BddWorld) {
    look_down_at(world, [0.0; 3]);
    hold_at(world, STROKE[0], 1);
    hold_at(world, STROKE[1], TWO_SECONDS);
}

#[then("the area darkens with each pass and has soft edges")]
fn then_airbrush_darkens_soft(world: &mut BddWorld) {
    let passes = recall(world, "passes");
    let is_darker = passes.windows(2).all(|pair| pair[1] > pair[0]);
    assert!(is_darker, "alpha after each pass: {passes:?}");
    let picture = read_canvas(world);
    let [left, _, right, _] = picture.bounds();
    let [solid, soft] = picture.across((left + right) / 2);
    assert!(
        soft > solid,
        "expected more soft pixels than the {solid} solid ones, got {soft}"
    );
}

/// The first spot, at the left, had one touch, and the second one had 2 seconds.
#[then("the paint at that point becomes darker over time")]
fn then_paint_darkens_over_time(world: &mut BddWorld) {
    let picture = read_canvas(world);
    let [left, _, right, _] = picture.bounds();
    let middle = (left + right) / 2;
    let [touched, held] = [left..middle, middle..right + 1].map(|side| picture.strongest(side));
    assert!(
        held > touched,
        "expected more paint than the alpha {touched} of a touch, got {held}"
    );
}

#[when(regex = r#"^I paint(?: a stroke)? with the brush at [Rr]adius (\d+)$"#)]
fn when_paint_brush_radius(world: &mut BddWorld, radius: usize) {
    start_named_tool(world, BRUSH);
    fill_field(world, "Radius", &radius.to_string());
    look_down_at(world, [0.0; 3]);
    drag_places(world, STROKE[0], STROKE[1]);
}

/// Opaque pixels and other painted pixels across the middle of the stroke.
fn stroke_section(world: &mut BddWorld) -> [usize; 2] {
    let picture = read_canvas(world);
    let [left, _, right, _] = picture.bounds();
    picture.across((left + right) / 2)
}

#[then("a solid stroke about 16 pixels wide is painted")]
fn then_solid_stroke_16px(world: &mut BddWorld) {
    let [solid, soft] = stroke_section(world);
    assert!(
        solid >= 14 && (15..=17).contains(&(solid + soft / 2)),
        "expected a solid stroke of 16 pixels, got {solid} solid and {soft} soft pixels"
    );
}

/// The stroke is symmetric about its path, thus each side can have one soft pixel.
#[then("the stroke is 16 canvas pixels wide with a 1 pixel antialiased edge")]
fn then_stroke_16px_antialiased(world: &mut BddWorld) {
    let [solid, soft] = stroke_section(world);
    assert!(
        (1..=2).contains(&soft) && (15..=16).contains(&solid),
        "expected 16 pixels with 1 soft pixel at each edge, got {solid} solid and {soft} soft"
    );
}

#[when(
    regex = r#"^I (?:pass the hard eraser over part of it|erase over it with the hard eraser)$"#
)]
fn when_hard_eraser_pass(world: &mut BddWorld) {
    stroke_with(world, HARD_ERASER, CROSSING);
}

/// Alpha at the start and at the middle of the stroke, now, and at its middle before the eraser.
fn stroke_alpha(world: &mut BddWorld) -> [f64; 3] {
    let note = recall(world, "stroke");
    let [left, right] = [note[0] as usize, note[1] as usize];
    let picture = read_canvas(world);
    let start = picture.strongest(left..left + 4);
    let middle = picture.strongest(middle_of(left, right));
    [start.into(), middle.into(), note[2]]
}

#[then("that part of the stroke is completely removed")]
#[then("the erased pixels become transparent rather than a background colour")]
fn then_hard_erased_removed(world: &mut BddWorld) {
    let [start, middle, _] = stroke_alpha(world);
    assert!(
        middle == 0.0 && start > 0.0,
        "expected no paint in the erased part only, got the alpha {middle} there and {start} at the start"
    );
}

#[when(regex = r#"^I pass the soft eraser over it(?: once)?$"#)]
fn when_soft_eraser_pass(world: &mut BddWorld) {
    stroke_with(world, SOFT_ERASER, CROSSING);
}

#[then("the stroke is partially faded rather than fully removed")]
fn then_stroke_partially_faded(world: &mut BddWorld) {
    let [_, middle, before] = stroke_alpha(world);
    assert!(
        middle > 0.0 && middle < before,
        "expected an alpha between 0 and {before}, got {middle}"
    );
}

#[then("the alpha there remains 0")]
fn then_alpha_remains_zero(world: &mut BddWorld) {
    let alpha = read_canvas(world).strongest(0..usize::MAX);
    assert_eq!(alpha, 0, "highest alpha of the canvas");
}

#[when("I drag a stroke with the pen")]
fn when_drag_pen_stroke(world: &mut BddWorld) {
    look_down_at(world, [0.0; 3]);
    drag_places(world, STROKE[0], STROKE[1]);
}

#[when("I RMB-drag diagonally")]
fn when_rmb_drag(world: &mut BddWorld) {
    look_down_at(world, [0.0; 3]);
    drag_with_button(world, "right");
}

#[when("I MMB-drag diagonally")]
fn when_mmb_drag(world: &mut BddWorld) {
    start_named_tool(world, PENCIL);
    look_down_at(world, [0.0; 3]);
    drag_with_button(world, "middle");
}

#[when("I drag with the left button using the pencil")]
fn when_pencil_left_drag(world: &mut BddWorld) {
    stroke_with(world, PENCIL, DIAGONAL);
}

#[then("a solid blue hard-edged stroke is painted")]
fn then_blue_pen_stroke(world: &mut BddWorld) {
    let picture = read_canvas(world);
    let [red, green, blue] = picture.ink();
    assert!(
        blue > 250.0 && red < 5.0 && green < 5.0,
        "expected blue ink, got {red} {green} {blue}"
    );
    let [solid, soft] = stroke_section(world);
    assert!(
        solid > 0 && soft <= 2,
        "expected hard edges, got {solid} solid and {soft} soft pixels"
    );
}

/// Width and height in pixels of all the paint.
fn painted_size(world: &mut BddWorld) -> [usize; 2] {
    let [left, top, right, bottom] = read_canvas(world).bounds();
    [right - left + 1, bottom - top + 1]
}

#[then("a vertical line along the canvas V axis is drawn")]
fn then_vertical_line(world: &mut BddWorld) {
    let [width, height] = painted_size(world);
    assert!(
        height > 4 * width,
        "expected a vertical line, got {width} x {height} pixels"
    );
}

#[then("a horizontal line along the canvas U axis is drawn")]
fn then_horizontal_line(world: &mut BddWorld) {
    let [width, height] = painted_size(world);
    assert!(
        width > 4 * height,
        "expected a horizontal line, got {width} x {height} pixels"
    );
}

#[then("a thin grey freehand stroke is painted on the active canvas layer")]
fn then_pencil_stroke(world: &mut BddWorld) {
    let [solid, soft] = stroke_section(world);
    assert!(
        (1..=4).contains(&(solid + soft)),
        "expected a thin stroke, got {solid} solid and {soft} soft pixels across it"
    );
    let ink = read_canvas(world).ink();
    let is_grey = ink.iter().all(|part| (part - ink[0]).abs() < 8.0);
    assert!(
        is_grey && ink[0] < 200.0,
        "expected grey paint, got {ink:?}"
    );
}

/// The drag with the middle button comes first, and its line is horizontal. Both lines have the
/// size of the diagonal drag in one direction, thus the paint is wide and high.
#[then("a horizontal stroke and then a vertical stroke are painted")]
fn then_horizontal_then_vertical(world: &mut BddWorld) {
    let first = recall(world, "first-stroke");
    assert!(
        first[0] > 4.0 * first[1],
        "expected a horizontal first line, got {first:?} pixels"
    );
    let [_, height] = painted_size(world);
    assert!(
        height as f64 > 4.0 * first[1],
        "expected a vertical second line, got a height of {height} pixels"
    );
}

/// Draw with the middle button, keep the size of the paint, and draw with the right button.
///
/// # Example
/// `draw_constrained_pencil(world);`
pub(super) fn draw_constrained_pencil(world: &mut BddWorld) {
    start_named_tool(world, PENCIL);
    look_down_at(world, [0.0; 3]);
    drag_with_button(world, "middle");
    let first = painted_size(world).map(|side| side as f64);
    remember(world, "first-stroke", &first);
    drag_with_button(world, "right");
}
