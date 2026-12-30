// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for `features/drawing/ordinate-dimension-set/ordinate-dimension-set.feature`.

use super::{
    baseline_ui::{
        SELECT, SELECT_MORE, assert_selected, center, circle_chords, click_edge, click_mm,
        close_menu, left_edge, right_of_view,
    },
    ordinate_dimension::{
        SINGLE_GAP_MM, choose_beside_view, labels, place_labels, wait_for_labels,
    },
};
use crate::{
    steps::{
        drawing::{
            helpers::{
                capture_drawing_frame, click_menu_item_live, list_annotations, open_ribbon_tab,
                right_click_until_widget, sheet_mm_to_screen, wait_for_widget,
            },
            state_polling::poll_state,
            view_ui::{parent_view, view_corners_mm, wait_for_marks},
        },
        expect,
        shell::shared::click_control,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::DrawingDimensionInfo;

/// The labels of the set are farther from the view than the single labels.
const SET_GAP_MM: f64 = 45.0;

/// Two labels are single ordinates; the others belong to the set.
fn set_labels(world: &BddWorld) -> Vec<DrawingDimensionInfo> {
    labels(world).split_off(2)
}

fn set_values(world: &BddWorld) -> Vec<f64> {
    set_labels(world)
        .iter()
        .map(|label| label.value_mm)
        .collect()
}

fn select_origin_mark(world: &mut BddWorld) {
    let origin = center(left_edge(world));
    click_mm(world, origin);
    expect::status(world, &[SELECT]);
}

fn place_set(world: &mut BddWorld) {
    place_labels(world, SET_GAP_MM);
    expect::status(world, &[SELECT_MORE]);
    world.tap_key("Escape").expect("end the command");
    expect::status(world, &["Ready"]);
}

/// Open the menu of the label at the height of the origin.
fn open_set_menu(world: &mut BddWorld) {
    let [x, _] = right_of_view(world, SET_GAP_MM);
    let [_, y] = center(left_edge(world));
    let at = sheet_mm_to_screen(world, [x, y]);
    right_click_until_widget(world, at, "Continuous Running");
}

fn choose_in_set_menu(world: &mut BddWorld, row: &str) {
    open_set_menu(world);
    click_menu_item_live(world, row);
}

/// Check a row of the menu of the set, and close the menu.
fn assert_row_checked(world: &mut BddWorld, group: Option<&str>, row: &str, checked: bool) {
    open_set_menu(world);
    if let Some(group) = group {
        click_menu_item_live(world, group);
    }
    expect::widget_checked(world, &[row], checked);
    close_menu(world, "Continuous Running");
}

/// The number of curves of each ordinate: a running line has an arrowhead.
fn ordinate_curves(world: &BddWorld) -> Vec<i64> {
    let annotations = list_annotations(world).into_iter();
    let ordinates = annotations.filter(|item| item.kind == "ordinateDimension");
    ordinates.map(|item| item.curve_count).collect()
}

fn assert_running(world: &BddWorld, is_running: bool) {
    let is_right = |curves: &Vec<i64>| {
        let set = curves.iter().skip(2);
        curves.len() > 2 && set.clone().all(|count| (*count > 1) == is_running)
    };
    let curves = poll_state(world, ordinate_curves, is_right);
    assert!(is_right(&curves), "running line {is_running}: {curves:?}");
}

/// The values of the set as text, thus a step can compare them later.
fn shown_values(world: &BddWorld) -> Vec<String> {
    let values = set_values(world).into_iter();
    values.map(|value| format!("{value:.3}")).collect()
}

fn turn(value: &str) -> String {
    match value.strip_prefix('-') {
        Some(size) => size.to_owned(),
        None if value.chars().all(|c| "0.".contains(c)) => value.to_owned(),
        None => format!("-{value}"),
    }
}

#[given("the view shows the block's left vertical edge and the cylindrical body's circular edge")]
fn given_view_shows_left_edge_and_circle(world: &mut BddWorld) {
    let (edge, circles) = (left_edge(world), circle_chords(world));
    assert!(
        edge[0][0] < circles[0][0][0],
        "left of the circle: {edge:?}, {circles:?}"
    );
}

#[given(
    "the user starts Ordinate, selects the view and the midpoint of the block's left edge as its origin, selects the circular edge, places the dimensions to the right and finishes the command"
)]
fn given_place_background_ordinate_midpoint(world: &mut BddWorld) {
    open_ribbon_tab(world, "Annotate");
    click_control(world, "Ordinate");
    expect::status(world, &["Select a view"]);
    let [low, high] = view_corners_mm(world, &parent_view(world).name);
    click_mm(world, [0, 1].map(|k| 0.5 * (low[k] + high[k])));
    expect::status(world, &["Select origin location"]);
    select_origin_mark(world);
    let [circle, _] = circle_chords(world);
    click_edge(world, circle);
    place_labels(world, SINGLE_GAP_MM);
    choose_beside_view(world, "OK");
    expect::status(world, &["Ready"]);
}

#[given("the view has an existing visible ordinate origin indicator")]
fn given_existing_visible_ordinate_origin(world: &mut BddWorld) {
    let _ = wait_for_labels(world, 2);
    let annotations = list_annotations(world);
    let mut origins = annotations
        .iter()
        .filter(|item| item.kind == "ordinateOrigin");
    assert!(
        origins.any(|origin| origin.curve_count > 0),
        "{annotations:?}"
    );
}

#[when("I start Ordinate Set from the Annotate ribbon")]
fn when_start_ordinate_set(world: &mut BddWorld) {
    open_ribbon_tab(world, "Annotate");
    click_control(world, "Ordinate Set");
    expect::status(world, &["Select origin point"]);
}

#[then("the status prompt asks me to select an origin point")]
fn then_prompt_select_origin_point(world: &mut BddWorld) {
    expect::status(world, &["Select origin point"]);
}

#[when("I select the existing origin indicator")]
fn when_select_existing_origin_indicator(world: &mut BddWorld) {
    select_origin_mark(world);
}

#[then("coordinate labels and leaders are previewed")]
fn then_coordinate_labels_and_leaders_previewed(world: &mut BddWorld) {
    let at = right_of_view(world, SET_GAP_MM);
    let at = sheet_mm_to_screen(world, at);
    world.hover_at(at).expect("move the pointer");
    let _ = wait_for_marks(world, "Ordinate Leader", 2);
    // The placed single ordinate of the origin has the same text.
    let _ = wait_for_marks(world, "0.00", 2);
}

#[then("the ordinate set is placed")]
fn then_ordinate_set_placed(world: &mut BddWorld) {
    let _ = wait_for_labels(world, 4);
}

#[then("the status prompt asks for additional model or sketch geometry")]
fn then_prompt_additional_geometry(world: &mut BddWorld) {
    expect::status(world, &[SELECT_MORE]);
}

#[then("the command ends and the set remains")]
fn then_command_ends_and_set_remains(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    let _ = wait_for_labels(world, 4);
}

#[given("the user starts Ordinate Set and selects the existing origin indicator")]
fn given_start_set_and_select_origin(world: &mut BddWorld) {
    when_start_ordinate_set(world);
    when_select_existing_origin_indicator(world);
}

#[given("Ordinate Set is selecting geometry from an existing origin")]
fn given_set_selecting_geometry(world: &mut BddWorld) {
    expect::status(world, &[SELECT]);
}

#[when("I right-click and expand Options")]
fn when_right_click_expand_options(world: &mut BddWorld) {
    choose_beside_view(world, "Options");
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
    given_start_set_and_select_origin(world);
    let [circle, _] = circle_chords(world);
    click_edge(world, circle);
    place_set(world);
}

#[given("an ordinate dimension set with multiple labels is placed")]
fn given_ordinate_set_with_multiple_labels(world: &mut BddWorld) {
    let _ = wait_for_labels(world, 4);
}

#[when("I right-click a label in the set")]
fn when_right_click_label_in_set(world: &mut BddWorld) {
    open_set_menu(world);
}

#[then("multiple set labels and leaders highlight together with grips")]
fn then_multiple_set_labels_highlight_with_grips(world: &mut BddWorld) {
    let _ = wait_for_marks(world, "Selected Dimension", 2);
    // The centre of the circle is at the height of the origin: the labels are one above the other,
    // and the knees of the two leaders are one point.
    let _ = wait_for_marks(world, "Dimension Grip", 5);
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
    given_start_set_and_select_origin(world);
    for end in left_edge(world) {
        click_mm(world, end);
    }
    assert_selected(world, 0);
    place_set(world);
}

#[given("the user enables Positive Both Directions for the set if it is not already enabled")]
#[given("a placed ordinate set has nonzero members on both sides of its origin")]
#[given("Positive Both Directions is enabled")]
fn given_set_has_opposite_side_members(world: &mut BddWorld) {
    let values = set_values(world);
    let zero = values.iter().filter(|value| **value == 0.0).count();
    assert_eq!(
        (values.len(), zero),
        (3, 1),
        "a label on each side: {values:?}"
    );
    assert_row_checked(world, Some("Options"), "Positive Both Directions", true);
}

#[when("I choose Reverse Direction from its context menu")]
fn when_choose_reverse_direction(world: &mut BddWorld) {
    choose_in_set_menu(world, "Reverse Direction");
}

#[then("Reverse Direction is checked")]
fn then_reverse_direction_checked(world: &mut BddWorld) {
    assert_row_checked(world, None, "Reverse Direction", true);
}

#[then("the visible nonzero values remain positive")]
fn then_nonzero_values_remain_positive(world: &mut BddWorld) {
    let values = set_values(world);
    assert!(
        values.iter().all(|value| *value >= 0.0),
        "positive values: {values:?}"
    );
}

#[when("I turn off Positive Both Directions in the set Options submenu")]
fn when_turn_off_positive_both_directions(world: &mut BddWorld) {
    choose_in_set_menu(world, "Options");
    click_menu_item_live(world, "Positive Both Directions");
}

#[then("members on opposite sides of the origin display opposite signs")]
fn then_opposite_side_members_display_opposite_signs(world: &mut BddWorld) {
    let has_signs = |values: &Vec<f64>| {
        values.iter().any(|value| *value > 0.0) && values.iter().any(|value| *value < 0.0)
    };
    let values = poll_state(world, set_values, has_signs);
    assert!(has_signs(&values), "opposite signs: {values:?}");
    world.drawing.dimension_names = shown_values(world);
}

#[then("the origin value remains zero")]
fn then_origin_value_remains_zero(world: &mut BddWorld) {
    let values = set_values(world);
    assert!(values.contains(&0.0), "the value at the origin: {values:?}");
}

#[when("I choose Reverse Direction again")]
fn when_choose_reverse_direction_again(world: &mut BddWorld) {
    choose_in_set_menu(world, "Reverse Direction");
}

#[then("the signs of the nonzero members reverse")]
fn then_signs_of_nonzero_members_reverse(world: &mut BddWorld) {
    let turned: Vec<String> = world
        .drawing
        .dimension_names
        .iter()
        .map(|text| turn(text))
        .collect();
    let now = poll_state(world, shown_values, |now| *now == turned);
    assert_eq!(now, turned, "the opposite signs");
}

#[then("their magnitudes and the zero value remain unchanged")]
fn then_magnitudes_and_zero_unchanged(world: &mut BddWorld) {
    let size = |text: &String| text.trim_start_matches('-').to_owned();
    let before: Vec<_> = world.drawing.dimension_names.iter().map(size).collect();
    let now: Vec<_> = shown_values(world).iter().map(size).collect();
    assert_eq!(now, before, "the magnitudes");
}

#[given("the user disables Continuous Running for the set if it is enabled")]
#[given("a placed ordinate set displays separate leaders")]
#[given("Continuous Running is unchecked in its context menu")]
fn given_set_displays_separate_leaders(world: &mut BddWorld) {
    assert_running(world, false);
    assert_row_checked(world, None, "Continuous Running", false);
}

#[when("I choose Continuous Running")]
fn when_choose_continuous_running(world: &mut BddWorld) {
    choose_in_set_menu(world, "Continuous Running");
}

#[then("a running line with an origin marker and member arrowheads appears")]
fn then_running_line_appears(world: &mut BddWorld) {
    assert_running(world, true);
    capture_drawing_frame(world, "ordinate-set-continuous-running");
}

#[then("the ordinate labels remain visible")]
fn then_ordinate_labels_remain_visible(world: &mut BddWorld) {
    let _ = wait_for_labels(world, 4);
}

#[when("I reopen the set context menu")]
fn when_reopen_set_context_menu(world: &mut BddWorld) {
    open_set_menu(world);
}

#[then("Continuous Running is checked")]
fn then_continuous_running_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Continuous Running"], true);
}

#[when("I choose Continuous Running again")]
fn when_choose_continuous_running_again(world: &mut BddWorld) {
    click_menu_item_live(world, "Continuous Running");
}

#[then("the running line and its origin marker disappear")]
fn then_running_line_disappears(world: &mut BddWorld) {
    assert_running(world, false);
}

#[then("the separate-leader appearance returns")]
fn then_separate_leader_appearance_returns(world: &mut BddWorld) {
    assert_eq!(ordinate_curves(world), [1; 4], "one leader for each label");
}
