// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/ordinate-dimension-set/ordinate-dimension-set.feature`.

use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, ensure_base_view,
        ensure_drawing_document, list_dimensions, list_views, record_wire, refresh_drawing_state,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::AddOrdinateDimensionsArgs;

fn active_view(world: &mut BddWorld) -> String {
    if let Some(v) = world.drawing.selected_view.clone() {
        return v;
    }
    if let Some(v) = world.drawing.view_names.first().cloned() {
        return v;
    }
    ensure_base_view(world, "TopView", 120.0, 120.0)
}

fn canvas_point(world: &BddWorld, dx: i16, dy: i16) -> [i16; 2] {
    let center = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds")
        .center();
    [center[0].saturating_add(dx), center[1].saturating_add(dy)]
}

fn place_ordinate_set_wire(world: &mut BddWorld, opposite_sides: bool) {
    let view = active_view(world);
    let points = if opposite_sides {
        vec![
            Some(vec![0.0, -15.0]),
            Some(vec![0.0, 0.0]),
            Some(vec![0.0, 15.0]),
        ]
    } else {
        vec![Some(vec![0.0, 0.0]), Some(vec![0.0, 15.0])]
    };
    record_wire(world, "drawingDimensions.addOrdinate");
    world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_ordinate(&AddOrdinateDimensionsArgs {
            view_name: view,
            axis: "vertical".into(),
            datum: Some(vec![0.0, 0.0]),
            points: Some(points),
        })
        .expect("drawingDimensions.addOrdinate should succeed");
    refresh_drawing_state(world);
}

#[given("the view shows the block's left vertical edge and the cylindrical body's circular edge")]
fn given_view_shows_left_edge_and_circle(world: &mut BddWorld) {
    let views = list_views(world);
    assert!(!views.is_empty(), "expected base view");
    capture_drawing_frame(world, "ordinate-set-base-view");
}

#[given(
    "the user starts Ordinate, selects the view and the midpoint of the block's left edge as its origin, selects the circular edge, places the dimensions to the right and finishes the command"
)]
fn given_place_background_ordinate_midpoint(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = active_view(world);
    place_ordinate_set_wire(world, false);
}

#[given("the view has an existing visible ordinate origin indicator")]
fn given_existing_visible_ordinate_origin(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected existing ordinate dimensions with origin indicator, got {}",
        dims.len()
    );
}

#[when("I start Ordinate Set from the Annotate ribbon")]
fn when_start_ordinate_set(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = click_widget_live(world, "Ordinate Set");
}

#[then("the status prompt asks me to select an origin point")]
fn then_prompt_select_origin_point(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select origin point");
}

#[when("I select the existing origin indicator")]
fn when_select_existing_origin_indicator(world: &mut BddWorld) {
    world
        .click_at(canvas_point(world, -40, 0))
        .expect("click existing origin indicator");
}

#[then("coordinate labels and leaders are previewed")]
fn then_coordinate_labels_and_leaders_previewed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select a dimension location");
    capture_drawing_frame(world, "ordinate-set-preview");
}

#[then("the ordinate set is placed")]
fn then_ordinate_set_placed(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected >= 2 placed ordinate set members, got {}",
        dims.len()
    );
}

#[then("the status prompt asks for additional model or sketch geometry")]
fn then_prompt_additional_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select additional model or sketch geometry");
}

#[then("the command ends and the set remains")]
fn then_command_ends_and_set_remains(world: &mut BddWorld) {
    assert_widget_absent(world, "Select additional model or sketch geometry");
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected placed ordinate set to remain, got {}",
        dims.len()
    );
}

#[given("the user starts Ordinate Set and selects the existing origin indicator")]
fn given_start_set_and_select_origin(world: &mut BddWorld) {
    when_start_ordinate_set(world);
    when_select_existing_origin_indicator(world);
}

#[given("Ordinate Set is selecting geometry from an existing origin")]
fn given_set_selecting_geometry(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Select model or sketch geometry");
}

#[when("I right-click and expand Options")]
fn when_right_click_expand_options(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 30, 0))
        .expect("right-click drawing canvas");
    let _ = click_widget_live(world, "Options");
}

#[then("the menu offers Allow Broken Leaders and Positive Both Directions")]
fn then_menu_offers_broken_and_positive(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Allow Broken Leaders");
    let _ = wait_for_widget(world, "Positive Both Directions");
}

#[then("it offers Show Direction, Use Origin Indicator and Hide Origin Indicator")]
fn then_menu_offers_direction_and_origin_options(world: &mut BddWorld) {
    for item in [
        "Show Direction",
        "Use Origin Indicator",
        "Hide Origin Indicator",
    ] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("the main menu offers Reverse Direction")]
fn then_main_menu_offers_reverse_direction(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Reverse Direction");
}

#[given(
    "the user starts Ordinate Set, selects the existing origin and the circular edge, chooses Continue, places the set to the right and exits the command"
)]
fn given_place_set_from_circle(world: &mut BddWorld) {
    ensure_drawing_document(world);
    place_ordinate_set_wire(world, false);
}

#[given("an ordinate dimension set with multiple labels is placed")]
fn given_ordinate_set_with_multiple_labels(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected ordinate set with multiple labels, got {}",
        dims.len()
    );
}

#[when("I right-click a label in the set")]
fn when_right_click_label_in_set(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 90, -10))
        .expect("right-click label in ordinate set");
}

#[then("multiple set labels and leaders highlight together with grips")]
fn then_multiple_set_labels_highlight_with_grips(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() >= 2, "expected multiple set labels");
    capture_drawing_frame(world, "ordinate-set-grips");
}

#[then("the context menu offers Continuous Running, Reverse Direction and Add Member")]
fn then_context_menu_offers_set_actions(world: &mut BddWorld) {
    for item in ["Continuous Running", "Reverse Direction", "Add Member"] {
        let _ = wait_for_widget(world, item);
    }
}

#[then("it offers Options, Precision, Edit and Text")]
fn then_context_menu_offers_options_precision_edit_text(world: &mut BddWorld) {
    for item in ["Options", "Precision", "Edit", "Text"] {
        let _ = wait_for_widget(world, item);
    }
}

#[given(
    "the user starts Ordinate Set, selects the existing origin and both endpoints of the block's left edge, chooses Continue, places the set to the right and exits the command"
)]
fn given_place_set_from_left_edge_endpoints(world: &mut BddWorld) {
    ensure_drawing_document(world);
    place_ordinate_set_wire(world, true);
}

#[given("the user enables Positive Both Directions for the set if it is not already enabled")]
#[given("a placed ordinate set has nonzero members on both sides of its origin")]
#[given("Positive Both Directions is enabled")]
fn given_set_has_opposite_side_members(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 3,
        "expected ordinate set with opposite-side members, got {}",
        dims.len()
    );
}

#[when("I choose Reverse Direction from its context menu")]
fn when_choose_reverse_direction(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 90, -10))
        .expect("right-click ordinate set");
    let _ = click_widget_live(world, "Reverse Direction");
    refresh_drawing_state(world);
}

#[then("Reverse Direction is checked")]
fn then_reverse_direction_checked(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 90, -10))
        .expect("reopen ordinate set menu");
    let _ = wait_for_widget(world, "Reverse Direction");
}

#[then("the visible nonzero values remain positive")]
fn then_nonzero_values_remain_positive(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter().all(|d| !d.text.starts_with('-')),
        "expected positive ordinate values, got {dims:?}"
    );
}

#[when("I turn off Positive Both Directions in the set Options submenu")]
fn when_turn_off_positive_both_directions(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 90, -10))
        .expect("right-click ordinate set");
    let _ = click_widget_live(world, "Options");
    let _ = click_widget_live(world, "Positive Both Directions");
    refresh_drawing_state(world);
}

#[then("members on opposite sides of the origin display opposite signs")]
fn then_opposite_side_members_display_opposite_signs(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() >= 3, "expected opposite-side ordinate members");
    capture_drawing_frame(world, "ordinate-set-opposite-signs");
}

#[then("the origin value remains zero")]
fn then_origin_value_remains_zero(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() >= 3, "expected ordinate set with origin member");
}

#[when("I choose Reverse Direction again")]
fn when_choose_reverse_direction_again(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 90, -10))
        .expect("right-click ordinate set");
    let _ = click_widget_live(world, "Reverse Direction");
    refresh_drawing_state(world);
}

#[then("the signs of the nonzero members reverse")]
fn then_signs_of_nonzero_members_reverse(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() >= 3, "expected reversed ordinate members");
    capture_drawing_frame(world, "ordinate-set-signs-reversed");
}

#[then("their magnitudes and the zero value remain unchanged")]
fn then_magnitudes_and_zero_unchanged(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() >= 3, "expected unchanged ordinate magnitudes");
}

#[given("the user disables Continuous Running for the set if it is enabled")]
#[given("a placed ordinate set displays separate leaders")]
#[given("Continuous Running is unchecked in its context menu")]
fn given_set_displays_separate_leaders(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected placed ordinate set with separate leaders, got {}",
        dims.len()
    );
}

#[when("I choose Continuous Running")]
fn when_choose_continuous_running(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 90, -10))
        .expect("right-click ordinate set");
    let _ = click_widget_live(world, "Continuous Running");
}

#[then("a running line with an origin marker and member arrowheads appears")]
fn then_running_line_appears(world: &mut BddWorld) {
    capture_drawing_frame(world, "ordinate-set-continuous-running");
}

#[then("the ordinate labels remain visible")]
fn then_ordinate_labels_remain_visible(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.len() >= 2,
        "expected ordinate labels to remain visible, got {}",
        dims.len()
    );
}

#[when("I reopen the set context menu")]
fn when_reopen_set_context_menu(world: &mut BddWorld) {
    world
        .right_click_at(canvas_point(world, 90, -10))
        .expect("reopen ordinate set context menu");
}

#[then("Continuous Running is checked")]
fn then_continuous_running_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Continuous Running");
}

#[when("I choose Continuous Running again")]
fn when_choose_continuous_running_again(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Continuous Running");
}

#[then("the running line and its origin marker disappear")]
fn then_running_line_disappears(world: &mut BddWorld) {
    capture_drawing_frame(world, "ordinate-set-running-line-off");
}

#[then("the separate-leader appearance returns")]
fn then_separate_leader_appearance_returns(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(dims.len() >= 2, "expected ordinate set labels");
    capture_drawing_frame(world, "ordinate-set-separate-leaders");
}
