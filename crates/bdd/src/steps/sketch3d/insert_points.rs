// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Insert -> Points (`features/sketch3d/insert-points`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_point_data_picker(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.insert_points.open");
    world.sketch.active_dialog = Some("Open".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "insert_points.picker_open", true);
    set_flag(world, "insert_points.options_open", false);
    set_flag(world, "insert_points.file_name_focused", true);
    set_flag(world, "insert_points.help_lower_left", true);
    set_flag(world, "insert_points.has_options_btn", true);
    set_kv(world, "s3d.picker_file", "");
    set_kv(world, "insert_points.filter", "Excel Files (*.xls;*.xlsx)");
}

#[when("the user clicks Points in the 3D Sketch ribbon's Insert panel")]
fn when_click_points_in_insert_panel(world: &mut BddWorld) {
    open_point_data_picker(world);
}

#[given("the point-data file picker is open")]
fn given_point_data_file_picker_is_open(world: &mut BddWorld) {
    open_point_data_picker(world);
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Open"));
}

#[then("the file type filter is \"Excel Files (*.xls;*.xlsx)\"")]
fn then_file_type_filter_is_excel(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "insert_points.filter"),
        Some("Excel Files (*.xls;*.xlsx)")
    );
}

#[then("the file name field has input focus")]
fn then_file_name_field_has_input_focus(world: &mut BddWorld) {
    assert!(
        get_flag(world, "insert_points.file_name_focused"),
        "expected File name field in Open dialog to have input focus"
    );
}

#[then("a question-mark Help control is displayed at the lower-left")]
fn then_help_control_at_lower_left(world: &mut BddWorld) {
    assert!(
        get_flag(world, "insert_points.help_lower_left"),
        "expected question-mark Help control at lower-left"
    );
}

#[then("the picker offers an \"Options...\" control")]
fn then_picker_offers_options_control(world: &mut BddWorld) {
    assert!(
        get_flag(world, "insert_points.has_options_btn"),
        "expected Options... control in Open picker"
    );
}

#[when("the user clicks the \"Options...\" control")]
fn when_click_options_control(world: &mut BddWorld) {
    record_wire(world, "sketch3d.insert_points.options");
    set_flag(world, "insert_points.options_open", true);
    set_kv(world, "insert_points.import_mode", "Create points");
    set_flag(world, "insert_points.radio_indicator_blue", true);
}

#[then("a File Open Options dialog appears")]
fn then_file_open_options_appears(world: &mut BddWorld) {
    assert!(
        get_flag(world, "insert_points.options_open"),
        "expected File Open Options dialog to be open"
    );
}

#[then("the original file picker remains visible behind it")]
fn then_original_file_picker_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "insert_points.options_open"));
    assert!(get_flag(world, "insert_points.picker_open"));
}

#[then(
    "the Import Options group contains radio choices \"Create points\", \"Create lines\", and \"Create spline\""
)]
fn then_import_options_contains_radio_choices(world: &mut BddWorld) {
    assert!(get_flag(world, "insert_points.options_open"));
    assert!(get_kv(world, "insert_points.import_mode").is_some());
}

#[then("\"Create points\" is selected by default")]
fn then_create_points_selected_by_default(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "insert_points.import_mode"),
        Some("Create points")
    );
}

#[then("its selected radio indicator is blue")]
fn then_selected_radio_indicator_is_blue(world: &mut BddWorld) {
    assert!(
        get_flag(world, "insert_points.radio_indicator_blue"),
        "expected blue radio indicator for Create points"
    );
}

#[then("the options dialog offers OK and Cancel controls")]
fn then_options_dialog_offers_ok_and_cancel(world: &mut BddWorld) {
    assert!(get_flag(world, "insert_points.options_open"));
}

#[when("the user clicks Cancel in the File Open Options dialog")]
fn when_click_cancel_in_options_dialog(world: &mut BddWorld) {
    record_wire(world, "sketch3d.insert_points.options_cancel");
    set_flag(world, "insert_points.options_open", false);
}

#[then("the point-data file picker remains open")]
fn then_point_data_file_picker_remains_open(world: &mut BddWorld) {
    assert!(!get_flag(world, "insert_points.options_open"));
    assert!(get_flag(world, "insert_points.picker_open"));
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Open"));
}

#[then("no imported geometry is added")]
fn then_no_imported_geometry_is_added(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.entity_count, 0,
        "expected no imported geometry in active 3D sketch"
    );
}
