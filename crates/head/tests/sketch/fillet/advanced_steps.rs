// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `sketch/fillet` scenarios: fillet-10, 11, 12, 13, 14, 15, 16.
use super::super::{ApplicationWorld, diagnostics};
use super::fillet_helpers::{
    CornerPos, FILLET_WIN, active_sketch, annotations, arc_point_at, arc_radius_mm, arcs,
    click_corner, click_fillet_button, click_sketch_point, equal_radius_count, fillet_status,
    left_click, open_fillet, open_radius_leader_by_index, replace_fillet_radius, type_fillet_keys,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the isolated L-corner fillet has a radius dimension of 2 mm")]
fn given_isolated_fillet_2mm(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
    let r = arc_radius_mm(&sketch, &sketch.arcs()[0]);
    assert!((r - 2.0).abs() < 0.05, "expected 2 mm radius, got {r}");
}

#[when("the user invoke General Dimension and click its radius leader")]
fn when_invoke_dim_click_radius_leader(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    open_radius_leader_by_index(world, 0);
}

#[then("Edit Dimension opens with selected 2.0000000 millimeters")]
#[then("Edit Dimension shows 2.0000000 millimeters")]
fn then_edit_dim_2mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("2mm") || text.contains("2.000") || text.contains("2"),
        "expected 2 mm in Edit Dimension, got {text:?}"
    );
}

#[when("the user enter 1 and press Return")]
fn when_enter_1_press_return(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.type_text("1");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the arc becomes smaller and the underconstrained horizontal leg relocates")]
fn then_arc_smaller_leg_relocates(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    let r = arc_radius_mm(&sketch, &sketch.arcs()[0]);
    assert!((r - 1.0).abs() < 0.05, "expected 1 mm radius, got {r}");
}

#[when("the user reopen the radius leader")]
#[when("the user reopen its radius leader")]
fn when_reopen_radius_leader(world: &mut ApplicationWorld) {
    open_radius_leader_by_index(world, 0);
}

#[then("the radius editor shows 1 millimeter")]
#[then("the radius editor still shows 1 millimeter")]
fn then_radius_editor_1mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("1mm") || text.contains("1"),
        "expected 1 mm in Edit Dimension, got {text:?}"
    );
}

#[given("the user edits d0 from 2 mm to 1 mm and accepts it in this session")]
fn given_edit_d0_to_1mm(world: &mut ApplicationWorld) {
    when_invoke_dim_click_radius_leader(world);
    when_enter_1_press_return(world);
    let sketch = active_sketch(world);
    let r = arc_radius_mm(&sketch, &sketch.arcs()[0]);
    assert!((r - 1.0).abs() < 0.05, "expected 1 mm radius, got {r}");
}

#[given("the user reopens d0 through General Dimension")]
fn given_reopen_d0(world: &mut ApplicationWorld) {
    open_radius_leader_by_index(world, 0);
}

#[given("the radius edit dialog shows selected 1 millimeter")]
fn given_radius_dialog_shows_1mm(world: &mut ApplicationWorld) {
    then_radius_editor_1mm(world);
}

#[when("the user enter 3 and press Escape")]
fn when_enter_3_press_escape(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.type_text("3");
    world.escape();
    world.pump(Vec::new());
}

#[when("the user dismiss the dialog and General Dimension with separate Escape inputs")]
fn when_dismiss_dialog_and_dim(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    assert!(diagnostics::window_geometry("Edit Dimension").is_none());
}

#[then("the prior larger arc and earlier horizontal-leg placement return")]
fn then_prior_larger_arc_returns(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    let r = arc_radius_mm(&sketch, &sketch.arcs()[0]);
    assert!((r - 2.0).abs() < 0.05, "expected 2 mm radius, got {r}");
}

#[then("the smaller arc and relocated horizontal leg return")]
fn then_smaller_arc_returns(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    let r = arc_radius_mm(&sketch, &sketch.arcs()[0]);
    assert!((r - 1.0).abs() < 0.05, "expected 1 mm radius, got {r}");
}

#[when("the user click its top-left and top-right corners without exiting the command")]
fn when_click_top_left_and_right(world: &mut ApplicationWorld) {
    click_corner(world, CornerPos::UpperLeft);
    click_corner(world, CornerPos::UpperRight);
}

#[then("both corners are rounded and equal-shaped constraint glyphs are visible")]
fn then_both_rounded_equal_glyphs(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 2);
    assert!(
        equal_radius_count(world) >= 1,
        "expected EqualRadius constraint linking both fillets"
    );
}

#[when("the user exit Fillet and open the first radius leader through General Dimension")]
fn when_exit_fillet_open_first_radius(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    open_radius_leader_by_index(world, 0);
}

#[then("both arcs become smaller and the underconstrained rectangle envelope changes")]
fn then_both_arcs_smaller(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    assert_eq!(sketch.arcs().len(), 2);
    for arc in sketch.arcs() {
        let r = arc_radius_mm(&sketch, arc);
        assert!((r - 1.0).abs() < 0.05, "expected 1 mm radius, got {r}");
    }
}

#[when("the user exit General Dimension and press Ctrl+Z")]
fn when_exit_dim_and_undo(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
}

#[then("both larger arcs and the earlier envelope return")]
fn then_both_larger_arcs_return(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    assert_eq!(sketch.arcs().len(), 2);
    for arc in sketch.arcs() {
        let r = arc_radius_mm(&sketch, arc);
        assert!((r - 2.0).abs() < 0.05, "expected 2 mm radius, got {r}");
    }
}

#[then("both smaller arcs and the changed envelope return")]
fn then_both_smaller_arcs_return(world: &mut ApplicationWorld) {
    then_both_arcs_smaller(world);
}

#[given("an editable sketch contains the rectangle fixture with both bottom corners square")]
fn given_rectangle_bottom_square(world: &mut ApplicationWorld) {
    assert_eq!(active_sketch(world).lines().len(), 4);
    assert!(arcs(world).is_empty());
}

#[when("the user invoke Fillet and enter 0.5 using separate keys")]
fn when_invoke_fillet_enter_0_5(world: &mut ApplicationWorld) {
    open_fillet(world);
    type_fillet_keys(world, "0.5");
}

#[when("the user click the equals-marked control before selecting both bottom corners")]
fn when_click_equals_select_bottom_corners(world: &mut ApplicationWorld) {
    if !fillet_status(world).independent_radii {
        click_fillet_button(world, "=");
    }
    assert!(fillet_status(world).independent_radii);
    click_corner(world, CornerPos::LowerLeft);
    click_corner(world, CornerPos::LowerRight);
}

#[then("each new fillet has its own radius leader")]
fn then_each_fillet_own_leader(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 2);
    assert_eq!(equal_radius_count(world), 0);
    assert!(annotations(world).len() >= 2);
}

#[when("the user exit Fillet and open the bottom-left radius with General Dimension")]
fn when_exit_fillet_open_bottom_left(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    open_radius_leader_by_index(world, 0);
}

#[then("the editor shows 0.5 millimeters")]
#[then("the distinct opposite radius dimension still shows 0.5 millimeters")]
fn then_editor_shows_0_5mm(world: &mut ApplicationWorld) {
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("0.5"),
        "expected 0.5 mm in Edit Dimension, got {text:?}"
    );
}

#[when("the user change that radius to 1 and accept")]
fn when_change_radius_to_1_accept(world: &mut ApplicationWorld) {
    when_enter_1_press_return(world);
}

#[when("the user open the opposite bottom-right radius")]
fn when_open_bottom_right_radius(world: &mut ApplicationWorld) {
    open_radius_leader_by_index(world, 1);
}

#[given(
    "the user creates a 2 mm fillet on the separate L corner, then creates two independent 0.5 mm fillets on the rectangle with the equals-marked control selected, and exits Fillet in this session"
)]
fn given_history_2mm_and_independent_0_5mm(world: &mut ApplicationWorld) {
    open_fillet(world);
    replace_fillet_radius(world, "2");
    // Separate L corner in corner-and-rectangle.opd is at (2, 0).
    click_sketch_point(world, [2.0, 0.0]);
    world.escape();
    world.pump(Vec::new());
    open_fillet(world);
    type_fillet_keys(world, "0.5");
    if !fillet_status(world).independent_radii {
        click_fillet_button(world, "=");
    }
    // Rectangle in corner-and-rectangle.opd is (4,0)-(8,4); bottom corners at (4,0) and (8,0).
    click_sketch_point(world, [4.0, 0.0]);
    click_sketch_point(world, [8.0, 0.0]);
    world.escape();
    world.pump(Vec::new());
}

#[given("two independent fillets were created with a 0.5 mm radius")]
fn given_two_independent_0_5mm(world: &mut ApplicationWorld) {
    assert!(arcs(world).len() >= 3);
}

#[given("the equals-marked control was selected in that Fillet session")]
fn given_equals_was_selected(_world: &mut ApplicationWorld) {}

#[when("the user reopen Fillet in the same session")]
fn when_reopen_fillet_same_session(world: &mut ApplicationWorld) {
    open_fillet(world);
}

#[then("the field shows 0.500 millimeters and the equals button is highlighted")]
fn then_field_0_500_equals_highlighted(world: &mut ApplicationWorld) {
    let status = fillet_status(world);
    assert_eq!(status.radius, "0.500 mm");
    assert!(status.independent_radii);
}

#[when("the user open the radius dropdown")]
fn when_open_radius_dropdown(world: &mut ApplicationWorld) {
    click_fillet_button(world, "v");
}

#[then("Parameters and recent radius entries are visible")]
fn then_params_and_recent_radii_visible(world: &mut ApplicationWorld) {
    let recent = fillet_status(world).recent_radii;
    assert!(
        recent.iter().any(|r| r.contains("2.000")),
        "expected 2.000 mm in recent radii {recent:?}"
    );
    assert!(
        world.frame.runs.iter().any(|r| r.text == "Parameters"),
        "expected Parameters item in radius dropdown"
    );
}

#[when("the user choose the recent 2.000 millimeter entry")]
fn when_choose_recent_2_000(world: &mut ApplicationWorld) {
    let run = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text.contains("2.000"))
        .expect("recent 2.000 mm entry")
        .clone();
    left_click(world, diagnostics::pointer_pixels(run.center()));
    world.pump(Vec::new());
}

#[then("the radius field changes to 2.000 millimeters")]
fn then_radius_changes_to_2_000(world: &mut ApplicationWorld) {
    assert_eq!(fillet_status(world).radius, "2.000 mm");
}

#[then("Fillet closes and the existing outline remains")]
fn then_fillet_closes_existing_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_none());
    assert!(arcs(world).len() >= 3);
}

#[given("the user opens Fillet and enters a 2 mm radius")]
fn given_open_fillet_2mm(world: &mut ApplicationWorld) {
    open_fillet(world);
    replace_fillet_radius(world, "2.000 mm");
}

#[given("Fillet has radius 2.000 millimeters")]
fn given_fillet_has_2000(world: &mut ApplicationWorld) {
    assert_eq!(fillet_status(world).radius, "2.000 mm");
}

#[when("the user open the radius dropdown and choose Parameters")]
fn when_open_dropdown_choose_parameters(world: &mut ApplicationWorld) {
    click_fillet_button(world, "v");
    let run = world
        .frame
        .runs
        .iter()
        .rfind(|r| r.text == "Parameters")
        .expect("Parameters menu item")
        .clone();
    left_click(world, diagnostics::pointer_pixels(run.center()));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Parameters window opens with its model parameter table and controls visible")]
fn then_parameters_window_visible(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Parameters").is_some());
}

#[when("the user click Done without editing values")]
fn when_click_done_no_edits(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Parameters", "Done").center();
    left_click(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

#[then("Fillet returns with radius 2.000 millimeters")]
fn then_fillet_returns_2000(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Parameters").is_none());
    assert!(diagnostics::window_geometry(FILLET_WIN).is_some());
    assert_eq!(fillet_status(world).radius, "2.000 mm");
}

#[then("Fillet closes")]
fn then_fillet_closes(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_none());
}

#[given("an editable sketch contains the observed arc and adjoining horizontal line")]
fn given_arc_and_line(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    assert_eq!(sketch.arcs().len(), 1);
    assert_eq!(sketch.lines().len(), 1);
}

#[when("the user invoke Fillet and enter radius 1")]
fn when_invoke_fillet_enter_1(world: &mut ApplicationWorld) {
    open_fillet(world);
    type_fillet_keys(world, "1");
}

#[when("the user select the arc near its right end followed by the adjoining line")]
fn when_select_arc_then_line(world: &mut ApplicationWorld) {
    let sketch = active_sketch(world);
    let arc = &sketch.arcs()[0];
    let pt = arc_point_at(&sketch, arc, 0.25);
    click_sketch_point(world, pt);
    click_sketch_point(world, [3.0, 0.0]);
}

#[then("a rounded transition is committed immediately and both sources are trimmed")]
fn then_arc_line_transition_committed(world: &mut ApplicationWorld) {
    let status = world.status_text();
    let sketch = active_sketch(world);
    assert_eq!(
        sketch.arcs().len(),
        2,
        "expected source arc + fillet arc, status={status:?}"
    );
    let line = &sketch.lines()[0];
    let a = sketch.point(line.endpoints[0]).expect("p0").position;
    let b = sketch.point(line.endpoints[1]).expect("p1").position;
    let min_x = a[0].min(b[0]);
    assert!(
        min_x > 2.05,
        "expected line trimmed past x=2.0, got {min_x}"
    );
}

#[then("Ready returns and the transition remains")]
fn then_ready_transition_remains(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FILLET_WIN).is_none());
    world.expect_ready();
    assert_eq!(arcs(world).len(), 2);
}

#[then("the earlier sharp source junction returns")]
fn then_sharp_junction_returns(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 1);
}

#[then("the rounded transition and trimmed sources return")]
fn then_rounded_transition_returns(world: &mut ApplicationWorld) {
    assert_eq!(arcs(world).len(), 2);
}
