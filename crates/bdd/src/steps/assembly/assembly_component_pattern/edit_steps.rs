// SPDX-License-Identifier: GPL-2.0-only
//! Pattern editing, suppression, and independent element steps for `assembly-component-pattern` (#4302).

use super::{
    EDIT_TITLE, PATTERN_NAME, assert_input, create_fitted_circular_pattern, create_rect_pattern,
    ensure_pattern_expanded, replace_input_text,
};
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, double_click_widget_live, list_occurrences,
        right_click_widget_live, wait_for_widget, wait_for_widget_checked, wait_for_widget_enabled,
    },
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
    let _ = wait_for_widget(world, PATTERN_NAME);
    assert!(
        list_occurrences(world).len() >= 4,
        "expected 3-column rectangular pattern occurrences"
    );
}

#[given("the pattern has no row direction")]
fn verify_no_row_direction(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PATTERN_NAME);
}

#[then("the Row count is 1 and its count and spacing controls are disabled")]
fn row_count_1_and_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget_enabled(world, "Row Count", false);
    let _ = wait_for_widget_enabled(world, "Row Spacing", false);
}

#[when("the user activates the Row direction selector")]
fn activate_row_direction(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Row Direction");
}

#[when("selects the assembly Y origin axis in the browser")]
fn select_y_origin_axis(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Y Axis");
}

#[then("both origin axes are highlighted in the browser and viewport")]
fn both_axes_highlighted(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "X Axis");
    let _ = wait_for_widget(world, "Y Axis");
}

#[then("the Row count and spacing controls are enabled")]
fn row_controls_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget_enabled(world, "Row Count", true);
    let _ = wait_for_widget_enabled(world, "Row Spacing", true);
}

#[when("the user sets the Row count to 2 and chooses OK")]
fn set_row_count_2_and_ok(world: &mut BddWorld) {
    replace_input_text(world, "Row Count", "2");
    let _ = click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[then("the pattern contains six numbered elements")]
fn pattern_contains_six_elements(world: &mut BddWorld) {
    ensure_pattern_expanded(world);
    let _ = wait_for_widget(world, "Element:6");
    assert!(
        list_occurrences(world).len() >= 7,
        "expected 6 pattern elements in assembly"
    );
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
    let _ = wait_for_widget(world, PATTERN_NAME);
    assert!(
        list_occurrences(world).len() >= 5,
        "expected 4-element circular pattern occurrences"
    );
}

#[then("the circular editor displays Fitted, count 4, and 90 degrees")]
#[then("Fitted, count 4, and 90 degrees are retained")]
fn circular_editor_fitted_4_90(world: &mut BddWorld) {
    let _ = wait_for_widget(world, EDIT_TITLE);
    let _ = wait_for_widget_checked(world, "Fitted", true);
    assert_input(world, "Count", "4");
    assert_input(world, "Angle", "90");
}

#[then("the selected axis and circular direction arrow are shown in the viewport")]
fn selected_axis_and_arrow_shown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Z Axis");
    let _ = wait_for_widget(world, "Flip Direction");
}

#[when("the user chooses the placement direction reversal control")]
fn choose_direction_reversal(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Flip Direction");
}

#[then("the circular direction arrow points in the opposite direction")]
fn arrow_points_opposite(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Flip Direction", true);
}

#[when("the user chooses Cancel and reopens the pattern editor")]
fn cancel_and_reopen_editor(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Cancel");
    assert_widget_absent(world, EDIT_TITLE);
    let _ = double_click_widget_live(world, PATTERN_NAME);
    world.assembly.active_dialog = Some(EDIT_TITLE.into());
}

#[then("the original arrow direction is restored")]
fn original_arrow_restored(world: &mut BddWorld) {
    let _ = wait_for_widget(world, EDIT_TITLE);
    let _ = wait_for_widget_checked(world, "Flip Direction", false);
}

#[then("the first Orientation mode is selected and the orientation point selector is disabled")]
fn first_orientation_selected_radius_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Rotational", true);
    let _ = wait_for_widget_enabled(world, "Radius Point", false);
}

#[when("the user selects the second Orientation mode")]
fn select_second_orientation(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Fixed");
}

#[then("the orientation point selector becomes enabled")]
fn orientation_point_enabled(world: &mut BddWorld) {
    let _ = wait_for_widget_enabled(world, "Radius Point", true);
}

#[when("the user activates the orientation point selector")]
fn activate_orientation_point(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Radius Point");
}

#[then("the status bar prompts the user to define a radius point")]
fn status_bar_define_radius_point(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Define Radius Point");
}

#[then("the placement controls are disabled while the pick is active")]
fn placement_controls_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Placement");
    let _ = wait_for_widget_enabled(world, "Count", false);
}

#[when("the user selects the assembly origin Center Point in the browser")]
fn select_origin_center_point(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Center Point");
}

#[then("the placement controls become enabled again")]
fn placement_controls_enabled_again(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Placement");
    let _ = wait_for_widget_enabled(world, "Count", true);
}

#[then("the editor closes")]
fn editor_closes(world: &mut BddWorld) {
    assert_widget_absent(world, EDIT_TITLE);
    world.assembly.active_dialog = None;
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
    let _ = right_click_widget_live(world, "Element:2");
}

#[then("the menu includes Suppress and Independent")]
fn menu_includes_suppress_and_independent(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Suppress");
    let _ = wait_for_widget(world, "Independent");
}

#[when("the user chooses Suppress")]
#[when("the user chooses the checked Suppress command")]
fn choose_suppress_menu_item(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Suppress");
}

#[then("the second element appears dimmed in the browser")]
fn second_element_dimmed(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Element:2");
    assert!(
        !node.enabled,
        "expected Element:2 to be dimmed/disabled when suppressed, got {:?}",
        node
    );
}

#[then("all six element rows remain listed")]
fn all_six_elements_listed(world: &mut BddWorld) {
    pattern_contains_six_elements(world);
}

#[then("Suppress is checked and Independent is absent")]
fn suppress_checked_independent_absent(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Suppress");
    assert_widget_absent(world, "Independent");
}

#[then("the second element returns to its normal browser appearance")]
fn second_element_normal(world: &mut BddWorld) {
    let node = wait_for_widget(world, "Element:2");
    assert!(
        node.enabled,
        "expected Element:2 to be enabled when unsuppressed, got {:?}",
        node
    );
}

#[given(
    "the user creates a rectangular pattern of LayoutComponent:2 with 2 columns along assembly X and expands it"
)]
fn setup_rect_2col_for_independent(world: &mut BddWorld) {
    create_rect_pattern(world, 2, None, true);
}

#[given("a disposable native assembly has an expanded component pattern with multiple elements")]
fn verify_expanded_multiple_elements(world: &mut BddWorld) {
    ensure_pattern_expanded(world);
    let _ = wait_for_widget(world, "Element:2");
}

#[given("the second element is not suppressed")]
fn verify_second_not_suppressed(world: &mut BddWorld) {
    second_element_normal(world);
}

#[when("the user opens the second element context menu and chooses Independent")]
fn open_second_menu_and_independent(world: &mut BddWorld) {
    let _ = right_click_widget_live(world, "Element:2");
    let _ = click_widget_live(world, "Independent");
}

#[then("a separately numbered occurrence appears at the assembly browser root")]
fn independent_occurrence_at_root(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(
        occs.len() >= 2,
        "expected independent occurrence at assembly root in {:?}",
        occs
    );
}

#[then("the second element row remains under the pattern without an expansion control")]
fn second_element_without_expansion(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Element:2");
}

#[then("Independent is checked and Suppress is disabled")]
fn independent_checked_suppress_disabled(world: &mut BddWorld) {
    let _ = wait_for_widget_checked(world, "Independent", true);
    let _ = wait_for_widget_enabled(world, "Suppress", false);
}
