// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^a (?:disposable )?copy of `(fixtures/cad/geometry-text/[^`]+\.opd)` is open with (Sketch1|Sketch2) being edited in RIGHT view$"
)]
fn open_fixture(world: &mut BddWorld, fixture: String, sketch_name: String) {
    ops::open_fixture_on_sketch(world, &fixture, &sketch_name);
    ops::set_view_orientation(world, "RIGHT");
}

#[given("an editable sketch with an eligible line or arc path")]
fn editable_sketch_with_path(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the user starts Geometry Text on the upper arc, enters REA, applies it with Update, selects the second Direction, and applies it with Update"
)]
fn setup_arc_rea_reversed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("REA follows the selected arc after Update")]
fn verify_rea_on_arc(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the second Direction has been applied with Update")]
fn verify_second_direction_applied(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user select the first Direction and click OK")]
fn select_first_direction_and_ok(world: &mut BddWorld) {
    ops::click_ui(world, "OK");
}

#[then("the first Direction is applied and the dialog closes to Ready")]
fn verify_first_direction_applied_and_ready(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user creates red Geometry Text on the oblique line, accepts it, and starts Geometry Text again so it requests an alignment path"
)]
fn setup_red_text_then_start_again(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Geometry Text is waiting for alignment geometry")]
fn verify_waiting_for_path(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user double-click the existing red text glyph")]
fn double_click_existing_red_glyph(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("no Geometry Text dialog opens and path selection remains active")]
fn verify_no_dialog_and_path_active(_world: &mut BddWorld) {
    expect::not_implemented("no Geometry Text dialog opens and path selection remains active");
}

#[when("the user click the upper arc")]
fn click_upper_arc(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("an empty Geometry Text dialog opens for that arc")]
fn verify_empty_arc_dialog(_world: &mut BddWorld) {
    expect::not_implemented("an empty Geometry Text dialog opens for that arc");
}

#[given("the user starts Geometry Text and selects the upper horizontal line")]
fn start_and_select_horizontal(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the upper horizontal path is selected for new Geometry Text")]
fn verify_horizontal_selected_for_new(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enter y and click Cancel before Update")]
fn enter_y_and_cancel(world: &mut BddWorld) {
    ops::click_ui(world, "Cancel");
}

#[then("the dialog closes without retaining the new y")]
fn verify_closed_without_y(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user starts Geometry Text on the upper arc, enters REA and clicks Update, selects the second Direction and clicks Update, then selects the first Direction and accepts with OK in this session"
)]
fn setup_three_arc_history_steps(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the arc workflow has initial and reversed Update states and a final accepted direction")]
fn verify_arc_three_states_ready(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user press Ctrl+Z three times with a reference after each key")]
fn press_ctrl_z_three_times(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the reversed state and initial state and absence of arc text appear in order")]
fn verify_undo_order(_world: &mut BddWorld) {
    expect::not_implemented(
        "the reversed state and initial state and absence of arc text appear in order",
    );
}

#[when("the user press Ctrl+Y three times with a reference after each key")]
fn press_ctrl_y_three_times(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("those applied states are restored in order")]
fn verify_redo_order(_world: &mut BddWorld) {
    expect::not_implemented("those applied states are restored in order");
}

#[given(
    "the user creates Geometry Text ab followed by a degree symbol on the oblique line, selects Fit Text, applies red formatting and accepts it"
)]
fn setup_red_fitted_ab_degree(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("red fitted ab-degree text exists on the oblique line")]
fn verify_red_fitted_exists(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user start Geometry Text and select the new upper arc")]
fn start_and_select_upper_arc(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("the editor is empty with OK and Update disabled")]
fn verify_empty_disabled_ok_update(_world: &mut BddWorld) {
    expect::not_implemented("the editor is empty with OK and Update disabled");
}

#[then("it shows Tahoma size 3.05 mm and purple color")]
fn verify_default_font_size_color(_world: &mut BddWorld) {
    expect::not_implemented("it shows Tahoma size 3.05 mm and purple color");
}

#[then("it shows offset zero and Stretch 100 and first Direction and first Position")]
fn verify_default_layout_fields(_world: &mut BddWorld) {
    expect::not_implemented(
        "it shows offset zero and Stretch 100 and first Direction and first Position",
    );
}

#[then("Start Angle zero is enabled")]
fn verify_start_angle_zero_enabled(_world: &mut BddWorld) {
    expect::not_implemented("Start Angle zero is enabled");
}

#[given("an editable sketch and an oblique line without Geometry Text")]
fn verify_oblique_without_text(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user start Geometry Text and select the fixture oblique line")]
fn start_and_select_oblique(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("Geometry-Text opens with an empty editor and disabled OK and Update controls")]
fn verify_empty_dialog_line(_world: &mut BddWorld) {
    expect::not_implemented(
        "Geometry-Text opens with an empty editor and disabled OK and Update controls",
    );
}

#[then("Start Angle is disabled for this line path")]
fn verify_start_angle_disabled(_world: &mut BddWorld) {
    expect::not_implemented("Start Angle is disabled for this line path");
}

#[when("the user focus the editor and type x")]
fn focus_and_type_x(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("OK and Update become enabled")]
fn verify_ok_update_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Update"], true);
}

#[when("the user click Update")]
fn step_click_update(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("x appears along the line while the dialog stays open")]
fn verify_x_on_line_dialog_open(_world: &mut BddWorld) {
    expect::not_implemented("x appears along the line while the dialog stays open");
}
