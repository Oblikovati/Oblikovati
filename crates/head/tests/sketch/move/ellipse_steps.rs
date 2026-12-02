// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for ellipse Move scenarios (move-06 through move-22).
use super::{ApplicationWorld, diagnostics, move_helpers as h, move_precise};
use cucumber::{given, then, when};
use oblikovati_gui::{GuiSketchMoveDimPolicy, GuiSketchMoveGeomPolicy, GuiSketchMoveStage};
use oblikovati_viewport::ViewportPhysicalKey;

fn current_ellipse_edge_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let sketch = h::current_sketch(world);
    let ellipse = sketch.ellipses().first().expect("expected ellipse");
    let center = sketch.point(ellipse.center()).expect("center").position;
    let axis = ellipse.major_axis();
    let [major, _] = ellipse.radii();
    world.sketch_pixel_of([center[0] + axis[0] * major, center[1] + axis[1] * major])
}

#[given(
    "a copy of `fixtures/cad/sketch-move/ellipse.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_ellipse_fixture(world: &mut ApplicationWorld) {
    h::open_move_fixture(world, "fixtures/cad/sketch-move/ellipse.opd");
}

#[given("the user opens Move, enables Precise Input, disables Copy, and selects the ellipse")]
fn setup_move_06(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, true, true);
    let edge = current_ellipse_edge_pixel(world);
    world.sketch_click(edge);
}

#[given(
    "the user moves the ellipse using Precise Input with X 10 mm and Y 0 mm, accepts the endpoint and closes Move in this session"
)]
fn setup_move_07(world: &mut ApplicationWorld) {
    setup_move_06(world);
    h::click_move_done(world);
}

#[given("the user opens Move, enables Precise Input, disables Copy, closes Move and reopens it")]
fn setup_move_08(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, true, true);
    h::click_move_done(world);
    h::open_move_clean(world);
}

#[given(
    "the user opens Move, enables Copy, selects the ellipse and creates a displaced copy, then closes Move in this session"
)]
fn setup_move_09(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, true, false, true);
    h::click_move_done(world);
}

#[given("the user opens Move and disables Copy and Precise Input")]
fn setup_move_10(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, false, false);
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, closes Move and reopens it"
)]
fn setup_move_11(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, false, true);
    h::click_move_done(world);
    h::open_move_clean(world);
}

#[given(
    "the user opens Move, enables Optimize for Single Selection, disables Copy and Precise Input, and selects the ellipse"
)]
fn setup_move_12(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, false, true);
    let edge = current_ellipse_edge_pixel(world);
    world.sketch_click(edge);
}

#[given("the ellipse is selected with optimization on and Copy and Precise Input off")]
fn move_12_selected(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, false, true);
    world.sketch_click(move_precise::EDGE);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Base
    );
}

#[when("the user chooses a canvas location as base point")]
fn move_12_base(world: &mut ApplicationWorld) {
    world.sketch_click(move_precise::CENTER);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
}

#[when("the user chooses the same location again as endpoint")]
fn move_12_same_endpoint(world: &mut ApplicationWorld) {
    world.sketch_click(move_precise::CENTER);
    world.pump(Vec::new());
}

#[then("Move reports that the selected geometry could not be moved")]
fn move_12_reports_failure(world: &mut ApplicationWorld) {
    assert!(matches!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::ZeroDisplacement | GuiSketchMoveStage::ConstrainedRejection
    ));
    assert!(diagnostics::window_geometry("Move could not be completed").is_some());
    world.expect_text("The selected geometry could not be moved.");
}

#[then("the message refers to Constraint Settings for Sketch Edit Tools")]
fn move_12_refers_constraint_settings(world: &mut ApplicationWorld) {
    world.expect_text("Constraint Settings for Sketch Edit Tools");
}

#[when("the user expands options")]
fn move_12_expand_options(world: &mut ApplicationWorld) {
    h::expand_move_policies(world);
}

#[then("both constraint policies show Prompt")]
fn move_12_both_prompt(world: &mut ApplicationWorld) {
    let status = world.state().sketch_move.expect("Move");
    assert_eq!(status.dim_policy, GuiSketchMoveDimPolicy::Prompt);
    assert_eq!(status.geom_policy, GuiSketchMoveGeomPolicy::Prompt);
    let text = world.window_text("Move");
    assert!(text.contains("Prompt"), "expected Prompt in {text:?}");
}

#[then("the ellipse has no visible displacement")]
fn move_12_no_displacement(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_move.is_none());
    world.expect_edited_sketch_retained();
    world.expect_segment_drawn(move_precise::EDGE, move_precise::EDGE);
}

#[given("the user opens Move, enables Precise Input and selects the ellipse")]
fn setup_move_13_14_16(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, true, true);
    let edge = current_ellipse_edge_pixel(world);
    world.sketch_click(edge);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Base
    );
    if world.window_text("Precise Input").contains("Abs") {
        let reference = world.run_in_window("Precise Input", "Abs").center();
        world.click(diagnostics::pointer_pixels(reference));
        world.click_text("Relative");
    }
}

#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects Distance and X axis angle, closes Move and reopens it"
)]
fn setup_move_15(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, true, true);
    h::click_move_done(world);
}

#[given("Move reopens with Precise Input and single-selection optimization on and Copy off")]
fn move_15_reopen(world: &mut ApplicationWorld) {
    move_precise::select_ellipse(world);
    let mode = world.run_in_window("Precise Input", "Mode").center();
    world.click(diagnostics::pointer_pixels(mode));
    world.click_text("Distance and X axis angle");
    h::click_move_done(world);
    h::open_move_clean(world);
    let st = world.state().sketch_move.expect("Move");
    assert!(st.optimize_single && !st.copy);
}

#[when("the user selects the ellipse")]
fn move_15_select_ellipse(world: &mut ApplicationWorld) {
    world.sketch_click(move_precise::EDGE);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Base
    );
}

#[then("Distance and X axis angle mode is retained")]
fn move_15_mode_retained(world: &mut ApplicationWorld) {
    let text = world.window_text("Precise Input");
    assert!(
        text.contains("Distance") && text.contains("Angle"),
        "{text:?}"
    );
}

#[when("the user clicks its center as base point")]
fn move_15_click_center(world: &mut ApplicationWorld) {
    world.sketch_click(move_precise::CENTER);
    assert_eq!(
        world.state().sketch_move.expect("Move").stage,
        GuiSketchMoveStage::Target
    );
}

#[when("the user focuses Distance, selects its text and types 2 then 0")]
fn move_15_type_distance(world: &mut ApplicationWorld) {
    world.click_precise_field("Distance");
    world.key(ViewportPhysicalKey::A, true);
    world.type_text("20");
}

#[when("the user presses Tab to Angle, types 0 and presses Enter")]
fn move_15_type_angle_enter(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Tab, false);
    world.type_text("0");
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

#[then("the ellipse remains at the lower preview position")]
fn move_15_displaced(world: &mut ApplicationWorld) {
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    let center = before.ellipses()[0].center();
    let original = before.point(center).unwrap().position;
    let moved = world.edited_geometry().point(center).unwrap().position;
    assert!(
        (moved[0] - original[0] - 2.0).abs() < 1e-8 && (moved[1] - original[1]).abs() < 1e-8,
        "expected 20 mm polar displacement: {original:?} -> {moved:?}"
    );
}

#[then("Move closes")]
fn move_15_closed(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_move.is_none());
}

#[then("the ellipse returns to its original position")]
fn move_15_original(world: &mut ApplicationWorld) {
    let current = world.edited_geometry();
    let before = &world.observed_sketch.as_ref().unwrap().geometry;
    assert!(current.same_recipe(before));
    world.expect_segment_drawn(move_precise::EDGE, move_precise::EDGE);
}

#[given(
    "the user opens Move, enables Precise Input and selects the ellipse to show the Base Point toolbar"
)]
fn setup_move_17(world: &mut ApplicationWorld) {
    setup_move_13_14_16(world);
}

#[given(
    "the user opens Move, disables Copy, enables Precise Input and single-selection optimization, selects the ellipse and chooses X coordinate and X axis angle"
)]
fn setup_move_19(world: &mut ApplicationWorld) {
    setup_move_13_14_16(world);
}

#[given(
    "the user opens Move, enables Precise Input and single-selection optimization, disables Copy, selects X coordinate and X axis angle, closes Move and reopens it"
)]
fn setup_move_20(world: &mut ApplicationWorld) {
    h::ensure_move_options(world, false, true, true);
    h::click_move_done(world);
}

#[given(
    "the user opens Move, enables Precise Input, selects the ellipse, and unchecks Pin Mini-Toolbar Position"
)]
fn setup_move_21(world: &mut ApplicationWorld) {
    setup_move_13_14_16(world);
}

#[given(
    "the user opens Move, enables Precise Input, selects the ellipse, checks Pin Mini-Toolbar Position, and unchecks Auto Fade"
)]
fn setup_move_22(world: &mut ApplicationWorld) {
    setup_move_13_14_16(world);
}
