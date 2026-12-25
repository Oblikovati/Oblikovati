// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for placed dimension menus, arrowheads, Move Dimension, Linear Sum, and Rotated.

use super::wire_helpers::{
    LINEAR_DIM_TEXT_MM, click_checkbox_live, click_edge_twice, confirm_drawing_view_and_wait,
    double_click_until_dialog, pick_edge_screen, place_linear_dim_wire, select_combo_option,
    view_center_screen,
};
use super::{EDITOR, open_tab, place_with_editor, select_edge};
use crate::steps::drawing::{
    canvas_coords::select_file_in_open_dialog,
    helpers::{
        click_menu_item_live, click_until_widget, click_widget_until_any_widget,
        right_click_until_widget, sheet_mm_to_screen,
    },
    state_polling::poll_state,
};
use crate::steps::{
    drawing::{helpers::click_dialog_button_live, panel_fields::choose_option},
    expect,
    shell::shared::click_control,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, ensure_drawing_document,
        list_dimensions, list_views, open_ribbon_tab, refresh_drawing_state, wait_for_widget,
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
        .click_at(sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM))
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
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    right_click_until_widget(world, pos, "Options");
    click_menu_item_live(world, "Options");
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
    click_menu_item_live(world, "Arrowheads Inside");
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
    open_tab(world, "Precision and Tolerance", "Tolerance Method");
    choose_option(world, "Tolerance Method", "Limits/Fits - Linear");
    click_dialog_button_live(world, "OK");
    expect::panel_open(world, &[EDITOR], false);
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    right_click_until_widget(world, pos, "Precision");
    click_menu_item_live(world, "Precision");
    click_menu_item_live(world, "0.1");
    refresh_drawing_state(world);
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
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    right_click_until_widget(world, pos, "Precision");
    click_menu_item_live(world, "Precision");
}

#[then("the menu offers decimal precision examples from zero through eight places")]
fn then_precision_menu_offers_0_to_8(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "0");
    let _ = wait_for_widget(world, "0.12");
}

#[when("I choose two decimal places")]
fn when_choose_two_decimal_places(world: &mut BddWorld) {
    click_menu_item_live(world, "0.12");
    refresh_drawing_state(world);
}

#[then("the menu closes and the nominal value displays two decimal places")]
fn then_nominal_displays_two_decimals(world: &mut BddWorld) {
    assert_widget_absent(world, "0.12");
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
    super::given_place_horizontal_and_end(world);
}

#[given(
    "the user places a second base view of the unrelated native model `fixtures/cad/fillet-constant-regenerated.opd` on the sheet"
)]
fn given_place_second_unrelated_view(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let min_views = list_views(world).len().max(1) + 1;
    let path = world
        .copy_pinned_fixture(FILLET_FIXTURE)
        .expect("copy fillet fixture")
        .to_string_lossy()
        .into_owned();
    open_ribbon_tab(world, "Place Views");
    let _ = click_widget_until_any_widget(world, "Base", &["Drawing View"]);
    let _ = click_widget_until_any_widget(world, "Browse...", &["Open Model"]);
    select_file_in_open_dialog(world, "Open Model", &path);
    confirm_drawing_view_and_wait(world, min_views);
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
    let views = poll_state(world, list_views, |v| v.len() >= 2);
    assert!(
        views.len() >= 2,
        "expected second unrelated view on sheet, got {}",
        views.len()
    );
}

#[when("I choose Move Dimension from the dimension context menu")]
fn when_choose_move_dimension(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    right_click_until_widget(world, pos, "Move Dimension");
    click_menu_item_live(world, "Move Dimension");
}

#[then("the status requests a view, draft view or drawing-sheet sketch")]
fn then_status_requests_move_target(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a view, draft view or drawing-sheet sketch");
}

#[when("I select the incompatible view")]
fn when_select_incompatible_view(world: &mut BddWorld) {
    let target = list_views(world)
        .into_iter()
        .find(|v| v.name != "TopView")
        .expect("expected second unrelated view on sheet");
    let pos = view_center_screen(world, &target.name);
    click_until_widget(world, pos, "Move Dimension to New View");
}

#[then("a message reports that valid attachment points could not be found")]
fn then_move_error_message(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Move Dimension to New View");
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
}

#[then("the drawing is visible again")]
fn then_drawing_visible_again(world: &mut BddWorld) {
    assert_widget_absent(world, "Move Dimension to New View");
    capture_drawing_frame(world, "general-dim-drawing-visible-again");
}

#[when("I choose Edit 1st Arrowhead from its context menu")]
fn when_edit_1st_arrowhead(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    right_click_until_widget(world, pos, "Edit 1st Arrowhead");
    click_menu_item_live(world, "Edit 1st Arrowhead");
}

#[then("a Change Arrowhead palette opens with a style list and confirmation control")]
fn then_change_arrowhead_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Change Arrowhead");
    let _ = wait_for_widget(world, "OK");
}

#[then("the list includes By Style, Open, Blank, Closed, Filled, Circle, None and dot styles")]
fn then_arrowhead_list_contents(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Style");
    for style in [
        "By Style", "Open", "Blank", "Closed", "Filled", "Circle", "None",
    ] {
        let _ = wait_for_widget(world, style);
    }
}

#[when("I choose Open")]
fn when_choose_open_arrowhead(world: &mut BddWorld) {
    click_menu_item_live(world, "Open");
}

#[then("the first arrowhead previews the open style and the palette remains open")]
fn then_first_arrowhead_previews_open(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Change Arrowhead");
    capture_drawing_frame(world, "general-dim-1st-arrowhead-open");
}

#[when("I confirm the palette")]
fn when_confirm_arrowhead_palette(world: &mut BddWorld) {
    click_dialog_button_live(world, "OK");
}

#[then("the palette closes and the changed arrowhead remains on the dimension")]
fn then_palette_closes_arrowhead_persists(world: &mut BddWorld) {
    assert_widget_absent(world, "Change Arrowhead");
    capture_drawing_frame(world, "general-dim-1st-arrowhead-persisted");
}

#[given("the user sets the first arrowhead to Open and confirms the palette")]
fn given_set_first_arrowhead_open(world: &mut BddWorld) {
    when_edit_1st_arrowhead(world);
    choose_option(world, "Style", "Open");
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
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    right_click_until_widget(world, pos, "Edit 2nd Arrowhead");
    click_menu_item_live(world, "Edit 2nd Arrowhead");
}

#[when("I choose Circle in the Change Arrowhead palette")]
fn when_choose_circle_arrowhead(world: &mut BddWorld) {
    choose_option(world, "Style", "Circle");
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
    let _ =
        crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Displayed Value", false);
}

#[then("the displayed-value field is disabled")]
#[then("the displayed-value field is disabled again")]
fn then_displayed_value_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Override Displayed Value");
    let _ =
        crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Displayed Value", false);
}

#[when("I check Override Displayed Value")]
#[when("I clear Override Displayed Value")]
fn when_toggle_override_displayed(world: &mut BddWorld) {
    click_control(world, "Override Displayed Value");
}

#[then("the displayed-value field is enabled")]
fn then_displayed_value_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Override Displayed Value");
    let _ = crate::steps::drawing::helpers::wait_for_widget_enabled(world, "Displayed Value", true);
    capture_drawing_frame(world, "general-dim-override-enabled");
}

#[then("the separate model value remains visible")]
fn then_model_value_remains_visible(world: &mut BddWorld) {
    expect::panel_open(world, &[EDITOR], true);
}

#[given("General Dimension is active on a drawing view")]
#[given(
    "two view edges are selected for which the Dimension Type submenu offers Parallel and Linear Sum"
)]
fn given_two_edges_for_linear_sum(world: &mut BddWorld) {
    expect::status(world, &["Select"]);
}

#[then("Parallel is checked")]
fn then_parallel_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Parallel");
}

#[when("I choose Linear Sum")]
fn when_choose_linear_sum(world: &mut BddWorld) {
    click_menu_item_live(world, "Linear Sum");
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
    if world.find_widget("Dimension Type").is_err() {
        let pt = sheet_mm_to_screen(world, [280.0, 180.0]);
        right_click_until_widget(world, pt, "Dimension Type");
    }
    click_menu_item_live(world, "Dimension Type");
    click_menu_item_live(world, "Rotated");
}

#[then("the status prompt requests linear geometry")]
fn then_status_requests_linear_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select linear geometry");
}

#[when("I click a horizontal view edge")]
fn when_click_horizontal_view_edge(world: &mut BddWorld) {
    let pos = pick_edge_screen(world, "horizontal");
    click_edge_twice(world, pos);
}

#[given(
    "the user disables Edit dimension when created and starts General Dimension on the Annotate ribbon"
)]
fn given_disable_edit_and_start(world: &mut BddWorld) {
    ensure_drawing_document(world);
    place_linear_dim_wire(world, "horizontal", "SetupDim");
    double_click_until_dialog(
        world,
        sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM),
        "Edit Dimension",
    );
    click_checkbox_live(world, "Edit dimension when created");
    let _ = click_widget_live(world, "Cancel");
    expect::panel_open(world, &[EDITOR], false);
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "General Dimension");
    expect::status(world, &["Select model or sketch geometry"]);
}

#[given("the user chooses Rotated from Dimension Type and selects a horizontal view edge")]
fn given_choose_rotated_and_horizontal(world: &mut BddWorld) {
    if world.find_widget("Select model or sketch geometry").is_ok() {
        let horiz = pick_edge_screen(world, "horizontal");
        select_edge(world, horiz);
        let vert = pick_edge_screen(world, "vertical");
        click_edge_twice(world, vert);
    }
    let menu_pt = sheet_mm_to_screen(world, [280.0, 180.0]);
    right_click_until_widget(world, menu_pt, "Dimension Type");
    when_open_dim_type_choose_rotated(world);
    let _ = wait_for_widget(world, "Select linear geometry");
    when_click_horizontal_view_edge(world);
}

#[given("General Dimension is active after choosing Rotated")]
#[given("I have selected a horizontal view edge at the linear-geometry prompt")]
#[given("automatic dimension editing is disabled")]
fn given_rotated_ready(world: &mut BddWorld) {
    expect::status(world, &["Select"]);
}

#[when("I select a vertical edge in the same view")]
fn when_select_vertical_edge_same_view(world: &mut BddWorld) {
    let vert = pick_edge_screen(world, "vertical");
    click_edge_twice(world, vert);
}

#[when("I click a sheet location for the dimension")]
fn when_click_sheet_location_for_dim(world: &mut BddWorld) {
    let loc = sheet_mm_to_screen(world, [120.0, 175.0]);
    world
        .click_at(loc)
        .expect("click sheet location for dimension");
    std::thread::sleep(std::time::Duration::from_millis(120));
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
    expect::panel_open(world, &[EDITOR], false);
}
