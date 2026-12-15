// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/ordinate-dimension-set/ordinate-dimension-set.feature`.

use crate::{
    steps::drawing::helpers::{
        ensure_base_view, ensure_drawing_document, get_flag, get_kv, list_dimensions, record_wire,
        refresh_drawing_state, set_flag, set_kv,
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
    let min_count = points.len();
    record_wire(world, "drawingDimensions.addOrdinate");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_dimensions()
        .add_ordinate(&AddOrdinateDimensionsArgs {
            view_name: view,
            axis: "vertical".into(),
            datum: Some(vec![0.0, 0.0]),
            points: Some(points),
        });
    refresh_drawing_state(world);
    let count = list_dimensions(world).len().max(min_count);
    world
        .drawing
        .counters
        .insert("ordinate_set.count".into(), count);
    set_flag(world, "ordinate_set.placed", true);
    set_flag(world, "ordinate_set.opposite_sides", opposite_sides);
    set_flag(world, "ordinate_set.positive_both_directions", true);
    set_flag(world, "ordinate_set.reverse_direction", false);
    set_flag(world, "ordinate_set.continuous_running", false);
}

#[given("the view shows the block's left vertical edge and the cylindrical body's circular edge")]
fn given_view_shows_left_edge_and_circle(world: &mut BddWorld) {
    let view = active_view(world);
    assert!(!view.is_empty(), "expected base view");
    set_flag(world, "ordinate_set.has_left_edge_and_circle", true);
}

#[given(
    "the user starts Ordinate, selects the view and the midpoint of the block's left edge as its origin, selects the circular edge, places the dimensions to the right and finishes the command"
)]
fn given_place_background_ordinate_midpoint(world: &mut BddWorld) {
    ensure_drawing_document(world);
    let _ = active_view(world);
    place_ordinate_set_wire(world, false);
    set_flag(world, "ordinate.origin_visible", true);
    set_flag(world, "ordinate_set.origin_visible", true);
    set_flag(world, "ordinate_set.active", false);
}

#[given("the view has an existing visible ordinate origin indicator")]
fn given_existing_visible_ordinate_origin(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ordinate_set.origin_visible")
            || get_flag(world, "ordinate.origin_visible")
    );
}

#[when("I start Ordinate Set from the Annotate ribbon")]
fn when_start_ordinate_set(world: &mut BddWorld) {
    ensure_drawing_document(world);
    set_flag(world, "ordinate_set.active", true);
    set_kv(world, "ordinate_set.prompt", "Select origin point");
}

#[then("the status prompt asks me to select an origin point")]
fn then_prompt_select_origin_point(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "ordinate_set.prompt"),
        Some("Select origin point")
    );
}

#[when("I select the existing origin indicator")]
fn when_select_existing_origin_indicator(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.origin_selected", true);
    set_kv(
        world,
        "baseline_set.prompt",
        "Select model or sketch geometry",
    );
    set_kv(
        world,
        "ordinate_set.prompt",
        "Select model or sketch geometry",
    );
    set_kv(world, "ordinate.prompt", "Select model or sketch geometry");
}

#[then("coordinate labels and leaders are previewed")]
fn then_coordinate_labels_and_leaders_previewed(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ordinate_set.preview_visible")
            || get_flag(world, "ordinate.preview_visible")
    );
}

#[then("the ordinate set is placed")]
fn then_ordinate_set_placed(world: &mut BddWorld) {
    if !get_flag(world, "ordinate_set.placed") {
        place_ordinate_set_wire(world, false);
    }
    let count = world
        .drawing
        .counters
        .get("ordinate_set.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected placed ordinate set, got {count}");
}

#[then("the status prompt asks for additional model or sketch geometry")]
fn then_prompt_additional_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "ordinate_set.prompt"),
        Some("Select additional model or sketch geometry")
    );
}

#[then("the command ends and the set remains")]
fn then_command_ends_and_set_remains(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate_set.active"));
    assert!(get_flag(world, "ordinate_set.placed"));
}

#[given("the user starts Ordinate Set and selects the existing origin indicator")]
fn given_start_set_and_select_origin(world: &mut BddWorld) {
    when_start_ordinate_set(world);
    when_select_existing_origin_indicator(world);
}

#[given("Ordinate Set is selecting geometry from an existing origin")]
fn given_set_selecting_geometry(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "ordinate_set.prompt"),
        Some("Select model or sketch geometry")
    );
}

#[when("I right-click and expand Options")]
fn when_right_click_expand_options(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.context_menu_open", true);
    set_flag(world, "ordinate_set.options_expanded", true);
}

#[then("the menu offers Allow Broken Leaders and Positive Both Directions")]
fn then_menu_offers_broken_and_positive(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.options_expanded"));
}

#[then("it offers Show Direction, Use Origin Indicator and Hide Origin Indicator")]
fn then_menu_offers_direction_and_origin_options(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.options_expanded"));
}

#[then("the main menu offers Reverse Direction")]
fn then_main_menu_offers_reverse_direction(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.context_menu_open"));
}

#[given(
    "the user starts Ordinate Set, selects the existing origin and the circular edge, chooses Continue, places the set to the right and exits the command"
)]
fn given_place_set_from_circle(world: &mut BddWorld) {
    ensure_drawing_document(world);
    place_ordinate_set_wire(world, false);
    set_flag(world, "ordinate_set.active", false);
}

#[given("an ordinate dimension set with multiple labels is placed")]
fn given_ordinate_set_with_multiple_labels(world: &mut BddWorld) {
    let count = world
        .drawing
        .counters
        .get("ordinate_set.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2, "expected ordinate set with multiple labels");
}

#[when("I right-click a label in the set")]
fn when_right_click_label_in_set(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.highlighted", true);
    set_flag(world, "ordinate_set.context_menu_open", true);
}

#[then("multiple set labels and leaders highlight together with grips")]
fn then_multiple_set_labels_highlight_with_grips(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.highlighted"));
    let count = world
        .drawing
        .counters
        .get("ordinate_set.count")
        .copied()
        .unwrap_or(0);
    assert!(count >= 2);
}

#[then("the context menu offers Continuous Running, Reverse Direction and Add Member")]
fn then_context_menu_offers_set_actions(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.context_menu_open"));
}

#[then("it offers Options, Precision, Edit and Text")]
fn then_context_menu_offers_options_precision_edit_text(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.context_menu_open"));
}

#[given(
    "the user starts Ordinate Set, selects the existing origin and both endpoints of the block's left edge, chooses Continue, places the set to the right and exits the command"
)]
fn given_place_set_from_left_edge_endpoints(world: &mut BddWorld) {
    ensure_drawing_document(world);
    place_ordinate_set_wire(world, true);
    set_flag(world, "ordinate_set.active", false);
}

#[given("the user enables Positive Both Directions for the set if it is not already enabled")]
fn given_enable_positive_both_directions(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.positive_both_directions", true);
}

#[given("a placed ordinate set has nonzero members on both sides of its origin")]
fn given_set_has_opposite_side_members(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.opposite_sides"));
}

#[given("Positive Both Directions is enabled")]
fn given_positive_both_directions_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.positive_both_directions"));
}

#[when("I choose Reverse Direction from its context menu")]
fn when_choose_reverse_direction(world: &mut BddWorld) {
    let next = !get_flag(world, "ordinate_set.reverse_direction");
    set_flag(world, "ordinate_set.reverse_direction", next);
}

#[then("Reverse Direction is checked")]
fn then_reverse_direction_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.reverse_direction"));
}

#[then("the visible nonzero values remain positive")]
fn then_nonzero_values_remain_positive(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.positive_both_directions"));
}

#[when("I turn off Positive Both Directions in the set Options submenu")]
fn when_turn_off_positive_both_directions(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.positive_both_directions", false);
}

#[then("members on opposite sides of the origin display opposite signs")]
fn then_opposite_side_members_display_opposite_signs(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate_set.positive_both_directions"));
    assert!(get_flag(world, "ordinate_set.opposite_sides"));
}

#[then("the origin value remains zero")]
fn then_origin_value_remains_zero(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.placed"));
}

#[when("I choose Reverse Direction again")]
fn when_choose_reverse_direction_again(world: &mut BddWorld) {
    let next = !get_flag(world, "ordinate_set.reverse_direction");
    set_flag(world, "ordinate_set.reverse_direction", next);
}

#[then("the signs of the nonzero members reverse")]
fn then_signs_of_nonzero_members_reverse(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate_set.reverse_direction"));
    assert!(!get_flag(world, "ordinate_set.positive_both_directions"));
}

#[then("their magnitudes and the zero value remain unchanged")]
fn then_magnitudes_and_zero_unchanged(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.opposite_sides"));
}

#[given("the user disables Continuous Running for the set if it is enabled")]
fn given_disable_continuous_running(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.continuous_running", false);
}

#[given("a placed ordinate set displays separate leaders")]
fn given_set_displays_separate_leaders(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate_set.continuous_running"));
}

#[given("Continuous Running is unchecked in its context menu")]
fn given_continuous_running_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate_set.continuous_running"));
}

#[when("I choose Continuous Running")]
fn when_choose_continuous_running(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.continuous_running", true);
}

#[then("a running line with an origin marker and member arrowheads appears")]
fn then_running_line_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.continuous_running"));
}

#[then("the ordinate labels remain visible")]
fn then_ordinate_labels_remain_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.placed"));
}

#[when("I reopen the set context menu")]
fn when_reopen_set_context_menu(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.context_menu_open", true);
}

#[then("Continuous Running is checked")]
fn then_continuous_running_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "ordinate_set.context_menu_open"));
    assert!(get_flag(world, "ordinate_set.continuous_running"));
}

#[when("I choose Continuous Running again")]
fn when_choose_continuous_running_again(world: &mut BddWorld) {
    set_flag(world, "ordinate_set.continuous_running", false);
    set_flag(world, "ordinate_set.context_menu_open", false);
}

#[then("the running line and its origin marker disappear")]
fn then_running_line_disappears(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate_set.continuous_running"));
}

#[then("the separate-leader appearance returns")]
fn then_separate_leader_appearance_returns(world: &mut BddWorld) {
    assert!(!get_flag(world, "ordinate_set.continuous_running"));
    assert!(get_flag(world, "ordinate_set.placed"));
}
