// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01–07: arc direction, path selection vs glyph double-click, cancel, undo/redo, defaults.
use super::super::super::{ApplicationWorld, x11_input};
use super::helpers::{
    OBSERVED_BOUNDS, OBSERVED_HISTORY_STATES, apply_red_formatting, click_cancel,
    click_dialog_button, click_ok, click_path, click_update, current_draft, double_click_text,
    focus_content_editor, horizontal_line_id, oblique_line_id, open_geometry_text_fixture,
    run_enabled_in_window, sample_text_bounds, send_action, send_draft, start_geometry_text,
    type_ascii, upper_arc_id,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchGeometryTextAction;
use oblikovati_model::sketch::{GeometryTextDirection, GeometryTextPosition};

#[given(
    regex = r"^a (?:disposable )?copy of `(fixtures/cad/geometry-text/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited in RIGHT view$"
)]
fn open_fixture(world: &mut ApplicationWorld, fixture: String, sketch_name: String) {
    open_geometry_text_fixture(world, &fixture, &sketch_name);
}

#[given("an editable sketch with an eligible line or arc path")]
fn editable_sketch_with_path(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_some());
    let geom = world.edited_geometry();
    assert!(!geom.lines().is_empty() || !geom.arcs().is_empty());
}

// --- Scenario 01 ---

#[given(
    "the user starts Geometry Text on the upper arc, enters REA, applies it with Update, selects the second Direction, and applies it with Update"
)]
fn setup_arc_rea_reversed(world: &mut ApplicationWorld) {
    let arc = upper_arc_id(world);
    start_geometry_text(world);
    click_path(world, arc);
    let mut draft = current_draft(world);
    draft.content = "REA".into();
    send_draft(world, draft);
    click_update(world);
    click_dialog_button(world, "Direction 2");
    click_update(world);
}

#[given("REA follows the selected arc after Update")]
fn verify_rea_on_arc(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    assert_eq!(geom.texts()[0].style.content, "REA");
}

#[given("the second Direction has been applied with Update")]
fn verify_second_direction_applied(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let layout = geom.texts()[0].geometry_path.as_ref().unwrap();
    assert_eq!(layout.direction, GeometryTextDirection::Reverse);
}

#[when("the user select the first Direction and click OK")]
fn select_first_direction_and_ok(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Direction 1");
    click_ok(world);
}

#[then("the first Direction is applied and the dialog closes to Ready")]
fn verify_first_direction_applied_and_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_none());
    world.expect_ready();
    let geom = world.edited_geometry();
    let layout = geom.texts()[0].geometry_path.as_ref().unwrap();
    assert_eq!(layout.direction, GeometryTextDirection::Forward);
}

// --- Scenario 02 ---

#[given(
    "the user creates red Geometry Text on the oblique line, accepts it, and starts Geometry Text again so it requests an alignment path"
)]
fn setup_red_text_then_start_again(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    start_geometry_text(world);
    click_path(world, oblique);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    apply_red_formatting(&mut draft, 2, None, false, false, false);
    send_draft(world, draft);
    click_ok(world);
    world.expect_ready();
    start_geometry_text(world);
}

#[given("Geometry Text is waiting for alignment geometry")]
fn verify_waiting_for_path(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_none());
    assert!(!world.state().sketch_at_ready);
}

#[when("the user double-click the existing red text glyph")]
fn double_click_existing_red_glyph(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    double_click_text(world, &text);
}

#[then("no Geometry Text dialog opens and path selection remains active")]
fn verify_no_dialog_and_path_active(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_none());
    assert!(!world.state().sketch_at_ready);
}

#[when("the user click the upper arc")]
fn click_upper_arc(world: &mut ApplicationWorld) {
    let arc = upper_arc_id(world);
    click_path(world, arc);
}

#[then("an empty Geometry Text dialog opens for that arc")]
fn verify_empty_arc_dialog(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert!(draft.content.is_empty());
    assert!(draft.path_is_arc);
}

// --- Scenario 03 ---

#[given("the user starts Geometry Text and selects the upper horizontal line")]
fn start_and_select_horizontal(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
}

#[given("the upper horizontal path is selected for new Geometry Text")]
fn verify_horizontal_selected_for_new(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert!(!draft.path_is_arc);
    assert!(draft.content.is_empty());
}

#[when("the user enter y and click Cancel before Update")]
fn enter_y_and_cancel(world: &mut ApplicationWorld) {
    focus_content_editor(world);
    type_ascii(world, "y");
    assert_eq!(current_draft(world).content, "y");
    click_cancel(world);
}

#[then("the dialog closes without retaining the new y")]
fn verify_closed_without_y(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_none());
    assert!(world.edited_geometry().texts().is_empty());
}

// --- Scenario 04 ---

#[given(
    "the user starts Geometry Text on the upper arc, enters REA and clicks Update, selects the second Direction and clicks Update, then selects the first Direction and accepts with OK in this session"
)]
fn setup_three_arc_history_steps(world: &mut ApplicationWorld) {
    setup_arc_rea_reversed(world);
    click_dialog_button(world, "Direction 1");
    click_ok(world);
    world.expect_ready();
}

#[given("the arc workflow has initial and reversed Update states and a final accepted direction")]
fn verify_arc_three_states_ready(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    assert_eq!(
        geom.texts()[0].geometry_path.as_ref().unwrap().direction,
        GeometryTextDirection::Forward
    );
}

#[when("the user press Ctrl+Z three times with a reference after each key")]
fn press_ctrl_z_three_times(world: &mut ApplicationWorld) {
    OBSERVED_HISTORY_STATES.with(|h| h.borrow_mut().clear());
    for _ in 0..3 {
        world.undo();
        let dir = world
            .edited_geometry()
            .texts()
            .first()
            .and_then(|t| t.geometry_path.as_ref())
            .map(|l| l.direction);
        OBSERVED_HISTORY_STATES.with(|h| h.borrow_mut().push(dir));
    }
}

#[then("the reversed state and initial state and absence of arc text appear in order")]
fn verify_undo_order(_world: &mut ApplicationWorld) {
    let states = OBSERVED_HISTORY_STATES.with(|h| h.borrow().clone());
    assert_eq!(
        states,
        vec![
            Some(GeometryTextDirection::Reverse),
            Some(GeometryTextDirection::Forward),
            None,
        ]
    );
}

#[when("the user press Ctrl+Y three times with a reference after each key")]
fn press_ctrl_y_three_times(world: &mut ApplicationWorld) {
    OBSERVED_HISTORY_STATES.with(|h| h.borrow_mut().clear());
    for _ in 0..3 {
        world.redo();
        let dir = world
            .edited_geometry()
            .texts()
            .first()
            .and_then(|t| t.geometry_path.as_ref())
            .map(|l| l.direction);
        OBSERVED_HISTORY_STATES.with(|h| h.borrow_mut().push(dir));
    }
}

#[then("those applied states are restored in order")]
fn verify_redo_order(_world: &mut ApplicationWorld) {
    let states = OBSERVED_HISTORY_STATES.with(|h| h.borrow().clone());
    assert_eq!(
        states,
        vec![
            Some(GeometryTextDirection::Forward),
            Some(GeometryTextDirection::Reverse),
            Some(GeometryTextDirection::Forward),
        ]
    );
}

// --- Scenario 05 ---

#[given(
    "the user creates Geometry Text ab followed by a degree symbol on the oblique line, selects Fit Text, applies red formatting and accepts it"
)]
fn setup_red_fitted_ab_degree(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    start_geometry_text(world);
    click_path(world, oblique);
    let mut draft = current_draft(world);
    draft.content = "ab°".into();
    draft.fit_to_path = true;
    apply_red_formatting(&mut draft, 3, None, false, false, false);
    send_draft(world, draft);
    click_ok(world);
    world.expect_ready();
}

#[given("red fitted ab-degree text exists on the oblique line")]
fn verify_red_fitted_exists(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    assert_eq!(geom.texts()[0].style.content, "ab°");
    assert!(geom.texts()[0].geometry_path.as_ref().unwrap().fit_to_path);
}

#[when("the user start Geometry Text and select the new upper arc")]
fn start_and_select_upper_arc(world: &mut ApplicationWorld) {
    let arc = upper_arc_id(world);
    start_geometry_text(world);
    click_path(world, arc);
}

#[then("the editor is empty with OK and Update disabled")]
fn verify_empty_disabled_ok_update(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert!(draft.content.is_empty());
    assert!(!run_enabled_in_window(world, "Geometry-Text", "OK"));
    assert!(!run_enabled_in_window(world, "Geometry-Text", "Update"));
}

#[then("it shows Tahoma size 3.05 mm and purple color")]
fn verify_default_font_size_color(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert_eq!(draft.family, "Tahoma");
    assert_eq!(draft.height_mm, "3.05");
    assert!(draft.formatting.runs.is_none());
}

#[then("it shows offset zero and Stretch 100 and first Direction and first Position")]
fn verify_default_layout_fields(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert_eq!(draft.offset_mm, "0");
    assert_eq!(draft.stretch_percent, "100");
    assert_eq!(draft.direction, GeometryTextDirection::Forward);
    assert_eq!(draft.position, GeometryTextPosition::First);
}

#[then("Start Angle zero is enabled")]
fn verify_start_angle_zero_enabled(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert!(draft.path_is_arc);
    assert_eq!(draft.start_angle_degrees, "0");
}

// --- Scenario 06 ---

#[given("an editable sketch and an oblique line without Geometry Text")]
fn verify_oblique_without_text(world: &mut ApplicationWorld) {
    let _ = oblique_line_id(world);
    assert!(world.edited_geometry().texts().is_empty());
}

#[when("the user start Geometry Text and select the fixture oblique line")]
fn start_and_select_oblique(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    start_geometry_text(world);
    click_path(world, oblique);
}

#[then("Geometry-Text opens with an empty editor and disabled OK and Update controls")]
fn verify_empty_dialog_line(world: &mut ApplicationWorld) {
    verify_empty_disabled_ok_update(world);
}

#[then("Start Angle is disabled for this line path")]
fn verify_start_angle_disabled(world: &mut ApplicationWorld) {
    assert!(!current_draft(world).path_is_arc);
}

#[when("the user focus the editor and type x")]
fn focus_and_type_x(world: &mut ApplicationWorld) {
    focus_content_editor(world);
    type_ascii(world, "x");
}

#[then("OK and Update become enabled")]
fn verify_ok_update_enabled(world: &mut ApplicationWorld) {
    assert!(!current_draft(world).content.is_empty());
    assert!(run_enabled_in_window(world, "Geometry-Text", "OK"));
    assert!(run_enabled_in_window(world, "Geometry-Text", "Update"));
}

#[when("the user click Update")]
fn step_click_update(world: &mut ApplicationWorld) {
    click_update(world);
}

#[then("x appears along the line while the dialog stays open")]
fn verify_x_on_line_dialog_open(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_some());
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    assert_eq!(geom.texts()[0].style.content, "x");
    let bounds = sample_text_bounds(world, &geom.texts()[0]);
    OBSERVED_BOUNDS.with(|b| *b.borrow_mut() = Some(bounds));
}

#[then("the dialog closes and x remains on the path at Ready")]
fn verify_closed_x_remains_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_none());
    world.expect_ready();
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    assert_eq!(geom.texts()[0].style.content, "x");
}

#[then("the applied x is removed")]
fn verify_x_removed(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().texts().is_empty());
}

#[then("x returns to the same visible line-path position")]
fn verify_x_returned_same_position(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    assert_eq!(geom.texts()[0].style.content, "x");
    let after = sample_text_bounds(world, &geom.texts()[0]);
    let before = OBSERVED_BOUNDS.with(|b| b.borrow().unwrap());
    for i in 0..4 {
        assert!((after[i] - before[i]).abs() < 1e-4);
    }
}

// --- Scenario 07 ---

#[given(
    "the user creates Geometry Text x on the oblique line, applies it with Update and closes the dialog"
)]
fn setup_x_on_oblique(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    start_geometry_text(world);
    click_path(world, oblique);
    let mut draft = current_draft(world);
    draft.content = "x".into();
    send_draft(world, draft);
    click_update(world);
    send_action(world, GuiSketchGeometryTextAction::Cancel);
}

#[given("a sketch with x already applied to a separate oblique line")]
fn verify_x_on_oblique(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    assert_eq!(geom.texts()[0].style.content, "x");
}

#[when("the user invoke Geometry Text and select the fixture horizontal line")]
fn invoke_and_select_horizontal(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
}

#[then("Geometry-Text opens with an empty editor")]
fn verify_empty_editor(world: &mut ApplicationWorld) {
    assert!(current_draft(world).content.is_empty());
}

#[when("the user focus the editor and type y")]
fn focus_and_type_y(world: &mut ApplicationWorld) {
    focus_content_editor(world);
    type_ascii(world, "y");
}

#[then("y appears in the editor and OK and Update become enabled")]
fn verify_y_in_editor_enabled(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).content, "y");
    assert!(run_enabled_in_window(world, "Geometry-Text", "OK"));
    assert!(run_enabled_in_window(world, "Geometry-Text", "Update"));
}

#[then("y is not yet displayed on the line")]
fn verify_y_not_yet_on_line(world: &mut ApplicationWorld) {
    assert!(
        world
            .edited_geometry()
            .texts()
            .iter()
            .all(|t| t.style.content != "y")
    );
}

#[when("the user click Cancel without Update or OK")]
fn click_cancel_without_update(world: &mut ApplicationWorld) {
    click_cancel(world);
}

#[then("the sketch returns Ready with no visible y text")]
fn verify_ready_no_y(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(
        world
            .edited_geometry()
            .texts()
            .iter()
            .all(|t| t.style.content != "y")
    );
}

#[then("the previously applied x remains")]
fn verify_x_remains(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    assert_eq!(geom.texts()[0].style.content, "x");
    let _ = x11_input::focus_window;
}
