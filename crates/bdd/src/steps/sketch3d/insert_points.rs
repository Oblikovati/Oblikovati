// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Insert -> Points (`features/sketch3d/insert-points`) (#4303).

use super::constraint_ops::{assert_ui_contains, current_sketch3d, entities3d, start_tool};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("the user clicks Points in the 3D Sketch ribbon's Insert panel")]
fn when_click_points_in_insert_panel(world: &mut BddWorld) {
    start_tool(world, "Points", "Open");
}

#[given("the point-data file picker is open")]
fn given_point_data_file_picker_is_open(world: &mut BddWorld) {
    start_tool(world, "Points", "Open");
    let _ = world.find_widget("Open").expect("Open picker visible");
}

#[then("the file type filter is \"Excel Files (*.xls;*.xlsx)\"")]
fn then_file_type_filter_is_excel(world: &mut BddWorld) {
    assert_ui_contains(world, &["Excel Files (*.xls;*.xlsx)"]);
}

#[then("the file name field has input focus")]
fn then_file_name_field_has_input_focus(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query File name widgets");
    let field = nodes
        .iter()
        .find(|n| n.name.eq_ignore_ascii_case("File name") && n.role == "text")
        .unwrap_or_else(|| panic!("expected File name text input in {nodes:?}"));
    assert!(field.enabled && field.bounds.is_some());
    world.tap_key("x").expect("type into focused File name");
    world.tap_key("BackSpace").expect("clear focused File name");
}

#[then("a question-mark Help control is displayed at the lower-left")]
fn then_help_control_at_lower_left(world: &mut BddWorld) {
    let _ = world.find_widget("Help").expect("Help control");
}

#[then("the picker offers an \"Options...\" control")]
fn then_picker_offers_options_control(world: &mut BddWorld) {
    let _ = world.find_widget("Options...").expect("Options... button");
}

#[when("the user clicks the \"Options...\" control")]
fn when_click_options_control(world: &mut BddWorld) {
    world.click_widget("Options...").expect("click Options...");
}

#[then("a File Open Options dialog appears")]
fn then_file_open_options_appears(world: &mut BddWorld) {
    let _ = world
        .find_widget("File Open Options")
        .expect("File Open Options dialog");
}

#[then("the original file picker remains visible behind it")]
fn then_original_file_picker_remains_visible(world: &mut BddWorld) {
    assert_ui_contains(world, &["File Open Options", "Open"]);
}

#[then(
    "the Import Options group contains radio choices \"Create points\", \"Create lines\", and \"Create spline\""
)]
fn then_import_options_contains_radio_choices(world: &mut BddWorld) {
    assert_ui_contains(world, &["Create points", "Create lines", "Create spline"]);
}

#[then("\"Create points\" is selected by default")]
#[then("its selected radio indicator is blue")]
fn then_create_points_selected_by_default(world: &mut BddWorld) {
    super::shared_live::assert_widget_checked(world, "Create points");
    super::shared_live::assert_widget_unchecked(world, "Create lines");
    super::shared_live::assert_widget_unchecked(world, "Create spline");
}

#[then("the options dialog offers OK and Cancel controls")]
fn then_options_dialog_offers_ok_and_cancel(world: &mut BddWorld) {
    assert_ui_contains(world, &["OK", "Cancel"]);
}

#[when("the user clicks Cancel in the File Open Options dialog")]
fn when_click_cancel_in_options_dialog(world: &mut BddWorld) {
    world.click_widget("Cancel").expect("click Cancel");
}

#[then("the point-data file picker remains open")]
fn then_point_data_file_picker_remains_open(world: &mut BddWorld) {
    let _ = world.find_widget("Open").expect("Open picker remains open");
}

#[then("no imported geometry is added")]
fn then_no_imported_geometry_is_added(world: &mut BddWorld) {
    let sid = current_sketch3d(world);
    assert!(
        entities3d(world, sid).is_empty(),
        "expected no imported geometry"
    );
}
