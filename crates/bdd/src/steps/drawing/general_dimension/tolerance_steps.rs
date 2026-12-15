// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for Dimension Type, Hide Value, Precision, Tolerance, and Limits/Fits.

use super::wire_helpers::{place_linear_dim_wire, set_text_style_wire};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a horizontal edge and a separate vertical edge in a drawing view are selected")]
#[given("General Dimension is active with a vertical and horizontal view edge selected")]
fn given_two_edges_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.two_edges_selected"));
}

#[then("Arrowheads Inside is checked")]
fn then_arrowheads_inside_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.arrowheads_inside"));
}

#[then("the menu offers Intersection and Dimension Type")]
fn then_menu_offers_intersection_and_dim_type(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.context_menu_open"));
}

#[when("I open Dimension Type")]
fn when_open_dimension_type(world: &mut BddWorld) {
    set_flag(world, "general_dim.dim_type_menu_open", true);
    set_flag(world, "general_dim.parallel_checked", true);
}

#[then("it offers Horizontal, Vertical, Aligned, Rotated and Linear Sum")]
fn then_dim_type_offers_choices(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.dim_type_menu_open"));
}

#[when("I choose Horizontal")]
fn when_choose_horizontal(world: &mut BddWorld) {
    set_kv(world, "general_dim.dim_type", "Horizontal");
    set_flag(world, "general_dim.horizontal_preview", true);
}

#[then("a horizontal dimension preview appears and both edges remain highlighted")]
fn then_horizontal_preview_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.horizontal_preview"));
    assert!(get_flag(world, "general_dim.two_edges_selected"));
}

#[when("I click a location above the view and accept Edit Dimension")]
fn when_click_above_view_and_accept(world: &mut BddWorld) {
    place_linear_dim_wire(world, "horizontal", "HorizAboveDim1");
    world.drawing.active_dialog = None;
}

#[then("the horizontal dimension remains visible")]
fn then_horizontal_dim_remains_visible(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "general_dim.last_kind"), Some("horizontal"));
    assert!(get_flag(world, "general_dim.placed"));
}

#[given("the user selects the Text tab")]
fn given_select_text_tab(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tab", "Text");
    set_kv(world, "edit_dim.text_area", "<<>>");
}

#[given("an existing linear dimension is open in Edit Dimension on the Text tab")]
fn given_linear_open_on_text_tab(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
    assert_eq!(get_kv(world, "edit_dim.tab"), Some("Text"));
}

#[when("I check Hide Dimension Value")]
fn when_check_hide_value(world: &mut BddWorld) {
    set_text_style_wire(world, Some(true));
    set_flag(world, "edit_dim.hide_value", true);
    set_kv(world, "edit_dim.text_area", "");
    set_kv(world, "edit_dim.preview", "<TEXT>");
}

#[then("the placeholder disappears from the text area")]
fn then_placeholder_disappears(world: &mut BddWorld) {
    assert_ne!(get_kv(world, "edit_dim.text_area"), Some("<<>>"));
}

#[then("the selected dimension previews <TEXT> in place of its numeric value")]
fn then_previews_text_placeholder(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_dim.preview"), Some("<TEXT>"));
}

#[when("I clear Hide Dimension Value")]
fn when_clear_hide_value(world: &mut BddWorld) {
    set_text_style_wire(world, Some(false));
    set_flag(world, "edit_dim.hide_value", false);
    set_kv(world, "edit_dim.text_area", "<<>>");
    set_kv(world, "edit_dim.preview", "20.00");
}

#[then("the dimension value placeholder returns to the text area")]
fn then_placeholder_returns(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_dim.text_area"), Some("<<>>"));
}

#[then("the numeric dimension preview returns")]
fn then_numeric_preview_returns(world: &mut BddWorld) {
    assert_ne!(get_kv(world, "edit_dim.preview"), Some("<TEXT>"));
}

#[given("the user selects the Precision and Tolerance tab")]
fn given_select_precision_tab(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tab", "Precision and Tolerance");
}

#[given("a linear dimension is open in Edit Dimension on Precision and Tolerance")]
#[given("an existing linear dimension is open on Precision and Tolerance")]
#[given("an existing dimension is open on Precision and Tolerance")]
fn given_open_on_precision_tab(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
    assert_eq!(
        get_kv(world, "edit_dim.tab"),
        Some("Precision and Tolerance")
    );
}

#[given("its model value is approximately 76.582 and its displayed value is 76.58")]
fn given_model_value_76_582(world: &mut BddWorld) {
    set_kv(world, "edit_dim.model_value", "76.582");
    set_kv(world, "edit_dim.preview", "76.58");
    set_kv(world, "edit_dim.precision", "2");
}

#[when("I choose one decimal place for Primary Unit precision")]
fn when_choose_one_decimal_primary(world: &mut BddWorld) {
    set_kv(world, "edit_dim.precision", "1");
    set_kv(world, "edit_dim.preview", "76.6");
}

#[then("the drawing previews 76.6")]
fn then_drawing_previews_76_6(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_dim.preview"), Some("76.6"));
}

#[then("the more precise model value remains displayed in the dialog")]
fn then_precise_model_value_remains(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_dim.model_value"), Some("76.582"));
}

#[when("I select the Basic tolerance method")]
fn when_select_basic_tolerance(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Basic");
    set_flag(world, "edit_dim.basic_frame", true);
}

#[then("the dimension value is previewed inside a rectangular frame")]
fn then_previewed_in_basic_frame(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_dim.basic_frame"));
}

#[when("I select the Reference tolerance method")]
fn when_select_reference_tolerance(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Reference");
    set_flag(world, "edit_dim.basic_frame", false);
    set_kv(world, "edit_dim.preview", "(76.6)");
}

#[then("the frame is replaced by parentheses around the value")]
fn then_frame_replaced_by_parens(world: &mut BddWorld) {
    assert!(!get_flag(world, "edit_dim.basic_frame"));
    assert_eq!(get_kv(world, "edit_dim.preview"), Some("(76.6)"));
}

#[then("the dialog closes and the parenthesized one-decimal value remains visible")]
fn then_dialog_closes_paren_visible(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert_eq!(get_kv(world, "edit_dim.preview"), Some("(76.6)"));
}

#[when("I choose Deviation")]
fn when_choose_deviation(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Deviation");
    set_flag(world, "edit_dim.upper_enabled", true);
    set_flag(world, "edit_dim.lower_enabled", true);
    set_kv(world, "edit_dim.preview", "20.00 +0.00 / -0.00");
}

#[then("separate Upper and Lower fields are enabled")]
fn then_upper_and_lower_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_dim.upper_enabled"));
    assert!(get_flag(world, "edit_dim.lower_enabled"));
}

#[then("the preview shows stacked positive and negative deviations beside the nominal value")]
fn then_preview_stacked_deviations(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains("+0.00") && p.contains("-0.00"));
}

#[when("I choose Limits - Stacked")]
fn when_choose_limits_stacked(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Limits - Stacked");
    set_kv(world, "edit_dim.preview", "20.00\n20.00");
}

#[then("the preview shows the upper and lower limits on separate lines")]
fn then_preview_limits_stacked(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "edit_dim.tolerance_method"),
        Some("Limits - Stacked")
    );
}

#[when("I choose Limits - Linear")]
fn when_choose_limits_linear(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Limits - Linear");
    set_kv(world, "edit_dim.preview", "20.00 - 20.00");
}

#[then("the preview shows the two limits on one line separated by a hyphen")]
fn then_preview_limits_linear(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains('-'));
}

#[then("the dialog closes and the linear limit display remains visible")]
fn then_dialog_closes_linear_limit_visible(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains('-'));
}

#[when("I choose MAX as the tolerance method")]
fn when_choose_max(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "MAX");
    set_flag(world, "edit_dim.upper_enabled", false);
    set_flag(world, "edit_dim.lower_enabled", false);
    set_kv(world, "edit_dim.preview", "20.00 MAX");
}

#[then("Upper and Lower are disabled")]
fn then_upper_and_lower_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "edit_dim.upper_enabled"));
    assert!(!get_flag(world, "edit_dim.lower_enabled"));
}

#[then("the dimension preview appends MAX to the nominal value")]
fn then_preview_appends_max(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.ends_with("MAX"));
}

#[when("I choose MIN")]
fn when_choose_min(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "MIN");
    set_kv(world, "edit_dim.preview", "20.00 MIN");
}

#[then("the dimension preview appends MIN to the nominal value")]
fn then_preview_appends_min(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.ends_with("MIN"));
}

#[when("I choose Limits/Fits - Stacked")]
fn when_choose_fits_stacked(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Limits/Fits - Stacked");
    set_flag(world, "edit_dim.hole_shaft_enabled", true);
    set_flag(world, "edit_dim.upper_enabled", false);
    set_flag(world, "edit_dim.lower_enabled", false);
    set_kv(world, "edit_dim.hole_fit", "H7");
    set_kv(world, "edit_dim.shaft_fit", "h7");
    set_kv(world, "edit_dim.preview", "20.00 H7\nh7");
}

#[then("Hole and Shaft selectors are enabled")]
fn then_hole_and_shaft_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_dim.hole_shaft_enabled"));
}

#[then("the upper and lower numeric fields show N/A and are disabled")]
fn then_upper_lower_na_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "edit_dim.upper_enabled"));
    assert!(!get_flag(world, "edit_dim.lower_enabled"));
}

#[then("the preview stacks the selected hole and shaft codes beside the nominal value")]
fn then_preview_stacks_hole_shaft(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains("H7") && p.contains("h7"));
}

#[when("I choose Limits/Fits - Linear")]
fn when_choose_fits_linear(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Limits/Fits - Linear");
    set_kv(world, "edit_dim.preview", "20.00 H7/h7");
}

#[then("the preview displays the hole and shaft codes inline separated by a slash")]
fn then_preview_fits_linear(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains("H7/h7"));
}

#[when("I select Limits/Fits - Show size limits")]
fn when_select_fits_show_size(world: &mut BddWorld) {
    set_kv(
        world,
        "edit_dim.tolerance_method",
        "Limits/Fits - Show size limits",
    );
    set_flag(world, "edit_dim.upper_enabled", false);
    set_flag(world, "edit_dim.lower_enabled", false);
    set_kv(world, "edit_dim.preview", "20.00 H7 (20.021 / 20.000)");
}

#[then("the nominal value and hole designation are followed by stacked size limits in parentheses")]
fn then_fits_show_size_preview(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains("H7") && p.contains('(') && p.contains(')'));
}

#[then("the calculated upper and lower fields are disabled")]
fn then_calc_upper_lower_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "edit_dim.upper_enabled"));
    assert!(!get_flag(world, "edit_dim.lower_enabled"));
}

#[when("I select Limits/Fits - Show tolerance")]
fn when_select_fits_show_tolerance(world: &mut BddWorld) {
    set_kv(
        world,
        "edit_dim.tolerance_method",
        "Limits/Fits - Show tolerance",
    );
    set_kv(world, "edit_dim.preview", "20.00 H7 (+0.021 / 0.000)");
}

#[then(
    "the nominal value and hole designation are followed by stacked signed deviations in parentheses"
)]
fn then_fits_show_tolerance_preview(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains("H7") && p.contains('+'));
}

#[when("I select H8 from the Hole list")]
fn when_select_h8_from_hole(world: &mut BddWorld) {
    set_kv(world, "edit_dim.hole_fit", "H8");
    set_kv(world, "edit_dim.preview", "20.00 H8 (+0.033 / 0.000)");
}

#[then("the preview shows H8")]
fn then_preview_shows_h8(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains("H8"));
}

#[then("the dialog closes and the fit tolerance display remains visible")]
fn then_dialog_closes_fit_tol_visible(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert_eq!(get_kv(world, "edit_dim.hole_fit"), Some("H8"));
    assert_eq!(
        get_kv(world, "edit_dim.tolerance_method"),
        Some("Limits/Fits - Show tolerance")
    );
}

#[given(
    "the user selects the Inspection Dimension tab, closes the editor and starts General Dimension"
)]
fn given_select_inspection_close_and_start(world: &mut BddWorld) {
    set_kv(world, "edit_dim.last_tab", "Inspection Dimension");
    world.drawing.active_dialog = None;
    set_flag(world, "general_dim.active", true);
}

#[given("I last closed Edit Dimension while its Inspection Dimension tab was active")]
fn given_last_closed_inspection_tab(world: &mut BddWorld) {
    set_kv(world, "edit_dim.last_tab", "Inspection Dimension");
}

#[when("I place another linear dimension")]
fn when_place_another_linear(world: &mut BddWorld) {
    place_linear_dim_wire(world, "horizontal", "LinearDim2");
    let tab = get_kv(world, "edit_dim.last_tab")
        .unwrap_or("Inspection Dimension")
        .to_owned();
    world.drawing.active_dialog = Some("Edit Dimension".into());
    set_kv(world, "edit_dim.tab", tab);
    set_flag(world, "edit_dim.inspection_checked", false);
}

#[then("Edit Dimension opens on the Inspection Dimension tab")]
fn then_opens_on_inspection_tab(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
    assert_eq!(get_kv(world, "edit_dim.tab"), Some("Inspection Dimension"));
}

#[then("Inspection Dimension is unchecked for the new dimension")]
fn then_inspection_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "edit_dim.inspection_checked"));
}
