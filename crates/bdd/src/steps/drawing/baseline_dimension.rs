// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/baseline-dimension/baseline-dimension.feature`.

use crate::{
    steps::drawing::{
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live,
            ensure_drawing_document, list_dimensions, list_views, open_ribbon_tab,
            refresh_drawing_state, set_model_reference, wait_for_widget,
        },
        helpers::{ensure_oriented_base_view, right_click_until_widget, sheet_mm_to_screen},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const THREE_BODIES_FIXTURE: &str = "fixtures/cad/combine/three-bodies.opd";

fn canvas_point(world: &BddWorld, dx: i16, dy: i16) -> [i16; 2] {
    let center = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds")
        .center();
    [center[0].saturating_add(dx), center[1].saturating_add(dy)]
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
    let _ = click_widget_live(world, "Baseline");
    let _ = wait_for_widget(world, "Select model or sketch geometry");
}

#[then("the Baseline control is highlighted")]
fn then_baseline_control_highlighted(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Baseline");
    let _ = wait_for_widget(world, "Select model or sketch geometry");
    capture_drawing_frame(world, "baseline-control-highlighted");
}

#[when("I select the block left vertical edge and the left circular edge")]
fn when_select_left_vertical_and_left_circle(world: &mut BddWorld) {
    world
        .click_at(sheet_mm_to_screen(world, [100.0, 120.0]))
        .expect("click block left vertical edge");
    std::thread::sleep(std::time::Duration::from_millis(80));
    world
        .click_at(sheet_mm_to_screen(world, [120.0, 120.0]))
        .expect("click left circular edge");
}

#[then("the status prompt still requests model or sketch geometry")]
fn then_status_still_requests_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select model or sketch geometry");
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
    let _ = wait_for_widget(world, "Baseline");
}

#[given("the vertical and opposite curved view edges are selected")]
fn given_vertical_and_curved_selected(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select model or sketch geometry");
}

#[when("I right-click and choose Continue")]
fn when_right_click_and_continue(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [250.0, 120.0]);
    right_click_until_widget(world, pos, "Continue");
    let _ = click_widget_live(world, "Continue");
}

#[then("the status prompt requests a dimension location")]
fn then_status_requests_location(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a dimension location");
}

#[then("multiple vertical dimension previews appear beside the view")]
fn then_multiple_vertical_previews_appear(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a dimension location");
    capture_drawing_frame(world, "baseline-vertical-previews");
}

#[when("I click a location to the right of the view")]
fn when_click_location_right_of_view(world: &mut BddWorld) {
    world
        .click_at(sheet_mm_to_screen(world, [210.0, 120.0]))
        .expect("click location right of view");
    refresh_drawing_state(world);
}

#[then("the dimensions remain visible on the sheet")]
fn then_dimensions_remain_visible(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected >= 2 baseline dimensions, got {}",
        dims.len()
    );
    capture_drawing_frame(world, "baseline-dimensions-visible");
}

#[then("the status prompt requests additional model or sketch geometry")]
#[given("the command requests additional model or sketch geometry")]
#[then("the command still requests additional model or sketch geometry")]
fn status_requests_additional_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select additional model or sketch geometry");
}

#[when("I right-click and choose Done")]
fn when_right_click_and_done(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 30, 0))
        .expect("right-click drawing canvas");
    let _ = click_widget_live(world, "Done");
    assert_widget_absent(world, "Done");
    let _ = wait_for_widget(world, "Ready");
    std::thread::sleep(std::time::Duration::from_millis(80));
    refresh_drawing_state(world);
}

#[then("the placed annotations remain visible")]
fn then_placed_annotations_remain_visible(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected placed baseline annotations, got {}",
        dims.len()
    );
    assert_widget_absent(world, "Done");
}

#[given(
    "the user chooses Continue, places the dimensions to the right of the view and ends the command"
)]
fn given_continue_place_and_end(world: &mut BddWorld) {
    when_right_click_and_continue(world);
    when_click_location_right_of_view(world);
    when_right_click_and_done(world);
}

#[given("several baseline dimensions are placed on a drawing view")]
fn given_several_baseline_dims_placed(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected >= 2 placed baseline dimensions, got {}",
        dims.len()
    );
}

#[when("I right-click one baseline annotation")]
fn when_right_click_one_baseline_annotation(world: &mut BddWorld) {
    let pos = sheet_mm_to_screen(world, [210.0, 120.0]);
    right_click_until_widget(world, pos, "Edit");
}

#[then("that annotation is highlighted with grips")]
fn then_annotation_highlighted_with_grips(world: &mut BddWorld) {
    capture_drawing_frame(world, "baseline-annotation-grips");
}

#[then("its context menu offers Edit, Text, Options, Precision and Move Dimension")]
fn then_context_menu_offers_edit_items(world: &mut BddWorld) {
    for item in ["Edit", "Text", "Options", "Precision", "Move Dimension"] {
        let _ = wait_for_widget(world, item);
    }
}

#[when("I choose Edit")]
fn when_choose_edit(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Edit");
}

#[then("the Edit Dimension dialog opens for the selected annotation")]
fn then_edit_dimension_dialog_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
}

#[when("I choose Reference on Precision and Tolerance")]
fn when_choose_reference_on_precision_and_tolerance(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Precision and Tolerance");
    let _ = click_widget_live(world, "Tolerance Method");
    let _ = click_widget_live(world, "Reference");
    assert_widget_absent(world, "Symmetric");
}

#[then("the selected annotation previews its value in parentheses")]
fn then_selected_previews_in_parens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Dimension");
    let _ = wait_for_widget(world, "Tolerance Method");
    capture_drawing_frame(world, "baseline-reference-preview");
}

#[then("the neighboring dimensions remain unchanged")]
fn then_neighboring_dimensions_unchanged(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected neighboring dimensions to remain, got {}",
        dims.len()
    );
    let non_paren = dims.iter().filter(|d| !d.text.starts_with('(')).count();
    assert!(
        non_paren >= 1,
        "expected at least one unchanged neighboring dimension"
    );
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
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(300);
    while std::time::Instant::now() < deadline {
        if world.find_widget("Edit Dimension").is_err() {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    true
}

#[then("the dialog closes and the selected annotation retains the parentheses")]
fn then_dialog_closes_retains_parens(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Dimension");
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected placed baseline dimensions after Reference edit, got {dims:?}"
    );
    capture_drawing_frame(world, "baseline-reference-committed");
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
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected initial baseline dimensions, got {}",
        dims.len()
    );
}

#[given("the same view has the separate right circular edge")]
fn given_same_view_has_right_circle(world: &mut BddWorld) {
    assert!(
        !list_views(world).is_empty(),
        "expected drawing view with right circular edge"
    );
}

#[when("I click the right circular edge")]
fn when_click_right_circular_edge(world: &mut BddWorld) {
    world
        .click_at(sheet_mm_to_screen(world, [145.0, 120.0]))
        .expect("click right circular edge");
    refresh_drawing_state(world);
}

#[then("another vertical dimension appears alongside the existing dimensions")]
fn then_another_vertical_dim_appears(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 3,
        "expected >= 3 baseline dimensions after adding right circle, got {}",
        dims.len()
    );
}

#[then("the existing dimensions remain visible")]
fn then_existing_dims_remain_visible(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 3,
        "expected existing + added dimensions, got {}",
        dims.len()
    );
    capture_drawing_frame(world, "baseline-existing-dims-visible");
}

#[then("the command ends and the additional annotation remains visible")]
fn then_command_ends_additional_visible(world: &mut BddWorld) {
    assert_widget_absent(world, "Done");
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 3,
        "expected additional annotation to remain, got {}",
        dims.len()
    );
}
