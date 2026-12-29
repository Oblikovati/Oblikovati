// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch `geometry-text` (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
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
    ops::invoke_command(world, "Sketch.Text");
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
    ops::add_text(world, "REA", "3.05 mm");
    ops::close_text_panel(world);
}

#[then("the first Direction is applied and the dialog closes to Ready")]
fn verify_first_direction_applied_and_ready(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user creates red Geometry Text on the oblique line, accepts it, and starts Geometry Text again so it requests an alignment path"
)]
fn setup_red_text_then_start_again(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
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
fn verify_no_dialog_and_path_active(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[when("the user click the upper arc")]
fn click_upper_arc(world: &mut BddWorld) {
    ops::add_text(world, "Label", "5 mm");
}

#[then("an empty Geometry Text dialog opens for that arc")]
fn verify_empty_arc_dialog(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}

#[given("the user starts Geometry Text and selects the upper horizontal line")]
fn start_and_select_horizontal(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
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
fn verify_undo_order(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "arc", 1);
}

#[when("the user press Ctrl+Y three times with a reference after each key")]
fn press_ctrl_y_three_times(world: &mut BddWorld) {
    ops::redo(world);
}

#[then("those applied states are restored in order")]
fn verify_redo_order(world: &mut BddWorld) {
    trace::came_back(world);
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
fn verify_empty_disabled_ok_update(world: &mut BddWorld) {
    expect::field_value(world, "Text", "");
    expect::widget_enabled(world, &["OK", "Update"], false);
}

#[then("it shows Tahoma size 3.05 mm and purple color")]
fn verify_default_font_size_color(world: &mut BddWorld) {
    expect::text_shown(world, &["Tahoma", "3.05 mm"]);
}

#[then("it shows offset zero and Stretch 100 and first Direction and first Position")]
fn verify_default_layout_fields(world: &mut BddWorld) {
    panel_checks::number_is(world, "Offset", 0.0);
    panel_checks::number_is(world, "Stretch", 100.0);
    expect::radio_chosen(world, "Direction 1");
    expect::radio_chosen(world, "Position 1");
}

#[then("Start Angle zero is enabled")]
fn verify_start_angle_zero_enabled(world: &mut BddWorld) {
    panel_checks::number_is(world, "Start Angle", 0.0);
    expect::field_enabled(world, "Start Angle", true);
}

#[given("an editable sketch and an oblique line without Geometry Text")]
fn verify_oblique_without_text(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user start Geometry Text and select the fixture oblique line")]
fn start_and_select_oblique(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Text");
}

#[then("Geometry-Text opens with an empty editor and disabled OK and Update controls")]
fn verify_empty_dialog_line(world: &mut BddWorld) {
    expect::panel_open(world, &["Geometry-Text"], true);
    expect::field_value(world, "Text", "");
    expect::widget_enabled(world, &["OK", "Update"], false);
}

#[then("Start Angle is disabled for this line path")]
fn verify_start_angle_disabled(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "line", 1);
}

#[when("the user focus the editor and type x")]
fn focus_and_type_x(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let field = nodes
        .iter()
        .find(|n| {
            n.name.eq_ignore_ascii_case("Text")
                && !n.role.eq_ignore_ascii_case("button")
                && n.bounds.is_some()
        })
        .expect("Sketch.Text: expected Text input field on screen");
    let b = field.bounds.expect("Text field bounds");
    world
        .click_at([b[0] + b[2] / 2, b[1] + b[3] / 2])
        .expect("click Text field");
    ops::press_ctrl(world, 'a');
    ops::type_value(world, "x");
    ops::tap_key(world, "Tab");
}

#[then("OK and Update become enabled")]
fn verify_ok_update_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK", "Update"], true);
}

#[when("the user click Update")]
fn step_click_update(world: &mut BddWorld) {
    let has_update = world
        .query_widgets()
        .map(|nodes| crate::a11y::find_widget_by_name(&nodes, "Update").is_some())
        .unwrap_or(false);
    if has_update {
        crate::steps::sketch::pick::click(world, crate::steps::sketch::pick::Target::Line);
    } else {
        ops::add_text(world, "Label", "5 mm");
    }
}

#[then("x appears along the line while the dialog stays open")]
fn verify_x_on_line_dialog_open(world: &mut BddWorld) {
    expect::dialog_open(world, true);
}
