// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 5-9 step bindings for `assembly/assembly-component-pattern`.
use super::super::*;
use super::setup::{
    EDIT_TITLE, PATTERN_NAME, active_dialog_title, click_browser_row, click_dialog_control,
    click_popup_item, create_rect_pattern, dialog_runs, double_click_browser_row,
    find_run_in_window, norm, popup_runs, replace_dialog_input, right_click_browser_row,
};
use cucumber::{given, then, when};

#[given(
    "the user patterns LayoutComponent:2 in one rectangular direction along assembly X with 3 columns at 2 mm spacing"
)]
fn setup_rect_3col(world: &mut ApplicationWorld) {
    create_rect_pattern(world, 3, None, false);
}

#[given(
    "a disposable native assembly has a rectangular component pattern with three columns along its X origin axis"
)]
fn verify_rect_3col(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let p = browser
        .component_patterns
        .first()
        .expect("expected pattern");
    assert_eq!(p.column_count, 3);
}

#[given("the pattern has no row direction")]
fn verify_no_row_direction(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let p = browser
        .component_patterns
        .first()
        .expect("expected pattern");
    assert!(p.row_axis.is_none());
}

#[then("the Row count is 1 and its count and spacing controls are disabled")]
fn row_count_1_and_disabled(world: &mut ApplicationWorld) {
    let texts: Vec<String> = dialog_runs(world)
        .into_iter()
        .map(|r| r.text.clone())
        .collect();
    assert!(texts.iter().any(|t| t.trim() == "1"), "got {texts:?}");
    assert!(!world.run_is_enabled("Row Count"));
    assert!(!world.run_is_enabled("Row Spacing"));
}

#[when("the user activates the Row direction selector")]
fn activate_row_direction(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Row Direction");
}

#[when("selects the assembly Y origin axis in the browser")]
fn select_y_origin_axis(world: &mut ApplicationWorld) {
    click_browser_row(world, "Y Axis");
}

#[then("both origin axes are highlighted in the browser and viewport")]
fn both_axes_highlighted(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .assembly_pattern_preview
        .expect("expected active preview");
    assert!(preview.highlighted_origin_rows.contains(&3));
    assert!(preview.highlighted_origin_rows.contains(&4));
    let x_run = find_run_in_window(world, "Model", "X Axis").clone();
    let y_run = find_run_in_window(world, "Model", "Y Axis").clone();
    let z_run = find_run_in_window(world, "Model", "Z Axis").clone();
    let sample = |run: &diagnostics::RenderedRun| {
        let [px, py] = diagnostics::pointer_pixels([run.maximum[0] + 8.0, run.center()[1]]);
        [px.max(0) as usize, py.max(0) as usize]
    };
    let bg_x = world.pixel_at(sample(&x_run));
    let bg_y = world.pixel_at(sample(&y_run));
    let bg_z = world.pixel_at(sample(&z_run));
    assert_ne!(
        bg_x, bg_z,
        "expected X Axis highlighted unlike unselected Z Axis"
    );
    assert_ne!(
        bg_y, bg_z,
        "expected Y Axis highlighted unlike unselected Z Axis"
    );
}

#[then("the Row count and spacing controls are enabled")]
fn row_controls_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Row Count"));
    assert!(world.run_is_enabled("Row Spacing"));
}

#[when("the user sets the Row count to 2 and chooses OK")]
fn set_row_count_2_and_ok(world: &mut ApplicationWorld) {
    replace_dialog_input(world, "Row Count", "2");
    click_dialog_control(world, "OK");
}

#[then("the pattern contains six numbered elements")]
fn pattern_contains_six_elements(world: &mut ApplicationWorld) {
    for idx in 1..=6 {
        let _ = find_run_in_window(world, "Model", &format!("Element:{idx}"));
    }
}

#[given(
    "the user creates a fitted circular pattern of LayoutComponent:2 around assembly Z with count 4 and angle 90 degrees"
)]
fn setup_fitted_circular_pattern(world: &mut ApplicationWorld) {
    super::create_fitted_circular(world);
}

#[given(
    "a disposable native assembly has a fitted circular component pattern with four elements and a 90 degree angle"
)]
#[given(
    "a disposable native assembly has a fitted circular component pattern around its Z origin axis"
)]
fn verify_fitted_circular(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let p = browser
        .component_patterns
        .first()
        .expect("expected pattern");
    assert_eq!(p.elements.len(), 4);
}

#[then("the circular editor displays Fitted, count 4, and 90 degrees")]
#[then("Fitted, count 4, and 90 degrees are retained")]
fn circular_editor_fitted_4_90(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(EDIT_TITLE).is_some());
    assert!(world.checked("Fitted"));
    let texts: Vec<String> = dialog_runs(world)
        .into_iter()
        .map(|r| r.text.clone())
        .collect();
    assert!(texts.iter().any(|t| t.trim() == "4"), "got {texts:?}");
    assert!(texts.iter().any(|t| norm(t) == "90deg"), "got {texts:?}");
}

#[then("the selected axis and circular direction arrow are shown in the viewport")]
fn selected_axis_and_arrow_shown(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .assembly_pattern_preview
        .expect("expected preview");
    assert!(preview.highlighted_origin_rows.contains(&5));
    let arrow = preview.circular_arrow.expect("expected circular arrow");
    assert!(!arrow.reversed);
}

#[when("the user chooses the placement direction reversal control")]
fn choose_direction_reversal(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Flip Direction");
}

#[then("the circular direction arrow points in the opposite direction")]
fn arrow_points_opposite(world: &mut ApplicationWorld) {
    let arrow = world
        .state()
        .assembly_pattern_preview
        .and_then(|p| p.circular_arrow)
        .expect("expected circular arrow");
    assert!(arrow.reversed, "expected arrow direction reversed");
}

#[when("the user chooses Cancel and reopens the pattern editor")]
fn cancel_and_reopen_editor(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Cancel");
    assert!(active_dialog_title().is_none());
    double_click_browser_row(world, PATTERN_NAME);
    assert!(diagnostics::window_geometry(EDIT_TITLE).is_some());
}

#[then("the original arrow direction is restored")]
fn original_arrow_restored(world: &mut ApplicationWorld) {
    let arrow = world
        .state()
        .assembly_pattern_preview
        .and_then(|p| p.circular_arrow)
        .expect("expected circular arrow");
    assert!(
        !arrow.reversed,
        "expected original arrow direction restored"
    );
}

#[then("the first Orientation mode is selected and the orientation point selector is disabled")]
fn first_orientation_selected_radius_disabled(world: &mut ApplicationWorld) {
    assert!(world.checked("Rotational"));
    assert!(!world.run_is_enabled("Radius Point"));
}

#[when("the user selects the second Orientation mode")]
fn select_second_orientation(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Fixed");
}

#[then("the orientation point selector becomes enabled")]
fn orientation_point_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Radius Point"));
}

#[when("the user activates the orientation point selector")]
fn activate_orientation_point(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Radius Point");
}

#[then("the status bar prompts the user to define a radius point")]
fn status_bar_define_radius_point(world: &mut ApplicationWorld) {
    let _ = find_run_in_window(world, "##status-bar", "Define Radius Point");
}

#[then("the placement controls are disabled while the pick is active")]
fn placement_controls_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Axis"));
    assert!(!world.run_is_enabled("Count"));
    assert!(!world.run_is_enabled("Angle"));
}

#[when("the user selects the assembly origin Center Point in the browser")]
fn select_origin_center_point(world: &mut ApplicationWorld) {
    click_browser_row(world, "Center Point");
}

#[then("the placement controls become enabled again")]
fn placement_controls_enabled_again(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Axis"));
    assert!(world.run_is_enabled("Count"));
    assert!(world.run_is_enabled("Angle"));
}

#[then("the editor closes")]
fn editor_closes(_world: &mut ApplicationWorld) {
    assert!(active_dialog_title().is_none(), "expected editor closed");
}

#[given(
    "the user creates a rectangular pattern of LayoutComponent:2 with 3 columns along assembly X and 2 rows along assembly Y, then expands it"
)]
fn setup_rect_3x2_expanded(world: &mut ApplicationWorld) {
    create_rect_pattern(world, 3, Some(2), true);
}

#[given("a disposable native assembly has an expanded component pattern with six elements")]
fn verify_expanded_six_elements(world: &mut ApplicationWorld) {
    pattern_contains_six_elements(world);
}

#[when("the user opens the context menu of the second element")]
#[when("the user opens the second element context menu again")]
fn open_second_element_menu(world: &mut ApplicationWorld) {
    right_click_browser_row(world, "Element:2");
}

#[then("the menu includes Suppress and Independent")]
fn menu_includes_suppress_and_independent(world: &mut ApplicationWorld) {
    let items: Vec<&str> = popup_runs(world)
        .into_iter()
        .map(|r| r.text.as_str())
        .collect();
    assert!(items.contains(&"Suppress"), "got {items:?}");
    assert!(items.contains(&"Independent"), "got {items:?}");
}

#[when("the user chooses Suppress")]
#[when("the user chooses the checked Suppress command")]
fn choose_suppress_menu_item(world: &mut ApplicationWorld) {
    click_popup_item(world, "Suppress");
}

#[then("the second element appears dimmed in the browser")]
fn second_element_dimmed(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let el2 = browser.component_patterns[0]
        .elements
        .get(1)
        .expect("expected Element:2");
    assert!(el2.suppressed, "expected Element:2 suppressed");
    let el1_run = find_run_in_window(world, "Model", "Element:1");
    let el2_run = find_run_in_window(world, "Model", "Element:2");
    assert_ne!(el1_run.color, el2_run.color, "expected Element:2 dimmed");
}

#[then("all six element rows remain listed")]
fn all_six_elements_listed(world: &mut ApplicationWorld) {
    pattern_contains_six_elements(world);
}

#[then("Suppress is checked and Independent is absent")]
fn suppress_checked_independent_absent(world: &mut ApplicationWorld) {
    assert!(world.checked("Suppress"));
    let items: Vec<&str> = popup_runs(world)
        .into_iter()
        .map(|r| r.text.as_str())
        .collect();
    assert!(
        !items.contains(&"Independent"),
        "expected Independent absent: {items:?}"
    );
}

#[then("the second element returns to its normal browser appearance")]
fn second_element_normal(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let el2 = browser.component_patterns[0]
        .elements
        .get(1)
        .expect("expected Element:2");
    assert!(!el2.suppressed, "expected Element:2 unsuppressed");
    let el1_run = find_run_in_window(world, "Model", "Element:1");
    let el2_run = find_run_in_window(world, "Model", "Element:2");
    assert_eq!(
        el1_run.color, el2_run.color,
        "expected normal color restored"
    );
}

#[given(
    "the user creates a rectangular pattern of LayoutComponent:2 with 2 columns along assembly X and expands it"
)]
fn setup_rect_2col_for_independent(world: &mut ApplicationWorld) {
    create_rect_pattern(world, 2, None, true);
}

#[given("a disposable native assembly has an expanded component pattern with multiple elements")]
fn verify_expanded_multiple_elements(world: &mut ApplicationWorld) {
    let _ = find_run_in_window(world, "Model", "Element:1");
    let _ = find_run_in_window(world, "Model", "Element:2");
}

#[given("the second element is not suppressed")]
fn verify_second_not_suppressed(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let el2 = browser.component_patterns[0]
        .elements
        .get(1)
        .expect("expected Element:2");
    assert!(!el2.suppressed);
}

#[when("the user opens the second element context menu and chooses Independent")]
fn open_second_menu_and_independent(world: &mut ApplicationWorld) {
    right_click_browser_row(world, "Element:2");
    click_popup_item(world, "Independent");
}

#[then("a separately numbered occurrence appears at the assembly browser root")]
fn independent_occurrence_at_root(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser
            .occurrences
            .iter()
            .any(|o| o.name == "LayoutComponent:3"),
        "expected LayoutComponent:3 at root: {:?}",
        browser.occurrences
    );
    let _ = find_run_in_window(world, "Model", "LayoutComponent:3");
}

#[then("the second element row remains under the pattern without an expansion control")]
fn second_element_without_expansion(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let el2 = browser.component_patterns[0]
        .elements
        .get(1)
        .expect("expected Element:2");
    assert!(el2.independent);
    assert!(el2.occurrence.is_none());
    let _ = find_run_in_window(world, "Model", "Element:2");
}

#[then("Independent is checked and Suppress is disabled")]
fn independent_checked_suppress_disabled(world: &mut ApplicationWorld) {
    assert!(world.checked("Independent"));
    assert!(!world.run_is_enabled("Suppress"));
}
