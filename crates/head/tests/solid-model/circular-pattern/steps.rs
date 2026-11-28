// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Pattern Circular Pattern scenarios (01..09, #3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiCircularPatternAxisRef, GuiCircularPatternComputeMethod, GuiCircularPatternInclusion,
    GuiCircularPatternOrientation, GuiCircularPatternOriginAxis, GuiCircularPatternPointRef,
    GuiCircularPatternPreview, GuiCircularPatternSpacing,
};
use setup::{
    CP_WINDOW, FAILURE_WINDOW, accept_cp_and_wait, assert_cp_ready, click_browser_item,
    click_cp_control, click_model_point, create_four_occurrence_pattern, open_circular_ribbon,
    pan_clear_of_panel, reopen_circular_pattern1, replace_field_below_label,
    replace_irregular_angle, select_origin_row,
};

#[given(
    "the centered solid block has a saved 1 mm raised Emboss1 from the circular profile on the top face"
)]
fn verify_centered_emboss_seed(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Emboss1"),
        "expected Emboss1 in browser: {:?}",
        browser.features
    );
}

#[when("I open Circular Pattern and select Emboss1")]
fn open_cp_and_select_emboss1(world: &mut ApplicationWorld) {
    open_circular_ribbon(world);
    click_browser_item(world, "Emboss1");
}

#[then("the panel shows 1 Feature")]
fn panel_shows_1_feature(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(
        text.contains("1Feature"),
        "expected 1 Feature in Circular Pattern panel, saw {text}"
    );
}

#[when("I select the origin Y axis")]
fn select_origin_y_axis(world: &mut ApplicationWorld) {
    select_origin_row(world, "Y Axis");
}

#[then("the panel shows that axis, a circular preview appears, and OK is enabled")]
fn panel_shows_axis_preview_and_ok(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(
        text.contains("YAxis"),
        "expected Y Axis in Circular Pattern panel, saw {text}"
    );
    assert_cp_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        !world.app().window.scene_triangles.is_empty(),
        "expected circular preview triangles"
    );
}

#[given(
    "Circular Pattern is open with Emboss1 selected around the origin Y axis and a 360 degree distribution"
)]
fn cp_open_with_emboss1_y_360(world: &mut ApplicationWorld) {
    open_circular_ribbon(world);
    click_browser_item(world, "Emboss1");
    select_origin_row(world, "Y Axis");
    assert_cp_ready(world);
}

#[when("I enter a count of 4 and press Enter")]
fn enter_count_4_and_press_enter(world: &mut ApplicationWorld) {
    replace_field_below_label(world, "Count", "4", true);
    world.pump(Vec::new());
    if super::super::diagnostics::window_geometry(CP_WINDOW).is_some() {
        accept_cp_and_wait(world);
    }
}

#[then("Circular Pattern1 appears in the browser")]
fn circular_pattern1_appears(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Circular Pattern1"),
        "expected Circular Pattern1 in browser: {:?}",
        browser.features
    );
    world.expect_text("CircularPattern1");
}

#[then("a new raised circular occurrence is visible on an adjacent face")]
fn new_raised_occurrence_visible_on_adjacent_face(world: &mut ApplicationWorld) {
    let max_x = world
        .app()
        .window
        .scene_triangles
        .iter()
        .flat_map(|t| t.positions)
        .map(|p| p[0])
        .fold(f32::NEG_INFINITY, f32::max);
    assert!(
        max_x > 2.05,
        "expected raised circular occurrence extending beyond X=2.0 cm face, saw max_x={max_x}"
    );
}

#[given("I open Circular Pattern properties")]
fn given_open_cp_properties(world: &mut ApplicationWorld) {
    open_circular_ribbon(world);
}

#[when("I select the second Orientation option")]
fn select_second_orientation_option(world: &mut ApplicationWorld) {
    click_cp_control(world, "Fixed");
}

#[then("a Base Point selector appears")]
fn base_point_selector_appears(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(
        text.contains("BasePoint"),
        "expected Base Point selector, saw {text}"
    );
}

#[when("I add an irregular angle")]
fn add_irregular_angle(world: &mut ApplicationWorld) {
    click_cp_control(world, "+ Add Irregular Angle");
}

#[then("a row appears with Select Members and an angle field")]
fn irregular_row_appears_with_select_members(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(
        text.contains("SelectMembers"),
        "expected Select Members row, saw {text}"
    );
}

#[given(
    "the user creates Circular Pattern1 from Emboss1 around the Y axis with four occurrences over 360 degrees"
)]
fn given_create_cp1_four_360(world: &mut ApplicationWorld) {
    create_four_occurrence_pattern(world);
}

#[given("Circular Pattern1 is open for editing")]
#[given("Circular Pattern1 is open for editing with the first Orientation option selected")]
#[given("Circular Pattern1 is open for editing with no Extents boundary")]
fn given_cp1_open_for_editing(world: &mut ApplicationWorld) {
    reopen_circular_pattern1(world);
}

#[when("I add an Irregular Angle row and select a preview occurrence")]
fn add_irregular_row_and_select_preview(world: &mut ApplicationWorld) {
    click_cp_control(world, "+ Add Irregular Angle");
    pan_clear_of_panel(world);
    // Occurrence 1 (90 deg around Y from (0, -1.25, 2.0)) lies at (2.0, -1.25, 0.0).
    click_model_point(world, [2.0, -1.25, 0.0]);
}

#[then("the row shows 1 Member and 90 degrees")]
fn row_shows_1_member_and_90(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(text.contains("1Member"), "expected 1 Member, saw {text}");
    let preview = world
        .state()
        .circular_pattern_preview
        .expect("expected preview");
    let first = preview
        .request
        .irregular_members
        .first()
        .expect("expected irregular member");
    assert!((first.angle_radians.to_degrees() - 90.0).abs() < 1e-3);
}

#[when("I replace the angle with 60 degrees")]
fn replace_irregular_angle_60(world: &mut ApplicationWorld) {
    replace_irregular_angle(world, "60");
}

#[then("the selected occurrence moves in the preview")]
fn selected_occurrence_moves_in_preview(world: &mut ApplicationWorld) {
    assert_cp_ready(world);
    let preview = world.state().circular_pattern_preview.unwrap();
    let first = preview
        .request
        .irregular_members
        .first()
        .expect("expected irregular member");
    assert!((first.angle_radians.to_degrees() - 60.0).abs() < 1e-3);
}

#[when("I accept and reopen the pattern")]
fn accept_and_reopen_pattern(world: &mut ApplicationWorld) {
    accept_cp_and_wait(world);
    reopen_circular_pattern1(world);
}

#[then("the irregular row shows 1 Member and 60 degrees")]
fn irregular_row_shows_1_member_60(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(text.contains("1Member"), "expected 1 Member, saw {text}");
    let preview = world.state().circular_pattern_preview.unwrap();
    let first = preview
        .request
        .irregular_members
        .first()
        .expect("expected retained irregular member");
    assert!((first.angle_radians.to_degrees() - 60.0).abs() < 1e-3);
}

#[given(
    "the user edits Circular Pattern1 to add an irregular member at 60 degrees and accepts the edit"
)]
#[given("the user edits the pattern to add one irregular member at 60 degrees and accepts")]
fn given_edit_add_irregular_60(world: &mut ApplicationWorld) {
    reopen_circular_pattern1(world);
    add_irregular_row_and_select_preview(world);
    replace_irregular_angle(world, "60");
    assert_cp_ready(world);
    accept_cp_and_wait(world);
}

#[when("I choose the first Distribution option and enter 45 for Angle")]
fn choose_first_distribution_and_45(world: &mut ApplicationWorld) {
    click_cp_control(world, "Incremental");
    replace_field_below_label(world, "Angle", "45", false);
}

#[then("the first Distribution option and 45 degrees are displayed")]
fn first_distribution_and_45_displayed(world: &mut ApplicationWorld) {
    let preview = world.state().circular_pattern_preview.unwrap();
    assert_eq!(preview.request.spacing, GuiCircularPatternSpacing::Between);
    assert!((preview.request.angle_degrees - 45.0).abs() < 1e-3);
}

#[then("the irregular member is still displayed at 60 degrees")]
fn irregular_member_still_60(world: &mut ApplicationWorld) {
    irregular_row_shows_1_member_60(world);
}

#[when("I expand Extents")]
fn expand_extents(world: &mut ApplicationWorld) {
    click_cp_control(world, "> Extents");
}

#[then("Boundary, Offset and Inclusion controls are shown")]
fn extents_controls_shown(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    for expected in ["Boundary", "Offset", "Inclusion"] {
        assert!(
            text.contains(expected),
            "expected {expected} in Extents, saw {text}"
        );
    }
}

#[when("I enter 0 for Count")]
fn enter_0_for_count(world: &mut ApplicationWorld) {
    replace_field_below_label(world, "Count", "0", false);
}

#[when("I replace 0 with 1")]
fn replace_0_with_1(world: &mut ApplicationWorld) {
    replace_field_below_label(world, "Count", "1", false);
}

#[given(
    "the user edits the pattern to select the first Distribution option and a 45-degree angle and accepts"
)]
fn given_edit_dist_45(world: &mut ApplicationWorld) {
    reopen_circular_pattern1(world);
    choose_first_distribution_and_45(world);
    assert_cp_ready(world);
    accept_cp_and_wait(world);
}

#[given("Circular Pattern1 has count 4 and Creation Method Identical and is open for editing")]
fn given_cp1_count4_identical_open(world: &mut ApplicationWorld) {
    reopen_circular_pattern1(world);
    let preview = world.state().circular_pattern_preview.unwrap();
    assert_eq!(preview.request.count, 4);
    assert_eq!(
        preview.request.compute_method,
        GuiCircularPatternComputeMethod::Identical
    );
}

#[when("I open Creation Method")]
fn open_creation_method(world: &mut ApplicationWorld) {
    click_cp_control(world, "Identical");
}

#[then("the menu shows Optimized, Identical and Adjust")]
fn creation_method_menu_shows_three(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.text());
    for expected in ["Optimized", "Identical", "Adjust"] {
        assert!(
            text.contains(expected),
            "expected {expected} in Creation Method menu, saw {text}"
        );
    }
}

#[when("I choose Optimized and click OK")]
fn choose_optimized_and_click_ok(world: &mut ApplicationWorld) {
    let opt = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|r| r.text == "Optimized")
        .expect("expected Optimized menu item")
        .center();
    world.click(super::super::diagnostics::pointer_pixels(opt));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let preview = world.state().circular_pattern_preview.unwrap();
    assert!(
        matches!(preview.result, GuiCircularPatternPreview::Failed(_)),
        "expected Failed preview for Optimized, got {preview:?}"
    );
    click_cp_control(world, "OK");
}

#[then("the MCAD Software reports Edit circular pattern failed")]
fn reports_edit_circular_pattern_failed(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FAILURE_WINDOW).is_some(),
        "expected Edit circular pattern failed modal, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(FAILURE_WINDOW));
    assert!(
        text.contains("Editcircularpatternfailed"),
        "expected Edit circular pattern failed message, saw {text}"
    );
}

#[then("the model view returns")]
fn model_view_returns(_world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FAILURE_WINDOW).is_none(),
        "expected failure modal closed"
    );
    assert!(
        super::super::diagnostics::window_geometry(CP_WINDOW).is_none(),
        "expected Circular Pattern panel closed"
    );
}

#[when("I select Center Point under Origin")]
#[when("I select the origin Center Point")]
fn select_origin_center_point(world: &mut ApplicationWorld) {
    select_origin_row(world, "Center Point");
}

#[then("Base Point shows 1 Point")]
fn base_point_shows_1_point(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(text.contains("1Point"), "expected 1 Point, saw {text}");
}

#[then("the second Orientation option and 1 Point are displayed")]
fn second_orientation_and_1_point_displayed(world: &mut ApplicationWorld) {
    let preview = world.state().circular_pattern_preview.unwrap();
    assert_eq!(
        preview.request.orientation,
        GuiCircularPatternOrientation::Fixed
    );
    assert_eq!(
        preview.request.base_point,
        Some(GuiCircularPatternPointRef::OriginCenter)
    );
    base_point_shows_1_point(world);
}

#[when("I activate Boundary and select the top planar face")]
fn activate_boundary_and_select_top_face(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    if !text.contains("Boundary") {
        click_cp_control(world, "> Extents");
    }
    click_cp_control(world, "Select Boundary");
    pan_clear_of_panel(world);
    // Top planar face of centered block sits at Y = 0.0 cm, X,Z in [-2, 2].
    click_model_point(world, [0.0, 0.0, 0.0]);
}

#[then("Boundary shows 1 Boundary and Offset and Inclusion are available")]
fn boundary_shows_1_boundary(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    for expected in ["1Boundary", "Offset", "Inclusion"] {
        assert!(
            text.contains(expected),
            "expected {expected} after boundary pick, saw {text}"
        );
    }
}

#[when("I enter 2 for Offset and select the third Inclusion option")]
fn enter_2_offset_and_third_inclusion(world: &mut ApplicationWorld) {
    replace_field_below_label(world, "Offset", "2", false);
    click_cp_control(world, "Base Point");
}

#[then("an Occurrence Base selector appears and OK is disabled")]
fn occurrence_base_appears_and_ok_disabled(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(
        text.contains("OccurrenceBase"),
        "expected Occurrence Base selector, saw {text}"
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled until Occurrence Base is picked"
    );
}

#[then("Occurrence Base shows 1 Point and OK is enabled")]
fn occurrence_base_shows_1_point_and_ok_enabled(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(text.contains("1Point"), "expected 1 Point, saw {text}");
    assert_cp_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

#[then(
    "the boundary, 2 mm offset, third Inclusion option and occurrence base point remain displayed"
)]
fn extents_settings_remain_displayed(world: &mut ApplicationWorld) {
    let preview = world.state().circular_pattern_preview.unwrap();
    assert!(preview.request.boundary_face.is_some());
    assert!((preview.request.offset_mm - 2.0).abs() < 1e-3);
    assert_eq!(
        preview.request.inclusion,
        GuiCircularPatternInclusion::BasePoint
    );
    assert_eq!(
        preview.request.occurrence_base,
        Some(GuiCircularPatternPointRef::OriginCenter)
    );
    assert_eq!(
        preview.request.axis_ref,
        Some(GuiCircularPatternAxisRef::Origin(
            GuiCircularPatternOriginAxis::Y
        ))
    );
    let text = super::super::world::squeezed(&world.window_text(CP_WINDOW));
    assert!(
        text.contains("1Boundary"),
        "expected 1 Boundary, saw {text}"
    );
    assert!(text.contains("1Point"), "expected 1 Point, saw {text}");
}
