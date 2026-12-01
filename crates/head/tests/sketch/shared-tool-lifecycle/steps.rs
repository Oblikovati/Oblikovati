// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/shared-tool-lifecycle`: repeated placement retention and Escape cancellation.
use super::super::{ApplicationWorld, diagnostics};
use super::arc_center_point::arc_fraction_pixel;
use cucumber::{given, then, when};

const LINE_START: [i32; 2] = [620, 300];
const LINE_END: [i32; 2] = [840, 420];
const RECT_FIRST: [i32; 2] = [820, 520];
const RECT_OPPOSITE: [i32; 2] = [1040, 660];
const CIRCLE_CENTER: [i32; 2] = [860, 520];
const CIRCLE_THROUGH: [i32; 2] = [940, 520];
const ELLIPSE_CENTER: [i32; 2] = [850, 550];
const ELLIPSE_AXIS: [i32; 2] = [1010, 470];
const ELLIPSE_MINOR: [i32; 2] = [880, 610];
const ARC3_START: [i32; 2] = [650, 250];
const ARC3_END: [i32; 2] = [650, 350];
const ARC3_ON: [i32; 2] = [600, 300];
const CARC_CENTER: [i32; 2] = [860, 560];
const CARC_START: [i32; 2] = [960, 560];
const CARC_END: [i32; 2] = [860, 660];
const CLEAR_POINTER: [i32; 2] = [1200, 760];

fn open_sketch1_ready(world: &mut ApplicationWorld, relative_fixture: &str) {
    let source = super::super::scenario_root().join(relative_fixture);
    let file_name = source
        .file_name()
        .unwrap_or_else(|| panic!("fixture path {relative_fixture:?} has no file name"));
    let path = world.scratch_folder().join(file_name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    world.open_fixture(&path);
    if world.state().authoring != oblikovati_gui::GuiAuthoringContext::Sketch {
        world.pump(Vec::new());
        let center = world
            .frame
            .runs
            .iter()
            .find(|run| run.text == "Sketch1" || run.text.starts_with("[DOF"))
            .expect("expected Sketch1 browser row")
            .center();
        let position = diagnostics::pointer_pixels(center);
        world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::Motion {
                position,
                modifiers: Default::default(),
            },
        )]);
        world.double_click(position);
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    world.expect_ready();
    world.remember_sketch_baseline();
}

fn select_rectangle(world: &mut ApplicationWorld) {
    world.click_text("Rectangle");
    world.pump(Vec::new());
}

fn select_circle(world: &mut ApplicationWorld) {
    world.click_text("Circle");
    world.pump(Vec::new());
}

fn select_ellipse(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Circle", "Ellipse");
    world.pump(Vec::new());
}

fn select_three_point_arc(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Center Arc", "Three Point Arc");
    world.pump(Vec::new());
}

fn select_center_arc(world: &mut ApplicationWorld) {
    let center = diagnostics::pointer_pixels(world.run("Center Arc").center());
    world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
        oblikovati_viewport::ViewportInput::Motion {
            position: center,
            modifiers: Default::default(),
        },
    )]);
    world.click(center);
    world.pump(Vec::new());
    if !world.status_shows("Select center") {
        world.click(center);
        world.pump(Vec::new());
    }
    world.expect_status("Select center");
}

fn select_tangent_arc(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Center Arc", "Tangent Arc");
    world.pump(Vec::new());
}

fn expect_rectangle_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 4, "rectangle sides");
    let corners = [
        RECT_FIRST,
        [RECT_OPPOSITE[0], RECT_FIRST[1]],
        RECT_OPPOSITE,
        [RECT_FIRST[0], RECT_OPPOSITE[1]],
    ];
    for index in 0..corners.len() {
        world.expect_segment_drawn(corners[index], corners[(index + 1) % corners.len()]);
    }
}

fn expect_circle_visible(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1, "circle count");
    let circle = geometry.circles()[0];
    let center = geometry.point(circle.center).unwrap().position;
    let edge = world.sketch_pixel_of([center[0] + circle.radius, center[1]]);
    world.expect_segment_drawn(edge, edge);
}

fn expect_ellipse_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 1, "ellipse count");
    world.expect_segment_drawn(ELLIPSE_AXIS, ELLIPSE_AXIS);
}

fn expect_arc_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().arcs().len(), 1, "arc count");
    let mid = arc_fraction_pixel(world, 0.5);
    world.expect_segment_drawn(mid, mid);
}

#[given(
    "a writable copy of `fixtures/cad/sketch-line/empty-xy.opd` is open with Sketch1 being edited and Ready"
)]
fn open_line_empty_xy(world: &mut ApplicationWorld) {
    open_sketch1_ready(world, "fixtures/cad/sketch-line/empty-xy.opd");
}

#[given(
    "a writable copy of `fixtures/cad/ellipse/empty-yz.opd` is open with Sketch1 being edited and Ready"
)]
fn open_ellipse_empty_yz(world: &mut ApplicationWorld) {
    open_sketch1_ready(world, "fixtures/cad/ellipse/empty-yz.opd");
}

#[given(
    "a writable copy of `fixtures/cad/arc-tangent/line-start.opd` is open with Sketch1 being edited and Ready"
)]
fn open_tangent_arc_line_start(world: &mut ApplicationWorld) {
    open_sketch1_ready(world, "fixtures/cad/arc-tangent/line-start.opd");
}

#[when("the user starts Line and clicks a start point and a distinct endpoint")]
fn start_and_place_line(world: &mut ApplicationWorld) {
    world.select_line_tool();
    world.sketch_click(LINE_START);
    world.sketch_click(LINE_END);
    world.hover(CLEAR_POINTER);
    world.pump(Vec::new());
}

#[when("the user starts Two Point Rectangle and clicks two diagonally opposite corners")]
fn start_and_place_rectangle(world: &mut ApplicationWorld) {
    select_rectangle(world);
    world.sketch_click(RECT_FIRST);
    world.sketch_click(RECT_OPPOSITE);
    world.hover(CLEAR_POINTER);
    world.pump(Vec::new());
}

#[when(
    "the user starts Center Point Circle and clicks a center and a distinct circumference point"
)]
fn start_and_place_circle(world: &mut ApplicationWorld) {
    select_circle(world);
    world.sketch_click(CIRCLE_CENTER);
    world.sketch_click(CIRCLE_THROUGH);
    world.hover(CLEAR_POINTER);
    world.pump(Vec::new());
}

#[when("the user starts Ellipse and chooses a center, first-axis point and point on the ellipse")]
fn start_and_place_ellipse(world: &mut ApplicationWorld) {
    select_ellipse(world);
    world.sketch_click(ELLIPSE_CENTER);
    world.sketch_click(ELLIPSE_AXIS);
    world.sketch_click(ELLIPSE_MINOR);
    world.hover(CLEAR_POINTER);
    world.pump(Vec::new());
}

#[when(
    "the user starts Three Point Arc and chooses a start, end and noncollinear point on the arc"
)]
fn start_and_place_three_point_arc(world: &mut ApplicationWorld) {
    select_three_point_arc(world);
    for point in [ARC3_START, ARC3_END, ARC3_ON] {
        world.hover(point);
        world.sketch_click(point);
    }
    world.hover(CLEAR_POINTER);
    world.pump(Vec::new());
}

#[when("the user starts Center Point Arc and chooses a center, start point and end direction")]
fn start_and_place_center_point_arc(world: &mut ApplicationWorld) {
    select_center_arc(world);
    world.sketch_click(CARC_CENTER);
    world.sketch_click(CARC_START);
    world.sketch_click(CARC_END);
    world.hover(CLEAR_POINTER);
    world.pump(Vec::new());
}

#[then("the accepted straight segment is visible")]
fn accepted_segment_is_visible(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1, "segment count");
    world.expect_segment_drawn(LINE_START, LINE_END);
}

#[then("the accepted rectangle is visible")]
fn accepted_rectangle_is_visible(world: &mut ApplicationWorld) {
    expect_rectangle_visible(world);
}

#[then("the accepted rectangle remains visible")]
fn accepted_rectangle_remains_visible(world: &mut ApplicationWorld) {
    world.expect_ready();
    expect_rectangle_visible(world);
}

#[then("the accepted circle is visible")]
fn accepted_circle_is_visible(world: &mut ApplicationWorld) {
    expect_circle_visible(world);
}

#[then("the accepted circle remains visible")]
fn accepted_circle_remains_visible(world: &mut ApplicationWorld) {
    world.expect_ready();
    expect_circle_visible(world);
}

#[then("the accepted ellipse is visible")]
fn accepted_ellipse_is_visible(world: &mut ApplicationWorld) {
    expect_ellipse_visible(world);
}

#[then("the accepted ellipse remains visible")]
fn accepted_ellipse_remains_visible(world: &mut ApplicationWorld) {
    world.expect_ready();
    expect_ellipse_visible(world);
}

#[then("the accepted arc is visible")]
fn accepted_arc_is_visible(world: &mut ApplicationWorld) {
    expect_arc_visible(world);
}

#[then("the accepted arc remains visible")]
fn accepted_arc_remains_visible(world: &mut ApplicationWorld) {
    world.expect_ready();
    expect_arc_visible(world);
}

#[then("the command requests the next connected endpoint")]
fn requests_next_connected_endpoint(world: &mut ApplicationWorld) {
    world.expect_status("Select end of line");
}

#[then("the command requests the first corner of another rectangle")]
fn requests_first_corner_of_another_rectangle(world: &mut ApplicationWorld) {
    world.expect_status("Select first corner");
}

#[then("the command requests the center of another circle")]
fn requests_center_of_another_circle(world: &mut ApplicationWorld) {
    world.expect_status("Select center of circle");
}

#[then("the command requests the center of another ellipse")]
fn requests_center_of_another_ellipse(world: &mut ApplicationWorld) {
    world.expect_status("Select center");
}

#[then("the command requests the start of another arc")]
fn requests_start_of_another_arc(world: &mut ApplicationWorld) {
    world.expect_status("Select start of arc");
}

#[then("the command requests the center of another arc")]
fn requests_center_of_another_arc(world: &mut ApplicationWorld) {
    world.expect_status("Select center");
}

#[when("the user starts Line and chooses a start point")]
fn start_line_first_input(world: &mut ApplicationWorld) {
    world.select_line_tool();
    world.sketch_click(LINE_START);
    world.expect_status("Select end of line");
}

#[when("the user starts Two Point Rectangle and chooses a first corner")]
fn start_rectangle_first_input(world: &mut ApplicationWorld) {
    select_rectangle(world);
    world.sketch_click(RECT_FIRST);
    world.expect_status("Select opposite corner");
}

#[when("the user starts Center Point Circle and chooses a center")]
fn start_circle_first_input(world: &mut ApplicationWorld) {
    select_circle(world);
    world.sketch_click(CIRCLE_CENTER);
    world.expect_status("Select point on circle");
}

#[when("the user starts Ellipse and chooses a center")]
fn start_ellipse_first_input(world: &mut ApplicationWorld) {
    select_ellipse(world);
    world.sketch_click(ELLIPSE_CENTER);
    world.expect_status("Select first axis point");
}

#[when("the user starts Three Point Arc and chooses a start point")]
fn start_three_point_arc_first_input(world: &mut ApplicationWorld) {
    select_three_point_arc(world);
    world.sketch_click(ARC3_START);
    world.expect_status("Select end of arc");
}

#[when("the user starts Center Point Arc and chooses a center")]
fn start_center_point_arc_first_input(world: &mut ApplicationWorld) {
    select_center_arc(world);
    world.sketch_click(CARC_CENTER);
    world.expect_status("Select start point");
}

#[when("the user starts Tangent Arc and selects the existing line endpoint")]
fn start_tangent_arc_first_input(world: &mut ApplicationWorld) {
    select_tangent_arc(world);
    let geometry = world.edited_geometry();
    let line = geometry
        .lines()
        .first()
        .copied()
        .expect("expected existing source line");
    let endpoint = geometry.point(line.endpoints[0]).unwrap().position;
    let pixel = world.sketch_pixel_of(endpoint);
    world.sketch_click(pixel);
    world.expect_status("Select end point");
}

#[when("the user presses Escape before completing the entity")]
fn escape_before_completing_entity(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then("the sketch returns to Ready without a new segment")]
fn ready_without_segment(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().lines().len(), 0, "lines");
}

#[then("the sketch returns to Ready without a new rectangle")]
fn ready_without_rectangle(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().lines().len(), 0, "lines");
}

#[then("the sketch returns to Ready without a new circle")]
fn ready_without_circle(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().circles().len(), 0, "circles");
}

#[then("the sketch returns to Ready without a new ellipse")]
fn ready_without_ellipse(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().ellipses().len(), 0, "ellipses");
}
