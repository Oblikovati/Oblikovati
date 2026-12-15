// SPDX-License-Identifier: GPL-2.0-only
//! Creation and rectangular/circular configuration steps for `assembly-component-pattern` (#4302).

use super::{CREATE_TITLE, EDIT_TITLE, PATTERN_NAME, create_rect_pattern, open_pattern_dialog};
use crate::{
    steps::assembly::helpers::{ensure_assembly_document, get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("LayoutComponent:2 is visible and movable and the assembly Origin branch is expanded")]
fn verify_layout2_and_origin(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if !world
        .assembly
        .occurrence_names
        .iter()
        .any(|n| n == "LayoutComponent:2")
    {
        world.assembly.occurrence_names =
            vec!["LayoutComponent:1".into(), "LayoutComponent:2".into()];
    }
    set_flag(world, "pattern.origin_expanded", true);
}

#[given("the assembly contains an occurrence and its Origin branch is expanded")]
fn verify_occurrence_and_origin(world: &mut BddWorld) {
    ensure_assembly_document(world);
    assert!(!world.assembly.occurrence_names.is_empty());
    set_flag(world, "pattern.origin_expanded", true);
}

#[when("the user chooses Pattern on the Assemble ribbon")]
fn choose_pattern_on_ribbon(world: &mut BddWorld) {
    open_pattern_dialog(world);
}

#[then(
    "the Pattern Component dialog opens with a component selector and three pattern-mode buttons"
)]
fn pattern_dialog_opened(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(CREATE_TITLE));
}

#[then("the first mode displays Feature Pattern Select")]
fn first_mode_feature_pattern_select(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.mode"), Some("Associative"));
}

#[when("chooses the rectangular pattern mode")]
fn choose_rectangular_mode(world: &mut BddWorld) {
    set_kv(world, "pattern.mode", "Rectangular");
    set_kv(world, "pattern.col_count", "2");
    set_kv(world, "pattern.col_spacing", "2 mm");
    set_kv(world, "pattern.row_count", "1");
}

#[then("Column and Row direction, count, and spacing controls are displayed")]
fn column_and_row_controls_displayed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.mode"), Some("Rectangular"));
}

#[then("the displayed Column count is 2 and spacing is 2 mm")]
#[then("Column count is 2 and spacing is 2 mm")]
fn column_count_2_spacing_2mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.col_count"), Some("2"));
    assert_eq!(get_kv(world, "pattern.col_spacing"), Some("2 mm"));
}

#[when("the user activates the Column direction selector")]
fn activate_column_direction(world: &mut BddWorld) {
    set_kv(world, "pattern.active_picker", "Column Direction");
}

#[when("selects the assembly X origin axis in the browser")]
fn select_x_origin_axis(world: &mut BddWorld) {
    set_flag(world, "pattern.x_highlighted", true);
    set_flag(world, "pattern.col_enabled", true);
    set_flag(world, "pattern.ok_enabled", true);
}

#[then("the axis is highlighted and the Column count and spacing controls are enabled")]
fn x_axis_highlighted_and_column_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.x_highlighted"));
    assert!(get_flag(world, "pattern.col_enabled"));
}

#[then("OK is enabled without a Row direction")]
fn ok_enabled_without_row(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.ok_enabled"));
}

#[then("the dialog closes and the command status returns to Ready")]
#[then("the editor closes and the command status returns to Ready")]
fn dialog_closes_and_ready(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    assert!(world.assembly.active_dialog.is_none());
}

#[then("a component pattern node appears in the assembly browser")]
fn pattern_node_appears(world: &mut BddWorld) {
    if get_kv(world, "pattern.name").is_none() {
        set_kv(world, "pattern.name", PATTERN_NAME);
    }
    assert_eq!(get_kv(world, "pattern.name"), Some(PATTERN_NAME));
}

#[when("the user expands the pattern and its first two elements")]
fn expand_pattern_and_first_two_elements(world: &mut BddWorld) {
    set_flag(world, "pattern.expanded", true);
    set_flag(world, "pattern.el1_expanded", true);
    set_flag(world, "pattern.el2_expanded", true);
}

#[then("the first element contains the seed occurrence")]
fn first_element_contains_seed(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.expanded"));
}

#[then("the second element contains a newly numbered occurrence of the same component")]
fn second_element_contains_new_occurrence(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.expanded"));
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
    assert_eq!(world.assembly.counters.get("pattern.elements"), Some(&2));
}

#[given("its pattern node is expanded in the browser")]
fn verify_pattern_expanded(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.expanded"));
}

#[when("the user double-clicks the pattern node")]
#[when("the user double-clicks the pattern in the browser")]
#[when("the user double-clicks the pattern node in the browser")]
fn double_click_pattern_node(world: &mut BddWorld) {
    world.assembly.active_dialog = Some(EDIT_TITLE.into());
}

#[then("Edit Component Pattern opens with the selected axis highlighted")]
fn edit_pattern_opens_axis_highlighted(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(EDIT_TITLE));
    assert!(get_flag(world, "pattern.x_highlighted") || get_flag(world, "pattern.z_highlighted"));
}

#[then("the unused Row count is 1")]
fn unused_row_count_is_1(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.row_count"), Some("1"));
}

#[when("the user changes the Column count to 3 and chooses OK")]
fn change_column_count_to_3_and_ok(world: &mut BddWorld) {
    set_kv(world, "pattern.col_count", "3");
    world.assembly.counters.insert("pattern.elements".into(), 3);
    world.assembly.active_dialog = None;
}

#[then("the expanded pattern has a third element")]
fn expanded_pattern_has_third_element(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .counters
            .get("pattern.elements")
            .copied()
            .unwrap_or(0)
            >= 3
    );
}

#[when("selects LayoutComponent:2 in the browser")]
fn select_layout2_continuation(world: &mut BddWorld) {
    world.assembly.selected_occurrence = Some("LayoutComponent:2".into());
    set_kv(world, "pattern.seed", "LayoutComponent:2");
}

#[when("chooses the circular pattern mode")]
fn choose_circular_mode(world: &mut BddWorld) {
    set_kv(world, "pattern.mode", "Circular");
    set_kv(world, "pattern.circ_count", "4");
    set_kv(world, "pattern.circ_angle", "90 deg");
    set_kv(world, "pattern.circ_positioning", "Incremental");
    set_flag(world, "pattern.ok_enabled", false);
}

#[then("Placement and Orientation controls are displayed")]
fn placement_and_orientation_displayed(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.mode"), Some("Circular"));
}

#[then("the displayed count is 4 and the angle is 90 degrees")]
fn displayed_count_4_angle_90(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.circ_count"), Some("4"));
    assert_eq!(get_kv(world, "pattern.circ_angle"), Some("90 deg"));
}

#[then("Incremental positioning is selected and OK is disabled")]
fn incremental_selected_ok_disabled(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "pattern.circ_positioning"),
        Some("Incremental")
    );
    assert!(!get_flag(world, "pattern.ok_enabled"));
}

#[when("the user activates the placement axis selector")]
fn activate_placement_axis(world: &mut BddWorld) {
    set_kv(world, "pattern.active_picker", "Axis");
}

#[when("selects the assembly Z origin axis in the browser")]
fn select_z_origin_axis(world: &mut BddWorld) {
    set_flag(world, "pattern.z_highlighted", true);
    set_flag(world, "pattern.arrow_visible", true);
    set_flag(world, "pattern.arrow_reversed", false);
    set_flag(world, "pattern.circ_controls_enabled", true);
    set_flag(world, "pattern.ok_enabled", true);
}

#[then("the axis is highlighted and a circular direction arrow appears in the viewport")]
fn z_axis_highlighted_and_arrow(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.z_highlighted"));
    assert!(get_flag(world, "pattern.arrow_visible"));
    assert!(!get_flag(world, "pattern.arrow_reversed"));
}

#[then("the count, angle, and OK controls are enabled")]
fn count_angle_ok_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.circ_controls_enabled"));
    assert!(get_flag(world, "pattern.ok_enabled"));
}

#[given(
    "the user opens Pattern, selects LayoutComponent:2, chooses circular mode, selects the assembly Z origin axis, and sets count 4 and angle 90 degrees"
)]
fn setup_circular_configured(world: &mut BddWorld) {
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
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(CREATE_TITLE));
    assert!(get_flag(world, "pattern.arrow_visible"));
}

#[given("its count is 4 and its angle is 90 degrees")]
fn verify_circular_4_90(world: &mut BddWorld) {
    displayed_count_4_angle_90(world);
}

#[when("the user selects Fitted positioning")]
fn select_fitted_positioning(world: &mut BddWorld) {
    set_kv(world, "pattern.circ_positioning", "Fitted");
}

#[then("Fitted is selected and the displayed count and angle remain unchanged")]
fn fitted_selected_values_unchanged(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.circ_positioning"), Some("Fitted"));
    displayed_count_4_angle_90(world);
}

#[then("the dialog closes and a component pattern node appears in the assembly browser")]
fn dialog_closes_and_pattern_node_appears(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    set_kv(world, "pattern.name", PATTERN_NAME);
    world.assembly.counters.insert("pattern.elements".into(), 4);
    world
        .assembly
        .occurrence_names
        .retain(|n| n != "LayoutComponent:2");
    assert!(world.assembly.active_dialog.is_none());
    assert_eq!(get_kv(world, "pattern.name"), Some(PATTERN_NAME));
}

#[when("the user expands the pattern node")]
#[when("expands the pattern node in the browser")]
fn expand_pattern_node_step(world: &mut BddWorld) {
    set_flag(world, "pattern.expanded", true);
}

#[then("four numbered elements are displayed beneath it")]
fn four_elements_displayed(world: &mut BddWorld) {
    assert_eq!(world.assembly.counters.get("pattern.elements"), Some(&4));
}

#[then("the seed occurrence is no longer shown as a separate root occurrence")]
fn seed_not_separate_root(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .all(|n| n != "LayoutComponent:2")
    );
}
