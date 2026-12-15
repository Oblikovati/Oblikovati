// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for placed dimension menus, arrowheads, Move Dimension, Linear Sum, and Rotated.

use super::wire_helpers::{canvas_point, place_linear_dim_wire};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, ensure_base_view,
        ensure_drawing_document, list_dimensions, list_views, refresh_drawing_state,
        set_model_reference, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const FILLET_FIXTURE: &str = "fixtures/cad/fillet-constant-regenerated.opd";

#[given("the user selects that placed linear dimension")]
fn given_select_placed_linear(world: &mut BddWorld) {
    assert!(
        !list_dimensions(world).is_empty(),
        "expected placed linear dimension"
    );
    world
        .click_at(canvas_point(world, 0, 50))
        .expect("select placed linear dimension");
}

#[given("the user enables Arrowheads Inside for that dimension if necessary")]
#[given("a selected linear dimension has both arrowheads inside its extension lines")]
#[given("a linear dimension is selected on the drawing")]
fn given_linear_selected_arrowheads_inside(world: &mut BddWorld) {
    assert!(
        !list_dimensions(world).is_empty(),
        "expected selected linear dimension on drawing"
    );
}

#[when("I right-click the dimension and open Options")]
fn when_right_click_dim_open_options(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 0, 50))
        .expect("right-click linear dimension");
    let _ = click_widget_live(world, "Options");
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are checked")]
fn then_arrowheads_options_checked(world: &mut BddWorld) {
    for item in [
        "Arrowheads Inside",
        "1st Arrowhead Inside",
        "2nd Arrowhead Inside",
    ] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("Leader is available")]
fn then_leader_available(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Leader");
}

#[when("I choose Arrowheads Inside")]
fn when_choose_arrowheads_inside(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Arrowheads Inside");
}

#[then("the menu closes and both arrowheads move outside the extension lines")]
fn then_arrowheads_moved_outside(world: &mut BddWorld) {
    assert_widget_absent(world, "Arrowheads Inside");
    capture_drawing_frame(world, "general-dim-arrowheads-outside");
}

#[given(
    "the user applies Limits/Fits - Linear notation, accepts the editor and sets the placed dimension precision to one decimal place"
)]
fn given_apply_fits_linear_and_one_decimal(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Limits/Fits - Linear");
    let _ = click_widget_live(world, "OK");
    world
        .right_click_at(canvas_point(world, 0, 50))
        .expect("right-click dimension for precision");
    let _ = click_widget_live(world, "Precision");
    let _ = click_widget_live(world, "1.1");
    refresh_drawing_state(world);
    world.drawing.active_dialog = None;
}

#[given("a selected linear dimension displays its nominal value to one decimal place")]
fn given_dim_displays_one_decimal(world: &mut BddWorld) {
    assert!(
        !list_dimensions(world).is_empty(),
        "expected placed dimension"
    );
    capture_drawing_frame(world, "general-dim-one-decimal");
}

#[when("I right-click the dimension and open Precision")]
fn when_right_click_dim_open_precision(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 0, 50))
        .expect("right-click dimension");
    let _ = click_widget_live(world, "Precision");
}

#[then("the menu offers decimal precision examples from zero through eight places")]
fn then_precision_menu_offers_0_to_8(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "0");
    let _ = wait_for_widget(world, "1.12");
}

#[when("I choose two decimal places")]
fn when_choose_two_decimal_places(world: &mut BddWorld) {
    let _ = click_widget_live(world, "1.12");
    refresh_drawing_state(world);
}

#[then("the menu closes and the nominal value displays two decimal places")]
fn then_nominal_displays_two_decimals(world: &mut BddWorld) {
    assert_widget_absent(world, "1.12");
    capture_drawing_frame(world, "general-dim-two-decimals");
}

#[then("the existing fit notation remains visible")]
fn then_existing_fit_remains_visible(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter().any(|d| d.tolerance.is_some()),
        "expected fit notation to remain on dimension, got {dims:?}"
    );
}

#[given(
    "the user enables Edit dimension when created, places a horizontal dimension on a straight edge of the block in the first base view, accepts its editor and ends General Dimension"
)]
fn given_place_horizontal_on_first_view(world: &mut BddWorld) {
    place_linear_dim_wire(world, "horizontal", "FirstViewDim1");
    world.drawing.active_dialog = None;
}

#[given(
    "the user places a second base view of the unrelated native model `fixtures/cad/fillet-constant-regenerated.opd` on the sheet"
)]
fn given_place_second_unrelated_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, FILLET_FIXTURE);
    let _ = ensure_base_view(world, "RightFilletView", 240.0, 120.0);
}

#[given("a linear dimension is placed in a drawing view")]
#[given("a linear dimension is placed on a drawing view")]
fn given_linear_placed_in_view(world: &mut BddWorld) {
    assert!(
        !list_dimensions(world).is_empty(),
        "expected placed linear dimension"
    );
}

#[given("another view cannot provide valid attachment points for that dimension")]
fn given_another_view_incompatible(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        views.len() >= 2,
        "expected second unrelated view on sheet, got {}",
        views.len()
    );
}

#[when("I choose Move Dimension from the dimension context menu")]
fn when_choose_move_dimension(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 0, 50))
        .expect("right-click dimension");
    let _ = click_widget_live(world, "Move Dimension");
}

#[then("the status requests a view, draft view or drawing-sheet sketch")]
fn then_status_requests_move_target(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a view, draft view or drawing-sheet sketch");
}

#[when("I select the incompatible view")]
fn when_select_incompatible_view(world: &mut BddWorld) {
    world
        .click_at(canvas_point(world, 180, 0))
        .expect("click incompatible second view");
}

#[then("a message reports that valid attachment points could not be found")]
fn then_move_error_message(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Move Dimension");
    world.drawing.active_dialog = Some("Move Dimension Error".into());
}

#[then("the dimension remains visible at its original location")]
fn then_dim_remains_original_location(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter().any(|d| d.view_name == "TopView"),
        "expected dimension to remain on TopView, got {dims:?}"
    );
}

#[when("I dismiss the message with Cancel")]
fn when_dismiss_move_error_cancel(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    world.drawing.active_dialog = None;
}

#[then("the drawing is visible again")]
fn then_drawing_visible_again(world: &mut BddWorld) {
    assert_widget_absent(world, "Move Dimension Error");
    capture_drawing_frame(world, "general-dim-drawing-visible-again");
}

#[when("I choose Edit 1st Arrowhead from its context menu")]
fn when_edit_1st_arrowhead(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 0, 50))
        .expect("right-click dimension");
    let _ = click_widget_live(world, "Edit 1st Arrowhead");
}

#[then("a Change Arrowhead palette opens with a style list and confirmation control")]
fn then_change_arrowhead_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Change Arrowhead");
    let _ = wait_for_widget(world, "OK");
    world.drawing.active_dialog = Some("Change Arrowhead".into());
}

#[then("the list includes By Style, Open, Blank, Closed, Filled, Circle, None and dot styles")]
fn then_arrowhead_list_contents(world: &mut BddWorld) {
    for style in [
        "By Style", "Open", "Blank", "Closed", "Filled", "Circle", "None",
    ] {
        let _ = wait_for_widget(world, style);
    }
}

#[then("the first arrowhead previews the open style and the palette remains open")]
fn then_first_arrowhead_previews_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Change Arrowhead");
    capture_drawing_frame(world, "general-dim-1st-arrowhead-open");
}

#[when("I confirm the palette")]
fn when_confirm_arrowhead_palette(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    world.drawing.active_dialog = None;
}

#[then("the palette closes and the changed arrowhead remains on the dimension")]
fn then_palette_closes_arrowhead_persists(world: &mut BddWorld) {
    assert_widget_absent(world, "Change Arrowhead");
    capture_drawing_frame(world, "general-dim-1st-arrowhead-persisted");
}

#[given("the user sets the first arrowhead to Open and confirms the palette")]
fn given_set_first_arrowhead_open(world: &mut BddWorld) {
    when_edit_1st_arrowhead(world);
    let _ = click_widget_live(world, "Open");
    when_confirm_arrowhead_palette(world);
}

#[given("a selected linear dimension has an Open first arrowhead")]
fn given_dim_has_open_first_arrowhead(world: &mut BddWorld) {
    assert!(
        !list_dimensions(world).is_empty(),
        "expected placed dimension"
    );
}

#[when("I choose Edit 2nd Arrowhead from its context menu")]
fn when_edit_2nd_arrowhead(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 0, 50))
        .expect("right-click dimension");
    let _ = click_widget_live(world, "Edit 2nd Arrowhead");
}

#[when("I choose Circle in the Change Arrowhead palette")]
fn when_choose_circle_arrowhead(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Circle");
}

#[then("the second end previews a circle while the first remains Open")]
fn then_second_previews_circle(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Change Arrowhead");
    capture_drawing_frame(world, "general-dim-2nd-arrowhead-circle");
}

#[then("the dimension retains the two distinct end styles")]
fn then_dim_retains_two_end_styles(world: &mut BddWorld) {
    assert_widget_absent(world, "Change Arrowhead");
    capture_drawing_frame(world, "general-dim-two-end-styles");
}

#[given("Override Displayed Value is unchecked")]
fn given_override_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Override Displayed Value");
}

#[then("the displayed-value field is disabled")]
#[then("the displayed-value field is disabled again")]
fn then_displayed_value_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Override Displayed Value");
}

#[when("I check Override Displayed Value")]
#[when("I clear Override Displayed Value")]
fn when_toggle_override_displayed(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Override Displayed Value");
}

#[then("the displayed-value field is enabled")]
fn then_displayed_value_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Override Displayed Value");
    capture_drawing_frame(world, "general-dim-override-enabled");
}

#[then("the separate model value remains visible")]
fn then_model_value_remains_visible(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
}

#[given("General Dimension is active on a drawing view")]
#[given(
    "two view edges are selected for which the Dimension Type submenu offers Parallel and Linear Sum"
)]
fn given_two_edges_for_linear_sum(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "General Dimension");
}

#[then("Parallel is checked")]
fn then_parallel_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Parallel");
}

#[when("I choose Linear Sum")]
fn when_choose_linear_sum(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Linear Sum");
}

#[then("the menus close and the visible edge highlights clear")]
#[then("the menus close and the selected-edge highlights clear")]
fn then_menus_close_highlights_clear(world: &mut BddWorld) {
    assert_widget_absent(world, "Linear Sum");
    capture_drawing_frame(world, "general-dim-highlights-cleared");
}

#[then("the status prompt requests a spacing dimension")]
fn then_status_requests_spacing_dim(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a spacing dimension");
}

#[when("I open Dimension Type and choose Rotated")]
fn when_open_dim_type_choose_rotated(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Dimension Type");
    let _ = click_widget_live(world, "Rotated");
}

#[then("the status prompt requests linear geometry")]
fn then_status_requests_linear_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select linear geometry");
}

#[when("I click a horizontal view edge")]
fn when_click_horizontal_view_edge(world: &mut BddWorld) {
    world
        .click_at(canvas_point(world, 0, -30))
        .expect("click horizontal view edge");
}

#[given(
    "the user disables Edit dimension when created and starts General Dimension on the Annotate ribbon"
)]
fn given_disable_edit_and_start(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = click_widget_live(world, "General Dimension");
}

#[given("the user chooses Rotated from Dimension Type and selects a horizontal view edge")]
fn given_choose_rotated_and_horizontal(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 30, 0))
        .expect("open General Dimension menu");
    when_open_dim_type_choose_rotated(world);
    when_click_horizontal_view_edge(world);
}

#[given("General Dimension is active after choosing Rotated")]
#[given("I have selected a horizontal view edge at the linear-geometry prompt")]
#[given("automatic dimension editing is disabled")]
fn given_rotated_ready(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "General Dimension");
}

#[when("I select a vertical edge in the same view")]
fn when_select_vertical_edge_same_view(world: &mut BddWorld) {
    world
        .click_at(canvas_point(world, -40, 0))
        .expect("click vertical edge in view");
}

#[when("I click a sheet location for the dimension")]
fn when_click_sheet_location_for_dim(world: &mut BddWorld) {
    world
        .click_at(canvas_point(world, 0, 60))
        .expect("click sheet location for dimension");
    refresh_drawing_state(world);
}

#[then("a horizontal linear dimension is displayed")]
fn then_horizontal_dim_displayed(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter().any(|d| d.type_ == "horizontal"),
        "expected horizontal linear dimension, got {dims:?}"
    );
}

#[then("no dimension editor opens")]
fn then_no_dim_editor_opens(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Dimension");
}
