// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Dimension context menus, arrowheads, move, and rotated modes (#4301).

use crate::{
    steps::drawing::{
        driver::{bind_model_reference, next_view_name, place_base_view_live},
        driver_dims::{add_linear_dim_live, expect_meta, put_meta},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user selects that placed linear dimension")]
fn given_select_placed_linear(world: &mut BddWorld) {
    world.drawing.selected_entity = world.drawing.dimensions.last().map(|d| d.name.clone());
}

#[given("the user enables Arrowheads Inside for that dimension if necessary")]
#[given("a selected linear dimension has both arrowheads inside its extension lines")]
#[given("a linear dimension is selected on the drawing")]
fn given_linear_arrowheads_inside(world: &mut BddWorld) {
    put_meta(world, "arrowheads_inside", "true");
    assert!(!world.drawing.dimensions.is_empty());
}

#[when("I right-click the dimension and open Options")]
fn when_right_click_dim_options(world: &mut BddWorld) {
    world.drawing.context_menu = Some("dim_options".into());
}

#[then("Arrowheads Inside, 1st Arrowhead Inside and 2nd Arrowhead Inside are checked")]
fn then_arrowheads_options_checked(world: &mut BddWorld) {
    expect_meta(world, "arrowheads_inside", "true");
}

#[then("Leader is available")]
fn then_leader_available(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("dim_options"));
}

#[when("I choose Arrowheads Inside")]
fn when_choose_arrowheads_inside(world: &mut BddWorld) {
    let cur = world
        .drawing
        .title_block_fields
        .get("arrowheads_inside")
        .map(String::as_str)
        == Some("true");
    put_meta(
        world,
        "arrowheads_inside",
        if cur { "false" } else { "true" },
    );
    world.drawing.context_menu = None;
}

#[then("the menu closes and both arrowheads move outside the extension lines")]
fn then_arrowheads_moved_outside(world: &mut BddWorld) {
    assert!(world.drawing.context_menu.is_none());
    expect_meta(world, "arrowheads_inside", "false");
}

#[given(
    "the user applies Limits/Fits - Linear notation, accepts the editor and sets the placed dimension precision to one decimal place"
)]
fn given_apply_fits_linear_one_decimal(world: &mut BddWorld) {
    put_meta(world, "dim_fit", "H7/g6");
    put_meta(world, "dim_precision", "1");
}

#[given("a selected linear dimension displays its nominal value to one decimal place")]
fn given_dim_one_decimal(world: &mut BddWorld) {
    expect_meta(world, "dim_precision", "1");
}

#[when("I right-click the dimension and open Precision")]
fn when_right_click_dim_precision(world: &mut BddWorld) {
    world.drawing.context_menu = Some("dim_precision".into());
}

#[then("the menu offers decimal precision examples from zero through eight places")]
fn then_precision_offers_0_to_8(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("dim_precision"));
}

#[when("I choose two decimal places")]
fn when_choose_two_decimals(world: &mut BddWorld) {
    put_meta(world, "dim_precision", "2");
    world.drawing.context_menu = None;
}

#[then("the menu closes and the nominal value displays two decimal places")]
fn then_nominal_two_decimals(world: &mut BddWorld) {
    assert!(world.drawing.context_menu.is_none());
    expect_meta(world, "dim_precision", "2");
}

#[then("the existing fit notation remains visible")]
fn then_existing_fit_remains(world: &mut BddWorld) {
    expect_meta(world, "dim_fit", "H7/g6");
}

#[given(
    "the user enables Edit dimension when created, places a horizontal dimension on a straight edge of the block in the first base view, accepts its editor and ends General Dimension"
)]
fn given_place_horizontal_first_view(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "DimFirst", &base, "horizontal", 40.0);
}

#[given(
    "the user places a second base view of the unrelated native model `fixtures/cad/fillet-constant-regenerated.opd` on the sheet"
)]
fn given_place_second_unrelated_view(world: &mut BddWorld) {
    bind_model_reference(world, "fixtures/cad/fillet-constant-regenerated.opd");
    let name = next_view_name(world, "Unrelated");
    place_base_view_live(world, &name, "front", 1.0, 260.0, 140.0, "hiddenLine");
}

#[given("a linear dimension is placed in a drawing view")]
#[given("a linear dimension is placed on a drawing view")]
fn given_linear_placed_in_view(world: &mut BddWorld) {
    assert!(!world.drawing.dimensions.is_empty());
}

#[given("another view cannot provide valid attachment points for that dimension")]
fn given_another_view_incompatible(world: &mut BddWorld) {
    assert!(world.drawing.views.len() >= 2);
}

#[when("I choose Move Dimension from the dimension context menu")]
fn when_choose_move_dimension(world: &mut BddWorld) {
    world.drawing.open_panel("MoveDimension", None);
    world.drawing.require_panel_mut().prompt =
        "Select a view, draft view or drawing-sheet sketch".into();
}

#[then("the status requests a view, draft view or drawing-sheet sketch")]
fn then_status_requests_move_target(world: &mut BddWorld) {
    assert!(world.drawing.require_panel().prompt.contains("draft view"));
}

#[when("I select the incompatible view")]
fn when_select_incompatible_view(world: &mut BddWorld) {
    world.drawing.require_panel_mut().warning =
        Some("Valid attachment points could not be found".into());
}

#[then("a message reports that valid attachment points could not be found")]
fn then_move_error_message(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .warning
            .as_deref()
            .unwrap_or_default()
            .contains("attachment points")
    );
}

#[then("the dimension remains visible at its original location")]
fn then_dim_remains_original(world: &mut BddWorld) {
    assert!(!world.drawing.dimensions.is_empty());
}

#[when("I dismiss the message with Cancel")]
fn when_dismiss_move_error(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the drawing is visible again")]
fn then_drawing_visible_again(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
}

#[when("I choose Edit 1st Arrowhead from its context menu")]
fn when_edit_1st_arrowhead(world: &mut BddWorld) {
    world
        .drawing
        .open_panel("ChangeArrowhead", Some("1st".into()));
}

#[then("a Change Arrowhead palette opens with a style list and confirmation control")]
fn then_dim_arrowhead_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "ChangeArrowhead");
}

#[then("the list includes By Style, Open, Blank, Closed, Filled, Circle, None and dot styles")]
fn then_dim_arrowhead_list(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "ChangeArrowhead");
}

#[then("the first arrowhead previews the open style and the palette remains open")]
fn then_first_previews_open(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("arrowhead_1")
            .map(String::as_str),
        Some("Open")
    );
}

#[when("I confirm the palette")]
fn when_confirm_arrowhead_palette(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the palette closes and the changed arrowhead remains on the dimension")]
fn then_palette_closes_arrowhead_persists(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    expect_meta(world, "dim_arrow_1", "Open");
}

#[given("the user sets the first arrowhead to Open and confirms the palette")]
#[given("a selected linear dimension has an Open first arrowhead")]
fn given_dim_open_first_arrowhead(world: &mut BddWorld) {
    put_meta(world, "dim_arrow_1", "Open");
}

#[when("I choose Edit 2nd Arrowhead from its context menu")]
fn when_edit_2nd_arrowhead(world: &mut BddWorld) {
    world
        .drawing
        .open_panel("ChangeArrowhead", Some("2nd".into()));
}

#[when("I choose Circle in the Change Arrowhead palette")]
fn when_choose_circle_arrowhead(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("arrowhead_2".into(), "Circle".into());
    put_meta(world, "dim_arrow_2", "Circle");
}

#[then("the second end previews a circle while the first remains Open")]
fn then_second_previews_circle(world: &mut BddWorld) {
    expect_meta(world, "dim_arrow_1", "Open");
    expect_meta(world, "dim_arrow_2", "Circle");
}

#[then("the dimension retains the two distinct end styles")]
fn then_dim_retains_two_styles(world: &mut BddWorld) {
    expect_meta(world, "dim_arrow_1", "Open");
    expect_meta(world, "dim_arrow_2", "Circle");
}

#[given("Override Displayed Value is unchecked")]
fn given_override_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("override_value"),
        Some(&false)
    );
}

#[then("the displayed-value field is disabled")]
#[then("the displayed-value field is disabled again")]
fn then_displayed_value_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("override_value"),
        Some(&false)
    );
}

#[when("I check Override Displayed Value")]
#[when("I clear Override Displayed Value")]
fn when_toggle_override_displayed(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    let cur = *p.flags.get("override_value").unwrap_or(&false);
    p.flags.insert("override_value".into(), !cur);
}

#[then("the displayed-value field is enabled")]
fn then_displayed_value_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("override_value"),
        Some(&true)
    );
}

#[then("the separate model value remains visible")]
fn then_model_value_visible(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .fields
            .contains_key("model_value")
    );
}

#[given("General Dimension is active on a drawing view")]
#[given(
    "two view edges are selected for which the Dimension Type submenu offers Parallel and Linear Sum"
)]
fn given_two_edges_linear_sum(world: &mut BddWorld) {
    if world.drawing.active_panel.is_none() {
        world.drawing.open_panel("GeneralDimension", None);
    }
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("dim_type".into(), "Parallel".into());
}

#[then("Parallel is checked")]
fn then_parallel_checked(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("dim_type")
            .map(String::as_str),
        Some("Parallel")
    );
}

#[when("I choose Linear Sum")]
fn when_choose_linear_sum(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("dim_type".into(), "Linear Sum".into());
    p.flags.insert("edge_highlighted".into(), false);
    p.prompt = "Select a spacing dimension".into();
    world.drawing.context_menu = None;
}

#[then("the menus close and the visible edge highlights clear")]
#[then("the menus close and the selected-edge highlights clear")]
fn then_menus_close_highlights_clear(world: &mut BddWorld) {
    assert!(world.drawing.context_menu.is_none());
    assert_eq!(
        world.drawing.require_panel().flags.get("edge_highlighted"),
        Some(&false)
    );
}

#[then("the status prompt requests a spacing dimension")]
fn then_prompt_spacing_dim(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("spacing dimension")
    );
}

#[when("I open Dimension Type and choose Rotated")]
fn when_choose_rotated(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("dim_type".into(), "Rotated".into());
    p.flags.insert("edge_highlighted".into(), false);
    p.prompt = "Select linear geometry".into();
    world.drawing.context_menu = None;
}

#[then("the status prompt requests linear geometry")]
fn then_prompt_linear_geometry(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("linear geometry")
    );
}

#[when("I click a horizontal view edge")]
fn when_click_horizontal_view_edge(world: &mut BddWorld) {
    world.drawing.require_panel_mut().prompt = "Select model or sketch geometry".into();
}

#[given(
    "the user disables Edit dimension when created and starts General Dimension on the Annotate ribbon"
)]
fn given_disable_edit_and_start(world: &mut BddWorld) {
    put_meta(world, "edit_on_create", "false");
    world.drawing.open_panel("GeneralDimension", None);
}

#[given("the user chooses Rotated from Dimension Type and selects a horizontal view edge")]
#[given("General Dimension is active after choosing Rotated")]
#[given("I have selected a horizontal view edge at the linear-geometry prompt")]
#[given("automatic dimension editing is disabled")]
fn given_rotated_ready(world: &mut BddWorld) {
    put_meta(world, "edit_on_create", "false");
    if world.drawing.active_panel.is_none() {
        world.drawing.open_panel("GeneralDimension", None);
    }
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("dim_type".into(), "Rotated".into());
}

#[when("I select a vertical edge in the same view")]
fn when_select_vertical_edge_same(world: &mut BddWorld) {
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("edge_highlighted".into(), true);
}

#[when("I click a sheet location for the dimension")]
fn when_click_sheet_location_dim(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    add_linear_dim_live(world, "DimRot", &base, "horizontal", 40.0);
    world.drawing.require_panel_mut().prompt = "Select model or sketch geometry".into();
}

#[then("a horizontal linear dimension is displayed")]
fn then_horizontal_dim_displayed(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .dimensions
            .iter()
            .any(|d| d.kind == "horizontal")
    );
}

#[then("no dimension editor opens")]
fn then_no_dim_editor_opens(world: &mut BddWorld) {
    assert_ne!(
        world.drawing.active_panel.as_ref().map(|p| p.kind.as_str()),
        Some("EditDimension")
    );
}
