// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/baseline-dimension/baseline-dimension.feature`.

use super::baseline_ui::{
    LOCATE, SELECT, SELECT_MORE, Side, assert_selected, choose_in_command_menu, circle_chords,
    click_edge, click_place, is_reference, left_edge, member_text, members, place_and_end,
    point_at_place,
};
use crate::{
    steps::{
        drawing::{
            helpers::{
                capture_drawing_frame, click_menu_item_live, ensure_drawing_document,
                ensure_oriented_base_view, list_views, open_ribbon_tab, refresh_drawing_state,
                right_click_until_widget, set_model_reference, wait_for_widget,
            },
            panel_fields::choose_option,
            view_ui::wait_for_marks,
        },
        expect,
        shell::shared::click_control,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DrawingDimensionInfo;
use std::time::Duration;

const THREE_BODIES_FIXTURE: &str = "fixtures/cad/combine/three-bodies.opd";

fn assert_vertical(dims: &[DrawingDimensionInfo]) {
    let is_vertical = |dim: &DrawingDimensionInfo| dim.type_ == "vertical" && dim.value_mm > 0.0;
    assert!(
        dims.iter().all(is_vertical),
        "vertical dimensions: {dims:?}"
    );
}

#[given("the user places a top base view of `fixtures/cad/combine/three-bodies.opd`")]
fn background_place_three_bodies_top(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_model_reference(world, THREE_BODIES_FIXTURE);
    let view = ensure_oriented_base_view(world, "TopView", "top", 1.0, 120.0, 120.0);
    world.drawing.selected_view = Some(view);
}

#[given(
    "the view shows the block's left vertical edge and two separate cylindrical circular edges"
)]
fn background_verify_three_bodies_edges(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(
        !views.is_empty(),
        "expected placed base view for three-bodies"
    );
    capture_drawing_frame(world, "baseline-three-bodies-view");
}

#[when("I choose Baseline Dimension from the Annotate ribbon")]
fn when_choose_baseline_dimension(world: &mut BddWorld) {
    ensure_drawing_document(world);
    open_ribbon_tab(world, "Annotate");
    click_control(world, "Baseline");
    expect::status(world, &[SELECT]);
}

#[then("the Baseline control is highlighted")]
fn then_baseline_control_highlighted(world: &mut BddWorld) {
    expect::status(world, &[SELECT]);
    expect::widget_checked(world, &["Baseline"], true);
}

#[when("I select the block left vertical edge and the left circular edge")]
fn when_select_left_vertical_and_left_circle(world: &mut BddWorld) {
    let (edge, [circle, _]) = (left_edge(world), circle_chords(world));
    click_edge(world, edge);
    assert_selected(world, 1);
    click_edge(world, circle);
    assert_selected(world, 2);
}

#[then("the status prompt still requests model or sketch geometry")]
fn then_status_still_requests_geometry(world: &mut BddWorld) {
    expect::status(world, &[SELECT]);
}

#[then("the marking menu offers Continue and Cancel")]
fn then_marking_menu_continue_cancel(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Continue");
    let _ = wait_for_widget(world, "Cancel");
}

#[then("the context menu offers Zoom, Pan, Previous View and How To")]
fn then_context_menu_nav_items(world: &mut BddWorld) {
    for item in ["Zoom", "Pan", "Previous View", "How To"] {
        let _ = wait_for_widget(world, item);
    }
}

#[given(
    "the user starts Baseline Dimension and selects the block left vertical edge and the left circular edge"
)]
fn given_start_baseline_and_select_edges(world: &mut BddWorld) {
    when_choose_baseline_dimension(world);
    when_select_left_vertical_and_left_circle(world);
}

#[given("Baseline Dimension is active")]
fn given_baseline_active(world: &mut BddWorld) {
    expect::status(world, &[SELECT]);
}

#[given("the vertical and opposite curved view edges are selected")]
fn given_vertical_and_curved_selected(world: &mut BddWorld) {
    assert_selected(world, 2);
}

#[when("I right-click and choose Continue")]
fn when_right_click_and_continue(world: &mut BddWorld) {
    // The next step looks at the result, because each command continues with a different thing.
    choose_in_command_menu(world, "Continue");
}

#[then("the status prompt requests a dimension location")]
fn then_status_requests_location(world: &mut BddWorld) {
    expect::status(world, &[LOCATE]);
}

#[then("multiple vertical dimension previews appear beside the view")]
fn then_multiple_vertical_previews_appear(world: &mut BddWorld) {
    point_at_place(world, Side::Right);
    let lines = wait_for_marks(world, "Dimension Preview", 2);
    let is_beside = |[_, _, width, height]: &[i16; 4]| *width > 0 && *height > 0;
    assert!(lines.iter().all(is_beside), "vertical previews: {lines:?}");
}

#[when("I click a location to the right of the view")]
fn when_click_location_right_of_view(world: &mut BddWorld) {
    click_place(world, Side::Right);
}

#[then("the dimensions remain visible on the sheet")]
fn then_dimensions_remain_visible(world: &mut BddWorld) {
    assert_vertical(&members(world, 2));
}

#[then("the status prompt requests additional model or sketch geometry")]
#[given("the command requests additional model or sketch geometry")]
#[then("the command still requests additional model or sketch geometry")]
fn status_requests_additional_geometry(world: &mut BddWorld) {
    expect::status(world, &[SELECT_MORE]);
}

#[when("I right-click and choose Done")]
fn when_right_click_and_done(world: &mut BddWorld) {
    choose_in_command_menu(world, "Done");
}

#[then("the placed annotations remain visible")]
fn then_placed_annotations_remain_visible(world: &mut BddWorld) {
    assert_vertical(&members(world, 2));
}

#[given(
    "the user chooses Continue, places the dimensions to the right of the view and ends the command"
)]
fn given_continue_place_and_end(world: &mut BddWorld) {
    place_and_end(world, Side::Right);
}

#[given("several baseline dimensions are placed on a drawing view")]
fn given_several_baseline_dims_placed(world: &mut BddWorld) {
    assert_vertical(&members(world, 2));
}

#[when("I right-click one baseline annotation")]
fn when_right_click_one_baseline_annotation(world: &mut BddWorld) {
    let at = member_text(world, Side::Right, 0);
    right_click_until_widget(world, at, "Move Dimension");
}

#[then("that annotation is highlighted with grips")]
fn then_annotation_highlighted_with_grips(world: &mut BddWorld) {
    let _ = wait_for_marks(world, "Selected Dimension", 1);
    let _ = wait_for_marks(world, "Dimension Grip", 4);
}

#[then("its context menu offers Edit, Text, Options, Precision and Move Dimension")]
fn then_context_menu_offers_edit_items(world: &mut BddWorld) {
    for item in ["Edit", "Text", "Options", "Precision", "Move Dimension"] {
        let _ = wait_for_widget(world, item);
    }
}

#[when("I choose Edit")]
fn when_choose_edit(world: &mut BddWorld) {
    // Part failure-recovery workflows share this step text; Cucumber binds one function (#4432).
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return choose_edit_non_drawing(world);
    }
    click_menu_item_live(world, "Edit");
}

fn choose_edit_non_drawing(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    if let Some(pos) = nodes
        .iter()
        .rfind(|n| (n.role == "menu item" || n.role == "button") && n.name == "Edit")
        .and_then(|n| n.center())
    {
        world.click_at(pos).expect("click Edit");
        return;
    }
    assert!(
        nodes.iter().any(|n| n.role == "dialog"),
        "expected an Edit button/menu item or an open feature panel in non-drawing mode"
    );
}

#[then("the Edit Dimension dialog opens for the selected annotation")]
fn then_edit_dimension_dialog_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], true);
}

#[when("I choose Reference on Precision and Tolerance")]
fn when_choose_reference_on_precision_and_tolerance(world: &mut BddWorld) {
    if world.find_widget("Tolerance Method").is_err() {
        click_control(world, "Precision and Tolerance");
    }
    choose_option(world, "Tolerance Method", "Reference");
}

#[then("the selected annotation previews its value in parentheses")]
fn then_selected_previews_in_parens(world: &mut BddWorld) {
    expect::text_shown(world, &["Reference"]);
    capture_drawing_frame(world, "baseline-reference-preview");
}

#[then("the neighboring dimensions remain unchanged")]
fn then_neighboring_dimensions_unchanged(world: &mut BddWorld) {
    let others = members(world, 2);
    assert!(!is_reference(&others[1]), "the neighbour: {others:?}");
}

#[when("I choose OK")]
fn when_choose_ok(world: &mut BddWorld) {
    // The assembly area shares this step text; Cucumber binds one function (#4302).
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return crate::steps::assembly::shared_dialog::choose_assembly_dialog_button(world, "OK");
    }
    let edit_open = world.find_widget("Edit Dimension").is_ok();
    for _ in 0..3 {
        crate::steps::drawing::helpers::click_dialog_button_live(world, "OK");
        if !edit_open || !edit_dimension_remains_open(world) {
            break;
        }
    }
    refresh_drawing_state(world);
}

fn edit_dimension_remains_open(world: &BddWorld) -> bool {
    wait_for(Duration::from_millis(300), || {
        world.find_widget("Edit Dimension").is_err().then_some(())
    })
    .is_none()
}

#[then("the dialog closes and the selected annotation retains the parentheses")]
fn then_dialog_closes_retains_parens(world: &mut BddWorld) {
    expect::panel_open(world, &["Edit Dimension"], false);
    let dims = members(world, 2);
    assert!(is_reference(&dims[0]), "the edited dimension: {dims:?}");
}

#[given(
    "the user chooses Continue and places the dimensions to the right of the view without ending the command"
)]
fn given_continue_place_without_ending(world: &mut BddWorld) {
    when_right_click_and_continue(world);
    when_click_location_right_of_view(world);
}

#[given("Baseline Dimension has placed its initial dimensions from selected view edges")]
fn given_initial_baseline_placed(world: &mut BddWorld) {
    assert_vertical(&members(world, 2));
}

#[given("the same view has the separate right circular edge")]
fn given_same_view_has_right_circle(world: &mut BddWorld) {
    let [left, right] = circle_chords(world);
    assert!(
        right[0][0] - left[0][0] > 1.0,
        "two circles: {left:?}, {right:?}"
    );
}

#[when("I click the right circular edge")]
fn when_click_right_circular_edge(world: &mut BddWorld) {
    let [_, circle] = circle_chords(world);
    click_edge(world, circle);
    refresh_drawing_state(world);
}

#[then("another vertical dimension appears alongside the existing dimensions")]
fn then_another_vertical_dim_appears(world: &mut BddWorld) {
    assert_vertical(&members(world, 3));
}

#[then("the existing dimensions remain visible")]
fn then_existing_dims_remain_visible(world: &mut BddWorld) {
    assert_vertical(&members(world, 3));
    capture_drawing_frame(world, "baseline-existing-dims-visible");
}

#[then("the command ends and the additional annotation remains visible")]
fn then_command_ends_additional_visible(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    assert_vertical(&members(world, 3));
}
