// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step bindings for `assembly/assembly-component-pattern`.
mod setup;
mod steps_part2;

use super::*;
use cucumber::{given, then, when};
use setup::{
    CREATE_TITLE, EDIT_TITLE, PATTERN_NAME, active_dialog_title, click_browser_row,
    click_dialog_control, create_fitted_circular_pattern, create_rect_pattern, dialog_runs,
    double_click_browser_row, expand_browser_node, find_run_in_window, norm, open_pattern_dialog,
    replace_dialog_input, runs_in_window,
};

pub(super) fn click_dialog_if_open(world: &mut ApplicationWorld, label: &str) -> bool {
    if active_dialog_title().is_none() {
        return false;
    }
    click_dialog_control(world, label);
    true
}

#[given("LayoutComponent:2 is visible and movable and the assembly Origin branch is expanded")]
fn verify_layout2_and_origin(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    let occ = browser
        .occurrences
        .iter()
        .find(|row| row.name == "LayoutComponent:2")
        .expect("expected LayoutComponent:2 occurrence");
    assert!(!occ.suppressed && !occ.grounded);
    let _ = find_run_in_window(world, "Model", "X Axis");
}

#[given("the assembly contains an occurrence and its Origin branch is expanded")]
fn verify_occurrence_and_origin(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected assembly browser");
    assert!(!browser.occurrences.is_empty());
    let _ = find_run_in_window(world, "Model", "X Axis");
}

#[when("the user chooses Pattern on the Assemble ribbon")]
fn choose_pattern_on_ribbon(world: &mut ApplicationWorld) {
    open_pattern_dialog(world);
}

#[then(
    "the Pattern Component dialog opens with a component selector and three pattern-mode buttons"
)]
fn pattern_dialog_opened(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CREATE_TITLE).is_some());
    for label in ["Components", "Associative", "Rectangular", "Circular"] {
        let _ = find_run_in_window(world, CREATE_TITLE, label);
    }
}

#[then("the first mode displays Feature Pattern Select")]
fn first_mode_feature_pattern_select(world: &mut ApplicationWorld) {
    let _ = find_run_in_window(world, CREATE_TITLE, "Feature Pattern Select");
}

#[when("chooses the rectangular pattern mode")]
fn choose_rectangular_mode(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Rectangular");
}

#[then("Column and Row direction, count, and spacing controls are displayed")]
fn column_and_row_controls_displayed(world: &mut ApplicationWorld) {
    for label in [
        "Column",
        "Column Direction",
        "Column Count",
        "Column Spacing",
        "Row",
        "Row Direction",
        "Row Count",
        "Row Spacing",
    ] {
        let _ = find_run_in_window(world, CREATE_TITLE, label);
    }
}

#[then("the displayed Column count is 2 and spacing is 2 mm")]
#[then("Column count is 2 and spacing is 2 mm")]
fn column_count_2_spacing_2mm(world: &mut ApplicationWorld) {
    let texts: Vec<String> = dialog_runs(world)
        .into_iter()
        .map(|r| r.text.clone())
        .collect();
    assert!(texts.iter().any(|t| t.trim() == "2"), "got {texts:?}");
    assert!(texts.iter().any(|t| norm(t) == "2mm"), "got {texts:?}");
}

#[when("the user activates the Column direction selector")]
fn activate_column_direction(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Column Direction");
}

#[when("selects the assembly X origin axis in the browser")]
fn select_x_origin_axis(world: &mut ApplicationWorld) {
    click_browser_row(world, "X Axis");
}

#[then("the axis is highlighted and the Column count and spacing controls are enabled")]
fn x_axis_highlighted_and_column_enabled(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .assembly_pattern_preview
        .expect("expected active pattern preview");
    assert!(preview.highlighted_origin_rows.contains(&3));
    assert!(world.run_is_enabled("Column Count"));
    assert!(world.run_is_enabled("Column Spacing"));
}

#[then("OK is enabled without a Row direction")]
fn ok_enabled_without_row(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("OK"));
}

#[then("the dialog closes and the command status returns to Ready")]
#[then("the editor closes and the command status returns to Ready")]
fn dialog_closes_and_ready(world: &mut ApplicationWorld) {
    assert!(active_dialog_title().is_none(), "expected dialog closed");
    let _ = find_run_in_window(world, "##status-bar", "Ready");
}

#[then("a component pattern node appears in the assembly browser")]
fn pattern_node_appears(world: &mut ApplicationWorld) {
    let _ = find_run_in_window(world, "Model", PATTERN_NAME);
}

#[when("the user expands the pattern and its first two elements")]
fn expand_pattern_and_first_two_elements(world: &mut ApplicationWorld) {
    expand_browser_node(world, PATTERN_NAME);
    expand_browser_node(world, "Element:1");
    expand_browser_node(world, "Element:2");
}

#[then("the first element contains the seed occurrence")]
fn first_element_contains_seed(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let pattern = browser
        .component_patterns
        .first()
        .expect("expected component pattern");
    let el1 = pattern.elements.first().expect("expected Element:1");
    assert_eq!(
        el1.occurrence.as_ref().map(|o| o.name.as_str()),
        Some("LayoutComponent:2")
    );
    let _ = find_run_in_window(world, "Model", "LayoutComponent:2");
}

#[then("the second element contains a newly numbered occurrence of the same component")]
fn second_element_contains_new_occurrence(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let pattern = browser
        .component_patterns
        .first()
        .expect("expected component pattern");
    let el2 = pattern.elements.get(1).expect("expected Element:2");
    let occ = el2.occurrence.as_ref().expect("expected occurrence in el2");
    assert_eq!(occ.name, "LayoutComponent:3");
    assert!(
        occ.component.ends_with(&pattern.component),
        "expected {:?} to reference {:?}",
        occ.component,
        pattern.component
    );
    let _ = find_run_in_window(world, "Model", "LayoutComponent:3");
}

#[given(
    "the user patterns LayoutComponent:2 in one rectangular direction along assembly X with 2 columns at 2 mm spacing and expands the pattern"
)]
fn setup_rect_2col_expanded(world: &mut ApplicationWorld) {
    create_rect_pattern(world, 2, None, true);
}

#[given(
    "a disposable native assembly has a one-direction component pattern with two elements and 2 mm column spacing"
)]
fn verify_rect_2col(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let p = browser
        .component_patterns
        .first()
        .expect("expected pattern");
    assert_eq!(p.elements.len(), 2);
}

#[given("its pattern node is expanded in the browser")]
fn verify_pattern_expanded(world: &mut ApplicationWorld) {
    let _ = find_run_in_window(world, "Model", "Element:1");
    let _ = find_run_in_window(world, "Model", "Element:2");
}

#[when("the user double-clicks the pattern node")]
#[when("the user double-clicks the pattern in the browser")]
#[when("the user double-clicks the pattern node in the browser")]
fn double_click_pattern_node(world: &mut ApplicationWorld) {
    double_click_browser_row(world, PATTERN_NAME);
    assert!(
        diagnostics::window_geometry(EDIT_TITLE).is_some(),
        "expected {EDIT_TITLE} to open"
    );
}

#[then("Edit Component Pattern opens with the selected axis highlighted")]
fn edit_pattern_opens_axis_highlighted(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_TITLE).is_some());
    let preview = world
        .state()
        .assembly_pattern_preview
        .expect("expected preview");
    assert!(preview.highlighted_origin_rows.contains(&3));
}

#[then("the unused Row count is 1")]
fn unused_row_count_is_1(world: &mut ApplicationWorld) {
    let texts: Vec<String> = dialog_runs(world)
        .into_iter()
        .map(|r| r.text.clone())
        .collect();
    assert!(texts.iter().any(|t| t.trim() == "1"), "got {texts:?}");
}

#[when("the user changes the Column count to 3 and chooses OK")]
fn change_column_count_to_3_and_ok(world: &mut ApplicationWorld) {
    replace_dialog_input(world, "Column Count", "3");
    click_dialog_control(world, "OK");
}

#[then("the expanded pattern has a third element")]
fn expanded_pattern_has_third_element(world: &mut ApplicationWorld) {
    let _ = find_run_in_window(world, "Model", "Element:3");
}

#[when("selects LayoutComponent:2 in the browser")]
fn select_layout2_continuation(world: &mut ApplicationWorld) {
    click_browser_row(world, "LayoutComponent:2");
}

#[when("chooses the circular pattern mode")]
fn choose_circular_mode(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Circular");
}

#[then("Placement and Orientation controls are displayed")]
fn placement_and_orientation_displayed(world: &mut ApplicationWorld) {
    for label in [
        "Placement",
        "Axis",
        "Count",
        "Angle",
        "Incremental",
        "Fitted",
        "Orientation",
        "Rotational",
        "Fixed",
        "Radius Point",
    ] {
        let _ = find_run_in_window(world, CREATE_TITLE, label);
    }
}

#[then("the displayed count is 4 and the angle is 90 degrees")]
fn displayed_count_4_angle_90(world: &mut ApplicationWorld) {
    let texts: Vec<String> = dialog_runs(world)
        .into_iter()
        .map(|r| r.text.clone())
        .collect();
    assert!(texts.iter().any(|t| t.trim() == "4"), "got {texts:?}");
    assert!(texts.iter().any(|t| norm(t) == "90deg"), "got {texts:?}");
}

#[then("Incremental positioning is selected and OK is disabled")]
fn incremental_selected_ok_disabled(world: &mut ApplicationWorld) {
    assert!(world.checked("Incremental"));
    assert!(!world.run_is_enabled("OK"));
}

#[when("the user activates the placement axis selector")]
fn activate_placement_axis(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Axis");
}

#[when("selects the assembly Z origin axis in the browser")]
fn select_z_origin_axis(world: &mut ApplicationWorld) {
    click_browser_row(world, "Z Axis");
}

#[then("the axis is highlighted and a circular direction arrow appears in the viewport")]
fn z_axis_highlighted_and_arrow(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .assembly_pattern_preview
        .expect("expected active preview");
    assert!(preview.highlighted_origin_rows.contains(&5));
    let arrow = preview
        .circular_arrow
        .expect("expected circular direction arrow");
    assert!(!arrow.reversed);
}

#[then("the count, angle, and OK controls are enabled")]
fn count_angle_ok_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Count"));
    assert!(world.run_is_enabled("Angle"));
    assert!(world.run_is_enabled("OK"));
}

#[given(
    "the user opens Pattern, selects LayoutComponent:2, chooses circular mode, selects the assembly Z origin axis, and sets count 4 and angle 90 degrees"
)]
fn setup_circular_configured(world: &mut ApplicationWorld) {
    open_pattern_dialog(world);
    click_browser_row(world, "LayoutComponent:2");
    click_dialog_control(world, "Circular");
    click_dialog_control(world, "Axis");
    click_browser_row(world, "Z Axis");
}

#[given(
    "a circular component pattern is being configured with one occurrence and an assembly origin axis"
)]
fn verify_circular_configuring(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(CREATE_TITLE).is_some());
    let preview = world
        .state()
        .assembly_pattern_preview
        .expect("expected preview");
    assert!(preview.circular_arrow.is_some());
}

#[given("its count is 4 and its angle is 90 degrees")]
fn verify_circular_4_90(world: &mut ApplicationWorld) {
    displayed_count_4_angle_90(world);
}

#[when("the user selects Fitted positioning")]
fn select_fitted_positioning(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Fitted");
}

#[then("Fitted is selected and the displayed count and angle remain unchanged")]
fn fitted_selected_values_unchanged(world: &mut ApplicationWorld) {
    assert!(world.checked("Fitted"));
    displayed_count_4_angle_90(world);
}

#[then("the dialog closes and a component pattern node appears in the assembly browser")]
fn dialog_closes_and_pattern_node_appears(world: &mut ApplicationWorld) {
    assert!(active_dialog_title().is_none());
    let _ = find_run_in_window(world, "Model", PATTERN_NAME);
}

#[when("the user expands the pattern node")]
#[when("expands the pattern node in the browser")]
fn expand_pattern_node_step(world: &mut ApplicationWorld) {
    expand_browser_node(world, PATTERN_NAME);
}

#[then("four numbered elements are displayed beneath it")]
fn four_elements_displayed(world: &mut ApplicationWorld) {
    for idx in 1..=4 {
        let _ = find_run_in_window(world, "Model", &format!("Element:{idx}"));
    }
}

#[then("the seed occurrence is no longer shown as a separate root occurrence")]
fn seed_not_separate_root(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser
            .occurrences
            .iter()
            .all(|o| o.name != "LayoutComponent:2"),
        "expected LayoutComponent:2 grouped under pattern, not root: {:?}",
        browser.occurrences
    );
    let _ = runs_in_window(world, "Model");
}

pub(super) fn create_fitted_circular(world: &mut ApplicationWorld) {
    create_fitted_circular_pattern(world);
}
