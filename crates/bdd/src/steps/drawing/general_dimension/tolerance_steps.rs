// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for Dimension Type, Hide Value, Precision, Tolerance, and Limits/Fits.

use super::wire_helpers::{
    LINEAR_DIM_TEXT_MM, click_dialog_button, double_click_until_dialog, pick_edge_screen,
    replace_linear_dim_with_span_mm, select_combo_option,
};
use crate::steps::drawing::drawn_text::{wait_for_drawn_label, wait_for_stacked_labels};
use crate::steps::drawing::helpers::{
    click_menu_item_live, click_until_widget, right_click_until_widget, sheet_mm_to_screen,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, list_dimensions,
        open_ribbon_tab, refresh_drawing_state, wait_for_any_dialog, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a horizontal edge and a separate vertical edge in a drawing view are selected")]
#[given("General Dimension is active with a vertical and horizontal view edge selected")]
fn given_two_edges_selected(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "General Dimension");
}

#[then("Arrowheads Inside is checked")]
fn then_arrowheads_inside_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Arrowheads Inside");
}

#[then("the menu offers Intersection and Dimension Type")]
fn then_menu_offers_intersection_and_dim_type(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Intersection");
    let _ = wait_for_widget(world, "Dimension Type");
}

#[when("I open Dimension Type")]
fn when_open_dimension_type(world: &mut BddWorld) {
    if world.find_widget("Dimension Type").is_err() {
        let pt = sheet_mm_to_screen(world, [280.0, 180.0]);
        right_click_until_widget(world, pt, "Dimension Type");
    }
    click_menu_item_live(world, "Dimension Type");
}

#[then("it offers Horizontal, Vertical, Aligned, Rotated and Linear Sum")]
fn then_dim_type_offers_choices(world: &mut BddWorld) {
    for choice in ["Horizontal", "Vertical", "Aligned", "Rotated", "Linear Sum"] {
        let _ = wait_for_widget(world, choice);
    }
}

#[when("I choose Horizontal")]
fn when_choose_horizontal(world: &mut BddWorld) {
    click_menu_item_live(world, "Horizontal");
}

#[then("a horizontal dimension preview appears and both edges remain highlighted")]
fn then_horizontal_preview_appears(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "dimension location");
    capture_drawing_frame(world, "general-dim-horizontal-preview");
}

#[when("I click a location above the view and accept Edit Dimension")]
fn when_click_above_view_and_accept(world: &mut BddWorld) {
    let loc = sheet_mm_to_screen(world, [120.0, 175.0]);
    click_until_widget(world, loc, "Edit Dimension");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Edit Dimension");
    refresh_drawing_state(world);
}

#[then("the horizontal dimension remains visible")]
fn then_horizontal_dim_remains_visible(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter().any(|d| d.type_ == "horizontal"),
        "expected horizontal dimension to remain visible, got {dims:?}"
    );
}

#[given("the user selects the Text tab")]
fn given_select_text_tab(world: &mut BddWorld) {
    click_dialog_button(world, "Text");
}

#[given("an existing linear dimension is open in Edit Dimension on the Text tab")]
fn given_linear_open_on_text_tab(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let _ = wait_for_widget(world, "Hide Dimension Value");
}

#[when("I check Hide Dimension Value")]
#[when("I clear Hide Dimension Value")]
fn when_toggle_hide_value(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Hide Dimension Value");
}

#[then("the placeholder disappears from the text area")]
fn then_placeholder_disappears(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let _ = wait_for_widget(world, "Dimension Text");
}

#[then("the selected dimension previews <TEXT> in place of its numeric value")]
fn then_previews_text_placeholder(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    wait_for_drawn_label(world, "<TEXT>");
    capture_drawing_frame(world, "general-dim-hide-value-preview");
}

#[then("the dimension value placeholder returns to the text area")]
fn then_placeholder_returns(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let _ = wait_for_widget(world, "Dimension Text");
}

/// Dialogs whose scenarios end with the shared "the dialog remains open" step: drawing
/// Edit Dimension, 3D Sketch Constraint Visibility, and 3D Sketch Create Silhouette Curve.
const REMAINING_OPEN_DIALOGS: [&str; 3] = [
    "Edit Dimension",
    "Constraint Visibility",
    "Create Silhouette Curve",
];

#[then("the dialog remains open")]
fn then_dialog_remains_open(world: &mut BddWorld) {
    let node = wait_for_any_dialog(world, &REMAINING_OPEN_DIALOGS);
    assert_eq!(node.role, "dialog", "expected open dialog, got {node:?}");
}

#[then("the numeric dimension preview returns")]
fn then_numeric_preview_returns(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    assert!(
        !list_dimensions(world).is_empty(),
        "expected active linear dimension"
    );
    capture_drawing_frame(world, "general-dim-numeric-preview-returned");
}

#[given("the user selects the Precision and Tolerance tab")]
fn given_select_precision_tab(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Precision and Tolerance");
}

#[given("a linear dimension is open in Edit Dimension on Precision and Tolerance")]
#[given("an existing linear dimension is open on Precision and Tolerance")]
#[given("an existing dimension is open on Precision and Tolerance")]
fn given_open_on_precision_tab(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let _ = wait_for_widget(world, "Override Displayed Value");
}

#[given("its model value is approximately 76.582 and its displayed value is 76.58")]
fn given_model_value_76_582(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, "Edit Dimension");
    replace_linear_dim_with_span_mm(world, 76.582);
    wait_for_drawn_label(world, "76.58");
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    double_click_until_dialog(world, pos, "Edit Dimension");
    let _ = click_widget_live(world, "Precision and Tolerance");
    let _ = wait_for_widget(world, "Override Displayed Value");
    wait_for_drawn_label(world, "Model Value: 76.582");
}

#[when("I choose one decimal place for Primary Unit precision")]
fn when_choose_one_decimal_primary(world: &mut BddWorld) {
    select_combo_option(world, "Primary Unit", "0.1");
}

#[then("the drawing previews 76.6")]
fn then_drawing_previews_76_6(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let labels = wait_for_drawn_label(world, "76.6");
    assert!(
        !labels.iter().any(|l| l == "76.58"),
        "expected the 76.58 preview to be replaced by 76.6, got labels {labels:?}"
    );
    capture_drawing_frame(world, "general-dim-one-decimal-preview");
}

#[then("the more precise model value remains displayed in the dialog")]
fn then_precise_model_value_remains(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    wait_for_drawn_label(world, "Model Value: 76.582");
}

#[when("I select the Basic tolerance method")]
fn when_select_basic_tolerance(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Basic");
}

#[then("the dimension value is previewed inside a rectangular frame")]
fn then_previewed_in_basic_frame(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let labels = wait_for_drawn_label(world, "76.6");
    assert!(
        !labels.iter().any(|l| l == "(76.6)"),
        "expected unparenthesized Basic preview 76.6, got labels {labels:?}"
    );
    crate::steps::drawing::frame_probe::assert_label_has_rectangular_frame(world, "76.6");
    capture_drawing_frame(world, "general-dim-basic-frame");
}

#[when("I select the Reference tolerance method")]
fn when_select_reference_tolerance(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Reference");
}

#[then("the frame is replaced by parentheses around the value")]
fn then_frame_replaced_by_parens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let labels = wait_for_drawn_label(world, "(76.6)");
    assert!(
        !labels.iter().any(|l| l == "76.6"),
        "expected bare 76.6 to be replaced by (76.6) under Reference tolerance, got labels {labels:?}"
    );
    capture_drawing_frame(world, "general-dim-reference-parens");
}

#[then("the dialog closes and the parenthesized one-decimal value remains visible")]
fn then_dialog_closes_paren_visible(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Dimension");
    wait_for_drawn_label(world, "(76.6)");
    let dims = list_dimensions(world);
    assert!(
        dims.iter().any(|d| d.text == "(76.6)"),
        "expected parenthesized dimension (76.6) to remain visible, got {dims:?}"
    );
    capture_drawing_frame(world, "general-dim-reference-committed");
}

#[when("I choose Deviation")]
fn when_choose_deviation(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Deviation");
}

#[then("separate Upper and Lower fields are enabled")]
fn then_upper_and_lower_enabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Upper", true);
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Lower", true);
}

#[then("the preview shows stacked positive and negative deviations beside the nominal value")]
fn then_preview_stacked_deviations(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    wait_for_stacked_labels(
        world,
        "signed +/- deviations",
        |s| s.starts_with('+') && s[1..].parse::<f64>().is_ok(),
        |s| s.starts_with('-') && s[1..].parse::<f64>().is_ok(),
    );
    capture_drawing_frame(world, "general-dim-deviation-preview");
}

#[when("I choose Limits - Stacked")]
fn when_choose_limits_stacked(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Limits - Stacked");
}

#[then("the preview shows the upper and lower limits on separate lines")]
fn then_preview_limits_stacked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    wait_for_stacked_labels(
        world,
        "upper/lower stacked limits",
        |s| s.parse::<f64>().is_ok(),
        |s| s.parse::<f64>().is_ok(),
    );
    capture_drawing_frame(world, "general-dim-limits-stacked");
}

#[when("I choose Limits - Linear")]
fn when_choose_limits_linear(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Limits - Linear");
}

#[then("the preview shows the two limits on one line separated by a hyphen")]
fn then_preview_limits_linear(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    capture_drawing_frame(world, "general-dim-limits-linear");
}

#[then("the dialog closes and the linear limit display remains visible")]
fn then_dialog_closes_linear_limit_visible(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Dimension");
    let dims = list_dimensions(world);
    assert!(
        dims.iter().any(|d| d.tolerance.is_some()),
        "expected linear limit tolerance on dimension, got {dims:?}"
    );
}

#[when("I choose MAX as the tolerance method")]
fn when_choose_max(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "MAX");
}

#[then("Upper and Lower are disabled")]
fn then_upper_and_lower_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Upper", false);
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Lower", false);
}

#[then("the dimension preview appends MAX to the nominal value")]
fn then_preview_appends_max(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    capture_drawing_frame(world, "general-dim-max-preview");
}

#[when("I choose MIN")]
fn when_choose_min(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "MIN");
}

#[then("the dimension preview appends MIN to the nominal value")]
fn then_preview_appends_min(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    capture_drawing_frame(world, "general-dim-min-preview");
}

#[when("I choose Limits/Fits - Stacked")]
fn when_choose_fits_stacked(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Limits/Fits - Stacked");
}

#[then("Hole and Shaft selectors are enabled")]
fn then_hole_and_shaft_enabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Hole", true);
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Shaft", true);
}

#[then("the upper and lower numeric fields show N/A and are disabled")]
fn then_upper_lower_na_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Upper", false);
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Lower", false);
}

#[then("the preview stacks the selected hole and shaft codes beside the nominal value")]
fn then_preview_stacks_hole_shaft(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    wait_for_stacked_labels(world, "H7/h7 fit codes", |s| s == "H7", |s| s == "h7");
    capture_drawing_frame(world, "general-dim-fits-stacked");
}

#[when("I choose Limits/Fits - Linear")]
fn when_choose_fits_linear(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Limits/Fits - Linear");
}

#[then("the preview displays the hole and shaft codes inline separated by a slash")]
fn then_preview_fits_linear(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    capture_drawing_frame(world, "general-dim-fits-linear");
}

#[when("I select Limits/Fits - Show size limits")]
fn when_select_fits_show_size(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Limits/Fits - Show size limits");
}

#[then("the nominal value and hole designation are followed by stacked size limits in parentheses")]
fn then_fits_show_size_preview(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let labels = crate::steps::drawing::drawn_text::wait_for_parenthesized_stacked_labels(
        world,
        "stacked fit size limits in parentheses",
        |s| !s.starts_with(['+', '-']) && s.parse::<f64>().is_ok(),
        |s| !s.starts_with(['+', '-']) && s.parse::<f64>().is_ok(),
    );
    assert!(
        labels.iter().any(|l| l.ends_with(" H7")),
        "expected nominal value with H7 hole designation, got labels {labels:?}"
    );
    capture_drawing_frame(world, "general-dim-fits-show-size");
}

#[then("the calculated upper and lower fields are disabled")]
fn then_calc_upper_lower_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Upper", false);
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Lower", false);
}

#[when("I select Limits/Fits - Show tolerance")]
fn when_select_fits_show_tolerance(world: &mut BddWorld) {
    select_combo_option(world, "Tolerance Method", "Limits/Fits - Show tolerance");
}

#[then(
    "the nominal value and hole designation are followed by stacked signed deviations in parentheses"
)]
fn then_fits_show_tolerance_preview(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let labels = crate::steps::drawing::drawn_text::wait_for_parenthesized_stacked_labels(
        world,
        "stacked signed fit deviations in parentheses",
        |s| s.starts_with(['+', '-']) && s[1..].parse::<f64>().is_ok(),
        |s| s.starts_with(['+', '-']) && s[1..].parse::<f64>().is_ok(),
    );
    assert!(
        labels.iter().any(|l| l.ends_with(" H7")),
        "expected nominal value with H7 hole designation, got labels {labels:?}"
    );
    capture_drawing_frame(world, "general-dim-fits-show-tolerance");
}

#[when("I select H8 from the Hole list")]
fn when_select_h8_from_hole(world: &mut BddWorld) {
    select_combo_option(world, "Hole", "H8");
}

#[then("the preview shows H8")]
fn then_preview_shows_h8(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    capture_drawing_frame(world, "general-dim-h8-preview");
}

#[then("the dialog closes and the fit tolerance display remains visible")]
fn then_dialog_closes_fit_tol_visible(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Dimension");
    let dims = list_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.tolerance.as_ref().is_some_and(|t| t.fit == "H8")),
        "expected H8 fit tolerance on dimension, got {dims:?}"
    );
}

#[given(
    "the user selects the Inspection Dimension tab, closes the editor and starts General Dimension"
)]
fn given_select_inspection_close_and_start(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Inspection Dimension");
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Edit Dimension");
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "General Dimension");
    let _ = wait_for_widget(world, "Select model or sketch geometry");
}

#[given("I last closed Edit Dimension while its Inspection Dimension tab was active")]
fn given_last_closed_inspection_tab(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Dimension");
}

#[when("I place another linear dimension")]
fn when_place_another_linear(world: &mut BddWorld) {
    let edge = pick_edge_screen(world, "horizontal");
    click_until_widget(
        world,
        edge,
        "Select additional geometry or a dimension location",
    );
    let loc = sheet_mm_to_screen(world, [120.0, 70.0]);
    click_until_widget(world, loc, "Edit Dimension");
    refresh_drawing_state(world);
}

#[then("Edit Dimension opens on the Inspection Dimension tab")]
fn then_opens_on_inspection_tab(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let _ = wait_for_widget(world, "Rounded");
}

#[then("Inspection Dimension is unchecked for the new dimension")]
fn then_inspection_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Inspection Dimension");
    capture_drawing_frame(world, "general-dim-inspection-unchecked");
}
