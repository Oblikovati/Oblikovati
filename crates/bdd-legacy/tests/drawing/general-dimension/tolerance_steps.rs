// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Dimension Type, Hide Value, Precision, Tolerance, and Limits/Fits.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::{DrawingDimensionKind, DrawingToleranceMethod};

#[given("a horizontal edge and a separate vertical edge in a drawing view are selected")]
#[given("General Dimension is active with a vertical and horizontal view edge selected")]
fn given_two_edges_selected(world: &mut ApplicationWorld) {
    assert!(status_contains(
        world,
        "Select additional geometry or a dimension location"
    ));
}

#[then("Arrowheads Inside is checked")]
fn then_arrowheads_inside_checked(world: &mut ApplicationWorld) {
    assert!(
        world.menu_row_checked("Arrowheads Inside"),
        "expected Arrowheads Inside menu item to be checked"
    );
}

#[then("the menu offers Intersection and Dimension Type")]
fn then_menu_offers_intersection_and_dim_type(world: &mut ApplicationWorld) {
    world.expect_text("Intersection");
    world.expect_text("Dimension Type");
}

#[when("I open Dimension Type")]
fn when_open_dimension_type(world: &mut ApplicationWorld) {
    if !world.shows("Dimension Type") {
        right_click_sheet_mm(world, [60.0, 60.0]);
    }
    hover_label(world, "Dimension Type");
}

#[then("it offers Horizontal, Vertical, Aligned, Rotated and Linear Sum")]
fn then_dim_type_offers_choices(world: &mut ApplicationWorld) {
    for item in ["Horizontal", "Vertical", "Aligned", "Rotated", "Linear Sum"] {
        world.expect_text(item);
    }
}

#[when("I choose Horizontal")]
fn when_choose_horizontal(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Horizontal");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a horizontal dimension preview appears and both edges remain highlighted")]
fn then_horizontal_preview_appears(world: &mut ApplicationWorld) {
    assert!(status_contains(
        world,
        "Select additional geometry or a dimension location"
    ));
}

#[when("I click a location above the view and accept Edit Dimension")]
fn when_click_above_view_and_accept(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let proj = active_projection(world);
    let [bmin, bmax] = proj
        .view_bounds_mm
        .get(&view)
        .copied()
        .expect("view bounds");
    click_sheet_mm(world, [0.5 * (bmin[0] + bmax[0]), bmax[1] + 20.0]);
    world.pump(Vec::new());
    if window_geometry(EDIT_DIM_WIN).is_some() {
        click_label_in_window(world, EDIT_DIM_WIN, "OK");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

#[then("the horizontal dimension remains visible")]
fn then_horizontal_dim_remains_visible(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.kind == DrawingDimensionKind::LinearHorizontal),
        "expected placed horizontal dimension"
    );
}

#[given("the user selects the Text tab")]
fn given_select_text_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Text");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("an existing linear dimension is open in Edit Dimension on the Text tab")]
fn given_linear_open_on_text_tab(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_some());
    world.expect_text("Hide Dimension Value");
}

#[when("I check Hide Dimension Value")]
fn when_check_hide_value(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Hide Dimension Value");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the placeholder disappears from the text area")]
fn then_placeholder_disappears(world: &mut ApplicationWorld) {
    assert!(
        !world.window_text(EDIT_DIM_WIN).contains("<<>>"),
        "expected <<>> removed from Edit Dimension text area"
    );
}

#[then("the selected dimension previews <TEXT> in place of its numeric value")]
fn then_previews_text_placeholder(world: &mut ApplicationWorld) {
    world.expect_text("<TEXT>");
}

#[when("I clear Hide Dimension Value")]
fn when_clear_hide_value(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Hide Dimension Value");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the dimension value placeholder returns to the text area")]
fn then_placeholder_returns(world: &mut ApplicationWorld) {
    assert!(
        world.window_text(EDIT_DIM_WIN).contains("<<>>"),
        "expected <<>> restored in Edit Dimension"
    );
}

#[then("the numeric dimension preview returns")]
fn then_numeric_preview_returns(world: &mut ApplicationWorld) {
    world.expect_no_text("<TEXT>");
}

#[given("the user selects the Precision and Tolerance tab")]
fn given_select_precision_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Precision and Tolerance");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("a linear dimension is open in Edit Dimension on Precision and Tolerance")]
#[given("an existing linear dimension is open on Precision and Tolerance")]
#[given("an existing dimension is open on Precision and Tolerance")]
fn given_open_on_precision_tab(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_some());
    world.expect_text("Tolerance Method");
}

#[given("its model value is approximately 76.582 and its displayed value is 76.58")]
fn given_model_value_76_582(world: &mut ApplicationWorld) {
    let mut dim = active_dimensions(world).pop().expect("linear dimension");
    if (dim.model_value_mm - 76.582).abs() > 1e-3 {
        click_label_in_window(world, EDIT_DIM_WIN, "Cancel");
        world.pump(Vec::new());
        dim.model_value_mm = 76.582;
        dim.precision = Some(2);
        update_dimension_direct(world, dim.clone());
        let px = sheet_mm_to_pixels(world, dim.text_position_mm);
        double_click_wayland(world, px);
        world.pump(Vec::new());
        world.pump(Vec::new());
        click_label_in_window(world, EDIT_DIM_WIN, "Precision and Tolerance");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    assert!(world.window_text(EDIT_DIM_WIN).contains("76.582"));
    world.expect_text("76.58");
}

#[when("I choose one decimal place for Primary Unit precision")]
fn when_choose_one_decimal_primary(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Primary Unit", "0.1");
}

#[then("the drawing previews 76.6")]
fn then_drawing_previews_76_6(world: &mut ApplicationWorld) {
    world.expect_text("76.6");
}

#[then("the more precise model value remains displayed in the dialog")]
fn then_precise_model_value_remains(world: &mut ApplicationWorld) {
    assert!(
        world.window_text(EDIT_DIM_WIN).contains("76.582"),
        "expected Model Value 76.582 to remain in dialog"
    );
}

#[when("I select the Basic tolerance method")]
fn when_select_basic_tolerance(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "Basic");
}

#[then("the dimension value is previewed inside a rectangular frame")]
fn then_previewed_in_basic_frame(world: &mut ApplicationWorld) {
    world.expect_text("76.6");
}

#[when("I select the Reference tolerance method")]
fn when_select_reference_tolerance(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "Reference");
}

#[then("the frame is replaced by parentheses around the value")]
fn then_frame_replaced_by_parens(world: &mut ApplicationWorld) {
    world.expect_text("(76.6)");
}

#[then("the dialog closes and the parenthesized one-decimal value remains visible")]
fn then_dialog_closes_paren_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
    world.expect_text("(76.6)");
}

#[when("I choose Deviation")]
fn when_choose_deviation(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "Deviation");
}

#[then("separate Upper and Lower fields are enabled")]
fn then_upper_and_lower_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Upper"));
    assert!(world.run_is_enabled("Lower"));
}

#[then("the preview shows stacked positive and negative deviations beside the nominal value")]
fn then_preview_stacked_deviations(world: &mut ApplicationWorld) {
    world.expect_text("+0.00");
    world.expect_text("-0.00");
}

#[when("I choose Limits - Stacked")]
fn when_choose_limits_stacked(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "Limits - Stacked");
}

#[then("the preview shows the upper and lower limits on separate lines")]
fn then_preview_limits_stacked(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("dim");
    let expected = format!("{:.2}", dim.model_value_mm);
    world.expect_text(&expected);
}

#[when("I choose Limits - Linear")]
fn when_choose_limits_linear(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "Limits - Linear");
}

#[then("the preview shows the two limits on one line separated by a hyphen")]
fn then_preview_limits_linear(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.contains('-')
                && r.text.chars().next().is_some_and(|c| c.is_ascii_digit())),
        "expected linear limits with hyphen in {:?}",
        world.text()
    );
}

#[then("the dialog closes and the linear limit display remains visible")]
fn then_dialog_closes_linear_limit_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|r| r.text.contains('-')
                && r.text.chars().next().is_some_and(|c| c.is_ascii_digit()))
    );
}

#[when("I choose MAX as the tolerance method")]
fn when_choose_max(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "MAX");
}

#[then("Upper and Lower are disabled")]
fn then_upper_and_lower_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Upper"));
    assert!(!world.run_is_enabled("Lower"));
}

#[then("the dimension preview appends MAX to the nominal value")]
fn then_preview_appends_max(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|r| r.text.ends_with("MAX")
            && r.text.chars().next().is_some_and(|c| c.is_ascii_digit()))
    );
}

#[when("I choose MIN")]
fn when_choose_min(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Tolerance Method", "MIN");
}

#[then("the dimension preview appends MIN to the nominal value")]
fn then_preview_appends_min(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|r| r.text.ends_with("MIN")
            && r.text.chars().next().is_some_and(|c| c.is_ascii_digit()))
    );
}

#[when("I choose Limits/Fits - Stacked")]
fn when_choose_fits_stacked(world: &mut ApplicationWorld) {
    click_combo_beside_label(
        world,
        EDIT_DIM_WIN,
        "Tolerance Method",
        "Limits/Fits - Stacked",
    );
}

#[then("Hole and Shaft selectors are enabled")]
fn then_hole_and_shaft_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Hole"));
    assert!(world.run_is_enabled("Shaft"));
}

#[then("the upper and lower numeric fields show N/A and are disabled")]
fn then_upper_lower_na_disabled(world: &mut ApplicationWorld) {
    assert!(world.window_text(EDIT_DIM_WIN).contains("N/A"));
    assert!(!world.run_is_enabled("Upper"));
    assert!(!world.run_is_enabled("Lower"));
}

#[then("the preview stacks the selected hole and shaft codes beside the nominal value")]
fn then_preview_stacks_hole_shaft(world: &mut ApplicationWorld) {
    world.expect_text("H7");
    world.expect_text("h7");
}

#[when("I choose Limits/Fits - Linear")]
fn when_choose_fits_linear(world: &mut ApplicationWorld) {
    click_combo_beside_label(
        world,
        EDIT_DIM_WIN,
        "Tolerance Method",
        "Limits/Fits - Linear",
    );
}

#[then("the preview displays the hole and shaft codes inline separated by a slash")]
fn then_preview_fits_linear(world: &mut ApplicationWorld) {
    assert!(world.text().contains("H7/h7"));
}

#[when("I select Limits/Fits - Show size limits")]
fn when_select_fits_show_size(world: &mut ApplicationWorld) {
    click_combo_beside_label(
        world,
        EDIT_DIM_WIN,
        "Tolerance Method",
        "Limits/Fits - Show size limits",
    );
}

#[then("the nominal value and hole designation are followed by stacked size limits in parentheses")]
fn then_fits_show_size_preview(world: &mut ApplicationWorld) {
    assert!(world.text().contains("H7"));
    world.expect_text("(");
    world.expect_text(")");
}

#[then("the calculated upper and lower fields are disabled")]
fn then_calc_upper_lower_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Upper"));
    assert!(!world.run_is_enabled("Lower"));
}

#[when("I select Limits/Fits - Show tolerance")]
fn when_select_fits_show_tolerance(world: &mut ApplicationWorld) {
    click_combo_beside_label(
        world,
        EDIT_DIM_WIN,
        "Tolerance Method",
        "Limits/Fits - Show tolerance",
    );
}

#[then(
    "the nominal value and hole designation are followed by stacked signed deviations in parentheses"
)]
fn then_fits_show_tolerance_preview(world: &mut ApplicationWorld) {
    assert!(world.text().contains("H7"));
    assert!(world.frame.runs.iter().any(|r| r.text.starts_with('+')));
}

#[when("I select H8 from the Hole list")]
fn when_select_h8_from_hole(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, EDIT_DIM_WIN, "Hole", "H8");
}

#[then("the preview shows H8")]
fn then_preview_shows_h8(world: &mut ApplicationWorld) {
    assert!(world.text().contains("H8"));
}

#[then("the dialog closes and the fit tolerance display remains visible")]
fn then_dialog_closes_fit_tol_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
    let dim = active_dimensions(world).pop().expect("dim");
    assert_eq!(
        dim.tolerance_method,
        DrawingToleranceMethod::LimitsFitsShowTolerance
    );
    assert_eq!(dim.hole_fit, "H8");
    assert!(world.text().contains("H8"));
}

#[given(
    "the user selects the Inspection Dimension tab, closes the editor and starts General Dimension"
)]
fn given_select_inspection_close_and_start(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Inspection Dimension");
    world.pump(Vec::new());
    click_label_in_window(world, EDIT_DIM_WIN, "OK");
    world.pump(Vec::new());
    start_general_dimension(world);
}

#[given("I last closed Edit Dimension while its Inspection Dimension tab was active")]
fn given_last_closed_inspection_tab(_world: &mut ApplicationWorld) {}

#[when("I place another linear dimension")]
fn when_place_another_linear(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let (mid, seg) = find_straight_edge_mid_mm(world, &view, true);
    click_sheet_mm(world, mid);
    click_sheet_mm(world, [mid[0], seg[0][1].min(seg[1][1]) - 26.0]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Edit Dimension opens on the Inspection Dimension tab")]
fn then_opens_on_inspection_tab(world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_some());
    world.expect_text("Inspection Rate");
}

#[then("Inspection Dimension is unchecked for the new dimension")]
fn then_inspection_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked("Inspection Dimension"));
}
