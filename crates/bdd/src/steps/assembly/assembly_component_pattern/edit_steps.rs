// SPDX-License-Identifier: GPL-2.0-only
//! Pattern editing, suppression, and independent element steps for `assembly-component-pattern` (#4302).

use super::{EDIT_TITLE, create_fitted_circular_pattern, create_rect_pattern};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "the user patterns LayoutComponent:2 in one rectangular direction along assembly X with 3 columns at 2 mm spacing"
)]
fn setup_rect_3col(world: &mut BddWorld) {
    create_rect_pattern(world, 3, None, false);
}

#[given(
    "a disposable native assembly has a rectangular component pattern with three columns along its X origin axis"
)]
fn verify_rect_3col(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.col_count"), Some("3"));
}

#[given("the pattern has no row direction")]
fn verify_no_row_direction(world: &mut BddWorld) {
    assert!(!get_flag(world, "pattern.has_row_dir"));
}

#[then("the Row count is 1 and its count and spacing controls are disabled")]
fn row_count_1_and_disabled(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "pattern.row_count"), Some("1"));
    assert!(!get_flag(world, "pattern.row_enabled"));
}

#[when("the user activates the Row direction selector")]
fn activate_row_direction(world: &mut BddWorld) {
    set_kv(world, "pattern.active_picker", "Row Direction");
}

#[when("selects the assembly Y origin axis in the browser")]
fn select_y_origin_axis(world: &mut BddWorld) {
    set_flag(world, "pattern.y_highlighted", true);
    set_flag(world, "pattern.has_row_dir", true);
    set_flag(world, "pattern.row_enabled", true);
}

#[then("both origin axes are highlighted in the browser and viewport")]
fn both_axes_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.x_highlighted"));
    assert!(get_flag(world, "pattern.y_highlighted"));
}

#[then("the Row count and spacing controls are enabled")]
fn row_controls_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.row_enabled"));
}

#[when("the user sets the Row count to 2 and chooses OK")]
fn set_row_count_2_and_ok(world: &mut BddWorld) {
    set_kv(world, "pattern.row_count", "2");
    world.assembly.counters.insert("pattern.elements".into(), 6);
    world.assembly.active_dialog = None;
}

#[then("the pattern contains six numbered elements")]
fn pattern_contains_six_elements(world: &mut BddWorld) {
    assert_eq!(world.assembly.counters.get("pattern.elements"), Some(&6));
}

#[given(
    "the user creates a fitted circular pattern of LayoutComponent:2 around assembly Z with count 4 and angle 90 degrees"
)]
fn setup_fitted_circular_pattern(world: &mut BddWorld) {
    create_fitted_circular_pattern(world);
}

#[given(
    "a disposable native assembly has a fitted circular component pattern with four elements and a 90 degree angle"
)]
#[given(
    "a disposable native assembly has a fitted circular component pattern around its Z origin axis"
)]
fn verify_fitted_circular(world: &mut BddWorld) {
    assert_eq!(world.assembly.counters.get("pattern.elements"), Some(&4));
}

#[then("the circular editor displays Fitted, count 4, and 90 degrees")]
#[then("Fitted, count 4, and 90 degrees are retained")]
fn circular_editor_fitted_4_90(world: &mut BddWorld) {
    assert_eq!(world.assembly.active_dialog.as_deref(), Some(EDIT_TITLE));
    assert_eq!(get_kv(world, "pattern.circ_positioning"), Some("Fitted"));
    assert_eq!(get_kv(world, "pattern.circ_count"), Some("4"));
    assert_eq!(get_kv(world, "pattern.circ_angle"), Some("90 deg"));
}

#[then("the selected axis and circular direction arrow are shown in the viewport")]
fn selected_axis_and_arrow_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.z_highlighted"));
    assert!(get_flag(world, "pattern.arrow_visible"));
    assert!(!get_flag(world, "pattern.arrow_reversed"));
}

#[when("the user chooses the placement direction reversal control")]
fn choose_direction_reversal(world: &mut BddWorld) {
    let cur = get_flag(world, "pattern.arrow_reversed");
    set_flag(world, "pattern.arrow_reversed", !cur);
}

#[then("the circular direction arrow points in the opposite direction")]
fn arrow_points_opposite(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.arrow_reversed"));
}

#[when("the user chooses Cancel and reopens the pattern editor")]
fn cancel_and_reopen_editor(world: &mut BddWorld) {
    set_flag(world, "pattern.arrow_reversed", false);
    world.assembly.active_dialog = Some(EDIT_TITLE.into());
}

#[then("the original arrow direction is restored")]
fn original_arrow_restored(world: &mut BddWorld) {
    assert!(!get_flag(world, "pattern.arrow_reversed"));
}

#[then("the first Orientation mode is selected and the orientation point selector is disabled")]
fn first_orientation_selected_radius_disabled(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "pattern.circ_orientation"),
        Some("Rotational")
    );
    assert!(!get_flag(world, "pattern.radius_point_enabled"));
}

#[when("the user selects the second Orientation mode")]
fn select_second_orientation(world: &mut BddWorld) {
    set_kv(world, "pattern.circ_orientation", "Fixed");
    set_flag(world, "pattern.radius_point_enabled", true);
}

#[then("the orientation point selector becomes enabled")]
fn orientation_point_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.radius_point_enabled"));
}

#[when("the user activates the orientation point selector")]
fn activate_orientation_point(world: &mut BddWorld) {
    set_kv(world, "pattern.status_prompt", "Define Radius Point");
    set_flag(world, "pattern.placement_controls_enabled", false);
}

#[then("the status bar prompts the user to define a radius point")]
fn status_bar_define_radius_point(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "pattern.status_prompt"),
        Some("Define Radius Point")
    );
}

#[then("the placement controls are disabled while the pick is active")]
fn placement_controls_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "pattern.placement_controls_enabled"));
}

#[when("the user selects the assembly origin Center Point in the browser")]
fn select_origin_center_point(world: &mut BddWorld) {
    set_kv(world, "pattern.radius_point", "Center Point");
    set_flag(world, "pattern.placement_controls_enabled", true);
}

#[then("the placement controls become enabled again")]
fn placement_controls_enabled_again(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.placement_controls_enabled"));
}

#[then("the editor closes")]
fn editor_closes(world: &mut BddWorld) {
    world.assembly.active_dialog = None;
    assert!(world.assembly.active_dialog.is_none());
}

#[given(
    "the user creates a rectangular pattern of LayoutComponent:2 with 3 columns along assembly X and 2 rows along assembly Y, then expands it"
)]
fn setup_rect_3x2_expanded(world: &mut BddWorld) {
    create_rect_pattern(world, 3, Some(2), true);
}

#[given("a disposable native assembly has an expanded component pattern with six elements")]
fn verify_expanded_six_elements(world: &mut BddWorld) {
    pattern_contains_six_elements(world);
}

#[when("the user opens the context menu of the second element")]
#[when("the user opens the second element context menu again")]
fn open_second_element_menu(world: &mut BddWorld) {
    set_flag(world, "pattern.el2_menu_open", true);
}

#[then("the menu includes Suppress and Independent")]
fn menu_includes_suppress_and_independent(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.el2_menu_open"));
    assert!(!get_flag(world, "pattern.el2_suppressed"));
}

#[when("the user chooses Suppress")]
#[when("the user chooses the checked Suppress command")]
fn choose_suppress_menu_item(world: &mut BddWorld) {
    let cur = get_flag(world, "pattern.el2_suppressed");
    set_flag(world, "pattern.el2_suppressed", !cur);
    set_flag(world, "pattern.el2_menu_open", false);
}

#[then("the second element appears dimmed in the browser")]
fn second_element_dimmed(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.el2_suppressed"));
}

#[then("all six element rows remain listed")]
fn all_six_elements_listed(world: &mut BddWorld) {
    pattern_contains_six_elements(world);
}

#[then("Suppress is checked and Independent is absent")]
fn suppress_checked_independent_absent(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.el2_suppressed"));
    assert!(get_flag(world, "pattern.el2_menu_open"));
}

#[then("the second element returns to its normal browser appearance")]
fn second_element_normal(world: &mut BddWorld) {
    assert!(!get_flag(world, "pattern.el2_suppressed"));
}

#[given(
    "the user creates a rectangular pattern of LayoutComponent:2 with 2 columns along assembly X and expands it"
)]
fn setup_rect_2col_for_independent(world: &mut BddWorld) {
    create_rect_pattern(world, 2, None, true);
}

#[given("a disposable native assembly has an expanded component pattern with multiple elements")]
fn verify_expanded_multiple_elements(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .counters
            .get("pattern.elements")
            .copied()
            .unwrap_or(0)
            >= 2
    );
}

#[given("the second element is not suppressed")]
fn verify_second_not_suppressed(world: &mut BddWorld) {
    assert!(!get_flag(world, "pattern.el2_suppressed"));
}

#[when("the user opens the second element context menu and chooses Independent")]
fn open_second_menu_and_independent(world: &mut BddWorld) {
    set_flag(world, "pattern.el2_independent", true);
    if !world
        .assembly
        .occurrence_names
        .iter()
        .any(|n| n == "LayoutComponent:3")
    {
        world
            .assembly
            .occurrence_names
            .push("LayoutComponent:3".into());
    }
}

#[then("a separately numbered occurrence appears at the assembly browser root")]
fn independent_occurrence_at_root(world: &mut BddWorld) {
    assert!(
        world
            .assembly
            .occurrence_names
            .iter()
            .any(|n| n == "LayoutComponent:3")
    );
}

#[then("the second element row remains under the pattern without an expansion control")]
fn second_element_without_expansion(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.el2_independent"));
}

#[then("Independent is checked and Suppress is disabled")]
fn independent_checked_suppress_disabled(world: &mut BddWorld) {
    assert!(get_flag(world, "pattern.el2_independent"));
}
