// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/drawing/ordinate-dimension-set/ordinate-dimension-set.feature`.
#[path = "helpers.rs"]
pub(super) mod helpers;
use super::drawing_base_view::helpers::{active_drawing, click_text_wayland};
use super::drawing_ordinate_dimension::helpers as ord;
use super::*;
use cucumber::{given, then, when};
use helpers::*;

#[given("the view shows the block's left vertical edge and the cylindrical body's circular edge")]
fn given_view_shows_left_edge_and_circle(world: &mut ApplicationWorld) {
    let view = ord::first_view_name(world);
    let (lo, hi) = find_left_vertical_edge_endpoints_mm(world, &view);
    assert!((hi[1] - lo[1]).abs() > 5.0, "expected left vertical edge");
    let _ = ord::find_circular_edge_mm(world, &view);
}

#[given(
    "the user starts Ordinate, selects the view and the midpoint of the block's left edge as its origin, selects the circular edge, places the dimensions to the right and finishes the command"
)]
fn given_place_background_ordinate_midpoint(world: &mut ApplicationWorld) {
    place_background_ordinate_at_left_midpoint(world);
}

#[given("the view has an existing visible ordinate origin indicator")]
fn given_existing_visible_ordinate_origin(world: &mut ApplicationWorld) {
    let origins = ord::active_ordinate_origins(world);
    assert!(
        origins.iter().any(|o| o.indicator_visible),
        "expected an existing visible ordinate origin indicator"
    );
}

#[when("I start Ordinate Set from the Annotate ribbon")]
fn when_start_ordinate_set(world: &mut ApplicationWorld) {
    start_ordinate_set(world);
}

#[then("the status prompt asks me to select an origin point")]
fn then_prompt_select_origin_point(world: &mut ApplicationWorld) {
    assert!(
        ord::status_contains(world, "Select origin point"),
        "expected 'Select origin point' prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I select the existing origin indicator")]
fn when_select_existing_origin_indicator(world: &mut ApplicationWorld) {
    select_existing_origin(world);
}

#[then("coordinate labels and leaders are previewed")]
fn then_coordinate_labels_and_leaders_previewed(world: &mut ApplicationWorld) {
    let view = ord::first_view_name(world);
    let [bmin, bmax] = ord::view_bounds(world, &view);
    ord::hover_sheet_mm(world, [bmax[0] + 42.0, 0.5 * (bmin[1] + bmax[1])]);
    let numeric_runs = world
        .frame
        .runs
        .iter()
        .filter(|r| {
            r.text.contains('.')
                && r.text
                    .chars()
                    .all(|c| c.is_ascii_digit() || c == '.' || c == '-')
        })
        .count();
    assert!(
        numeric_runs >= 2,
        "expected previewed coordinate labels, found {numeric_runs} in {:?}",
        world.text()
    );
}

#[then("the ordinate set is placed")]
fn then_ordinate_set_placed(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members.len() >= 2,
        "expected placed ordinate set members, got {}",
        members.len()
    );
}

#[then("the status prompt asks for additional model or sketch geometry")]
fn then_prompt_additional_geometry(world: &mut ApplicationWorld) {
    assert!(
        ord::status_contains(world, "Select additional model or sketch geometry"),
        "expected additional model or sketch geometry prompt, got {:?}",
        world.window_text("##status-bar")
    );
}

#[then("the command ends and the set remains")]
fn then_command_ends_and_set_remains(world: &mut ApplicationWorld) {
    assert!(
        !ord::status_contains(world, "Select additional model or sketch geometry")
            && !ord::status_contains(world, "Select origin point")
            && !ord::status_contains(world, "Select model or sketch geometry"),
        "expected Ordinate Set command to have ended, status: {:?}",
        world.window_text("##status-bar")
    );
    let members = active_ordinate_set_members(world);
    assert!(members.len() >= 2, "expected placed set to remain");
}

#[given("the user starts Ordinate Set and selects the existing origin indicator")]
fn given_start_set_and_select_origin(world: &mut ApplicationWorld) {
    start_ordinate_set(world);
    select_existing_origin(world);
}

#[given("Ordinate Set is selecting geometry from an existing origin")]
fn given_set_selecting_geometry(world: &mut ApplicationWorld) {
    assert!(
        ord::status_contains(world, "Select model or sketch geometry"),
        "expected geometry-selection stage, got {:?}",
        world.window_text("##status-bar")
    );
}

#[when("I right-click and expand Options")]
fn when_right_click_expand_options(world: &mut ApplicationWorld) {
    ord::right_click_sheet_mm(world, [60.0, 60.0]);
    world.expect_text("Options");
    hover_label(world, "Options");
}

#[then("the menu offers Allow Broken Leaders and Positive Both Directions")]
fn then_menu_offers_broken_and_positive(world: &mut ApplicationWorld) {
    world.expect_text("Allow Broken Leaders");
    world.expect_text("Positive Both Directions");
}

#[then("it offers Show Direction, Use Origin Indicator and Hide Origin Indicator")]
fn then_menu_offers_direction_and_origin_options(world: &mut ApplicationWorld) {
    world.expect_text("Show Direction");
    world.expect_text("Use Origin Indicator");
    world.expect_text("Hide Origin Indicator");
}

#[then("the main menu offers Reverse Direction")]
fn then_main_menu_offers_reverse_direction(world: &mut ApplicationWorld) {
    world.expect_text("Reverse Direction");
}

#[given(
    "the user starts Ordinate Set, selects the existing origin and the circular edge, chooses Continue, places the set to the right and exits the command"
)]
fn given_place_set_from_circle(world: &mut ApplicationWorld) {
    place_ordinate_set_from_circle(world);
}

#[given("an ordinate dimension set with multiple labels is placed")]
fn given_ordinate_set_with_multiple_labels(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members.len() >= 2,
        "expected ordinate set with multiple labels, got {}",
        members.len()
    );
}

#[when("I right-click a label in the set")]
fn when_right_click_label_in_set(world: &mut ApplicationWorld) {
    right_click_set_label(world);
}

#[then("multiple set labels and leaders highlight together with grips")]
fn then_multiple_set_labels_highlight_with_grips(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members.len() >= 2,
        "expected multiple highlighted set members"
    );
    let first_set = members[0].ordinate_set_id.as_deref();
    assert!(
        first_set.is_some()
            && members
                .iter()
                .all(|m| m.ordinate_set_id.as_deref() == first_set),
        "expected all members to share one ordinate_set_id"
    );
}

#[then("the context menu offers Continuous Running, Reverse Direction and Add Member")]
fn then_context_menu_offers_set_actions(world: &mut ApplicationWorld) {
    world.expect_text("Continuous Running");
    world.expect_text("Reverse Direction");
    world.expect_text("Add Member");
}

#[then("it offers Options, Precision, Edit and Text")]
fn then_context_menu_offers_options_precision_edit_text(world: &mut ApplicationWorld) {
    world.expect_text("Options");
    world.expect_text("Precision");
    world.expect_text("Edit");
    world.expect_text("Text");
}

#[given(
    "the user starts Ordinate Set, selects the existing origin and both endpoints of the block's left edge, chooses Continue, places the set to the right and exits the command"
)]
fn given_place_set_from_left_edge_endpoints(world: &mut ApplicationWorld) {
    place_ordinate_set_from_left_edge_endpoints(world);
}

#[given("the user enables Positive Both Directions for the set if it is not already enabled")]
fn given_enable_positive_both_directions(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    if members
        .first()
        .is_some_and(|m| !m.set_options.positive_both_directions)
    {
        right_click_set_label(world);
        hover_label(world, "Options");
        click_text_wayland(world, "Positive Both Directions");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

#[given("a placed ordinate set has nonzero members on both sides of its origin")]
fn given_set_has_opposite_side_members(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    let has_neg = members
        .iter()
        .any(|m| m.signed_delta_mm.is_some_and(|d| d < -1e-3));
    let has_pos = members
        .iter()
        .any(|m| m.signed_delta_mm.is_some_and(|d| d > 1e-3));
    let has_zero = members.iter().any(|m| m.model_value_mm.abs() < 1e-3);
    assert!(
        has_neg && has_pos && has_zero,
        "expected nonzero members on both sides of origin plus zero, got {members:?}"
    );
}

#[given("Positive Both Directions is enabled")]
fn given_positive_both_directions_enabled(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members
            .iter()
            .all(|m| m.set_options.positive_both_directions),
        "expected Positive Both Directions enabled"
    );
}

#[when("I choose Reverse Direction from its context menu")]
fn when_choose_reverse_direction(world: &mut ApplicationWorld) {
    right_click_set_label(world);
    world.expect_text("Reverse Direction");
    click_text_wayland(world, "Reverse Direction");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Reverse Direction is checked")]
fn then_reverse_direction_checked(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members.iter().all(|m| m.set_options.reverse_direction),
        "expected reverse_direction=true on set"
    );
    right_click_set_label(world);
    assert!(
        world.checked("Reverse Direction"),
        "expected Reverse Direction to be checked in context menu"
    );
}

#[then("the visible nonzero values remain positive")]
fn then_nonzero_values_remain_positive(world: &mut ApplicationWorld) {
    let labels = formatted_set_labels(world);
    assert!(
        labels.iter().all(|(_, text)| !text.starts_with('-')),
        "expected all labels positive while Positive Both Directions is on, got {labels:?}"
    );
}

#[when("I turn off Positive Both Directions in the set Options submenu")]
fn when_turn_off_positive_both_directions(world: &mut ApplicationWorld) {
    if !world.shows("Options") {
        right_click_set_label(world);
    }
    world.expect_text("Options");
    hover_label(world, "Options");
    world.expect_text("Positive Both Directions");
    click_text_wayland(world, "Positive Both Directions");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("members on opposite sides of the origin display opposite signs")]
fn then_opposite_side_members_display_opposite_signs(world: &mut ApplicationWorld) {
    let labels = formatted_set_labels(world);
    let has_neg = labels.iter().any(|(_, t)| t.starts_with('-'));
    let has_pos = labels
        .iter()
        .any(|(_, t)| !t.starts_with('-') && t != "0.00");
    assert!(
        has_neg && has_pos,
        "expected opposite signs on opposite sides of origin, got {labels:?}"
    );
}

#[then("the origin value remains zero")]
fn then_origin_value_remains_zero(world: &mut ApplicationWorld) {
    let labels = formatted_set_labels(world);
    assert!(
        labels.iter().any(|(_, t)| t == "0.00"),
        "expected unsigned zero origin label '0.00', got {labels:?}"
    );
}

#[when("I choose Reverse Direction again")]
fn when_choose_reverse_direction_again(world: &mut ApplicationWorld) {
    right_click_set_label(world);
    world.expect_text("Reverse Direction");
    click_text_wayland(world, "Reverse Direction");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the signs of the nonzero members reverse")]
fn then_signs_of_nonzero_members_reverse(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members.iter().all(|m| !m.set_options.reverse_direction),
        "expected reverse_direction toggled back to false"
    );
    let (_, doc) = active_drawing(world);
    let style = doc.resolve_dimension_style(None);
    for m in &members {
        if let Some(delta) = m.signed_delta_mm
            && delta.abs() > 1e-3
        {
            let formatted = m.format(&style);
            if delta < 0.0 {
                assert!(
                    formatted.starts_with('-'),
                    "expected negative label for negative-side member, got {formatted:?}"
                );
            } else {
                assert!(
                    !formatted.starts_with('-'),
                    "expected positive label for positive-side member, got {formatted:?}"
                );
            }
        }
    }
}

#[then("their magnitudes and the zero value remain unchanged")]
fn then_magnitudes_and_zero_unchanged(world: &mut ApplicationWorld) {
    let labels = formatted_set_labels(world);
    assert!(
        labels.iter().any(|(_, t)| t == "0.00"),
        "expected zero label unchanged, got {labels:?}"
    );
    let nonzero_mags: Vec<f64> = active_ordinate_set_members(world)
        .into_iter()
        .filter(|m| m.model_value_mm > 1e-3)
        .map(|m| m.model_value_mm)
        .collect();
    assert!(
        nonzero_mags.len() >= 2 && nonzero_mags.iter().all(|v| (*v - 15.0).abs() < 0.5),
        "expected unchanged 15mm opposite-side magnitudes, got {nonzero_mags:?}"
    );
}

#[given("the user disables Continuous Running for the set if it is enabled")]
fn given_disable_continuous_running(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    if members
        .first()
        .is_some_and(|m| m.set_options.continuous_running)
    {
        right_click_set_label(world);
        click_text_wayland(world, "Continuous Running");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

#[given("a placed ordinate set displays separate leaders")]
fn given_set_displays_separate_leaders(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members.len() >= 2 && members.iter().all(|m| !m.set_options.continuous_running),
        "expected separate-leader ordinate set"
    );
}

#[given("Continuous Running is unchecked in its context menu")]
fn given_continuous_running_unchecked(world: &mut ApplicationWorld) {
    right_click_set_label(world);
    world.expect_text("Continuous Running");
    assert!(
        !world.checked("Continuous Running"),
        "expected Continuous Running unchecked"
    );
}

#[when("I choose Continuous Running")]
fn when_choose_continuous_running(world: &mut ApplicationWorld) {
    if !world.shows("Continuous Running") {
        right_click_set_label(world);
    }
    world.expect_text("Continuous Running");
    click_text_wayland(world, "Continuous Running");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a running line with an origin marker and member arrowheads appears")]
fn then_running_line_appears(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members.len() >= 2 && members.iter().all(|m| m.set_options.continuous_running),
        "expected continuous_running=true on all set members"
    );
}

#[then("the ordinate labels remain visible")]
fn then_ordinate_labels_remain_visible(world: &mut ApplicationWorld) {
    let labels = formatted_set_labels(world);
    assert!(
        labels.len() >= 2,
        "expected ordinate labels to remain visible, got {labels:?}"
    );
    for (_, text) in &labels {
        world.expect_text(text);
    }
}

#[when("I reopen the set context menu")]
fn when_reopen_set_context_menu(world: &mut ApplicationWorld) {
    right_click_set_label(world);
    world.expect_text("Continuous Running");
}

#[then("Continuous Running is checked")]
fn then_continuous_running_checked(world: &mut ApplicationWorld) {
    assert!(
        world.checked("Continuous Running"),
        "expected Continuous Running checked"
    );
}

#[when("I choose Continuous Running again")]
fn when_choose_continuous_running_again(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Continuous Running");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the running line and its origin marker disappear")]
fn then_running_line_disappears(world: &mut ApplicationWorld) {
    let members = active_ordinate_set_members(world);
    assert!(
        members.iter().all(|m| !m.set_options.continuous_running),
        "expected continuous_running=false after second toggle"
    );
}

#[then("the separate-leader appearance returns")]
fn then_separate_leader_appearance_returns(world: &mut ApplicationWorld) {
    let labels = formatted_set_labels(world);
    assert!(labels.len() >= 2, "expected separate-leader labels visible");
    for (_, text) in &labels {
        world.expect_text(text);
    }
}
