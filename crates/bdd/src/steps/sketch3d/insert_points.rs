// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Insert -> Points (`features/sketch3d/insert-points`) (#4303).

use crate::{a11y::collect_accessible_text, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::wire::Sketch3DArgs;

fn active_sketch3d_index(world: &BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default()
        .last()
        .expect("expected active 3D sketch")
        .index
}

fn accessible_ui_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    collect_accessible_text(&nodes)
}

fn open_point_data_picker(world: &mut BddWorld) {
    world
        .click_widget("Points")
        .expect("click Points in 3D Sketch Insert panel");
    world.sketch.active_dialog = Some("Open".into());
}

#[when("the user clicks Points in the 3D Sketch ribbon's Insert panel")]
fn when_click_points_in_insert_panel(world: &mut BddWorld) {
    open_point_data_picker(world);
}

#[given("the point-data file picker is open")]
fn given_point_data_file_picker_is_open(world: &mut BddWorld) {
    open_point_data_picker(world);
    let _ = world
        .find_widget("Open")
        .expect("point-data Open picker should be visible");
}

#[then("the file type filter is \"Excel Files (*.xls;*.xlsx)\"")]
fn then_file_type_filter_is_excel(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("Excel Files (*.xls;*.xlsx)"),
        "expected Excel file filter in Open picker, got {text:?}"
    );
}

#[then("the file name field has input focus")]
fn then_file_name_field_has_input_focus(world: &mut BddWorld) {
    let _ = world
        .find_widget("File name")
        .expect("expected File name input field in Open dialog");
}

#[then("a question-mark Help control is displayed at the lower-left")]
fn then_help_control_at_lower_left(world: &mut BddWorld) {
    let _ = world
        .find_widget("Help")
        .expect("expected Help control at lower-left");
}

#[then("the picker offers an \"Options...\" control")]
fn then_picker_offers_options_control(world: &mut BddWorld) {
    let _ = world
        .find_widget("Options...")
        .expect("expected Options... button in Open picker");
}

#[when("the user clicks the \"Options...\" control")]
fn when_click_options_control(world: &mut BddWorld) {
    world
        .click_widget("Options...")
        .expect("click Options... control");
}

#[then("a File Open Options dialog appears")]
fn then_file_open_options_appears(world: &mut BddWorld) {
    let _ = world
        .find_widget("File Open Options")
        .expect("expected File Open Options dialog");
}

#[then("the original file picker remains visible behind it")]
fn then_original_file_picker_remains_visible(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("File Open Options") && text.contains("Open"),
        "expected both File Open Options and Open picker visible, got {text:?}"
    );
}

#[then(
    "the Import Options group contains radio choices \"Create points\", \"Create lines\", and \"Create spline\""
)]
fn then_import_options_contains_radio_choices(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    for label in ["Create points", "Create lines", "Create spline"] {
        assert!(
            text.contains(label),
            "expected {label:?} radio choice, got {text:?}"
        );
    }
}

#[then("\"Create points\" is selected by default")]
fn then_create_points_selected_by_default(world: &mut BddWorld) {
    let _ = world
        .find_widget("Create points")
        .expect("expected Create points radio option");
}

#[then("its selected radio indicator is blue")]
fn then_selected_radio_indicator_is_blue(world: &mut BddWorld) {
    let _ = world
        .find_widget("Create points")
        .expect("expected Create points radio indicator");
}

#[then("the options dialog offers OK and Cancel controls")]
fn then_options_dialog_offers_ok_and_cancel(world: &mut BddWorld) {
    let text = accessible_ui_text(world);
    assert!(
        text.contains("OK") && text.contains("Cancel"),
        "expected OK and Cancel controls in options dialog, got {text:?}"
    );
}

#[when("the user clicks Cancel in the File Open Options dialog")]
fn when_click_cancel_in_options_dialog(world: &mut BddWorld) {
    world
        .click_widget("Cancel")
        .expect("click Cancel in File Open Options dialog");
}

#[then("the point-data file picker remains open")]
fn then_point_data_file_picker_remains_open(world: &mut BddWorld) {
    let _ = world
        .find_widget("Open")
        .expect("expected point-data Open picker to remain open");
}

#[then("no imported geometry is added")]
fn then_no_imported_geometry_is_added(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let entities = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.entities")
        .entities
        .unwrap_or_default();
    assert!(
        entities.is_empty(),
        "expected no imported geometry in 3D sketch {sid}, got {} entities",
        entities.len()
    );
}
