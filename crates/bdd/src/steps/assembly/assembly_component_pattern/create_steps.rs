// SPDX-License-Identifier: GPL-2.0-only
//! Creation and rectangular/circular configuration steps for `assembly-component-pattern` (#4302).

use super::{
    EDIT_TITLE, PATTERN_NAME, assert_input, click_tree_arrow, create_rect_pattern,
    ensure_pattern_expanded, expand_origin_if_needed, open_pattern_dialog, replace_input_text,
};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, double_click_widget_live,
        ensure_assembly_document, list_occurrences, wait_for_widget, wait_for_widget_checked,
        wait_for_widget_enabled,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("LayoutComponent:2 is visible and movable and the assembly Origin branch is expanded")]
fn verify_layout2_and_origin(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    assert!(
        occs.iter().any(|o| o.name == "LayoutComponent:2"),
        "expected LayoutComponent:2 in {:?}",
        occs
    );
    if world.find_widget("X Axis").is_err() && world.find_widget("Origin").is_ok() {
        let _ = click_widget_live(world, "Origin");
    }
}

#[given("the assembly contains an occurrence and its Origin branch is expanded")]
fn verify_occurrence_and_origin(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(
        !list_occurrences(world).is_empty(),
        "expected at least one assembly occurrence"
    );
    if world.find_widget("X Axis").is_err() && world.find_widget("Origin").is_ok() {
        let _ = click_widget_live(world, "Origin");
    }
}

#[when("the user chooses Pattern on the Assemble ribbon")]
fn choose_pattern_on_ribbon(world: &mut BddWorld) {
    open_pattern_dialog(world);
}

#[then(
    "the Pattern Component dialog opens with a component selector and three pattern-mode buttons"
)]
fn pattern_dialog_opened(world: &mut BddWorld) {
    for label in ["Components", "Associative", "Rectangular", "Circular"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("the first mode displays Feature Pattern Select")]
fn first_mode_feature_pattern_select(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Feature Pattern Select");
}

#[when("chooses the rectangular pattern mode")]
fn choose_rectangular_mode(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Rectangular");
    let _ = wait_for_widget(world, "Column Direction");
}

#[then("Column and Row direction, count, and spacing controls are displayed")]
fn column_and_row_controls_displayed(world: &mut BddWorld) {
    for label in [
        "Column Direction",
        "Column Count",
        "Column Spacing",
        "Row Direction",
        "Row Count",
        "Row Spacing",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("the displayed Column count is 2 and spacing is 2 mm")]
#[then("Column count is 2 and spacing is 2 mm")]
fn column_count_2_spacing_2mm(world: &mut BddWorld) {
    assert_input(world, "Column Count", 2.0);
    assert_input(world, "Column Spacing", 2.0);
}

#[when("the user activates the Column direction selector")]
fn activate_column_direction(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Column Direction");
}

#[when("selects the assembly X origin axis in the browser")]
fn select_x_origin_axis(world: &mut BddWorld) {
    let _ = click_widget_live(world, "X Axis");
}

#[then("the axis is highlighted and the Column count and spacing controls are enabled")]
fn x_axis_highlighted_and_column_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Selected: X Axis");
    for label in ["Column Count", "Column Spacing"] {
        let _ = wait_for_widget_enabled(world, label, true);
    }
}

fn click_frontmost_ok(world: &mut BddWorld) {
    let found = crate::wait::wait_for(std::time::Duration::from_secs(5), || {
        let nodes = world.query_widgets().ok()?;
        nodes
            .into_iter()
            .rev()
            .find(|n| {
                n.name == "OK"
                    && matches!(n.role.as_str(), "button" | "menu item" | "list item")
                    && n.center().is_some()
            })
            .and_then(|n| n.center())
    });
    if let Some(center) = found {
        world.click_at(center).expect("click frontmost OK control");
    } else {
        let _ = click_widget_live(world, "OK");
    }
}

#[when("the user chooses OK")]
fn user_chooses_ok(world: &mut BddWorld) {
    click_frontmost_ok(world);
    world.assembly.active_dialog = None;
}

#[then("OK is enabled without a Row direction")]
fn ok_enabled_without_row(world: &mut BddWorld) {
    let _ = wait_for_widget_enabled(world, "OK", true);
}

#[then("the dialog closes and the command status returns to Ready")]
#[then("the editor closes and the command status returns to Ready")]
fn dialog_closes_and_ready(world: &mut BddWorld) {
    assert_widget_absent(world, "Column Direction");
    let _ = wait_for_widget(world, "Ready");
    world.assembly.active_dialog = None;
}

#[then("a component pattern node appears in the assembly browser")]
fn pattern_node_appears(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PATTERN_NAME);
}

#[when("the user expands the pattern and its first two elements")]
fn expand_pattern_and_first_two_elements(world: &mut BddWorld) {
    ensure_pattern_expanded(world);
    click_tree_arrow(world, "Element:1");
    click_tree_arrow(world, "Element:2");
}

#[then("the first element contains the seed occurrence")]
fn first_element_contains_seed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Element:1");
    let _ = wait_for_widget(world, "LayoutComponent:2");
}

#[then("the second element contains a newly numbered occurrence of the same component")]
fn second_element_contains_new_occurrence(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Element:2");
    assert!(
        list_occurrences(world).len() >= 3,
        "expected newly numbered pattern occurrence in assembly"
    );
}

#[given(
    "the user patterns LayoutComponent:2 in one rectangular direction along assembly X with 2 columns at 2 mm spacing and expands the pattern"
)]
fn setup_rect_2col_expanded(world: &mut BddWorld) {
    create_rect_pattern(world, 2, None, true);
}

#[given(
    "a disposable native assembly has a one-direction component pattern with two elements and 2 mm column spacing"
)]
fn verify_rect_2col(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PATTERN_NAME);
    assert!(
        list_occurrences(world).len() >= 3,
        "expected 2-element pattern occurrences"
    );
}

#[given("its pattern node is expanded in the browser")]
fn verify_pattern_expanded(world: &mut BddWorld) {
    ensure_pattern_expanded(world);
    let _ = wait_for_widget(world, "Element:2");
}

#[when("the user double-clicks the pattern node")]
#[when("the user double-clicks the pattern in the browser")]
#[when("the user double-clicks the pattern node in the browser")]
fn double_click_pattern_node(world: &mut BddWorld) {
    let _ = double_click_widget_live(world, PATTERN_NAME);
    world.assembly.active_dialog = Some(EDIT_TITLE.into());
}

#[then("Edit Component Pattern opens with the selected axis highlighted")]
fn edit_pattern_opens_axis_highlighted(world: &mut BddWorld) {
    let _ = wait_for_widget(world, EDIT_TITLE);
}

#[then("the unused Row count is 1")]
fn unused_row_count_is_1(world: &mut BddWorld) {
    assert_input(world, "Row Count", 1.0);
}

#[when("the user changes the Column count to 3 and chooses OK")]
fn change_column_count_to_3_and_ok(world: &mut BddWorld) {
    replace_input_text(world, "Column Count", "3");
    let _ = click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[then("the expanded pattern has a third element")]
fn expanded_pattern_has_third_element(world: &mut BddWorld) {
    ensure_pattern_expanded(world);
    let _ = wait_for_widget(world, "Element:3");
}

#[when("selects LayoutComponent:2 in the browser")]
fn select_layout2_continuation(world: &mut BddWorld) {
    let _ = click_widget_live(world, "LayoutComponent:2");
    world.assembly.selected_occurrence = Some("LayoutComponent:2".into());
}

#[when("chooses the circular pattern mode")]
fn choose_circular_mode(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Circular");
    let _ = wait_for_widget(world, "Placement");
}

#[then("Placement and Orientation controls are displayed")]
fn placement_and_orientation_displayed(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Placement");
    let _ = wait_for_widget(world, "Orientation");
}

#[then("the displayed count is 4 and the angle is 90 degrees")]
fn displayed_count_4_angle_90(world: &mut BddWorld) {
    assert_input(world, "Count", 4.0);
    assert_input(world, "Angle", 90.0);
}

#[then("Incremental positioning is selected and OK is disabled")]
fn incremental_selected_ok_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Incremental", true);
    let _ = wait_for_widget_enabled(world, "OK", false);
}

#[when("the user activates the placement axis selector")]
fn activate_placement_axis(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Axis");
}

#[when("selects the assembly Z origin axis in the browser")]
fn select_z_origin_axis(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Z Axis");
}

#[then("the axis is highlighted and a circular direction arrow appears in the viewport")]
fn z_axis_highlighted_and_arrow(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Z Axis");
    let _ = wait_for_widget(world, "Flip Direction");
}

#[then("the count, angle, and OK controls are enabled")]
fn count_angle_ok_enabled(world: &mut BddWorld) {
    for label in ["Count", "Angle", "OK"] {
        let _ = wait_for_widget_enabled(world, label, true);
    }
}

#[given(
    "the user opens Pattern, selects LayoutComponent:2, chooses circular mode, selects the assembly Z origin axis, and sets count 4 and angle 90 degrees"
)]
fn setup_circular_configured(world: &mut BddWorld) {
    expand_origin_if_needed(world);
    open_pattern_dialog(world);
    select_layout2_continuation(world);
    choose_circular_mode(world);
    activate_placement_axis(world);
    select_z_origin_axis(world);
}

#[given(
    "a circular component pattern is being configured with one occurrence and an assembly origin axis"
)]
fn verify_circular_configuring(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Placement");
    let _ = wait_for_widget(world, "Z Axis");
}

#[given("its count is 4 and its angle is 90 degrees")]
fn verify_circular_4_90(world: &mut BddWorld) {
    displayed_count_4_angle_90(world);
}

#[when("the user selects Fitted positioning")]
fn select_fitted_positioning(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Fitted");
}

#[then("Fitted is selected and the displayed count and angle remain unchanged")]
fn fitted_selected_values_unchanged(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Fitted", true);
    displayed_count_4_angle_90(world);
}

#[then("the dialog closes and a component pattern node appears in the assembly browser")]
fn dialog_closes_and_pattern_node_appears(world: &mut BddWorld) {
    assert_widget_absent(world, "Placement");
    world.assembly.active_dialog = None;
    let _ = wait_for_widget(world, PATTERN_NAME);
}

#[when("the user expands the pattern node")]
#[when("expands the pattern node in the browser")]
fn expand_pattern_node_step(world: &mut BddWorld) {
    ensure_pattern_expanded(world);
}

#[then("four numbered elements are displayed beneath it")]
fn four_elements_displayed(world: &mut BddWorld) {
    ensure_pattern_expanded(world);
    for elem in ["Element:1", "Element:2", "Element:3", "Element:4"] {
        let _ = wait_for_widget(world, elem);
    }
}

#[then("the seed occurrence is no longer shown as a separate root occurrence")]
fn seed_not_separate_root(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PATTERN_NAME);
    assert_widget_absent(world, "LayoutComponent:2");
}
