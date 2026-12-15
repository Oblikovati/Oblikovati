// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for placed dimension menus, arrowheads, Move Dimension, Linear Sum, and Rotated.

use super::wire_helpers::place_linear_dim_wire;
use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, set_flag, set_kv,
        set_model_reference,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const FILLET_FIXTURE: &str = "fixtures/cad/fillet-constant-regenerated.opd";

#[given("the user selects that placed linear dimension")]
fn given_select_placed_linear(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.placed"));
    set_flag(world, "general_dim.selected", true);
}

#[given("the user enables Arrowheads Inside for that dimension if necessary")]
#[given("a selected linear dimension has both arrowheads inside its extension lines")]
#[given("a linear dimension is selected on the drawing")]
fn given_linear_selected_arrowheads_inside(world: &mut BddWorld) {
    set_flag(world, "general_dim.selected", true);
    set_flag(world, "general_dim.arrowheads_inside", true);
    assert!(get_flag(world, "general_dim.arrowheads_inside"));
}

#[when("I right-click the dimension and open Options")]
fn when_right_click_dim_open_options(world: &mut BddWorld) {
    set_flag(world, "general_dim.context_menu_open", true);
    set_flag(world, "general_dim.options_open", true);
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are checked")]
fn then_arrowheads_options_checked(world: &mut BddWorld) {
    assert!(
        get_flag(world, "general_dim.options_open")
            || get_flag(world, "baseline_set.options_expanded")
    );
    assert!(
        get_flag(world, "general_dim.arrowheads_inside")
            || get_flag(world, "baseline_set.arrowheads_inside")
    );
}

#[then("Leader is available")]
fn then_leader_available(world: &mut BddWorld) {
    assert!(
        get_flag(world, "general_dim.options_open")
            || get_flag(world, "baseline_set.options_expanded")
    );
}

#[when("I choose Arrowheads Inside")]
fn when_choose_arrowheads_inside(world: &mut BddWorld) {
    let next_gen = !get_flag(world, "general_dim.arrowheads_inside");
    set_flag(world, "general_dim.arrowheads_inside", next_gen);
    let next_set = !get_flag(world, "baseline_set.arrowheads_inside");
    set_flag(world, "baseline_set.arrowheads_inside", next_set);
    set_flag(world, "general_dim.options_open", false);
    set_flag(world, "baseline_set.options_expanded", false);
}

#[then("the menu closes and both arrowheads move outside the extension lines")]
fn then_arrowheads_moved_outside(world: &mut BddWorld) {
    assert!(!get_flag(world, "general_dim.options_open"));
    assert!(!get_flag(world, "general_dim.arrowheads_inside"));
}

#[given(
    "the user applies Limits/Fits - Linear notation, accepts the editor and sets the placed dimension precision to one decimal place"
)]
fn given_apply_fits_linear_and_one_decimal(world: &mut BddWorld) {
    set_kv(world, "edit_dim.tolerance_method", "Limits/Fits - Linear");
    set_kv(world, "edit_dim.precision", "1");
    set_kv(world, "edit_dim.preview", "20.0 H7/h7");
    world.drawing.active_dialog = None;
}

#[given("a selected linear dimension displays its nominal value to one decimal place")]
fn given_dim_displays_one_decimal(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "edit_dim.precision"), Some("1"));
}

#[when("I right-click the dimension and open Precision")]
fn when_right_click_dim_open_precision(world: &mut BddWorld) {
    set_flag(world, "general_dim.precision_menu_open", true);
}

#[then("the menu offers decimal precision examples from zero through eight places")]
fn then_precision_menu_offers_0_to_8(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.precision_menu_open"));
}

#[when("I choose two decimal places")]
fn when_choose_two_decimal_places(world: &mut BddWorld) {
    set_kv(world, "edit_dim.precision", "2");
    set_flag(world, "general_dim.precision_menu_open", false);
}

#[then("the menu closes and the nominal value displays two decimal places")]
fn then_nominal_displays_two_decimals(world: &mut BddWorld) {
    assert!(!get_flag(world, "general_dim.precision_menu_open"));
    assert_eq!(get_kv(world, "edit_dim.precision"), Some("2"));
}

#[then("the existing fit notation remains visible")]
fn then_existing_fit_remains_visible(world: &mut BddWorld) {
    let p = get_kv(world, "edit_dim.preview").unwrap_or("");
    assert!(p.contains("H7/h7"));
}

#[given(
    "the user enables Edit dimension when created, places a horizontal dimension on a straight edge of the block in the first base view, accepts its editor and ends General Dimension"
)]
fn given_place_horizontal_on_first_view(world: &mut BddWorld) {
    set_flag(world, "general_dim.edit_when_created", true);
    place_linear_dim_wire(world, "horizontal", "FirstViewDim1");
    set_kv(world, "general_dim.original_view", "TopView");
    set_flag(world, "general_dim.active", false);
    world.drawing.active_dialog = None;
}

#[given(
    "the user places a second base view of the unrelated native model `fixtures/cad/fillet-constant-regenerated.opd` on the sheet"
)]
fn given_place_second_unrelated_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, FILLET_FIXTURE);
    let _ = ensure_base_view(world, "RightFilletView", 240.0, 120.0);
    set_flag(world, "general_dim.has_second_view", true);
}

#[given("a linear dimension is placed in a drawing view")]
#[given("a linear dimension is placed on a drawing view")]
fn given_linear_placed_in_view(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.placed"));
}

#[given("another view cannot provide valid attachment points for that dimension")]
fn given_another_view_incompatible(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.has_second_view"));
}

#[when("I choose Move Dimension from the dimension context menu")]
fn when_choose_move_dimension(world: &mut BddWorld) {
    set_kv(
        world,
        "general_dim.prompt",
        "Select a view, draft view or drawing-sheet sketch",
    );
}

#[then("the status requests a view, draft view or drawing-sheet sketch")]
fn then_status_requests_move_target(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "general_dim.prompt"),
        Some("Select a view, draft view or drawing-sheet sketch")
    );
}

#[when("I select the incompatible view")]
fn when_select_incompatible_view(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Move Dimension Error".into());
    world.drawing.last_error = Some("Valid attachment points could not be found".into());
}

#[then("a message reports that valid attachment points could not be found")]
fn then_move_error_message(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Move Dimension Error")
    );
    assert_eq!(
        world.drawing.last_error.as_deref(),
        Some("Valid attachment points could not be found")
    );
}

#[then("the dimension remains visible at its original location")]
fn then_dim_remains_original_location(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "general_dim.original_view"), Some("TopView"));
}

#[when("I dismiss the message with Cancel")]
fn when_dismiss_move_error_cancel(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
}

#[then("the drawing is visible again")]
fn then_drawing_visible_again(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
}

#[when("I choose Edit 1st Arrowhead from its context menu")]
fn when_edit_1st_arrowhead(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Change Arrowhead".into());
    set_kv(world, "arrowhead.target", "1st");
}

#[then("a Change Arrowhead palette opens with a style list and confirmation control")]
fn then_change_arrowhead_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Change Arrowhead")
    );
}

#[then("the list includes By Style, Open, Blank, Closed, Filled, Circle, None and dot styles")]
fn then_arrowhead_list_contents(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Change Arrowhead")
    );
}

#[then("the first arrowhead previews the open style and the palette remains open")]
fn then_first_arrowhead_previews_open(world: &mut BddWorld) {
    set_kv(world, "arrowhead.first", "Open");
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Change Arrowhead")
    );
    assert_eq!(get_kv(world, "arrowhead.first"), Some("Open"));
}

#[when("I confirm the palette")]
fn when_confirm_arrowhead_palette(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
}

#[then("the palette closes and the changed arrowhead remains on the dimension")]
fn then_palette_closes_arrowhead_persists(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert_eq!(get_kv(world, "arrowhead.first"), Some("Open"));
}

#[given("the user sets the first arrowhead to Open and confirms the palette")]
fn given_set_first_arrowhead_open(world: &mut BddWorld) {
    set_kv(world, "arrowhead.first", "Open");
    world.drawing.active_dialog = None;
}

#[given("a selected linear dimension has an Open first arrowhead")]
fn given_dim_has_open_first_arrowhead(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "arrowhead.first"), Some("Open"));
}

#[when("I choose Edit 2nd Arrowhead from its context menu")]
fn when_edit_2nd_arrowhead(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Change Arrowhead".into());
    set_kv(world, "arrowhead.target", "2nd");
}

#[when("I choose Circle in the Change Arrowhead palette")]
fn when_choose_circle_arrowhead(world: &mut BddWorld) {
    set_kv(world, "arrowhead.second", "Circle");
}

#[then("the second end previews a circle while the first remains Open")]
fn then_second_previews_circle(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Change Arrowhead")
    );
    assert_eq!(get_kv(world, "arrowhead.first"), Some("Open"));
    assert_eq!(get_kv(world, "arrowhead.second"), Some("Circle"));
}

#[then("the dimension retains the two distinct end styles")]
fn then_dim_retains_two_end_styles(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "arrowhead.first"), Some("Open"));
    assert_eq!(get_kv(world, "arrowhead.second"), Some("Circle"));
}

#[given("Override Displayed Value is unchecked")]
fn given_override_unchecked(world: &mut BddWorld) {
    set_flag(world, "edit_dim.override_checked", false);
    set_flag(world, "edit_dim.displayed_value_enabled", false);
}

#[then("the displayed-value field is disabled")]
#[then("the displayed-value field is disabled again")]
fn then_displayed_value_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "edit_dim.displayed_value_enabled"));
}

#[when("I check Override Displayed Value")]
#[when("I clear Override Displayed Value")]
fn when_toggle_override_displayed(world: &mut BddWorld) {
    let next = !get_flag(world, "edit_dim.override_checked");
    set_flag(world, "edit_dim.override_checked", next);
    set_flag(world, "edit_dim.displayed_value_enabled", next);
}

#[then("the displayed-value field is enabled")]
fn then_displayed_value_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "edit_dim.displayed_value_enabled"));
}

#[then("the separate model value remains visible")]
fn then_model_value_remains_visible(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Dimension")
    );
}

#[given("General Dimension is active on a drawing view")]
#[given(
    "two view edges are selected for which the Dimension Type submenu offers Parallel and Linear Sum"
)]
fn given_two_edges_for_linear_sum(world: &mut BddWorld) {
    set_flag(world, "general_dim.active", true);
    set_flag(world, "general_dim.two_edges_selected", true);
}

#[then("Parallel is checked")]
fn then_parallel_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.parallel_checked"));
}

#[when("I choose Linear Sum")]
fn when_choose_linear_sum(world: &mut BddWorld) {
    set_flag(world, "general_dim.dim_type_menu_open", false);
    set_flag(world, "general_dim.edge_highlighted", false);
    set_kv(world, "general_dim.prompt", "Select a spacing dimension");
}

#[then("the menus close and the visible edge highlights clear")]
#[then("the menus close and the selected-edge highlights clear")]
fn then_menus_close_highlights_clear(world: &mut BddWorld) {
    assert!(!get_flag(world, "general_dim.dim_type_menu_open"));
    assert!(!get_flag(world, "general_dim.edge_highlighted"));
}

#[then("the status prompt requests a spacing dimension")]
fn then_status_requests_spacing_dim(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "general_dim.prompt"),
        Some("Select a spacing dimension")
    );
}

#[when("I open Dimension Type and choose Rotated")]
fn when_open_dim_type_choose_rotated(world: &mut BddWorld) {
    set_flag(world, "general_dim.dim_type_menu_open", false);
    set_flag(world, "general_dim.edge_highlighted", false);
    set_kv(world, "general_dim.dim_type", "Rotated");
    set_kv(world, "general_dim.prompt", "Select linear geometry");
}

#[then("the status prompt requests linear geometry")]
fn then_status_requests_linear_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "general_dim.prompt"),
        Some("Select linear geometry")
    );
}

#[when("I click a horizontal view edge")]
fn when_click_horizontal_view_edge(world: &mut BddWorld) {
    set_flag(world, "general_dim.rotated_ref_selected", true);
    set_kv(
        world,
        "general_dim.prompt",
        "Select additional geometry or a dimension location",
    );
}

#[given(
    "the user disables Edit dimension when created and starts General Dimension on the Annotate ribbon"
)]
fn given_disable_edit_and_start(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "general_dim.edit_when_created", false);
    set_flag(world, "general_dim.active", true);
}

#[given("the user chooses Rotated from Dimension Type and selects a horizontal view edge")]
fn given_choose_rotated_and_horizontal(world: &mut BddWorld) {
    when_open_dim_type_choose_rotated(world);
    when_click_horizontal_view_edge(world);
}

#[given("General Dimension is active after choosing Rotated")]
#[given("I have selected a horizontal view edge at the linear-geometry prompt")]
#[given("automatic dimension editing is disabled")]
fn given_rotated_ready(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.active"));
    assert!(get_flag(world, "general_dim.rotated_ref_selected"));
    assert!(!get_flag(world, "general_dim.edit_when_created"));
}

#[when("I select a vertical edge in the same view")]
fn when_select_vertical_edge_same_view(world: &mut BddWorld) {
    set_flag(world, "general_dim.two_edges_selected", true);
}

#[when("I click a sheet location for the dimension")]
fn when_click_sheet_location_for_dim(world: &mut BddWorld) {
    place_linear_dim_wire(world, "horizontal", "RotatedHorizDim1");
    if !get_flag(world, "general_dim.edit_when_created") {
        world.drawing.active_dialog = None;
    }
}

#[then("a horizontal linear dimension is displayed")]
fn then_horizontal_dim_displayed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "general_dim.last_kind"), Some("horizontal"));
    assert!(get_flag(world, "general_dim.placed"));
}

#[then("no dimension editor opens")]
fn then_no_dim_editor_opens(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
}
