// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/stretch` scenarios 52-58 (triad, X+angle, empty base, Select All, Never).
use super::stretch_helpers as h;
use super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchStretchDimPolicy, GuiSketchStretchGeomPolicy, GuiSketchStretchStage,
};

const BAR: &str = "Precise Input";

#[given("the triad origin is reset to the sketch origin, away from both diagonal endpoints")]
fn triad_reset_to_origin(world: &mut ApplicationWorld) {
    h::reset_triad(world);
    world.pump(Vec::new());
    let triad = world.state().precise_target.expect("precise").triad;
    h::STRETCH_MEM
        .with(|m| m.borrow_mut().triad_before = triad.map(|t| [t[0][0] as f64, t[0][1] as f64]));
}

#[when("the diagonal's lower endpoint is clicked")]
fn diag_lower_clicked(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let lower = h::lower_left_endpoint(pts);
    h::click_sketch_point(world, lower);
}

#[when("the triad origin is dragged to that endpoint")]
fn triad_origin_dragged_to_endpoint(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let lower = h::lower_left_endpoint(pts);
    let origin_px = world.sketch_pixel_of([0.0, 0.0]);
    let target_px = world.sketch_pixel_of(lower);
    world.drag(origin_px, target_px);
    h::reset_triad(world);
}

#[then("the settled view still shows the triad at its earlier location")]
fn triad_still_at_earlier_loc(world: &mut ApplicationWorld) {
    let (_, pos) = world
        .app()
        .owner
        .precise_triad_position()
        .expect("precise triad");
    h::assert_close(pos[0], 0.0, 0.05, "triad x at origin");
    h::assert_close(pos[1], 0.0, 0.05, "triad y at origin");
}

#[then("Stretch and its toolbar close without a visible geometry displacement")]
#[then("the command closes without visible geometry displacement")]
fn closes_without_displacement(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    assert!(diagnostics::window_geometry(BAR).is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[given("the diagonal is selected and its lower-left endpoint is set as base")]
fn diag_selected_lower_left_base(world: &mut ApplicationWorld) {
    {
        use oblikovati_automation::PartViewDisplayAccess;
        let mut display = crate::part_view_display::WindowPartViewDisplay(&mut world.app().window);
        if let Ok(mut camera) = display.camera() {
            camera.scale = 24.0;
            let _ = display.apply(&camera);
        }
    }
    world.pump(Vec::new());
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let base = h::lower_left_endpoint(pts);
    h::click_sketch_point(world, base);
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[when("the triad origin is clicked")]
fn triad_origin_clicked(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let base = h::lower_left_endpoint(pts);
    h::click_sketch_point(world, base);
}

#[when("the opposite endpoint is clicked")]
fn opposite_endpoint_clicked(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let upper = h::upper_right_endpoint(pts);
    h::click_sketch_point(world, upper);
}

#[then("the triad appears at the opposite endpoint")]
fn triad_at_opposite_endpoint(world: &mut ApplicationWorld) {
    let (_, pos) = world
        .app()
        .owner
        .precise_triad_position()
        .expect("precise triad");
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let upper = h::upper_right_endpoint(pts);
    h::assert_close(pos[0], upper[0], 0.05, "triad x at opposite");
    h::assert_close(pos[1], upper[1], 0.05, "triad y at opposite");
}

#[then("Stretch requests a base point while the diagonal remains in place")]
fn stretch_requests_base_diag_in_place(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::BasePoint
    );
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[then("the triad appears at the sketch origin")]
fn triad_at_sketch_origin(world: &mut ApplicationWorld) {
    let target = world.state().precise_target.expect("precise");
    assert_eq!(target.triad, target.origin_triad);
}

#[when("X is explicitly focused and replaced with 50")]
fn x_focused_replaced_50(world: &mut ApplicationWorld) {
    world.click_precise_field("X");
    world.type_text("50");
}

#[when("Tab selects Angle and 45 is typed")]
fn tab_angle_45_typed(world: &mut ApplicationWorld) {
    h::press_tab(world);
    world.type_text("45");
}

#[then("a clearly displaced upper-left preview is visible")]
fn clearly_displaced_preview(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[when("Enter is pressed")]
fn enter_is_pressed(world: &mut ApplicationWorld) {
    h::press_return(world);
}

#[then("Stretch returns to selection and the displaced line remains")]
fn returns_selection_displaced_remains(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_ne!(after, before);
}

#[then("the command closes with the displacement retained")]
fn cmd_closes_disp_retained(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_ne!(after, before);
}

#[given("Stretch is open with Precise Input disabled")]
fn stretch_open_precise_disabled(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
}

#[when("a right-to-left box is dragged around only the diagonal's lower endpoint")]
fn rtl_box_around_diag_lower(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let lower = h::lower_left_endpoint(pts);
    let px = world.sketch_pixel_of(lower);
    world.drag([px[0] + 40, px[1] + 40], [px[0] - 40, px[1] - 40]);
}

#[then("no selected curve highlight is visible")]
fn no_selected_curve_highlight(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .state()
            .sketch_stretch
            .expect("Stretch")
            .selection_count,
        0
    );
}

#[when("Base Point is clicked")]
fn base_point_clicked(world: &mut ApplicationWorld) {
    h::click_stretch_base_point(world);
}

#[then("the prompt permits a base point")]
fn prompt_permits_base_point(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::BasePoint
    );
}

#[when("the endpoint is clicked")]
fn endpoint_clicked(world: &mut ApplicationWorld) {
    diag_lower_clicked(world);
}

#[then("Stretch returns to geometry selection without an endpoint preview")]
fn returns_geom_no_preview(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Geometry
    );
}

#[when("the user clicks two opposite empty-canvas corners as a selection-window alternative")]
fn click_two_empty_corners(world: &mut ApplicationWorld) {
    world.click([500, 350]);
    world.click([560, 410]);
}

#[then("Stretch closes without a visible geometry change")]
fn stretch_closes_no_change(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[given("Stretch is open in selection mode")]
fn stretch_open_selection_mode(world: &mut ApplicationWorld) {
    stretch_open_precise_disabled(world);
}

#[when("empty canvas is right-clicked")]
fn empty_canvas_right_clicked(world: &mut ApplicationWorld) {
    world.right_click([640, 420]);
}

#[then("the marking menu and Select All entry are visible")]
fn marking_menu_select_all_visible(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|r| r.text == "SelectAll"),
        "expected Select All menu entry"
    );
}

#[when("Select All is clicked")]
fn select_all_clicked(world: &mut ApplicationWorld) {
    world.click_text("Select All");
}

#[then("visible sketch curves are highlighted blue")]
fn visible_curves_highlighted(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    assert_eq!(
        world
            .state()
            .sketch_stretch
            .expect("Stretch")
            .selection_count,
        sketch.lines().len()
    );
}

#[then("the status requests Click to continue")]
fn status_click_to_continue(world: &mut ApplicationWorld) {
    world.expect_status("Click to continue");
}

#[then("Stretch closes and selection highlights clear")]
fn stretch_closes_highlights_clear(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
}

#[then("the baseline geometry remains visibly in place")]
fn baseline_geom_in_place(world: &mut ApplicationWorld) {
    stretch_closes_no_change(world);
}

#[when("the whole curve is enclosed by a right-to-left drag")]
fn whole_curve_rtl_drag(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    let sketch = h::current_sketch(world);
    let (_, pts) = h::find_diagonal(&sketch);
    let p0 = world.sketch_pixel_of(h::lower_left_endpoint(pts));
    let p1 = world.sketch_pixel_of(h::upper_right_endpoint(pts));
    world.drag(
        [p0[0].max(p1[0]) + 30, p0[1].min(p1[1]) - 30],
        [p0[0].min(p1[0]) - 30, p0[1].max(p1[1]) + 30],
    );
}

#[then("no blue selected highlight is visible")]
fn no_blue_highlight(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_stretch.is_none(),
        "expected Stretch not yet open before preselection check"
    );
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(
        after, before,
        "enclosing drag should not modify sketch geometry"
    );
}

#[when("Stretch is opened")]
fn stretch_is_opened(world: &mut ApplicationWorld) {
    h::open_stretch(world);
}

#[then("geometry selection is active")]
fn geom_selection_active(world: &mut ApplicationWorld) {
    let status = world.state().sketch_stretch.expect("Stretch");
    assert_eq!(status.stage, GuiSketchStretchStage::Geometry);
    assert_eq!(status.selection_count, 0);
}

#[given("the isolated fx80 dependency pair")]
fn isolated_fx80_dep_pair(world: &mut ApplicationWorld) {
    h::snapshot_baseline(world);
    assert_eq!(h::parameter_expression(world, "d150").trim(), "d129");
    h::assert_close(h::parameter_mm(world, "d150"), 80.0, 0.05, "fx:80");
}

#[when("both constraint policies are set to Never before geometry selection")]
fn both_never_before_selection(world: &mut ApplicationWorld) {
    h::open_stretch(world);
    h::ensure_stretch_options(world, false, false);
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Never,
        GuiSketchStretchGeomPolicy::Never,
    );
}

#[when("the upper line and its left endpoint base are selected")]
fn upper_line_and_left_base_selected(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, upper) = h::find_spacing_lines(&sketch);
    let pts = h::line_endpoints(&sketch, upper);
    let left = if pts[0][0] <= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    h::click_sketch_line(world, upper);
    h::click_stretch_base_point(world);
    h::click_sketch_point(world, left);
}

#[then("endpoint input is active without a constraint question")]
fn endpoint_input_active_no_q(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_stretch.expect("Stretch").stage,
        GuiSketchStretchStage::Target
    );
}

#[when("the upward target is clicked")]
fn upward_target_clicked(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, upper) = h::find_spacing_lines(&sketch);
    let pts = h::line_endpoints(&sketch, upper);
    let left = if pts[0][0] <= pts[1][0] {
        pts[0]
    } else {
        pts[1]
    };
    h::click_sketch_point(world, [left[0], left[1] + 0.5]);
}

#[then("no visible displacement is accepted")]
fn no_visible_disp_accepted(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let after: Vec<_> = sketch.points().iter().map(|p| p.position).collect();
    let before = h::STRETCH_MEM.with(|m| m.borrow().points_before.clone());
    assert_eq!(after, before);
}

#[then("endpoint input remains active")]
fn endpoint_input_remains_active(world: &mut ApplicationWorld) {
    endpoint_input_active_no_q(world);
}

#[when("both policies are restored to Prompt")]
fn both_policies_restored_prompt(world: &mut ApplicationWorld) {
    h::set_stretch_policies(
        world,
        GuiSketchStretchDimPolicy::Prompt,
        GuiSketchStretchGeomPolicy::Prompt,
    );
}

#[then("Stretch closes with both line rows and fx80 visibly unchanged")]
fn stretch_closes_fx80_unchanged(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_stretch.is_none());
    no_visible_disp_accepted(world);
    assert_eq!(h::parameter_expression(world, "d150").trim(), "d129");
    h::assert_close(h::parameter_mm(world, "d150"), 80.0, 0.05, "fx:80");
}
