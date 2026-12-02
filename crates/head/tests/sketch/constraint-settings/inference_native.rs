// SPDX-License-Identifier: GPL-2.0-only
//! Compare inferred horizontal constraints using repeatable native clicks (#4158).
use super::super::ApplicationWorld;
use cucumber::{given, then, when};
use oblikovati_model::sketch::PlanarConstraint;
use std::cell::RefCell;

const TEST_CLICKS: [[i32; 2]; 2] = [[620, 300], [840, 302]];
const SCENARIO_CLICKS: [[i32; 2]; 2] = [[620, 300], [820, 302]];

#[derive(Default)]
struct InferenceScenarioState {
    clicks: [[i32; 2]; 2],
    glyph_during_creation: Option<String>,
}

thread_local! {
    static SCENARIO_STATE: RefCell<InferenceScenarioState> =
        RefCell::new(InferenceScenarioState::default());
}

#[given(
    "a disposable copy of `fixtures/cad/constraint-settings/empty-yz.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_empty_yz_right_view(world: &mut ApplicationWorld) {
    SCENARIO_STATE.with(|slot| *slot.borrow_mut() = InferenceScenarioState::default());
    super::constraint_settings_inference::open_disposable_sketch_fixture(
        world,
        "fixtures/cad/constraint-settings/empty-yz.opd",
    );
    assert!(world.edited_geometry().lines().is_empty());
}

#[given("Precise Input is active in Y-coordinate and X-axis-angle mode")]
fn precise_input_y_and_angle(world: &mut ApplicationWorld) {
    world.select_line_tool();
    world.pump(Vec::new());
    prepare_precise_input(world);
    press_escape(world);
}

fn scroll_application_options_to(world: &mut ApplicationWorld, label: &str) {
    use oblikovati_viewport::{ViewportEvent, ViewportInput};
    let Some((position, size)) = super::super::diagnostics::window_geometry("Application Options")
    else {
        panic!("expected Application Options window to be open");
    };
    let at = super::super::diagnostics::pointer_pixels([
        position[0] + size[0] * 0.5,
        position[1] + size[1] * 0.5,
    ]);
    for _ in 0..8 {
        if world.shows(label) {
            return;
        }
        world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
            position: at,
            modifiers: Default::default(),
        })]);
        world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
            position: at,
            notches: -2,
        })]);
        world.pump(Vec::new());
    }
}

#[given("Show constraints for selected objects is enabled")]
fn enable_show_constraints_for_selected(world: &mut ApplicationWorld) {
    world.open_application_options();
    scroll_application_options_to(world, "Show constraints for selected objects");
    if !world.checked("Show constraints for selected objects") {
        world.click_text("Show constraints for selected objects");
        world.click_text("Apply");
    }
    world.close_application_options();
    world.click_text("Sketch");
    world.pump(Vec::new());
    assert!(
        world
            .state()
            .sketch_options
            .expect("expected sketch options")
            .show_constraints_for_selected_objects
    );
}

#[given("Infer constraints is unchecked")]
fn uncheck_infer_constraints(world: &mut ApplicationWorld) {
    set_inference(world, false);
    assert!(
        !world
            .state()
            .document_sketch_settings
            .expect("expected sketch settings")
            .infer_constraints
    );
}

#[given(
    "the viewport is framed so an isolated near-horizontal line can be drawn away from the origin"
)]
fn frame_isolated_near_horizontal(world: &mut ApplicationWorld) {
    let origin = world.sketch_pixel_of([0., 0.]);
    let mut start = SCENARIO_CLICKS[0];
    if (start[0] - origin[0]).abs() < 40 && (start[1] - origin[1]).abs() < 40 {
        start = [origin[0] + 80, origin[1] - 80];
    }
    let clicks = [start, [start[0] + 200, start[1] + 2]];
    SCENARIO_STATE.with(|slot| slot.borrow_mut().clicks = clicks);
}

#[when(
    "the user creates a line with two pointer clicks away from the origin, the second 200 pixels right and 2 pixels down from the first"
)]
fn create_near_horizontal_line_two_clicks(world: &mut ApplicationWorld) {
    let clicks = SCENARIO_STATE.with(|slot| slot.borrow().clicks);
    place_line_without_escape(world, clicks);
}

#[when("exit Line and select the segment with Show constraints for selected objects enabled")]
fn exit_line_and_select_segment(world: &mut ApplicationWorld) {
    press_escape(world);
    assert_eq!(world.edited_geometry().lines().len(), 1);
    let mid = world.line_point(0, 0.5);
    click_pixel(world, mid);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let line = world.edited_geometry().lines()[0].id;
    assert_eq!(
        world.state().sketch_selection.entities,
        [(edit.sketch, line)]
    );
}

#[then("no constraint glyph is visible in that selection frame")]
fn no_constraint_glyph_visible(world: &mut ApplicationWorld) {
    assert_eq!(horizontal_constraints(world), 0);
    assert!(
        world.app().owner.sketch_constraint_marks().is_empty(),
        "expected no visible constraint glyph"
    );
    world.expect_no_annotation("H");
}

#[when("the user undoes the segment")]
fn undo_created_segment(world: &mut ApplicationWorld) {
    #[cfg(target_os = "linux")]
    {
        super::super::x11_input::focus_window();
        super::super::x11_input::press_control_letter(b'z');
        world.pump(Vec::new());
    }
    #[cfg(not(target_os = "linux"))]
    world.undo();
    assert!(world.edited_geometry().lines().is_empty());
}

#[when("restores Infer constraints and Persist constraints with Horizontal inference enabled")]
fn restore_inference_and_horizontal(world: &mut ApplicationWorld) {
    world.open_application_options();
    world.click_text("Constraint Settings");
    world.click_text("Inference");
    if !world.checked("Infer constraints") {
        world.click_text("Infer constraints");
    }
    if !world.checked("Persist constraints") {
        world.click_text("Persist constraints");
    }
    if !world.checked("Horizontal") {
        world.click_text("Horizontal");
    }
    let point = world.run_in_window("Constraint Settings", "OK").center();
    world.click(super::super::diagnostics::pointer_pixels(point));
    world.close_application_options();
    world.click_text("Sketch");
    world.pump(Vec::new());
}

#[when("the user creates a replacement line using the same pointer locations and viewport framing")]
fn create_replacement_line(world: &mut ApplicationWorld) {
    let clicks = SCENARIO_STATE.with(|slot| slot.borrow().clicks);
    place_line_without_escape(world, clicks);
    let marks = world.app().owner.sketch_constraint_marks();
    let during = marks
        .iter()
        .find(|mark| world.frame.runs.iter().any(|run| run.text == mark.text))
        .map(|mark| mark.text.clone());
    SCENARIO_STATE.with(|slot| slot.borrow_mut().glyph_during_creation = during);
    press_escape(world);
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[then("a constraint glyph appears during creation and after Escape")]
fn glyph_during_creation_and_after_escape(world: &mut ApplicationWorld) {
    let during = SCENARIO_STATE.with(|slot| slot.borrow().glyph_during_creation.clone());
    let marks = world.app().owner.sketch_constraint_marks();
    let constraints = world.edited_geometry().constraints().to_vec();
    let glyph = during.unwrap_or_else(|| {
        panic!(
            "expected a constraint glyph during line creation; marks={marks:?}, constraints={constraints:?}"
        )
    });
    assert!(
        constraints.iter().any(|item| matches!(
            item.relation,
            PlanarConstraint::LineHorizontal { .. } | PlanarConstraint::LineVertical { .. }
        )),
        "expected an inferred axis constraint, got {constraints:?}"
    );
    world.expect_annotation(&glyph);
}

#[then("the selection popup identifies a Constraint")]
fn selection_popup_identifies_constraint(world: &mut ApplicationWorld) {
    let glyph = SCENARIO_STATE
        .with(|slot| slot.borrow().glyph_during_creation.clone())
        .expect("expected recorded constraint glyph");
    let center = world.exact_run_center(&glyph);
    move_and_click_pixel(world, center);
    world.expect_text("1. Constraint (Sketch1)");
}

#[cfg(target_os = "linux")]
#[test]
fn inference_toggle_changes_the_same_native_line_gesture() {
    let mut world = ApplicationWorld::new();
    world.start_sketch_on("XY Plane");
    set_inference(&mut world, false);
    draw_near_horizontal_line(&mut world);
    assert_eq!(horizontal_constraints(&mut world), 0);
    super::super::x11_input::press_control_letter(b'z');
    world.pump(Vec::new());
    assert!(world.edited_geometry().lines().is_empty());
    set_inference(&mut world, true);
    draw_near_horizontal_line(&mut world);
    assert_eq!(horizontal_constraints(&mut world), 1);
    world.close();
}

fn set_inference(world: &mut ApplicationWorld, enabled: bool) {
    world.open_application_options();
    world.click_text("Constraint Settings");
    world.click_text("Inference");
    if world.checked("Infer constraints") != enabled {
        world.click_text("Infer constraints");
    }
    if enabled && !world.checked("Persist constraints") {
        world.click_text("Persist constraints");
    }
    let point = world.run_in_window("Constraint Settings", "OK").center();
    world.click(super::super::diagnostics::pointer_pixels(point));
    world.close_application_options();
    world.click_text("Sketch");
    world.pump(Vec::new());
}

#[cfg(target_os = "linux")]
fn draw_near_horizontal_line(world: &mut ApplicationWorld) {
    super::super::x11_input::focus_window();
    let line = super::super::diagnostics::pointer_pixels(world.run("Line").center());
    super::super::x11_input::click(line);
    world.pump(Vec::new());
    world.expect_status("Select start of line");
    prepare_precise_input(world);
    for point in TEST_CLICKS {
        super::super::x11_input::click(point);
        world.pump(Vec::new());
    }
    super::super::x11_input::press_escape();
    world.pump(Vec::new());
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

fn place_line_without_escape(world: &mut ApplicationWorld, clicks: [[i32; 2]; 2]) {
    let line = super::super::diagnostics::pointer_pixels(world.run("Line").center());
    click_pixel(world, line);
    world.expect_status("Select start of line");
    for point in clicks {
        click_pixel(world, point);
    }
    world.pump(Vec::new());
}

fn click_pixel(world: &mut ApplicationWorld, point: [i32; 2]) {
    #[cfg(target_os = "linux")]
    {
        super::super::x11_input::focus_window();
        super::super::x11_input::click(point);
    }
    #[cfg(not(target_os = "linux"))]
    world.sketch_click(point);
    world.pump(Vec::new());
}

fn move_and_click_pixel(world: &mut ApplicationWorld, point: [i32; 2]) {
    #[cfg(target_os = "linux")]
    {
        super::super::x11_input::focus_window();
        super::super::x11_input::move_pointer(point);
        world.pump(Vec::new());
        super::super::x11_input::click(point);
    }
    #[cfg(not(target_os = "linux"))]
    {
        world.pump(vec![super::super::world::pointer_motion(point)]);
        world.sketch_click(point);
    }
    world.pump(Vec::new());
}

fn press_escape(world: &mut ApplicationWorld) {
    #[cfg(target_os = "linux")]
    {
        super::super::x11_input::focus_window();
        super::super::x11_input::press_escape();
        world.pump(Vec::new());
    }
    #[cfg(not(target_os = "linux"))]
    world.escape();
}

fn horizontal_constraints(world: &mut ApplicationWorld) -> usize {
    world
        .edited_geometry()
        .constraints()
        .iter()
        .filter(|item| matches!(item.relation, PlanarConstraint::LineHorizontal { .. }))
        .count()
}

fn prepare_precise_input(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry("Precise Input").is_none() {
        world.open_precise_input();
    }
    let mode = world.run_in_window("Precise Input", "Mode").center();
    world.click(super::super::diagnostics::pointer_pixels(mode));
    world.pump(Vec::new());
    world.click_text("Y coordinate and X axis angle");
    world.pump(Vec::new());
    let _ = world.precise_field_position("Y");
    let _ = world.precise_field_position("Angle");
}
