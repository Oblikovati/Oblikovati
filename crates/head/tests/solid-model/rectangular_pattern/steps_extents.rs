// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Rectangular Pattern scenarios (05..08, #3918).
use super::setup::{
    FAILED_MODAL, PATTERN_WINDOW, choose_combo_option, click_modal_button, click_model_point,
    click_pattern_control, collapse_section_if_open, double_click_pattern1,
    enter_irregular_distance, enter_labeled_field, preview_occurrence_count, select_origin_row,
};
use super::{super::super::*, set_direction_b_x_2_5mm};
use cucumber::{given, then, when};
use oblikovati_model::feature::rectangular_pattern::{
    PatternBoundaryInclusion, PatternPointRef, RectangularDistribution,
};

#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis and accepts"
)]
fn given_edit_pattern1_add_dir_b(world: &mut ApplicationWorld) {
    double_click_pattern1(world);
    set_direction_b_x_2_5mm(world);
    click_pattern_control(world, "OK");
    assert!(super::super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_none());
}

#[given("the two-direction pattern is reopened for editing")]
fn given_two_direction_reopened(world: &mut ApplicationWorld) {
    double_click_pattern1(world);
}

#[when("the user adds an irregular distance under Direction B and selects a preview occurrence")]
fn add_irregular_dir_b_select_occurrence(world: &mut ApplicationWorld) {
    click_pattern_control(world, "+ Irregular B");
    // Preview occurrence [0, 1] is at (-2.0 + 0.5, -1.25, 2.05) = (-1.5, -1.25, 2.05).
    click_model_point(world, [-1.5, -1.25, 2.05]);
}

#[then("the row shows 1 Member")]
fn irregular_row_shows_one_member(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert_eq!(preview.request.irregular[1].len(), 1);
    assert_eq!(preview.request.irregular[1][0].members.len(), 1);
    let text = super::super::super::world::squeezed(&world.window_text(PATTERN_WINDOW));
    assert!(
        text.contains("1Member"),
        "expected 1 Member in irregular row, saw {text}"
    );
}

#[when("the user enters 3 and accepts the edit")]
fn enter_3_and_accept_edit(world: &mut ApplicationWorld) {
    enter_irregular_distance(world, "3");
    assert!(preview_occurrence_count(world).is_some());
    click_pattern_control(world, "OK");
    assert!(super::super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_none());
}

#[when("the user reopens the pattern")]
fn user_reopens_pattern(world: &mut ApplicationWorld) {
    if super::super::solid_sketch_driven_pattern::reopen_sdp1_if_present(world) {
        return;
    }
    double_click_pattern1(world);
}

#[then("the irregular row shows 1 Member and 3 mm")]
fn irregular_row_shows_1_member_and_3mm(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert_eq!(preview.request.irregular[1].len(), 1);
    assert_eq!(preview.request.irregular[1][0].members.len(), 1);
    assert_eq!(preview.request.irregular[1][0].distance.trim(), "3 mm");
}

#[given(
    "the user edits Rectangular Pattern1 to add two occurrences at 5 mm along the X axis, adds an irregular Direction B member at 3 mm and accepts"
)]
fn given_edit_pattern1_dir_b_and_irregular(world: &mut ApplicationWorld) {
    double_click_pattern1(world);
    set_direction_b_x_2_5mm(world);
    add_irregular_dir_b_select_occurrence(world);
    irregular_row_shows_one_member(world);
    enter_3_and_accept_edit(world);
}

#[given("Rectangular Pattern1 is reopened with Direction A Number 2")]
fn given_reopened_dir_a_num_2(world: &mut ApplicationWorld) {
    double_click_pattern1(world);
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert_eq!(preview.request.counts[0].trim(), "2");
}

#[when("the user chooses the first Direction A Distribution option and enters 3 for Number")]
fn choose_first_dist_a_and_3(world: &mut ApplicationWorld) {
    choose_combo_option(world, "Distribution A", "Spacing");
    enter_labeled_field(world, "Number A", "3");
}

#[then("Direction A shows Number 3, the first Distribution option and Distance 5 mm")]
fn dir_a_shows_3_spacing_5mm(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert_eq!(preview.request.counts[0].trim(), "3");
    assert_eq!(
        preview.request.distribution[0],
        RectangularDistribution::Spacing
    );
    assert_eq!(preview.request.distances[0].trim(), "5 mm");
}

#[then("Direction B still shows Number 2 and one irregular member at 3 mm")]
fn dir_b_still_2_and_irregular_3mm(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert_eq!(preview.request.counts[1].trim(), "2");
    assert_eq!(preview.request.irregular[1].len(), 1);
    assert_eq!(preview.request.irregular[1][0].members.len(), 1);
    assert_eq!(preview.request.irregular[1][0].distance.trim(), "3 mm");
}

#[given(
    "the user edits Direction A to use the first Distribution option with three occurrences at 5 mm and accepts"
)]
fn given_edit_dir_a_3_spacing_5mm(world: &mut ApplicationWorld) {
    double_click_pattern1(world);
    choose_first_dist_a_and_3(world);
    click_pattern_control(world, "OK");
    assert!(super::super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_none());
}

#[given("Rectangular Pattern1 is open for editing with no Extents boundary")]
fn given_open_for_editing_no_boundary(world: &mut ApplicationWorld) {
    double_click_pattern1(world);
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    assert!(preview.request.boundary.is_none());
}

#[when("the user selects the top planar face as Boundary")]
fn select_top_planar_face_as_boundary(world: &mut ApplicationWorld) {
    collapse_section_if_open(world, "Direction A");
    collapse_section_if_open(world, "Direction B");
    click_pattern_control(world, "Select Boundary");
    // Open spot on top planar face [-4..0, -2.5..0, 2.0] away from embosses: (-3.2, -0.5, 2.0).
    click_model_point(world, [-3.2, -0.5, 2.0]);
}

#[then("the selector shows 1 Boundary and Offset and Inclusion become available")]
fn boundary_shows_1_offset_and_inclusion(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text(PATTERN_WINDOW));
    assert!(
        text.contains("1Boundary") && text.contains("Offset") && text.contains("Inclusion"),
        "expected 1 Boundary, Offset, Inclusion, saw {text}"
    );
}

#[when("the user chooses the third Inclusion option")]
fn choose_third_inclusion_option(world: &mut ApplicationWorld) {
    choose_combo_option(world, "Inclusion", "Occurrence Base");
}

#[then("Occurrence Base appears and OK is disabled")]
fn occurrence_base_appears_ok_disabled(world: &mut ApplicationWorld) {
    let text = super::super::super::world::squeezed(&world.window_text(PATTERN_WINDOW));
    assert!(
        text.contains("OccurrenceBase") && text.contains("SelectPoint"),
        "expected Occurrence Base selector, saw {text}"
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled until Occurrence Base point selected"
    );
}

#[when("the user selects the origin Center Point")]
fn select_origin_center_point(world: &mut ApplicationWorld) {
    select_origin_row(world, "Center Point");
}

#[then("Occurrence Base shows 1 Point and OK is enabled")]
fn occurrence_base_1_point_ok_enabled(world: &mut ApplicationWorld) {
    if super::super::super::diagnostics::window_geometry("Circular Pattern").is_some() {
        let text = super::super::super::world::squeezed(&world.window_text("Circular Pattern"));
        assert!(text.contains("1Point"), "expected 1 Point, saw {text}");
        let preview = world
            .state()
            .circular_pattern_preview
            .expect("expected circular pattern preview");
        assert_eq!(
            preview.result,
            oblikovati_gui::GuiCircularPatternPreview::Ready
        );
        assert!(world.run_is_enabled("OK"), "expected OK enabled");
        return;
    }
    let text = super::super::super::world::squeezed(&world.window_text(PATTERN_WINDOW));
    assert!(
        text.contains("1Point"),
        "expected 1 Point in Occurrence Base, saw {text}"
    );
    let preview = world
        .state()
        .rectangular_pattern_preview
        .expect("expected preview state");
    let boundary = preview
        .request
        .boundary
        .as_ref()
        .expect("expected boundary draft");
    assert_eq!(boundary.inclusion, PatternBoundaryInclusion::OccurrenceBase);
    assert_eq!(
        boundary.occurrence_base,
        Some(PatternPointRef::OriginCenter)
    );
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

#[then("the MCAD Software reports Edit rectangular pattern failed")]
fn reports_edit_rectangular_pattern_failed(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry(FAILED_MODAL).is_some(),
        "expected '{FAILED_MODAL}' modal, saw {}",
        world.text()
    );
    let text = super::super::super::world::squeezed(&world.window_text(FAILED_MODAL));
    assert!(
        text.contains("Editrectangularpatternfailed"),
        "expected Edit rectangular pattern failed message, saw {text}"
    );
}

#[when("the user chooses Edit")]
fn user_chooses_edit_on_failure_modal(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_choose_edit(world) {
        return;
    }
    click_modal_button(world, "Edit");
}

#[then("the properties return with the boundary and occurrence base selected")]
fn properties_return_with_boundary_and_base(world: &mut ApplicationWorld) {
    assert!(
        super::super::super::diagnostics::window_geometry(FAILED_MODAL).is_none(),
        "expected {FAILED_MODAL} closed, geom={:?}, text={:?}",
        super::super::super::diagnostics::window_geometry(FAILED_MODAL),
        world.window_text(FAILED_MODAL)
    );
    assert!(super::super::super::diagnostics::window_geometry(PATTERN_WINDOW).is_some());
    let text = super::super::super::world::squeezed(&world.window_text(PATTERN_WINDOW));
    assert!(
        text.contains("1Boundary") && text.contains("1Point"),
        "expected 1 Boundary and 1 Point retained, saw {text}"
    );
}

#[when("the user cancels the pending edit")]
fn cancel_pending_edit(world: &mut ApplicationWorld) {
    click_pattern_control(world, "Cancel");
}

#[then("the properties close")]
fn properties_close(_world: &mut ApplicationWorld) {
    for win in [PATTERN_WINDOW, "Sketch Driven Pattern"] {
        assert!(
            super::super::super::diagnostics::window_geometry(win).is_none(),
            "expected {win} properties panel closed"
        );
    }
}

#[when("the user enters 0 for Direction A Number")]
fn enter_zero_dir_a_number(world: &mut ApplicationWorld) {
    enter_labeled_field(world, "Number A", "0");
}

#[when("the user replaces it with 3")]
fn replace_dir_a_number_with_3(world: &mut ApplicationWorld) {
    enter_labeled_field(world, "Number A", "3");
}

#[when("the user enters 0 for Direction A Distance")]
fn enter_zero_dir_a_distance(world: &mut ApplicationWorld) {
    enter_labeled_field(world, "Distance A", "0");
}

#[then("the model view returns")]
fn model_view_returns(world: &mut ApplicationWorld) {
    for win in [
        FAILED_MODAL,
        PATTERN_WINDOW,
        "Edit circular pattern failed",
        "Circular Pattern",
    ] {
        assert!(
            super::super::super::diagnostics::window_geometry(win).is_none(),
            "expected {win} closed"
        );
    }
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Part
    );
}
