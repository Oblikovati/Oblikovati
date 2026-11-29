// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/arc-tangent`: tangent arcs off line and arc endpoints, measurement, and radius edits.
use super::super::{ApplicationWorld, diagnostics};
use super::arc_center_point::arc_fraction_pixel;
use cucumber::{given, then, when};
use oblikovati_model::{
    quantity::Dimension,
    sketch::{SketchArc2D, SketchEntityId},
    units::UnitsOfMeasure,
};
use oblikovati_viewport::ViewportPhysicalKey;

#[path = "major.rs"]
mod major;

fn copy_fixture(world: &mut ApplicationWorld, name: &str) -> std::path::PathBuf {
    let source = super::super::scenario_root()
        .join("fixtures/cad/arc-tangent")
        .join(name);
    let path = world.scratch_folder().join(name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    path
}

fn open_fixture(world: &mut ApplicationWorld, name: &str) {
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
}

fn edit_sketch1(world: &mut ApplicationWorld) {
    use oblikovati_viewport::{ViewportEvent, ViewportInput};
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
    world.remember_sketch_baseline();
}

fn mm_point(x: f64, y: f64) -> [f64; 2] {
    let units = UnitsOfMeasure::default();
    [x, y].map(|value| units.from_preferred(value, Dimension::Length).value)
}

fn select_tangent_arc(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Center Arc", "Tangent Arc");
}

fn click_origin(world: &mut ApplicationWorld) {
    let origin = world.sketch_pixel_of([0., 0.]);
    world.sketch_click(origin);
}

fn newest_arc(world: &mut ApplicationWorld) -> SketchArc2D {
    *world
        .edited_geometry()
        .arcs()
        .last()
        .expect("expected an arc")
}

fn arc_radius_mm(world: &mut ApplicationWorld, arc: SketchArc2D) -> f64 {
    let geometry = world.edited_geometry();
    let center = geometry.point(arc.center).unwrap().position;
    let start = geometry.point(arc.start).unwrap().position;
    (start[0] - center[0]).hypot(start[1] - center[1]) * 10.
}

fn source_arc_right_endpoint(world: &mut ApplicationWorld) -> [f64; 2] {
    let geometry = world.edited_geometry();
    let arc = geometry.arcs()[0];
    let p0 = geometry.point(arc.start).unwrap().position;
    let p1 = geometry.point(arc.end).unwrap().position;
    if p1[0] >= p0[0] { p1 } else { p0 }
}

fn measure_newest_arc(world: &mut ApplicationWorld, fraction: f64) {
    world.key(ViewportPhysicalKey::M, false);
    let at = arc_fraction_pixel(world, fraction);
    world.sketch_click(at);
}

fn close_measure(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
}

fn has_tangent_mark_at(world: &mut ApplicationWorld, expected: [f64; 2]) -> bool {
    world
        .app()
        .owner
        .sketch_constraint_marks()
        .into_iter()
        .any(|mark| {
            mark.text == "T"
                && (mark.at[0] - expected[0]).abs() < 1e-4
                && (mark.at[1] - expected[1]).abs() < 1e-4
        })
}

fn edit_radial_dimension(world: &mut ApplicationWorld, value: &str, accept: bool) {
    world.open_dimension_label("4.386");
    world.type_text(value);
    if accept {
        world.key(ViewportPhysicalKey::Enter, false);
    } else {
        world.escape();
    }
    world.pump(Vec::new());
}

// Shared fixture givens
#[given(
    regex = r"^`fixtures/cad/arc-tangent/(line-start|line-measurement|major-start|major-radius)\.opd` is open$"
)]
fn open_arc_tangent_fixture(world: &mut ApplicationWorld, fixture: String) {
    open_fixture(world, &format!("{fixture}.opd"));
}

#[given("`Sketch1` is being edited with its 10 mm line ending at the origin")]
fn sketch1_with_line_ending_at_origin(world: &mut ApplicationWorld) {
    edit_sketch1(world);
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1, "expected 10 mm source line");
    let end = geometry
        .point(geometry.lines()[0].endpoints[1])
        .unwrap()
        .position;
    assert!(
        end[0].abs() < 1e-6 && end[1].abs() < 1e-6,
        "line end {end:?}"
    );
}

#[given("`Sketch1` is being edited")]
fn sketch1_being_edited(world: &mut ApplicationWorld) {
    edit_sketch1(world);
}

#[given("`Sketch1` contains the measured line-connected tangent arc")]
fn sketch1_measured_line_arc(world: &mut ApplicationWorld) {
    edit_sketch1(world);
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1, "expected source line");
    assert_eq!(geometry.arcs().len(), 1, "expected measured tangent arc");
}

#[given("`Sketch1` contains a lower-right source arc and a free target point")]
fn sketch1_major_start(world: &mut ApplicationWorld) {
    edit_sketch1(world);
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 1, "expected source arc");
    assert!(geometry.points().len() >= 5, "expected free target point");
}

#[given("`Sketch1` contains the joined continuation and its 4.386 mm radius dimension")]
fn sketch1_major_radius(world: &mut ApplicationWorld) {
    edit_sketch1(world);
    let geometry = world.edited_geometry();
    assert_eq!(
        geometry.arcs().len(),
        2,
        "expected source and continuation arcs"
    );
    world.expect_annotation("4.386");
}

// Scenario 01
#[when("the user selects Tangent Arc from the Arc choices")]
fn choose_tangent_arc(world: &mut ApplicationWorld) {
    select_tangent_arc(world);
}

#[when("the user selects the line endpoint at the origin")]
fn pick_origin_endpoint(world: &mut ApplicationWorld) {
    click_origin(world);
}

#[when("the user selects the endpoint at (8.937, 4.595) mm in sketch coordinates")]
fn pick_line_arc_end(world: &mut ApplicationWorld) {
    let pixel = world.sketch_pixel_of(mm_point(8.937, 4.595));
    world.sketch_click(pixel);
}

#[then("a connected arc appears at the shared endpoint")]
fn connected_arc_at_origin(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 1, "expected connected tangent arc");
    let arc = geometry.arcs()[0];
    let start = geometry.point(arc.start).unwrap().position;
    assert!(
        start[0].abs() < 1e-4 && start[1].abs() < 1e-4,
        "start {start:?}"
    );
    let mid = arc_fraction_pixel(world, 0.5);
    world.expect_segment_drawn(mid, mid);
}

#[then("a tangent glyph appears at the shared endpoint")]
fn tangent_glyph_at_origin(world: &mut ApplicationWorld) {
    assert!(
        has_tangent_mark_at(world, [0., 0.]),
        "expected tangent glyph at origin"
    );
    world.expect_annotation("T");
}

// Scenario 02
#[when("the user chooses Tangent Arc and clicks empty canvas away from the line")]
fn tangent_arc_empty_canvas(world: &mut ApplicationWorld) {
    select_tangent_arc(world);
    let empty = world.sketch_pixel_of(mm_point(15., 15.));
    world.sketch_click(empty);
}

#[then("Select start point remains active without a new arc or error dialog")]
fn start_point_remains_active(world: &mut ApplicationWorld) {
    world.expect_status("Select start point");
    world.expect_no_text("Warning");
    assert_eq!(world.edited_geometry().arcs().len(), 0, "expected no arc");
}

#[then("Select end point becomes active")]
fn end_point_becomes_active(world: &mut ApplicationWorld) {
    world.expect_status("Select end point");
}

#[then("Precise Input is displayed")]
fn precise_input_displayed(world: &mut ApplicationWorld) {
    assert!(
        world.state().precise_target.is_some(),
        "expected precise target for endpoint selection"
    );
    assert!(
        diagnostics::window_geometry("##sketch-hud").is_some(),
        "expected dynamic input HUD during endpoint selection"
    );
}

// Scenario 03
#[given(
    "the user starts Tangent Arc and selects the line endpoint so the command requests an end point"
)]
#[given(
    "the user starts Tangent Arc and selects the line endpoint at the origin so the command requests an end point"
)]
fn started_tangent_arc_at_origin(world: &mut ApplicationWorld) {
    select_tangent_arc(world);
    click_origin(world);
    world.expect_status("Select end point");
}

#[then("the source line remains")]
fn source_line_remains(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().lines().len(), 1, "source line");
}

// Scenario 04
#[when(
    "the user creates a tangent arc from the line endpoint to (8.937, 4.595) mm in sketch coordinates"
)]
fn create_line_tangent_arc(world: &mut ApplicationWorld) {
    select_tangent_arc(world);
    click_origin(world);
    let pixel = world.sketch_pixel_of(mm_point(8.937, 4.595));
    world.sketch_click(pixel);
    assert_eq!(
        world.edited_geometry().arcs().len(),
        1,
        "created tangent arc"
    );
}

#[when("the user exits Tangent Arc")]
fn exit_tangent_arc(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[then("the arc is removed and its source line remains")]
fn arc_removed_line_remains(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 0, "arc removed by undo");
    assert_eq!(geometry.lines().len(), 1, "source line remains");
}

#[then("the arc and its source line are visible again")]
fn arc_and_line_visible(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.arcs().len(), 1, "arc restored by redo");
    assert_eq!(geometry.lines().len(), 1, "source line restored");
    let mid = arc_fraction_pixel(world, 0.5);
    world.expect_segment_drawn(mid, mid);
}

// Scenario 05
#[when("the user opens Measure and selects the arc")]
fn measure_line_connected_arc(world: &mut ApplicationWorld) {
    measure_newest_arc(world, 0.25);
}

#[then("radius is 10.988 mm and diameter is 21.977 mm")]
fn line_arc_radius_diameter(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 10.988 mm");
    world.expect_measure("Diameter 21.977 mm");
}

#[then("length is 10.437 mm and sweep is 54.42 degrees")]
fn line_arc_length_sweep(world: &mut ApplicationWorld) {
    world.expect_measure("Length 10.437 mm");
    world.expect_measure("Sweep 54.42 deg");
}

// Scenario 06
#[when("the user clicks that same origin position for the end point")]
fn click_same_origin_for_end(world: &mut ApplicationWorld) {
    click_origin(world);
}

#[then("Select end point remains active without a new arc or error dialog")]
fn end_point_remains_active(world: &mut ApplicationWorld) {
    world.expect_status("Select end point");
    world.expect_no_text("Warning");
    assert_eq!(world.edited_geometry().arcs().len(), 0, "expected no arc");
}

#[when("the user presses 6")]
fn press_six(world: &mut ApplicationWorld) {
    world.type_text("6");
}

#[then("command alias input is visible and no arc size changes")]
fn command_alias_visible(world: &mut ApplicationWorld) {
    let alias = world.window_text("##command-alias");
    assert!(alias.contains('6'), "expected 6 in command alias {alias:?}");
    assert_eq!(world.edited_geometry().arcs().len(), 0, "no arc created");
}

#[then("Ready returns and no new tangent arc is visible")]
fn ready_no_new_tangent_arc(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().arcs().len(), 0, "no tangent arc");
}
