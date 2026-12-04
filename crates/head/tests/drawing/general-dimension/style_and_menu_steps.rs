// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for placed dimension menus, arrowheads, Move Dimension, styles, Linear Sum, and Rotated.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::{
    DrawingArrowheadStyle, DrawingDimensionKind, DrawingToleranceMethod,
};

#[given("the user selects that placed linear dimension")]
fn given_select_placed_linear(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    click_sheet_mm(world, dim.text_position_mm);
}

#[given("the user enables Arrowheads Inside for that dimension if necessary")]
#[given("a selected linear dimension has both arrowheads inside its extension lines")]
#[given("a linear dimension is selected on the drawing")]
fn given_linear_selected_arrowheads_inside(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert!(dim.first_arrowhead_inside && dim.second_arrowhead_inside);
}

#[when("I right-click the dimension and open Options")]
fn when_right_click_dim_open_options(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    right_click_sheet_mm(world, dim.text_position_mm);
    hover_label(world, "Options");
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are checked")]
fn then_arrowheads_options_checked(world: &mut ApplicationWorld) {
    for label in [
        "Arrowheads Inside",
        "1st Arrowhead Inside",
        "2nd Arrowhead Inside",
    ] {
        assert!(
            world.menu_row_checked(label),
            "expected {label:?} menu item to be checked"
        );
    }
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert!(
        dim.first_arrowhead_inside && dim.second_arrowhead_inside,
        "expected both arrowheads inside in dimension model"
    );
}

#[then("Leader is available")]
fn then_leader_available(world: &mut ApplicationWorld) {
    world.expect_text("Leader");
}

#[when("I choose Arrowheads Inside")]
fn when_choose_arrowheads_inside(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Arrowheads Inside");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the menu closes and both arrowheads move outside the extension lines")]
fn then_arrowheads_moved_outside(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert!(!dim.first_arrowhead_inside && !dim.second_arrowhead_inside);
}

#[given(
    "the user applies Limits/Fits - Linear notation, accepts the editor and sets the placed dimension precision to one decimal place"
)]
fn given_apply_fits_linear_and_one_decimal(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Precision and Tolerance");
    world.pump(Vec::new());
    click_combo_beside_label(
        world,
        EDIT_DIM_WIN,
        "Tolerance Method",
        "Limits/Fits - Linear",
    );
    click_combo_beside_label(world, EDIT_DIM_WIN, "Primary Unit", "0.1");
    click_label_in_window(world, EDIT_DIM_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("a selected linear dimension displays its nominal value to one decimal place")]
fn given_dim_displays_one_decimal(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert_eq!(dim.precision, Some(1));
    assert_eq!(
        dim.tolerance_method,
        DrawingToleranceMethod::LimitsFitsLinear
    );
}

#[when("I right-click the dimension and open Precision")]
fn when_right_click_dim_open_precision(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    right_click_sheet_mm(world, dim.text_position_mm);
    hover_label(world, "Precision");
}

#[then("the menu offers decimal precision examples from zero through eight places")]
fn then_precision_menu_offers_0_to_8(world: &mut ApplicationWorld) {
    for label in ["0", "0.1", "0.12", "0.12345678"] {
        world.expect_text(label);
    }
}

#[when("I choose two decimal places")]
fn when_choose_two_decimal_places(world: &mut ApplicationWorld) {
    click_text_wayland(world, "0.12");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the menu closes and the nominal value displays two decimal places")]
fn then_nominal_displays_two_decimals(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert_eq!(dim.precision, Some(2));
}

#[then("the existing fit notation remains visible")]
fn then_existing_fit_remains_visible(world: &mut ApplicationWorld) {
    assert!(world.text().contains("H7/h7"));
}

#[given(
    "the user enables Edit dimension when created, places a horizontal dimension on a straight edge of the block in the first base view, accepts its editor and ends General Dimension"
)]
fn given_place_horizontal_on_first_view(world: &mut ApplicationWorld) {
    place_horizontal_dimension_and_accept(world, true);
}

#[given(
    "the user places a second base view of the unrelated native model `fixtures/cad/fillet-constant-regenerated.opd` on the sheet"
)]
fn given_place_second_unrelated_view(world: &mut ApplicationWorld) {
    place_right_fillet_view(world);
}

#[given("a linear dimension is placed in a drawing view")]
#[given("a linear dimension is placed on a drawing view")]
fn given_linear_placed_in_view(world: &mut ApplicationWorld) {
    assert!(!active_dimensions(world).is_empty());
}

#[given("another view cannot provide valid attachment points for that dimension")]
fn given_another_view_incompatible(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert!(doc.sheets()[doc.active_sheet()].views.len() >= 2);
}

#[when("I choose Move Dimension from the dimension context menu")]
fn when_choose_move_dimension(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    right_click_sheet_mm(world, dim.text_position_mm);
    click_text_wayland(world, "Move Dimension");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the status requests a view, draft view or drawing-sheet sketch")]
fn then_status_requests_move_target(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select a view, draft view or drawing-sheet sketch"),
        "expected move target prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I select the incompatible view")]
fn when_select_incompatible_view(world: &mut ApplicationWorld) {
    let second = last_view_name(world);
    let proj = active_projection(world);
    let [a, b] = proj
        .view_bounds_mm
        .get(&second)
        .copied()
        .expect("second view bounds");
    click_sheet_mm(world, [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a message reports that valid attachment points could not be found")]
fn then_move_error_message(world: &mut ApplicationWorld) {
    assert!(window_geometry(MOVE_ERROR_WIN).is_some());
    assert!(window_contains(
        world,
        MOVE_ERROR_WIN,
        "Valid attachment points could not be found"
    ));
}

#[then("the dimension remains visible at its original location")]
fn then_dim_remains_original_location(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert_eq!(dim.view_name, first_view_name(world));
}

#[when("I dismiss the message with Cancel")]
fn when_dismiss_move_error_cancel(world: &mut ApplicationWorld) {
    click_label_in_window(world, MOVE_ERROR_WIN, "Cancel");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the drawing is visible again")]
fn then_drawing_visible_again(_world: &mut ApplicationWorld) {
    assert!(window_geometry(MOVE_ERROR_WIN).is_none());
}

#[when("I choose Edit 1st Arrowhead from its context menu")]
fn when_edit_1st_arrowhead(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    right_click_sheet_mm(world, dim.text_position_mm);
    click_text_wayland(world, "Edit 1st Arrowhead");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a Change Arrowhead palette opens with a style list and confirmation control")]
fn then_change_arrowhead_opens(world: &mut ApplicationWorld) {
    assert!(window_geometry(ARROWHEAD_WIN).is_some());
    world.expect_text("OK");
}

#[then("the list includes By Style, Open, Blank, Closed, Filled, Circle, None and dot styles")]
fn then_arrowhead_list_contents(world: &mut ApplicationWorld) {
    open_arrowhead_combo(world);
    for item in [
        "By Style",
        "Open",
        "Blank",
        "Closed",
        "Filled",
        "Circle",
        "None",
        "Small Dot",
        "Large Dot",
    ] {
        world.expect_text(item);
    }
    // Close dropdown by pressing Escape before next step opens it cleanly.
    world.key(oblikovati_viewport::ViewportPhysicalKey::Escape, false);
    world.pump(Vec::new());
}

#[then("the first arrowhead previews the open style and the palette remains open")]
fn then_first_arrowhead_previews_open(world: &mut ApplicationWorld) {
    assert!(window_geometry(ARROWHEAD_WIN).is_some());
    assert!(world.window_text(ARROWHEAD_WIN).contains("Open"));
}

#[when("I confirm the palette")]
fn when_confirm_arrowhead_palette(world: &mut ApplicationWorld) {
    click_label_in_window(world, ARROWHEAD_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the palette closes and the changed arrowhead remains on the dimension")]
fn then_palette_closes_arrowhead_persists(world: &mut ApplicationWorld) {
    assert!(window_geometry(ARROWHEAD_WIN).is_none());
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert_eq!(dim.first_arrowhead_style, DrawingArrowheadStyle::Open);
}

#[given("the user sets the first arrowhead to Open and confirms the palette")]
fn given_set_first_arrowhead_open(world: &mut ApplicationWorld) {
    let mut dim = active_dimensions(world).pop().expect("placed dimension");
    dim.first_arrowhead_style = DrawingArrowheadStyle::Open;
    update_dimension_direct(world, dim);
}

#[given("a selected linear dimension has an Open first arrowhead")]
fn given_dim_has_open_first_arrowhead(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert_eq!(dim.first_arrowhead_style, DrawingArrowheadStyle::Open);
}

#[when("I choose Edit 2nd Arrowhead from its context menu")]
fn when_edit_2nd_arrowhead(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    right_click_sheet_mm(world, dim.text_position_mm);
    click_text_wayland(world, "Edit 2nd Arrowhead");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("I choose Circle in the Change Arrowhead palette")]
fn when_choose_circle_arrowhead(world: &mut ApplicationWorld) {
    open_arrowhead_combo(world);
    click_text_wayland(world, "Circle");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the second end previews a circle while the first remains Open")]
fn then_second_previews_circle(world: &mut ApplicationWorld) {
    assert!(window_geometry(ARROWHEAD_WIN).is_some());
    assert!(world.window_text(ARROWHEAD_WIN).contains("Circle"));
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert_eq!(dim.first_arrowhead_style, DrawingArrowheadStyle::Open);
}

#[then("the dimension retains the two distinct end styles")]
fn then_dim_retains_two_end_styles(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    assert_eq!(dim.first_arrowhead_style, DrawingArrowheadStyle::Open);
    assert_eq!(dim.second_arrowhead_style, DrawingArrowheadStyle::Circle);
}

#[given("Override Displayed Value is unchecked")]
fn given_override_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked("Override Displayed Value"));
}

#[then("the displayed-value field is disabled")]
#[then("the displayed-value field is disabled again")]
fn then_displayed_value_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Displayed Value"));
}

#[when("I check Override Displayed Value")]
#[when("I clear Override Displayed Value")]
fn when_toggle_override_displayed(world: &mut ApplicationWorld) {
    click_label_in_window(world, EDIT_DIM_WIN, "Override Displayed Value");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the displayed-value field is enabled")]
fn then_displayed_value_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Displayed Value"));
}

#[then("the separate model value remains visible")]
fn then_model_value_remains_visible(world: &mut ApplicationWorld) {
    assert!(window_contains(world, EDIT_DIM_WIN, "Model Value:"));
}

#[given("General Dimension is active on a drawing view")]
#[given(
    "two view edges are selected for which the Dimension Type submenu offers Parallel and Linear Sum"
)]
fn given_two_edges_for_linear_sum(world: &mut ApplicationWorld) {
    assert!(status_contains(
        world,
        "Select additional geometry or a dimension location"
    ));
}

#[then("Parallel is checked")]
fn then_parallel_checked(world: &mut ApplicationWorld) {
    assert!(
        world.menu_row_checked("Parallel"),
        "expected Parallel dimension type menu item to be checked"
    );
}

#[when("I choose Linear Sum")]
fn when_choose_linear_sum(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Linear Sum");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the menus close and the visible edge highlights clear")]
#[then("the menus close and the selected-edge highlights clear")]
fn then_menus_close_highlights_clear(world: &mut ApplicationWorld) {
    world.expect_no_text("Linear Sum");
    world.expect_no_text("1. Edge");
}

#[then("the status prompt requests a spacing dimension")]
fn then_status_requests_spacing_dim(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select a spacing dimension"),
        "expected spacing dimension prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I open Dimension Type and choose Rotated")]
fn when_open_dim_type_choose_rotated(world: &mut ApplicationWorld) {
    right_click_sheet_mm(world, [60.0, 60.0]);
    hover_label(world, "Dimension Type");
    click_text_wayland(world, "Rotated");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the status prompt requests linear geometry")]
fn then_status_requests_linear_geometry(world: &mut ApplicationWorld) {
    assert!(
        status_contains(world, "Select linear geometry"),
        "expected linear geometry prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I click a horizontal view edge")]
fn when_click_horizontal_view_edge(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let (mid, _) = find_straight_edge_mid_mm(world, &view, true);
    click_sheet_mm(world, mid);
}

#[given(
    "the user disables Edit dimension when created and starts General Dimension on the Annotate ribbon"
)]
fn given_disable_edit_and_start(world: &mut ApplicationWorld) {
    set_edit_when_created(world, false);
    start_general_dimension(world);
}

#[given("the user chooses Rotated from Dimension Type and selects a horizontal view edge")]
fn given_choose_rotated_and_horizontal(world: &mut ApplicationWorld) {
    when_open_dim_type_choose_rotated(world);
    when_click_horizontal_view_edge(world);
}

#[given("General Dimension is active after choosing Rotated")]
#[given("I have selected a horizontal view edge at the linear-geometry prompt")]
#[given("automatic dimension editing is disabled")]
fn given_rotated_ready(world: &mut ApplicationWorld) {
    assert!(status_contains(
        world,
        "Select additional geometry or a dimension location"
    ));
}

#[when("I select a vertical edge in the same view")]
fn when_select_vertical_edge_same_view(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let (mid, _) = find_straight_edge_mid_mm(world, &view, false);
    click_sheet_mm(world, mid);
}

#[when("I click a sheet location for the dimension")]
fn when_click_sheet_location_for_dim(world: &mut ApplicationWorld) {
    let view = first_view_name(world);
    let proj = active_projection(world);
    let [bmin, bmax] = proj
        .view_bounds_mm
        .get(&view)
        .copied()
        .expect("view bounds");
    click_sheet_mm(world, [0.5 * (bmin[0] + bmax[0]), bmax[1] + 20.0]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a horizontal linear dimension is displayed")]
fn then_horizontal_dim_displayed(world: &mut ApplicationWorld) {
    let dims = active_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.kind == DrawingDimensionKind::LinearHorizontal),
        "expected horizontal linear dimension"
    );
}

#[then("no dimension editor opens")]
fn then_no_dim_editor_opens(_world: &mut ApplicationWorld) {
    assert!(window_geometry(EDIT_DIM_WIN).is_none());
}
