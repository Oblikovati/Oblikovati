// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/circle-tangent`: three-line tangent circles, cancellation, history, and measurement.
use super::super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportPhysicalKey};

#[path = "diameter.rs"]
mod diameter;

#[derive(Clone, Copy)]
pub(super) struct RectEdges {
    pub top: SketchEntityId,
    pub bottom: SketchEntityId,
    pub left: SketchEntityId,
    pub right: SketchEntityId,
}

fn copy_fixture(world: &mut ApplicationWorld, name: &str) -> std::path::PathBuf {
    let source = super::super::scenario_root()
        .join("fixtures/cad/circle-tangent")
        .join(name);
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    path
}

fn open_fixture_and_edit_sketch1(world: &mut ApplicationWorld, name: &str) {
    let path = copy_fixture(world, name);
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&path, true)
        .unwrap_or_else(|error| panic!("open {path:?}: {error}"));
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
    let center = world.run_in_window("Model", "Sketch1").center();
    let position = diagnostics::pointer_pixels(center);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.double_click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
    fit_view(world);
    world.remember_sketch_baseline();
}

pub(super) fn fit_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.2 })
        .unwrap();
    world.pump(Vec::new());
}

pub(super) fn click_paired(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = Default::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
}

pub(super) fn rect_edges(geometry: &Sketch2D) -> RectEdges {
    let mut horizontals: Vec<(f64, SketchEntityId)> = Vec::new();
    let mut verticals: Vec<(f64, SketchEntityId)> = Vec::new();
    for line in geometry.lines() {
        let a = geometry.point(line.endpoints[0]).unwrap().position;
        let b = geometry.point(line.endpoints[1]).unwrap().position;
        if (a[1] - b[1]).abs() <= (a[0] - b[0]).abs() {
            horizontals.push(((a[1] + b[1]) * 0.5, line.id));
        } else {
            verticals.push(((a[0] + b[0]) * 0.5, line.id));
        }
    }
    horizontals.sort_by(|l, r| l.0.total_cmp(&r.0));
    verticals.sort_by(|l, r| l.0.total_cmp(&r.0));
    assert!(
        horizontals.len() >= 2 && verticals.len() >= 2,
        "expected rectangle edges: h={horizontals:?} v={verticals:?}"
    );
    RectEdges {
        bottom: horizontals[0].1,
        top: horizontals[horizontals.len() - 1].1,
        left: verticals[0].1,
        right: verticals[verticals.len() - 1].1,
    }
}

pub(super) fn line_midpoint(geometry: &Sketch2D, id: SketchEntityId) -> [f64; 2] {
    let line = geometry.line(id).unwrap();
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

fn click_line_midpoint(world: &mut ApplicationWorld, id: SketchEntityId) {
    let mid = line_midpoint(&world.edited_geometry(), id);
    let px = world.sketch_pixel_of(mid);
    click_paired(world, px);
}

fn select_tangent_circle(world: &mut ApplicationWorld) {
    let caption = world.run("Circle").clone();
    let arrow = if caption.text.ends_with('▼') {
        diagnostics::pointer_pixels([caption.maximum[0] - 2., caption.center()[1]])
    } else {
        let center = world
            .frame
            .runs
            .iter()
            .find(|r| {
                r.text == "▼"
                    && r.minimum[0] > caption.maximum[0]
                    && (r.center()[1] - caption.center()[1]).abs() < 4.
            })
            .expect("expected Circle dropdown arrow")
            .center();
        diagnostics::pointer_pixels(center)
    };
    click_paired(world, arrow);
    let choice = diagnostics::pointer_pixels(world.run("Tangent Circle").center());
    click_paired(world, choice);
    world.expect_status("Select first line");
}

pub(super) fn circle_circumference_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let circle = geometry
        .circles()
        .last()
        .copied()
        .expect("expected a circle");
    let center = geometry.point(circle.center).unwrap().position;
    let offset = circle.radius * std::f64::consts::FRAC_1_SQRT_2;
    world.sketch_pixel_of([center[0] + offset, center[1] - offset])
}

pub(super) fn tangent_mark_count(world: &mut ApplicationWorld) -> usize {
    world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .filter(|mark| mark.text == "T")
        .count()
}

fn assert_circle_inside_rectangle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1, "expected one tangent circle");
    let circle = geometry.circles()[0];
    let center = geometry.point(circle.center).unwrap().position;
    let edges = rect_edges(&geometry);
    let top_y = line_midpoint(&geometry, edges.top)[1];
    let bottom_y = line_midpoint(&geometry, edges.bottom)[1];
    let left_x = line_midpoint(&geometry, edges.left)[0];
    let right_x = line_midpoint(&geometry, edges.right)[0];
    assert!(
        center[0] > left_x && center[0] < right_x && center[1] > bottom_y && center[1] < top_y,
        "circle center {center:?} outside [{left_x}..{right_x}, {bottom_y}..{top_y}]"
    );
    let at = circle_circumference_pixel(world);
    world.expect_segment_drawn(at, at);
}

// Shared fixture givens
#[given(
    regex = r"^a copy of `fixtures/cad/circle-tangent/(square-supports|ellipse-dimensioned|measured-rectangle-candidate|bounded-supports-candidate|three-tangent-aligned|three-tangent-aligned-diameter10)\.opd` is open with Sketch1 being edited( and Ready)?$"
)]
fn open_circle_tangent_fixture(world: &mut ApplicationWorld, fixture: String, _ready: String) {
    open_fixture_and_edit_sketch1(world, &format!("{fixture}.opd"));
}

// Scenario 01
#[given("its top, left and right support lines are distinct")]
fn distinct_support_lines(world: &mut ApplicationWorld) {
    let edges = rect_edges(&world.edited_geometry());
    assert_ne!(edges.top, edges.left);
    assert_ne!(edges.top, edges.right);
    assert_ne!(edges.left, edges.right);
}

#[when("the user select Tangent Circle and select the top, left and right supports in order")]
fn select_top_left_right(world: &mut ApplicationWorld) {
    select_tangent_circle(world);
    let edges = rect_edges(&world.edited_geometry());
    click_line_midpoint(world, edges.top);
    click_line_midpoint(world, edges.left);
    click_line_midpoint(world, edges.right);
}

#[then("a circle is created inside the support profile")]
#[then("a circle appears inside the square")]
fn circle_inside_profile(world: &mut ApplicationWorld) {
    assert_circle_inside_rectangle(world);
}

#[then("the first-line prompt returns with three tangent glyphs visible")]
fn first_line_with_three_glyphs(world: &mut ApplicationWorld) {
    world.expect_status("Select first line");
    assert_eq!(tangent_mark_count(world), 3, "expected 3 tangent glyphs");
    world.expect_annotation("T");
}

// Scenarios 06 & 07
#[when("the user choose Circle Tangent from its dropdown")]
#[when("the user restart Tangent Circle")]
#[when("Tangent Circle is selected from the Circle dropdown")]
#[when("the user choose Tangent Circle from the Circle dropdown")]
fn choose_tangent_circle_dropdown(world: &mut ApplicationWorld) {
    select_tangent_circle(world);
}

#[when("the user select the square top edge")]
#[when("the user select the rectangle top edge")]
fn select_top_edge(world: &mut ApplicationWorld) {
    let edges = rect_edges(&world.edited_geometry());
    click_line_midpoint(world, edges.top);
}

#[when("the user select the square left edge")]
#[when("the user select the rectangle left edge")]
fn select_left_edge(world: &mut ApplicationWorld) {
    let edges = rect_edges(&world.edited_geometry());
    click_line_midpoint(world, edges.left);
}

#[when("the user select the rectangle bottom edge")]
fn select_bottom_edge(world: &mut ApplicationWorld) {
    let edges = rect_edges(&world.edited_geometry());
    click_line_midpoint(world, edges.bottom);
}

#[then("the prompt requests the first line")]
#[then("Select first line is requested again")]
fn prompt_first_line(world: &mut ApplicationWorld) {
    world.expect_status("Select first line");
}

#[then("the prompt requests the second line")]
fn prompt_second_line(world: &mut ApplicationWorld) {
    world.expect_status("Select second line");
}

#[then("the prompt requests the third line to create a circle")]
#[then("the prompt requests the third line")]
fn prompt_third_line(world: &mut ApplicationWorld) {
    world.expect_status("Select third line");
}

// Scenario 08
#[when("the user invoke Tangent Circle and select its top edge")]
fn invoke_and_select_top(world: &mut ApplicationWorld) {
    select_tangent_circle(world);
    select_top_edge(world);
}

#[when("the user click that same edge again")]
fn click_same_top_again(world: &mut ApplicationWorld) {
    select_top_edge(world);
}

#[then("Select second line remains active without an error dialog")]
fn second_line_without_error(world: &mut ApplicationWorld) {
    world.expect_status("Select second line");
    world.expect_no_text("Warning");
    assert_eq!(world.edited_geometry().circles().len(), 0, "no circle yet");
}

#[when("the user select the distinct left edge and then the right edge")]
fn select_left_then_right(world: &mut ApplicationWorld) {
    let edges = rect_edges(&world.edited_geometry());
    click_line_midpoint(world, edges.left);
    click_line_midpoint(world, edges.right);
}

#[then("three tangent glyphs appear")]
fn three_tangent_glyphs(world: &mut ApplicationWorld) {
    assert_eq!(tangent_mark_count(world), 3, "expected 3 tangent glyphs");
    world.expect_annotation("T");
}

#[then("the circle remains visible")]
fn circle_remains_visible(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_circle_inside_rectangle(world);
}

// Scenario 09
#[given(
    "the user creates a tangent circle by selecting its top, left and right edges in that order in this session"
)]
fn create_square_tangent_circle(world: &mut ApplicationWorld) {
    select_top_left_right(world);
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    assert_eq!(world.edited_geometry().circles().len(), 1);
}

#[then("the circle disappears and its support square remains")]
fn circle_disappears_square_remains(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 0, "circle removed by undo");
    assert_eq!(geometry.lines().len(), 4, "support square remains");
}

#[when("the user open Measure and select the circle")]
fn open_measure_select_circle(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    let at = circle_circumference_pixel(world);
    click_paired(world, at);
}

#[then("its displayed diameter is 11.862 mm and radius is 5.931 mm")]
fn square_circle_diameter_radius(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 11.862 mm");
    world.expect_measure("Radius 5.931 mm");
}

#[then("its center is X 0.000 mm, Y -28.770 mm, Z -36.120 mm")]
fn square_circle_center(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y -28.770 Z -36.120 mm");
}

// Scenario 10
#[given("the ellipse has annotations 8 and 4")]
fn ellipse_has_annotations(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
    world.expect_annotation("8");
    world.expect_annotation("4");
}

#[when("the ellipse bottom curve is clicked")]
fn click_ellipse_bottom(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let ellipse = geometry.ellipses()[0];
    let center = geometry.point(ellipse.center()).unwrap().position;
    let bottom = [center[0], center[1] - ellipse.radii()[1]];
    let px = world.sketch_pixel_of(bottom);
    click_paired(world, px);
}

#[then("Select first line remains active without an error dialog or new circle")]
fn first_line_remains_active(world: &mut ApplicationWorld) {
    world.expect_status("Select first line");
    world.expect_no_text("Warning");
    assert_eq!(world.edited_geometry().circles().len(), 0);
}

#[then("Ready appears with the ellipse retained")]
fn ready_with_ellipse_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().ellipses().len(), 1);
    assert_eq!(world.edited_geometry().circles().len(), 0);
}

// Scenario 11
#[given("the sketch contains a rectangle and a separate ellipse")]
fn sketch_has_rectangle_and_ellipse(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4, "rectangle");
    assert_eq!(geometry.ellipses().len(), 1, "ellipse");
}

#[then("a circle commits on the third selection and the first-line prompt returns")]
fn circle_commits_first_line_returns(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 1);
    world.expect_status("Select first line");
}

#[when("Escape exits repetition and Measure selects the circle curve")]
fn escape_and_measure_circle(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
    open_measure_select_circle(world);
}

#[then("diameter is 8.509 mm and radius is 4.255 mm")]
fn measured_rect_diameter_radius(world: &mut ApplicationWorld) {
    world.expect_measure("Diameter 8.509 mm");
    world.expect_measure("Radius 4.255 mm");
}

#[then("global center is 0.000, 2.786, 36.797 mm")]
fn measured_rect_center(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 2.786 Z 36.797 mm");
}

#[then("the circle and its supports remain visible")]
fn circle_and_supports_visible(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.circles().len(), 1);
    assert_eq!(geometry.lines().len(), 4);
    let at = circle_circumference_pixel(world);
    world.expect_segment_drawn(at, at);
}
