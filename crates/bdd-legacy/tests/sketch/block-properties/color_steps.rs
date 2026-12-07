// SPDX-License-Identifier: GPL-2.0-only
//! Custom color picker, RGB swatch retention, and undo/redo steps for `block-properties`.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_api::types::OVERRIDE_COLOR_SOURCE;

const ORANGE: [u8; 3] = [255, 128, 64];

#[given("Geometry Properties is open for Block1:2 and shows Red with Apply disabled")]
#[given("Geometry Properties is open for Block1:2 and shows Red")]
fn props_open_block1_2_red(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:2");
    expect_control_value(world, "Line Color", "Red");
    assert!(!world.run_is_enabled("Apply"));
}

#[when("the user open Geometry Properties for Block1:2")]
fn open_props_block1_2(world: &mut ApplicationWorld) {
    open_browser_properties(world, "Block1:2");
}

#[when("the user choose Select from Line Color")]
fn choose_select_from_line_color(world: &mut ApplicationWorld) {
    choose_combo(world, "Line Color", "Select");
}

#[then("the Color window shows Basic colors and Custom colors slots")]
fn color_window_shows_slots(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(COLOR_WIN).is_some());
    let text = world.window_text(COLOR_WIN);
    assert!(
        text.contains("Basiccolors"),
        "expected Basic colors: {text:?}"
    );
    assert!(
        text.contains("Customcolors"),
        "expected Custom colors: {text:?}"
    );
}

#[then("spectrum, luminance, RGB and Hue/Sat/Lum controls appear")]
fn spectrum_rgb_hsl_appear(world: &mut ApplicationWorld) {
    let (_, size) = diagnostics::window_geometry(COLOR_WIN).expect("Color dialog");
    assert!(
        size[0] > 500.,
        "expected expanded Color dialog, width={}",
        size[0]
    );
    let text = world.window_text(COLOR_WIN);
    for label in ["Hue", "Saturation", "Luminance", "Red", "Green", "Blue"] {
        assert!(text.contains(label), "expected {label} in {text:?}");
    }
}

#[when("the user select an orange basic swatch")]
fn select_orange_swatch(world: &mut ApplicationWorld) {
    select_orange_basic_swatch(world);
}

#[then("RGB displays 255, 128, 64 and Hue/Sat/Lum displays 13, 240, 150")]
fn rgb_and_hsl_display_orange(world: &mut ApplicationWorld) {
    let text = world.window_text(COLOR_WIN);
    for expected in ["255", "128", "64", "13", "240", "150"] {
        assert!(
            text.contains(expected),
            "expected {expected} in Color window text {text:?}"
        );
    }
}

#[when("the user cancel the Color window")]
fn cancel_color_window(world: &mut ApplicationWorld) {
    click_color_button(world, "Cancel");
    assert!(diagnostics::window_geometry(COLOR_WIN).is_none());
}

#[then("outer Line Color is Red and Apply is disabled")]
fn outer_line_color_red_apply_disabled(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Color", "Red");
    assert!(!world.run_is_enabled("Apply"));
}

#[then("Default line type and weight and Scale off remain")]
fn default_type_weight_scale_off_remain(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Type", "Default");
    expect_control_value(world, "Line Weight", "Default");
    assert_eq!(block_instance(world, 2).line_scale(), None);
}

#[when("the user cancel Geometry Properties")]
fn cancel_geometry_properties(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
}

#[then("the dialog closes without applying a custom color")]
fn dialog_closes_without_custom_color(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
    assert_instance_color(world, 2, Some([255, 0, 0]));
}

// Scenario 11, 12, 13
#[when("the user choose Line Color Select and select an orange basic swatch")]
#[when("the user choose Line Color Select and select the orange basic swatch")]
fn choose_select_and_orange_swatch(world: &mut ApplicationWorld) {
    choose_combo(world, "Line Color", "Select");
    select_orange_basic_swatch(world);
}

#[when("the user clicks OK in the Color window")]
fn clicks_ok_in_color_window(world: &mut ApplicationWorld) {
    click_color_button(world, "OK");
    assert!(diagnostics::window_geometry(COLOR_WIN).is_none());
}

#[when("the user click OK in the Color window and click Apply in Geometry Properties")]
fn ok_color_and_apply_props(world: &mut ApplicationWorld) {
    click_color_button(world, "OK");
    click_props_button(world, "Apply");
}

#[then("Geometry Properties shows an orange swatch labeled (255)(128)(64)")]
fn props_shows_orange_swatch_label(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Color", "(255)(128)(64)");
}

#[then("Apply is disabled and the parent dialog remains open")]
fn apply_disabled_parent_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_some());
    assert!(!world.run_is_enabled("Apply"));
}

#[then("the block rectangle and both circles display orange")]
#[then("the unselected rectangle and both inner circles display orange")]
fn block_displays_orange(world: &mut ApplicationWorld) {
    assert_instance_color(world, 2, Some(ORANGE));
}

#[then("surrounding independent red curves remain red")]
fn independent_red_curves_remain_red(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().first().expect("independent red circle");
    let fmt = geometry
        .entity_format(circle.id)
        .expect("format")
        .expect("red override");
    assert_eq!(fmt.override_color.source, OVERRIDE_COLOR_SOURCE);
    assert_eq!(
        [
            fmt.override_color.r,
            fmt.override_color.g,
            fmt.override_color.b
        ],
        [255, 0, 0]
    );
}

#[when("the user close with Cancel and reopen Properties for the same block instance")]
fn close_cancel_reopen_same_props(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    let target = last_target();
    open_browser_properties(world, &target);
}

#[then("Line Color displays (255)(128)(64)")]
fn line_color_displays_orange_rgb(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Color", "(255)(128)(64)");
}

#[then("Line Type and Line Weight display Default")]
#[then("Line Type and Line Weight are Default")]
fn type_and_weight_default(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Type", "Default");
    expect_control_value(world, "Line Weight", "Default");
}

#[when("the user click Cancel and clear selection")]
fn click_cancel_and_clear(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    clear_canvas_selection(world);
}

#[then("Geometry Properties is closed")]
#[then("Geometry Properties closes without a further change")]
fn props_is_closed(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
}

#[when("the user close Geometry Properties with Cancel")]
fn close_props_cancel(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
}

#[then("the block outlines display Red")]
fn block_outlines_display_red(world: &mut ApplicationWorld) {
    assert_instance_color(world, 2, Some([255, 0, 0]));
}

#[when("the user press Ctrl+Y and click an empty canvas area")]
fn press_ctrl_y_and_empty_canvas(world: &mut ApplicationWorld) {
    world.redo();
    settle(world);
    clear_canvas_selection(world);
}

#[when("the user press Ctrl+Z again and reopen the same instance Properties")]
fn press_ctrl_z_again_and_reopen(world: &mut ApplicationWorld) {
    world.undo();
    settle(world);
    let target = last_target();
    open_browser_properties(world, &target);
}

#[then("Line Color is Red")]
fn line_color_is_red(world: &mut ApplicationWorld) {
    expect_control_value(world, "Line Color", "Red");
}

#[then("Scale is unchecked with disabled 1,00 and Apply is disabled")]
fn scale_unchecked_100_and_apply_disabled(world: &mut ApplicationWorld) {
    let val = scale_value_text(world);
    assert!(
        val.contains("1.00") || val.contains("1,00"),
        "scale: {val:?}"
    );
    assert_eq!(block_instance(world, 2).line_scale(), None);
    assert!(!world.run_is_enabled("Apply"));
}
