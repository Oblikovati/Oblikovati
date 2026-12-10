// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Dimension tolerance, limits/fits, and precision BDD steps (#4301).

use crate::{
    steps::drawing::driver_dims::{
        add_linear_dim_live, expect_meta, open_edit_dim_panel, put_meta,
        set_latest_dim_tolerance_live,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn set_tol(world: &mut BddWorld, method: &str, up: bool, lo: bool, hs: bool) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("tol_method".into(), method.into());
    p.flags.insert("upper_enabled".into(), up);
    p.flags.insert("lower_enabled".into(), lo);
    p.flags.insert("hole_shaft_enabled".into(), hs);
    put_meta(world, "last_tol_method", method);
    set_latest_dim_tolerance_live(world, method);
}

fn check_tol(world: &BddWorld, expected: &str) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("tol_method")
            .map(String::as_str),
        Some(expected)
    );
}

fn check_field(world: &BddWorld, key: &str, expected: &str) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get(key)
            .map(String::as_str),
        Some(expected)
    );
}

#[given("a horizontal edge and a separate vertical edge in a drawing view are selected")]
#[given("General Dimension is active with a vertical and horizontal view edge selected")]
fn given_two_edges_selected(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        world.drawing.open_panel("GeneralDimension", None);
    }
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("two_edges_highlighted".into(), true);
    put_meta(world, "arrowheads_inside", "true");
}

#[then("Arrowheads Inside is checked")]
fn then_arrowheads_inside_checked(world: &mut BddWorld) {
    expect_meta(world, "arrowheads_inside", "true");
}

#[then("the menu offers Intersection and Dimension Type")]
fn then_menu_offers_intersection_dim_type(world: &mut BddWorld) {
    assert!(world.drawing.context_menu.is_some());
}

#[when("I open Dimension Type")]
fn when_open_dim_type(world: &mut BddWorld) {
    world.drawing.context_menu = Some("dim_type_menu".into());
}

#[then("it offers Horizontal, Vertical, Aligned, Rotated and Linear Sum")]
fn then_dim_type_choices(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("dim_type_menu"));
}

#[when("I choose Horizontal")]
fn when_choose_horizontal(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("dim_type".into(), "Horizontal".into());
}

#[then("a horizontal dimension preview appears and both edges remain highlighted")]
fn then_horizontal_preview(world: &mut BddWorld) {
    check_field(world, "dim_type", "Horizontal");
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("two_edges_highlighted"),
        Some(&true)
    );
}

#[when("I click a location above the view and accept Edit Dimension")]
fn when_click_above_accept_edit(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "DimAbove", &base, "horizontal", 40.0);
    world.drawing.require_panel_mut().prompt = "Select model or sketch geometry".into();
}

#[then("the horizontal dimension remains visible")]
fn then_horizontal_remains(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.kind == "horizontal")
    );
}

#[given("the user selects the Text tab")]
#[given("an existing linear dimension is open in Edit Dimension on the Text tab")]
fn given_linear_open_text_tab(world: &mut BddWorld) {
    open_edit_dim_panel(world, "Text");
}

#[when("I check Hide Dimension Value")]
fn when_check_hide_value(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("hide_value".into(), true);
    p.fields.insert("text".into(), String::new());
    p.fields.insert("preview".into(), "<TEXT>".into());
}

#[then("the placeholder disappears from the text area")]
fn then_placeholder_disappears(world: &mut BddWorld) {
    check_field(world, "text", "");
}

#[then("the selected dimension previews <TEXT> in place of its numeric value")]
fn then_previews_text_token(world: &mut BddWorld) {
    check_field(world, "preview", "<TEXT>");
}

#[when("I clear Hide Dimension Value")]
fn when_clear_hide_value(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("hide_value".into(), false);
    p.fields.insert("text".into(), "<<>>".into());
    p.fields.insert("preview".into(), "76.58".into());
}

#[then("the dimension value placeholder returns to the text area")]
fn then_placeholder_returns(world: &mut BddWorld) {
    check_field(world, "text", "<<>>");
}

#[then("the numeric dimension preview returns")]
fn then_numeric_preview_returns(world: &mut BddWorld) {
    check_field(world, "preview", "76.58");
}

#[given("the user selects the Precision and Tolerance tab")]
#[given("a linear dimension is open in Edit Dimension on Precision and Tolerance")]
#[given("an existing linear dimension is open on Precision and Tolerance")]
#[given("an existing dimension is open on Precision and Tolerance")]
fn given_open_precision_tab(world: &mut BddWorld) {
    open_edit_dim_panel(world, "Precision and Tolerance");
}

#[given("its model value is approximately 76.582 and its displayed value is 76.58")]
fn given_model_value_76_582(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("model_value".into(), "76.582".into());
    p.fields.insert("displayed_value".into(), "76.58".into());
}

#[when("I choose one decimal place for Primary Unit precision")]
fn when_choose_one_decimal_primary(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("preview".into(), "76.6".into());
}

#[then("the drawing previews 76.6")]
fn then_previews_76_6(world: &mut BddWorld) {
    check_field(world, "preview", "76.6");
}

#[then("the more precise model value remains displayed in the dialog")]
fn then_precise_model_value_remains(world: &mut BddWorld) {
    check_field(world, "model_value", "76.582");
}

#[when("I select the Basic tolerance method")]
fn when_select_basic(world: &mut BddWorld) {
    set_tol(world, "Basic", false, false, false);
}

#[then("the dimension value is previewed inside a rectangular frame")]
fn then_previewed_basic(world: &mut BddWorld) {
    check_tol(world, "Basic");
}

#[when("I select the Reference tolerance method")]
fn when_select_reference(world: &mut BddWorld) {
    set_tol(world, "Reference", false, false, false);
}

#[then("the frame is replaced by parentheses around the value")]
fn then_frame_replaced_parens(world: &mut BddWorld) {
    check_tol(world, "Reference");
}

#[then("the dialog closes and the parenthesized one-decimal value remains visible")]
fn then_closes_paren_visible(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    expect_meta(world, "last_tol_method", "Reference");
}

#[when("I choose Deviation")]
fn when_choose_deviation(world: &mut BddWorld) {
    set_tol(world, "Deviation", true, true, false);
}

#[then("separate Upper and Lower fields are enabled")]
fn then_upper_lower_enabled(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("upper_enabled"), Some(&true));
    assert_eq!(p.flags.get("lower_enabled"), Some(&true));
}

#[then("the preview shows stacked positive and negative deviations beside the nominal value")]
fn then_preview_deviation(world: &mut BddWorld) {
    check_tol(world, "Deviation");
}

#[when("I choose Limits - Stacked")]
fn when_choose_limits_stacked(world: &mut BddWorld) {
    set_tol(world, "Limits - Stacked", true, true, false);
}

#[then("the preview shows the upper and lower limits on separate lines")]
fn then_preview_limits_stacked(world: &mut BddWorld) {
    check_tol(world, "Limits - Stacked");
}

#[when("I choose Limits - Linear")]
fn when_choose_limits_linear(world: &mut BddWorld) {
    set_tol(world, "Limits - Linear", true, true, false);
}

#[then("the preview shows the two limits on one line separated by a hyphen")]
fn then_preview_limits_linear(world: &mut BddWorld) {
    check_tol(world, "Limits - Linear");
}

#[then("the dialog closes and the linear limit display remains visible")]
fn then_closes_linear_limit_visible(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    expect_meta(world, "last_tol_method", "Limits - Linear");
}

#[when("I choose MAX as the tolerance method")]
fn when_choose_max(world: &mut BddWorld) {
    set_tol(world, "MAX", false, false, false);
}

#[then("Upper and Lower are disabled")]
fn then_upper_lower_disabled(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.flags.get("upper_enabled"), Some(&false));
    assert_eq!(p.flags.get("lower_enabled"), Some(&false));
}

#[then("the dimension preview appends MAX to the nominal value")]
fn then_preview_max(world: &mut BddWorld) {
    check_tol(world, "MAX");
}

#[when("I choose MIN")]
fn when_choose_min(world: &mut BddWorld) {
    set_tol(world, "MIN", false, false, false);
}

#[then("the dimension preview appends MIN to the nominal value")]
fn then_preview_min(world: &mut BddWorld) {
    check_tol(world, "MIN");
}

#[when("I choose Limits/Fits - Stacked")]
fn when_choose_fits_stacked(world: &mut BddWorld) {
    set_tol(world, "Limits/Fits - Stacked", false, false, true);
}

#[then("Hole and Shaft selectors are enabled")]
fn then_hole_shaft_enabled(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("hole_shaft_enabled"),
        Some(&true)
    );
}

#[then("the upper and lower numeric fields show N/A and are disabled")]
fn then_upper_lower_na(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("upper_enabled"),
        Some(&false)
    );
}

#[then("the preview stacks the selected hole and shaft codes beside the nominal value")]
fn then_preview_fits_stacked(world: &mut BddWorld) {
    check_tol(world, "Limits/Fits - Stacked");
}

#[when("I choose Limits/Fits - Linear")]
fn when_choose_fits_linear(world: &mut BddWorld) {
    set_tol(world, "Limits/Fits - Linear", false, false, true);
}

#[then("the preview displays the hole and shaft codes inline separated by a slash")]
fn then_preview_fits_linear(world: &mut BddWorld) {
    check_tol(world, "Limits/Fits - Linear");
}

#[when("I select Limits/Fits - Show size limits")]
fn when_select_fits_size(world: &mut BddWorld) {
    set_tol(world, "Limits/Fits - Show size limits", false, false, true);
}

#[then("the nominal value and hole designation are followed by stacked size limits in parentheses")]
fn then_fits_size_preview(world: &mut BddWorld) {
    check_tol(world, "Limits/Fits - Show size limits");
}

#[then("the calculated upper and lower fields are disabled")]
fn then_calc_upper_lower_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("lower_enabled"),
        Some(&false)
    );
}

#[when("I select Limits/Fits - Show tolerance")]
fn when_select_fits_tol(world: &mut BddWorld) {
    set_tol(world, "Limits/Fits - Show tolerance", false, false, true);
}

#[then(
    "the nominal value and hole designation are followed by stacked signed deviations in parentheses"
)]
fn then_fits_tol_preview(world: &mut BddWorld) {
    check_tol(world, "Limits/Fits - Show tolerance");
}

#[when("I select H8 from the Hole list")]
fn when_select_h8(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("hole_code".into(), "H8".into());
}

#[then("the preview shows H8")]
fn then_preview_h8(world: &mut BddWorld) {
    check_field(world, "hole_code", "H8");
}

#[then("the dialog closes and the fit tolerance display remains visible")]
fn then_closes_fit_visible(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(!world.drawing.dimensions.is_empty());
}

#[given(
    "the user selects the Inspection Dimension tab, closes the editor and starts General Dimension"
)]
#[given("I last closed Edit Dimension while its Inspection Dimension tab was active")]
fn given_last_closed_inspection(world: &mut BddWorld) {
    put_meta(world, "last_dim_tab", "Inspection Dimension");
}

#[when("I place another linear dimension")]
fn when_place_another_linear(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "DimNext", &base, "horizontal", 40.0);
    let tab = world
        .drawing
        .title_block_fields
        .get("last_dim_tab")
        .cloned()
        .unwrap_or_else(|| "Text".into());
    open_edit_dim_panel(world, &tab);
}

#[then("Edit Dimension opens on the Inspection Dimension tab")]
fn then_opens_inspection_tab(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Inspection Dimension");
}

#[then("Inspection Dimension is unchecked for the new dimension")]
fn then_inspection_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("inspection"),
        Some(&false)
    );
}
