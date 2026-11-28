// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Pattern Sketch Driven Pattern scenarios (01..08, #3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchDrivenPatternComputeMethod, GuiSketchDrivenPatternOrientation,
    GuiSketchDrivenPatternPreview,
};
use setup::{
    FAILURE_WINDOW, SDP_WINDOW, accept_sdp_and_wait, assert_sdp_compute_method,
    assert_sdp_orientation, assert_sdp_ready, cancel_sdp_modal_or_panel, click_browser_item,
    click_planar_side_face, click_sdp_clear_on_row, click_sdp_control, click_top_corner_vertex,
    create_initial_pattern_first_orientation,
    edit_with_second_orientation_side_face_and_corner_base, open_sdp_ribbon,
    raised_top_triangle_count, reopen_sdp1,
};

pub(in super::super) fn accept_sdp_from_shared(world: &mut ApplicationWorld) {
    accept_sdp_and_wait(world);
}

pub(in super::super) fn cancel_sdp_from_shared(world: &mut ApplicationWorld) {
    cancel_sdp_modal_or_panel(world);
}

#[given("its completed sketch contains two points on a plane coincident with the top face")]
fn completed_sketch_contains_two_points(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let auto = browser
        .sketch_driven_pattern_auto_points
        .expect("expected completed two-point sketch");
    assert_eq!(
        auto.points.len(),
        2,
        "expected exactly 2 sketch points, saw {:?}",
        auto.points
    );
}

#[when("the user opens Sketch Driven Pattern")]
fn user_opens_sketch_driven_pattern(world: &mut ApplicationWorld) {
    open_sdp_ribbon(world);
}

#[then("the Sketch Point selector displays 2 Points")]
fn sketch_point_selector_displays_2_points(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    assert!(
        text.contains("2Points"),
        "expected '2 Points' in Sketch Driven Pattern panel, saw {text}"
    );
}

#[then("OK is unavailable until a feature is selected")]
fn ok_unavailable_until_feature_selected(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before feature selection"
    );
}

#[given("the two-point sketch is selected in Sketch Driven Pattern")]
fn two_point_sketch_selected_in_sdp(world: &mut ApplicationWorld) {
    open_sdp_ribbon(world);
    sketch_point_selector_displays_2_points(world);
}

#[when("the user selects Emboss1")]
fn user_selects_emboss1(world: &mut ApplicationWorld) {
    click_browser_item(world, "Emboss1");
}

#[then("two additional occurrences are previewed at the sketch points")]
fn two_additional_occurrences_previewed(world: &mut ApplicationWorld) {
    assert_sdp_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        raised_top_triangle_count(world) > 40,
        "expected raised circular occurrence triangles in preview"
    );
}

#[when("the user accepts the first orientation")]
fn user_accepts_first_orientation(world: &mut ApplicationWorld) {
    assert_sdp_orientation(world, GuiSketchDrivenPatternOrientation::Identical);
    accept_sdp_and_wait(world);
}

#[then("Sketch Driven Pattern1 appears in the browser")]
fn sdp1_appears_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Sketch Driven Pattern1"),
        "expected Sketch Driven Pattern1 in browser: {:?}",
        browser.features
    );
    world.expect_text("Sketch Driven Pattern1");
}

#[then("two new raised circular occurrences are visible on the face")]
fn two_new_raised_occurrences_visible(world: &mut ApplicationWorld) {
    let raised: Vec<[f32; 3]> = world
        .app()
        .window
        .scene_triangles
        .iter()
        .flat_map(|t| t.positions)
        .filter(|p| p[2] > 2.05)
        .collect();
    // Seed at X=-2.0 cm, occurrences at X=-1.0 cm and X=-3.0 cm.
    assert!(
        raised.iter().any(|p| (p[0] + 1.0).abs() < 0.2),
        "expected raised circular occurrence near X=-1.0 cm"
    );
    assert!(
        raised.iter().any(|p| (p[0] + 3.0).abs() < 0.2),
        "expected raised circular occurrence near X=-3.0 cm"
    );
}

#[given("Sketch Driven Pattern is open with Emboss1 and both sketch points selected")]
fn sdp_open_with_emboss1_and_two_points(world: &mut ApplicationWorld) {
    open_sdp_ribbon(world);
    click_browser_item(world, "Emboss1");
    assert_sdp_ready(world);
}

#[when("the user chooses the second Orientation option")]
fn chooses_second_orientation_option(world: &mut ApplicationWorld) {
    click_sdp_control(world, "Reference Face");
}

#[then("a Reference Face selector appears and OK is unavailable without a reference face")]
fn reference_face_selector_appears_and_ok_unavailable(world: &mut ApplicationWorld) {
    assert_sdp_orientation(world, GuiSketchDrivenPatternOrientation::ReferenceFace);
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    assert!(
        text.contains("SelectReferenceFace"),
        "expected Reference Face selector, saw {text}"
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled without reference face"
    );
}

#[when("the user returns to the first orientation")]
fn returns_to_first_orientation(world: &mut ApplicationWorld) {
    click_sdp_control(world, "Identical");
}

#[then("the Reference Face selector disappears and the preview returns")]
fn reference_face_selector_disappears_and_preview_returns(world: &mut ApplicationWorld) {
    assert_sdp_orientation(world, GuiSketchDrivenPatternOrientation::Identical);
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    assert!(
        !text.contains("SelectReferenceFace"),
        "expected Reference Face selector hidden, saw {text}"
    );
    assert_sdp_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled again");
}

#[given(
    "the user creates Sketch Driven Pattern1 using Emboss1, the two sketch points and the first orientation"
)]
#[given(
    "the user creates Sketch Driven Pattern1 from Emboss1 and the two points using the first orientation"
)]
fn creates_sdp1_first_orientation(world: &mut ApplicationWorld) {
    create_initial_pattern_first_orientation(world);
}

#[when("the user edits it and selects the second orientation")]
fn edits_it_and_selects_second_orientation(world: &mut ApplicationWorld) {
    reopen_sdp1(world);
    click_sdp_control(world, "Reference Face");
}

#[when("the user selects the planar side face as the reference face")]
fn selects_planar_side_face_as_reference(world: &mut ApplicationWorld) {
    click_planar_side_face(world);
}

#[then("the selector shows 1 Face, a preview appears, and OK is enabled")]
fn selector_shows_1_face_preview_and_ok_enabled(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    assert!(
        text.contains("1Face"),
        "expected '1 Face' in panel, saw {text}"
    );
    assert_sdp_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

pub(crate) fn accept_and_reopen_sdp_if_open(world: &mut ApplicationWorld) -> bool {
    if super::super::diagnostics::window_geometry(SDP_WINDOW).is_none() {
        return false;
    }
    accept_sdp_and_wait(world);
    reopen_sdp1(world);
    true
}

#[then("the second orientation and 1 Face remain selected")]
fn second_orientation_and_1_face_remain(world: &mut ApplicationWorld) {
    assert_sdp_orientation(world, GuiSketchDrivenPatternOrientation::ReferenceFace);
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    assert!(
        text.contains("1Face"),
        "expected '1 Face' retained after reopen, saw {text}"
    );
}

#[given("Sketch Driven Pattern1 is open for editing with the two sketch points selected")]
fn sdp1_open_for_editing_with_two_points(world: &mut ApplicationWorld) {
    reopen_sdp1(world);
    sketch_point_selector_displays_2_points(world);
}

#[when("the user activates Base Point and selects the top corner vertex at (0, 0, 20) mm")]
fn activates_base_point_and_selects_corner(world: &mut ApplicationWorld) {
    click_sdp_control(world, "Select Base Point");
    click_top_corner_vertex(world);
}

#[then("Base Point shows 1 Point and the occurrence preview shifts")]
fn base_point_shows_1_point_and_preview_shifts(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    assert!(
        text.contains("1Point"),
        "expected '1 Point' for Base Point, saw {text}"
    );
    assert_sdp_ready(world);
    // Shifted occurrences move to (-2.2, -1.45) and (-2.7, -1.45) cm.
    let raised: Vec<[f32; 3]> = world
        .app()
        .window
        .scene_triangles
        .iter()
        .flat_map(|t| t.positions)
        .filter(|p| p[2] > 2.05)
        .collect();
    assert!(
        raised
            .iter()
            .any(|p| (p[0] + 2.7).abs() < 0.2 && (p[1] + 1.45).abs() < 0.2),
        "expected shifted occurrence near (-2.7, -1.45, >2.05)"
    );
}

#[then("the properties panel closes and the part display updates")]
fn properties_closes_and_part_display_updates(world: &mut ApplicationWorld) {
    assert!(super::super::diagnostics::window_geometry(SDP_WINDOW).is_none());
    assert!(!world.app().window.scene_triangles.is_empty());
}

#[given(
    "the user edits Sketch Driven Pattern1, selects the second orientation and a planar side reference face, chooses the top corner at (0, 0, 20) mm as Base Point and accepts"
)]
fn edits_sdp1_with_ref_face_and_corner_base(world: &mut ApplicationWorld) {
    edit_with_second_orientation_side_face_and_corner_base(world);
}

#[given("Sketch Driven Pattern1 is reopened for editing")]
fn sdp1_reopened_for_editing(world: &mut ApplicationWorld) {
    reopen_sdp1(world);
}

#[when("the user opens Creation Method")]
fn opens_creation_method(world: &mut ApplicationWorld) {
    click_sdp_control(world, "Creation Method: Identical");
}

#[then("Optimized, Identical, and Adjust are offered")]
fn optimized_identical_adjust_offered(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    for expected in ["Optimized", "Identical", "Adjust"] {
        assert!(
            text.contains(expected),
            "expected {expected} in Creation Method, saw {text}"
        );
    }
}

#[when("the user selects Optimized and accepts")]
fn selects_optimized_and_accepts(world: &mut ApplicationWorld) {
    click_sdp_control(world, "Optimized");
    let preview = world
        .state()
        .sketch_driven_pattern_preview
        .expect("expected sketch driven pattern preview");
    assert!(
        matches!(preview.result, GuiSketchDrivenPatternPreview::Failed(_)),
        "expected Optimized failure preview, got {preview:?}"
    );
    click_sdp_control(world, "OK");
    world.pump(Vec::new());
}

#[then("the MCAD Software reports problems executing the edit")]
fn reports_problems_executing_edit(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FAILURE_WINDOW).is_some(),
        "expected Edit Sketch Driven Pattern Failure modal, saw {}",
        world.text()
    );
}

#[then("the expanded warning reports that one or more feature occurrences failed to execute")]
fn expanded_warning_reports_occurrences_failed(world: &mut ApplicationWorld) {
    let part_label = world
        .state()
        .browser
        .map(|b| super::super::world::squeezed(&b.name))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "Part1".to_string());
    let root_center = world.run_in_window(FAILURE_WINDOW, &part_label).center();
    world.click(super::super::diagnostics::pointer_pixels(root_center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let feat_label = super::super::world::squeezed("Sketch Driven Pattern1");
    let feat_center = world.run_in_window(FAILURE_WINDOW, &feat_label).center();
    world.click(super::super::diagnostics::pointer_pixels(feat_center));
    for _ in 0..3 {
        world.pump(Vec::new());
    }
    let text = super::super::world::squeezed(&world.window_text(FAILURE_WINDOW));
    assert!(
        text.contains("Oneormorefeatureoccurrencesfailedtoexecute"),
        "expected occurrence failure message in modal, saw {text}"
    );
}

#[given("Sketch Driven Pattern1 is reopened for editing with Creation Method Identical")]
fn sdp1_reopened_with_identical(world: &mut ApplicationWorld) {
    reopen_sdp1(world);
    assert_sdp_compute_method(world, GuiSketchDrivenPatternComputeMethod::Identical);
}

#[when("the user chooses Adjust and clicks OK")]
fn chooses_adjust_and_clicks_ok(world: &mut ApplicationWorld) {
    click_sdp_control(world, "Creation Method: Identical");
    click_sdp_control(world, "Adjust");
    assert_sdp_ready(world);
    accept_sdp_and_wait(world);
}

pub(crate) fn reopen_sdp1_if_present(world: &mut ApplicationWorld) -> bool {
    let has_sdp = world.state().browser.as_ref().is_some_and(|browser| {
        browser
            .features
            .iter()
            .any(|f| f.name == "Sketch Driven Pattern1")
    });
    if !has_sdp {
        return false;
    }
    reopen_sdp1(world);
    true
}

#[then("Creation Method shows Adjust")]
fn creation_method_shows_adjust(world: &mut ApplicationWorld) {
    assert_sdp_compute_method(world, GuiSketchDrivenPatternComputeMethod::Adjust);
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    assert!(
        text.contains("CreationMethod:Adjust"),
        "expected Creation Method: Adjust, saw {text}"
    );
}

#[then("the two sketch points, base point and reference face remain displayed")]
fn points_base_and_ref_face_remain(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    for expected in ["2Points", "1Point", "1Face"] {
        assert!(
            text.contains(expected),
            "expected {expected} retained, saw {text}"
        );
    }
}

#[given(
    "Sketch Driven Pattern1 is reopened for editing with its two points, Emboss1, base point, reference face and the solid selected"
)]
fn sdp1_reopened_with_all_selections(world: &mut ApplicationWorld) {
    reopen_sdp1(world);
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    for expected in ["Emboss1", "2Points", "1Point", "1Face", "Solid1"] {
        assert!(
            text.contains(expected),
            "expected {expected} displayed on reopen, saw {text}"
        );
    }
}

#[when("the user clears the Sketch Point selection")]
fn clears_sketch_point_selection(world: &mut ApplicationWorld) {
    click_sdp_clear_on_row(world, "Sketch Point");
}

#[then("the Sketch Point selector is empty")]
fn sketch_point_selector_is_empty(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    assert!(
        text.contains("SelectSketchPoint"),
        "expected empty Sketch Point selector prompt, saw {text}"
    );
    assert!(
        !text.contains("2Points"),
        "expected 2 Points cleared, saw {text}"
    );
}

#[then("the feature, base point, reference face, and solid selections remain displayed")]
fn other_selections_remain_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(SDP_WINDOW));
    for expected in ["Emboss1", "1Point", "1Face", "Solid1"] {
        assert!(
            text.contains(expected),
            "expected {expected} still displayed after clearing Sketch Point, saw {text}"
        );
    }
}
