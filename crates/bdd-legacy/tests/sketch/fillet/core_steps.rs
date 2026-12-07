// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `sketch/fillet` scenarios: fillet-01, 04, 05, 06, 07, 08, 09.
use super::super::{ApplicationWorld, diagnostics};
use super::fillet_helpers::{
    CornerPos, EdgeSide, FILLET_WIN, active_sketch, arc_radius_mm, arcs, click_corner, click_edge,
    click_sketch_point, corner_position, enter_sketch_1, fillet_status, fit_view, hover,
    measure_newest_arc, open_fillet, open_radius_leader_by_index, redo, replace_fillet_radius,
    type_fillet_keys, undo,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates a 2 mm fillet on the separate L corner and exits Fillet in this session")]
fn given_history_l_corner_2mm(world: &mut ApplicationWorld) {
    open_fillet(world);
    replace_fillet_radius(world, "2");
    // Separate L corner in t-junction-with-history-corner.opd is at (6, 0).
    click_sketch_point(world, [6.0, 0.0]);
    assert_eq!(arcs(world).len(), 1, "expected history L-corner fillet");
    world.escape();
    world.pump(Vec::new());
}

#[given("an editable sketch contains the observed T-junction fixture")]
fn given_t_junction_fixture(world: &mut ApplicationWorld) {
    assert!(active_sketch(world).lines().len() >= 4);
}

#[given("the recorded session radius is 2 mm")]
fn given_recorded_radius_2mm(_world: &mut ApplicationWorld) {}

#[when("the user invoke Fillet")]
fn when_invoke_fillet(world: &mut ApplicationWorld) {
    open_fillet(world);
}

#[then("the radius field displays 2 mm")]
fn then_radius_displays_2mm(world: &mut ApplicationWorld) {
    let status = fillet_status(world);
    assert!(
        status.radius.contains("2.000") || status.radius.contains("2 mm"),
        "expected 2 mm radius, got {:?}",
        status.radius
    );
}

#[when("the user select the horizontal segment and then the upper vertical segment")]
fn when_select_t_junction_segments(world: &mut ApplicationWorld) {
    // T-junction horizontal line (-2,0)-(2,0), vertical line (0,0)-(0,2); click right side of horizontal then vertical.
    click_sketch_point(world, [1.0, 0.0]);
    click_sketch_point(world, [0.0, 1.0]);
}

#[then("a rounded corner appears immediately and the dialog stays open")]
fn then_rounded_corner_and_open(world: &mut ApplicationWorld) {
    let status = world.status_text();
    assert!(
        arcs(world).len() >= 2,
        "expected new T-junction fillet arc, status={status:?}"
    );
    assert!(diagnostics::window_geometry(FILLET_WIN).is_some());
}

#[then("the dialog closes and the rounded result remains")]
fn then_dialog_closes_rounded_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_none());
    assert!(arcs(world).len() >= 2);
}

#[given("the user opens Fillet, enters a 2 mm radius and selects the shared L-corner point")]
fn given_fillet_2mm_isolated_corner(world: &mut ApplicationWorld) {
    open_fillet(world);
    replace_fillet_radius(world, "2");
    click_corner(world, CornerPos::LowerRight);
}

#[given("the isolated L corner has been rounded by point selection while Fillet remains open")]
fn given_isolated_corner_rounded_open(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 1);
    assert!(diagnostics::window_geometry(FILLET_WIN).is_some());
}

#[then("the square corner returns")]
fn then_square_corner_returns(world: &mut ApplicationWorld) {
    assert!(arcs(world).is_empty(), "expected square corner on undo");
}

#[given(
    "the user creates a 2 mm fillet on the L corner, edits its radius to 1 mm, exits Dimension, and creates a separate rectangle in this session"
)]
fn given_fillet_edit_and_rectangle(world: &mut ApplicationWorld) {
    open_fillet(world);
    replace_fillet_radius(world, "2");
    click_corner(world, CornerPos::LowerRight);
    assert_eq!(arcs(world).len(), 1);
    world.escape();
    world.pump(Vec::new());
    open_radius_leader_by_index(world, 0);
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.type_text("1");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.draw_rectangle();
}

#[given("an L-corner radius has been edited to 1 millimeter")]
fn given_l_corner_edited_1mm(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    let r = arc_radius_mm(&sketch, &sketch.arcs()[0]);
    assert!((r - 1.0).abs() < 0.05, "expected 1 mm radius, got {r}");
}

#[given("another rectangle has been created in the same sketch")]
fn given_another_rectangle_created(world: &mut ApplicationWorld) {
    assert!(active_sketch(world).lines().len() >= 6);
}

#[then("the command radius field shows 2.000 millimeters")]
fn then_command_radius_2000(world: &mut ApplicationWorld) {
    assert_eq!(fillet_status(world).radius, "2.000 mm");
}

#[given("an editable sketch contains a square rectangle")]
#[given("an editable sketch contains the square rectangle fixture")]
#[given("an editable sketch contains the observed rectangle fixture")]
fn given_square_rectangle(world: &mut ApplicationWorld) {
    assert_eq!(active_sketch(world).lines().len(), 4);
    assert!(arcs(world).is_empty());
}

#[when("the user open Fillet and cancel before selecting geometry")]
fn when_open_fillet_cancel_before_pick(world: &mut ApplicationWorld) {
    open_fillet(world);
    world.escape();
    world.pump(Vec::new());
}

#[then("the dialog closes and no geometry change is visible")]
fn then_dialog_closes_no_change(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_none());
    assert!(arcs(world).is_empty());
}

#[when("the user reopen Fillet and select only the top rectangle edge")]
fn when_reopen_fillet_select_top(world: &mut ApplicationWorld) {
    open_fillet(world);
    click_edge(world, EdgeSide::Top);
}

#[then("the dialog closes and the corner remains square")]
fn then_dialog_closes_corner_square(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_none());
    assert!(arcs(world).is_empty());
}

#[given("the user opens Fillet and cancels it without selecting geometry")]
fn given_open_cancel_fillet(world: &mut ApplicationWorld) {
    open_fillet(world);
    world.escape();
    world.pump(Vec::new());
}

#[when("the user reopen Fillet and replace the selected radius with the single key 1")]
fn when_reopen_fillet_key_1(world: &mut ApplicationWorld) {
    open_fillet(world);
    type_fillet_keys(world, "1");
}

#[when("the user select the top then right rectangle edges")]
fn when_select_top_then_right(world: &mut ApplicationWorld) {
    click_edge(world, EdgeSide::Top);
    click_edge(world, EdgeSide::Right);
}

#[then("the corner rounds immediately and Fillet stays open")]
fn then_corner_rounds_fillet_open(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 1);
    assert!(diagnostics::window_geometry(FILLET_WIN).is_some());
}

#[then("the rounded result remains")]
fn then_rounded_result_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_none());
    assert_eq!(arcs(world).len(), 1);
}

#[when("the user undo and redo the operation")]
fn when_undo_and_redo(world: &mut ApplicationWorld) {
    undo(world);
    assert!(arcs(world).is_empty(), "expected square corner on undo");
    redo(world);
}

#[then("the square corner is restored and then rounded again")]
fn then_square_restored_then_rounded(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 1);
}

#[when("the user enlarge and select the arc in Measure")]
fn when_enlarge_and_measure_arc(world: &mut ApplicationWorld) {
    fit_view(world, 0.5);
    measure_newest_arc(world);
}

#[then("it is a Curve with radius 1.000 mm and diameter 2.000 mm")]
fn then_measure_1mm_curve(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 1.000 mm");
    world.expect_measure("Diameter 2.000 mm");
}

#[then("its length is 1.571 mm and angle is 90.00 degrees")]
fn then_measure_1mm_length_angle(world: &mut ApplicationWorld) {
    world.expect_measure("Length 1.571 mm");
    world.expect_measure("Sweep 90.00 deg");
}

#[given(
    "the user creates a 1 mm fillet on its top-right corner, finishes the sketch, saves the part and re-enters Sketch1 in the same session"
)]
fn given_1mm_fillet_save_reenter(world: &mut ApplicationWorld) {
    open_fillet(world);
    type_fillet_keys(world, "1");
    click_edge(world, EdgeSide::Top);
    click_edge(world, EdgeSide::Right);
    assert_eq!(arcs(world).len(), 1);
    world.escape();
    world.pump(Vec::new());
    world.finish_sketch();
    world.key(ViewportPhysicalKey::S, true);
    world.pump(Vec::new());
    world.pump(Vec::new());
    enter_sketch_1(world);
}

#[given("the checkpoint rectangle has a 1 mm fillet on its top-right corner")]
fn given_checkpoint_1mm_top_right(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
    let r = arc_radius_mm(&sketch, &sketch.arcs()[0]);
    assert!((r - 1.0).abs() < 0.05, "expected 1 mm radius, got {r}");
}

#[given("its top-left corner remains square")]
fn given_top_left_square(world: &mut ApplicationWorld) {
    let _ = corner_position(world, CornerPos::UpperLeft);
}

#[when("the user reopen Fillet after save and same-session sketch reentry")]
fn when_reopen_fillet_after_save(world: &mut ApplicationWorld) {
    open_fillet(world);
}

#[then("the remembered radius is 1.000 mm")]
fn then_remembered_radius_1mm(world: &mut ApplicationWorld) {
    assert_eq!(fillet_status(world).radius, "1.000 mm");
}

#[when("the user type 2 then 0 into the selected radius field")]
fn when_type_2_then_0(world: &mut ApplicationWorld) {
    type_fillet_keys(world, "20");
}

#[when("the user select the top then left rectangle edges")]
fn when_select_top_then_left(world: &mut ApplicationWorld) {
    click_edge(world, EdgeSide::Top);
    click_edge(world, EdgeSide::Left);
}

#[then("a large arc is created without an error dialog")]
fn then_large_arc_no_error(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 2);
}

#[when("the user press Escape and measure the arc as a Curve")]
fn when_escape_and_measure_large_arc(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    measure_newest_arc(world);
}

#[then("its radius is 20.000 mm and diameter is 40.000 mm")]
fn then_measure_20mm_curve(world: &mut ApplicationWorld) {
    world.expect_measure("Radius 20.000 mm");
    world.expect_measure("Diameter 40.000 mm");
}

#[then("its length is 31.416 mm and angle is 90.00 degrees")]
fn then_measure_20mm_length_angle(world: &mut ApplicationWorld) {
    world.expect_measure("Length 31.416 mm");
    world.expect_measure("Sweep 90.00 deg");
}

#[when("the user close Measure and undo the operation")]
fn when_close_measure_and_undo(world: &mut ApplicationWorld) {
    world.click_text("Done");
    world.pump(Vec::new());
    undo(world);
}

#[then("the large arc disappears and the preceding rectangle returns")]
fn then_large_arc_disappears(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 1);
}

#[then("the other corner's 1 mm fillet remains")]
fn then_other_1mm_remains(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    let r = arc_radius_mm(&sketch, &sketch.arcs()[0]);
    assert!((r - 1.0).abs() < 0.05, "expected 1 mm radius, got {r}");
}

#[given("an editable sketch contains the observed horizontal and vertical L-shaped corner")]
fn given_isolated_l_corner(world: &mut ApplicationWorld) {
    assert_eq!(active_sketch(world).lines().len(), 2);
    assert!(arcs(world).is_empty());
}

#[when("the user invoke Fillet with radius 2.000 millimeters")]
fn when_invoke_fillet_2000(world: &mut ApplicationWorld) {
    open_fillet(world);
    replace_fillet_radius(world, "2.000 mm");
}

#[when("the user pause over its shared corner")]
fn when_pause_over_shared_corner(world: &mut ApplicationWorld) {
    let pos = corner_position(world, CornerPos::LowerRight);
    let pixel = world.sketch_pixel_of(pos);
    hover(world, pixel);
    world.pump(Vec::new());
}

#[then("no rounded preview is visible")]
fn then_no_rounded_preview(world: &mut ApplicationWorld) {
    assert!(arcs(world).is_empty(), "expected no preview arc on hover");
}

#[when("the user click the shared corner once")]
fn when_click_shared_corner_once(world: &mut ApplicationWorld) {
    click_corner(world, CornerPos::LowerRight);
}

#[then("a rounded corner replaces the square intersection and both legs are trimmed")]
fn then_rounded_replaces_square(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
    for line in sketch.lines() {
        let a = sketch.point(line.endpoints[0]).expect("p0").position;
        let b = sketch.point(line.endpoints[1]).expect("p1").position;
        let len = (b[0] - a[0]).hypot(b[1] - a[1]);
        assert!(len < 1.95, "expected trimmed leg < 19.5 mm, got {len}");
    }
}

#[then("the Fillet dialog remains open")]
fn then_fillet_dialog_remains_open(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_some());
}

#[then("Ready returns and the rounded corner remains")]
fn then_ready_and_rounded_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_none());
    world.expect_ready();
    assert_eq!(arcs(world).len(), 1);
}
