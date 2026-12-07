// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/arc-three-point`: arcs through a start, an end and a point on the curve.
use super::super::{ApplicationWorld, capture_framebuffer, diagnostics};
use super::arc_center_point::arc_fraction_pixel;
use cucumber::{given, then, when};
use oblikovati_model::sketch::SketchArc2D;
use oblikovati_viewport::ViewportPhysicalKey;

#[path = "canonical.rs"]
mod canonical;
#[path = "interaction.rs"]
mod interaction;
#[path = "numeric.rs"]
mod numeric;

/// The recording's 350,250, 350,350 and 300,300: moved clear of this window's browser panel.
const START: [i32; 2] = [650, 250];
const END: [i32; 2] = [650, 350];
const ON_ARC: [i32; 2] = [600, 300];
/// The recording's 1530,600 and 1530,660 lie past this window's edge: the same places at half scale.
const REPEATED_START: [i32; 2] = [765, 300];
const DISTINCT_END: [i32; 2] = [765, 330];
const ROW_START: [i32; 2] = [560, 500];
const ROW_END: [i32; 2] = [760, 500];
const ROW_BETWEEN: [i32; 2] = [660, 500];
const BELOW_ROW: [i32; 2] = [660, 600];
const SURROUNDING_LINE: [[i32; 2]; 2] = [[780, 300], [980, 300]];
fn require_recorded_fixture(case: &str) {
    super::super::gap_runner::block_fixture(&format!(
        "{case}: recorded sketch, view, and pointer inputs are unavailable; see arc-three-point/BLOCKERS.md"
    ));
}
fn select_tool(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Center Arc", "Three Point Arc");
}
fn arcs(world: &mut ApplicationWorld) -> usize {
    world.edited_geometry().arcs().len()
}
fn newest_arc(world: &mut ApplicationWorld) -> SketchArc2D {
    *world
        .edited_geometry()
        .arcs()
        .last()
        .expect("expected an arc")
}
fn arc_center_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let arc = newest_arc(world);
    let center = world.edited_geometry().point(arc.center).unwrap().position;
    world.sketch_pixel_of(center)
}
/// Where the arc's middle shows, whichever way it turns.
fn arc_middle_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    arc_fraction_pixel(world, 0.5)
}
fn pointer_arc(world: &mut ApplicationWorld) {
    select_tool(world);
    for point in [START, END, ON_ARC] {
        world.hover(point);
        world.sketch_click(point);
    }
}
fn exit_tool(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}
fn measure_arc(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::M, false);
    let at = arc_fraction_pixel(world, 0.25);
    world.sketch_click(at);
}
fn close_measure(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
}
fn major_arc_restored(_: &mut ApplicationWorld) {
    require_recorded_fixture("recorded major arc");
}
fn seeded_ready(_: &mut ApplicationWorld, needed: usize) {
    require_recorded_fixture(&format!("recorded sketch with {needed} dimensions needed"));
}
fn ellipse_and_circle(_: &mut ApplicationWorld) {
    require_recorded_fixture("recorded ellipse and tangent-circle sketch");
}
fn dimensioned_minor_arc(_: &mut ApplicationWorld) {
    require_recorded_fixture("recorded minor arc and radius dimension");
}
fn expect_rows(world: &ApplicationWorld, rows: &[&str]) {
    for row in rows {
        world.expect_measure(row);
    }
}
// arc-three-point-01
#[when(
    "the user select Three Point Arc and select a start, end, and noncollinear point on the arc"
)]
fn three_points(world: &mut ApplicationWorld) {
    pointer_arc(world);
}
#[then("one arc has the chosen endpoints and passes through the third point")]
fn through_all(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world), 1, "arcs");
    let arc = newest_arc(world);
    let geometry = world.edited_geometry();
    let pixel_of = |world: &mut ApplicationWorld, point| {
        let at = geometry.point(point).unwrap().position;
        world.sketch_pixel_of(at)
    };
    assert_eq!(pixel_of(world, arc.start), START, "start pixel");
    assert_eq!(pixel_of(world, arc.end), END, "end pixel");
    assert_eq!(arc_middle_pixel(world), ON_ARC, "middle of the turn");
}
#[then("the command requests another arc start")]
#[then("the command requests another start point")]
fn another_start(world: &mut ApplicationWorld) {
    let status = world.status_text();
    assert!(
        status.contains("Selectstartofarc") || status.contains("Selectstartpoint"),
        "expected start prompt in {status:?}"
    );
}
// arc-three-point-02 and arc-three-point-16
#[when("I select endpoints and then click their screen row between them")]
#[when("the user select endpoints and then click their screen row between them")]
fn collinear_third(world: &mut ApplicationWorld) {
    select_tool(world);
    world.sketch_click(ROW_START);
    world.sketch_click(ROW_END);
    world.sketch_click(ROW_BETWEEN);
}
#[then("Select point on arc remains active without a committed arc or error dialog")]
#[then("Select point on arc remains active without an error dialog or new arc")]
fn on_arc_stays(world: &mut ApplicationWorld) {
    world.expect_status("Select point on arc");
    world.expect_no_text("Warning");
    assert_eq!(arcs(world), 0, "arcs");
}
#[given("I selected the start and end on the same screen row")]
#[given("the user selected the start and end on the same screen row")]
fn same_row(_: &mut ApplicationWorld) {
    require_recorded_fixture("recorded same-screen-row boundary");
}
#[when("the user click between them on that row for the third point")]
fn between(world: &mut ApplicationWorld) {
    world.sketch_click(ROW_BETWEEN);
}
#[when("the user select a point below that row")]
fn below_row(world: &mut ApplicationWorld) {
    world.sketch_click(BELOW_ROW);
}
#[then("a lower-bowed arc commits and Select start of arc returns")]
fn lower_bowed(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world), 1, "arcs");
    assert_eq!(arc_middle_pixel(world), BELOW_ROW, "middle of the turn");
    world.expect_status("Select start of arc");
}
#[then("Ready returns with the new arc retained")]
fn ready_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(arcs(world), 1, "arcs");
}
// arc-three-point-03
#[given("Three Point Arc is requesting a point on the arc after both endpoints were selected")]
fn asks_on_arc(world: &mut ApplicationWorld) {
    select_tool(world);
    world.sketch_click(START);
    world.sketch_click(END);
    world.expect_status("Select point on arc");
}
#[then("the sketch returns to Ready without a new arc")]
fn ready_empty(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(arcs(world), 0, "arcs");
}
// arc-three-point-04
#[given("the user have committed one valid change through this feature")]
#[given("the user has committed one valid arc through this feature")]
fn committed(world: &mut ApplicationWorld) {
    world.select_line_tool();
    for point in SURROUNDING_LINE {
        world.sketch_click(point);
    }
    exit_tool(world);
    assert_eq!(world.edited_geometry().lines().len(), 1, "fixture line");
    pointer_arc(world);
    assert_eq!(arcs(world), 1, "arcs");
    world.record_initial_sketch();
}
#[given("the user have exited the creation or edit command")]
#[given("the user has exited the creation or edit command")]
fn exited(world: &mut ApplicationWorld) {
    #[cfg(target_os = "linux")]
    if world.text_creation_baseline.is_some() {
        super::super::x11_input::press_keysym(0xff1b);
        world.pump(Vec::new());
        world.expect_ready();
        return;
    }
    exit_tool(world);
}
#[then("the last feature transaction is undone")]
fn undone(world: &mut ApplicationWorld) {
    if let Some(expected) = world.text_creation_baseline.clone() {
        assert_eq!(
            world.edited_geometry(),
            expected,
            "sketch before Text creation"
        );
        return;
    }
    assert_eq!(arcs(world), 0, "arcs");
    surrounding_unchanged(world);
}
#[when("I press Ctrl+Y once")]
#[when("the user press Ctrl+Y once")]
fn redo_once(world: &mut ApplicationWorld) {
    world.redo();
}
#[then("that transaction is restored")]
fn restored(world: &mut ApplicationWorld) {
    if world.text_creation_baseline.is_some() {
        let current = world.edited_geometry();
        assert_eq!(current, world.observed_sketch.as_ref().unwrap().geometry);
        return;
    }
    assert_eq!(arcs(world), 1, "arcs");
    surrounding_unchanged(world);
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.arcs(), before.arcs(), "restored arc");
    let arc = before.arcs()[0];
    for id in [arc.center, arc.start, arc.end] {
        assert_eq!(current.point(id).unwrap(), before.point(id).unwrap());
    }
}
fn surrounding_unchanged(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(current.lines(), before.lines(), "surrounding lines");
    for id in before.lines()[0].endpoints {
        assert_eq!(current.point(id).unwrap(), before.point(id).unwrap());
    }
}
#[then("the arc and surrounding geometry are visible again")]
fn visible_again(world: &mut ApplicationWorld) {
    let (from, to) = (
        arc_fraction_pixel(world, 0.2),
        arc_fraction_pixel(world, 0.3),
    );
    world.expect_segment_drawn(from, to);
    world.expect_segment_drawn(SURROUNDING_LINE[0], SURROUNDING_LINE[1]);
}
// arc-three-point-05 and arc-three-point-09
#[given("the three-point arc has been restored by Redo")]
#[given("the three-point arc has been restored")]
fn restored_by_redo(world: &mut ApplicationWorld) {
    major_arc_restored(world);
}
#[when("the user open Measure and select its curve")]
#[when("the user open Measure and select its upper curve")]
fn measure_curve(world: &mut ApplicationWorld) {
    measure_arc(world);
}
#[then("radius is 4.751 mm, diameter 9.501 mm, length 15.657 mm and sweep 188.83 degrees")]
fn major_rows(world: &mut ApplicationWorld) {
    expect_rows(
        world,
        &[
            "Radius 4.751 mm",
            "Diameter 9.501 mm",
            "Length 15.657 mm",
            "Sweep 188.83 deg",
        ],
    );
}
// The recording's session wrote decimal commas; this product writes points.
#[then("its displayed radius is 4,751 mm and diameter is 9,501 mm")]
fn comma_radius(world: &mut ApplicationWorld) {
    expect_rows(world, &["Radius 4.751 mm", "Diameter 9.501 mm"]);
}
#[then("its length is 15,657 mm and angle is 188,83 deg")]
fn comma_length(world: &mut ApplicationWorld) {
    expect_rows(world, &["Length 15.657 mm", "Sweep 188.83 deg"]);
}
#[then("its center is X 0,000 mm, Y 22,838 mm, Z 33,371 mm")]
fn comma_center(world: &mut ApplicationWorld) {
    world.expect_measure("Center X 0.000 Y 22.838 Z 33.371 mm");
}
// arc-three-point-06 to arc-three-point-08
#[given("the sketch is Ready with 156 dimensions needed")]
fn ready_156(world: &mut ApplicationWorld) {
    seeded_ready(world, 156);
}
#[when("the user choose Arc Three Point and click start 350,250")]
fn tool_and_start(world: &mut ApplicationWorld) {
    select_tool(world);
    world.sketch_click(START);
}
#[then("the prompt requests the end of the arc")]
fn asks_end(world: &mut ApplicationWorld) {
    world.expect_status("Select end of arc");
}
#[then("156 dimensions are still needed")]
fn still_156(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(156);
}
#[when("the user invoke Three Point Arc")]
fn invoke(world: &mut ApplicationWorld) {
    select_tool(world);
}
#[when("the user click start 350,250 and end 350,350")]
fn start_and_end(world: &mut ApplicationWorld) {
    world.sketch_click(START);
    world.sketch_click(END);
}
#[then("the prompt requests a point on the arc")]
fn asks_point(world: &mut ApplicationWorld) {
    world.expect_status("Select point on arc");
}
#[when("the user press Escape before selecting the third point")]
fn escape_before_third(world: &mut ApplicationWorld) {
    exit_tool(world);
}
#[when("the user click start 350,250, end 350,350, and point on arc 300,300")]
fn all_three(world: &mut ApplicationWorld) {
    world.sketch_click(START);
    world.sketch_click(END);
    world.sketch_click(ON_ARC);
}
#[then("an arc opening to the right appears")]
fn opens_right(world: &mut ApplicationWorld) {
    let center = arc_center_pixel(world);
    let middle = arc_middle_pixel(world);
    assert!(
        middle[0] < center[0],
        "middle {middle:?} from center {center:?}"
    );
}
#[then("the arc remains and 161 dimensions are needed")]
#[then("the arc returns and 161 dimensions are needed")]
fn arc_161(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world), 1, "arcs");
    world.expect_dimensions_needed(161);
}
#[then("the arc disappears and 156 dimensions are needed")]
fn gone_156(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world), 0, "arcs");
    world.expect_dimensions_needed(156);
}
// arc-three-point-10
#[given("the sketch is Ready with 161 dimensions needed")]
fn ready_161(world: &mut ApplicationWorld) {
    seeded_ready(world, 161);
}
#[when("the user invoke Three Point Arc and click start 1530,600")]
fn tool_repeated_start(world: &mut ApplicationWorld) {
    select_tool(world);
    world.sketch_click(REPEATED_START);
}
#[when("the user click 1530,600 again for the end")]
fn repeated_end(world: &mut ApplicationWorld) {
    world.sketch_click(REPEATED_START);
}
#[then("Select end of arc remains active without an error dialog")]
fn end_stays(world: &mut ApplicationWorld) {
    world.expect_status("Select end of arc");
}
#[when("the user click the distinct endpoint 1530,660")]
fn distinct_end(world: &mut ApplicationWorld) {
    world.sketch_click(DISTINCT_END);
}
#[then("Select point on arc becomes active")]
fn point_active(world: &mut ApplicationWorld) {
    world.expect_status("Select point on arc");
}
#[then("the MCAD Software returns to Ready without adding an arc")]
fn ready_no_arc(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(arcs(world), 0, "arcs");
}
#[then("161 dimensions are still needed")]
fn still_161(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(161);
}

#[test]
fn recorded_arc_fixture_guard_reports_the_missing_inputs() {
    let error = std::panic::catch_unwind(|| require_recorded_fixture("recorded major arc"))
        .expect_err("the recorded fixture must not be inferred");
    let message = error.downcast_ref::<String>().expect("fixture diagnostic");
    assert!(message.contains("BDD fixture blocked: recorded major arc"));
    assert!(message.contains("sketch, view, and pointer inputs"));
}
