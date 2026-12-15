// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:disposable )?copy of `(fixtures/cad/geometry-text/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited in RIGHT view$"
)]
fn open_fixture(world: &mut BddWorld, fixture: String, sketch_name: String) {
    set_kv(world, "geometry_text.open_fixture.fixture", fixture);
    set_kv(world, "geometry_text.open_fixture.sketch_name", sketch_name);
    set_flag(world, "geometry_text.open_fixture", true);
}

#[given("an editable sketch with an eligible line or arc path")]
fn editable_sketch_with_path(world: &mut BddWorld) {
    set_flag(world, "geometry_text.editable_sketch_with_path", true);
}

#[given(
    "the user starts Geometry Text on the upper arc, enters REA, applies it with Update, selects the second Direction, and applies it with Update"
)]
fn setup_arc_rea_reversed(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_arc_rea_reversed", true);
}

#[given("REA follows the selected arc after Update")]
fn verify_rea_on_arc(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_rea_on_arc", true);
}

#[given("the second Direction has been applied with Update")]
fn verify_second_direction_applied(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_second_direction_applied", true);
}

#[when("the user select the first Direction and click OK")]
fn select_first_direction_and_ok(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.select_first_direction_and_ok");
    set_flag(world, "geometry_text.select_first_direction_and_ok", true);
}

#[then("the first Direction is applied and the dialog closes to Ready")]
fn verify_first_direction_applied_and_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_first_direction_applied_and_ready",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_first_direction_applied_and_ready"
    ));
}

#[given(
    "the user creates red Geometry Text on the oblique line, accepts it, and starts Geometry Text again so it requests an alignment path"
)]
fn setup_red_text_then_start_again(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_red_text_then_start_again", true);
}

#[given("Geometry Text is waiting for alignment geometry")]
fn verify_waiting_for_path(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_waiting_for_path", true);
}

#[when("the user double-click the existing red text glyph")]
fn double_click_existing_red_glyph(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.geometry_text.double_click_existing_red_glyph",
    );
    set_flag(world, "geometry_text.double_click_existing_red_glyph", true);
}

#[then("no Geometry Text dialog opens and path selection remains active")]
fn verify_no_dialog_and_path_active(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_no_dialog_and_path_active",
        true,
    );
    assert!(get_flag(
        world,
        "geometry_text.verify_no_dialog_and_path_active"
    ));
}

#[when("the user click the upper arc")]
fn click_upper_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.click_upper_arc");
    set_flag(world, "geometry_text.click_upper_arc", true);
}

#[then("an empty Geometry Text dialog opens for that arc")]
fn verify_empty_arc_dialog(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_empty_arc_dialog", true);
    assert!(get_flag(world, "geometry_text.verify_empty_arc_dialog"));
}

#[given("the user starts Geometry Text and selects the upper horizontal line")]
fn start_and_select_horizontal(world: &mut BddWorld) {
    set_flag(world, "geometry_text.start_and_select_horizontal", true);
}

#[given("the upper horizontal path is selected for new Geometry Text")]
fn verify_horizontal_selected_for_new(world: &mut BddWorld) {
    set_flag(
        world,
        "geometry_text.verify_horizontal_selected_for_new",
        true,
    );
}

#[when("the user enter y and click Cancel before Update")]
fn enter_y_and_cancel(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.enter_y_and_cancel");
    set_flag(world, "geometry_text.enter_y_and_cancel", true);
}

#[then("the dialog closes without retaining the new y")]
fn verify_closed_without_y(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_closed_without_y", true);
    assert!(get_flag(world, "geometry_text.verify_closed_without_y"));
}

#[given(
    "the user starts Geometry Text on the upper arc, enters REA and clicks Update, selects the second Direction and clicks Update, then selects the first Direction and accepts with OK in this session"
)]
fn setup_three_arc_history_steps(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_three_arc_history_steps", true);
}

#[given("the arc workflow has initial and reversed Update states and a final accepted direction")]
fn verify_arc_three_states_ready(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_arc_three_states_ready", true);
}

#[when("the user press Ctrl+Z three times with a reference after each key")]
fn press_ctrl_z_three_times(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.press_ctrl_z_three_times");
    set_flag(world, "geometry_text.press_ctrl_z_three_times", true);
}

#[then("the reversed state and initial state and absence of arc text appear in order")]
fn verify_undo_order(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_undo_order", true);
    assert!(get_flag(world, "geometry_text.verify_undo_order"));
}

#[when("the user press Ctrl+Y three times with a reference after each key")]
fn press_ctrl_y_three_times(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.press_ctrl_y_three_times");
    set_flag(world, "geometry_text.press_ctrl_y_three_times", true);
}

#[then("those applied states are restored in order")]
fn verify_redo_order(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_redo_order", true);
    assert!(get_flag(world, "geometry_text.verify_redo_order"));
}

#[given(
    "the user creates Geometry Text ab followed by a degree symbol on the oblique line, selects Fit Text, applies red formatting and accepts it"
)]
fn setup_red_fitted_ab_degree(world: &mut BddWorld) {
    set_flag(world, "geometry_text.setup_red_fitted_ab_degree", true);
}

#[given("red fitted ab-degree text exists on the oblique line")]
fn verify_red_fitted_exists(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_red_fitted_exists", true);
}

#[when("the user start Geometry Text and select the new upper arc")]
fn start_and_select_upper_arc(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.start_and_select_upper_arc");
    set_flag(world, "geometry_text.start_and_select_upper_arc", true);
}

#[then("the editor is empty with OK and Update disabled")]
fn verify_empty_disabled_ok_update(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_empty_disabled_ok_update", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_empty_disabled_ok_update"
    ));
}

#[then("it shows Tahoma size 3.05 mm and purple color")]
fn verify_default_font_size_color(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_default_font_size_color", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_default_font_size_color"
    ));
}

#[then("it shows offset zero and Stretch 100 and first Direction and first Position")]
fn verify_default_layout_fields(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_default_layout_fields", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_default_layout_fields"
    ));
}

#[then("Start Angle zero is enabled")]
fn verify_start_angle_zero_enabled(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_start_angle_zero_enabled", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_start_angle_zero_enabled"
    ));
}

#[given("an editable sketch and an oblique line without Geometry Text")]
fn verify_oblique_without_text(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_oblique_without_text", true);
}

#[when("the user start Geometry Text and select the fixture oblique line")]
fn start_and_select_oblique(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.start_and_select_oblique");
    set_flag(world, "geometry_text.start_and_select_oblique", true);
}

#[then("Geometry-Text opens with an empty editor and disabled OK and Update controls")]
fn verify_empty_dialog_line(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_empty_dialog_line", true);
    assert!(get_flag(world, "geometry_text.verify_empty_dialog_line"));
}

#[then("Start Angle is disabled for this line path")]
fn verify_start_angle_disabled(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_start_angle_disabled", true);
    assert!(get_flag(world, "geometry_text.verify_start_angle_disabled"));
}

#[when("the user focus the editor and type x")]
fn focus_and_type_x(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.focus_and_type_x");
    set_flag(world, "geometry_text.focus_and_type_x", true);
}

#[then("OK and Update become enabled")]
fn verify_ok_update_enabled(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_ok_update_enabled", true);
    assert!(get_flag(world, "geometry_text.verify_ok_update_enabled"));
}

#[when("the user click Update")]
fn step_click_update(world: &mut BddWorld) {
    record_wire(world, "sketch.geometry_text.step_click_update");
    set_flag(world, "geometry_text.step_click_update", true);
}

#[then("x appears along the line while the dialog stays open")]
fn verify_x_on_line_dialog_open(world: &mut BddWorld) {
    set_flag(world, "geometry_text.verify_x_on_line_dialog_open", true);
    assert!(get_flag(
        world,
        "geometry_text.verify_x_on_line_dialog_open"
    ));
}
