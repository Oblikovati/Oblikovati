// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `features/sketch/project-flat-pattern/scenario.feature`.
use super::super::super::ApplicationWorld;
use super::helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchProjectGeometryAction;

#[when("the user opens the Sketch projection dropdown")]
#[when("the user expands the projection dropdown")]
fn when_open_projection_dropdown(world: &mut ApplicationWorld) {
    h::send_project_action(world, GuiSketchProjectGeometryAction::OpenProjectionFlyout);
    assert!(
        world.state().sketch_projection_flyout_open,
        "expected Sketch projection dropdown to be open"
    );
}

#[then("Project Flat Pattern is disabled")]
#[then("Project Flat Pattern is visibly disabled")]
fn then_project_flat_pattern_disabled(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.sketch_projection_flyout_open,
        "expected projection dropdown open"
    );
    assert!(
        !GuiSketchProjectGeometryAction::ProjectFlatPattern.enabled(&state),
        "expected Project Flat Pattern disabled in an ordinary part sketch"
    );
    world.expect_text("Project Flat Pattern");
}

#[then("the other four recorded projection entries are available")]
fn then_other_four_projection_entries_available(world: &mut ApplicationWorld) {
    let state = world.state();
    for (label, action) in [
        ("Project Geometry", GuiSketchProjectGeometryAction::Start),
        (
            "Project Cut Edges",
            GuiSketchProjectGeometryAction::ProjectCutEdges,
        ),
        (
            "Project DWG Geometry",
            GuiSketchProjectGeometryAction::ProjectDwgGeometry,
        ),
        (
            "Project to 3D Sketch",
            GuiSketchProjectGeometryAction::ProjectTo3dSketch,
        ),
    ] {
        assert!(
            action.enabled(&state),
            "expected {label} to be available in an ordinary part sketch"
        );
        world.expect_text(label);
    }
}

#[then("the dropdown closes without a projection command selection")]
fn then_dropdown_closes_without_selection(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        !state.sketch_projection_flyout_open,
        "expected projection dropdown to close on Escape"
    );
    assert!(
        state.sketch_project_geometry.is_none(),
        "expected no projection command selected"
    );
}

#[given("the user creates a 1 mm thick sheet-metal base from its 120 by 80 mm XY profile")]
fn given_create_sheet_metal_base(world: &mut ApplicationWorld) {
    h::create_sheet_metal_base_120x80(world);
}

#[given(
    "the user creates a 30 mm flange at 90 degrees with a 1 mm bend radius along the profile edge from (0, 0) to (120, 0) mm"
)]
fn given_create_30mm_flange(world: &mut ApplicationWorld) {
    h::create_30mm_flange(world);
}

#[given(
    "the user creates Projection Sketch on the base face and creates a Flat Pattern before returning to the folded part"
)]
fn given_create_projection_sketch_and_flat_pattern(world: &mut ApplicationWorld) {
    h::create_projection_sketch_and_flat_pattern(world);
}

#[given("the existing `Projection Sketch` on the base face is being edited")]
#[given("`Projection Sketch` is being edited")]
fn given_projection_sketch_being_edited(world: &mut ApplicationWorld) {
    h::edit_sketch_by_name(world, "Projection Sketch");
    h::set_base_face_view(world);
}

#[given("the part contains a 120 mm flange and an existing Flat Pattern")]
fn given_part_contains_flange_and_flat_pattern(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        GuiSketchProjectGeometryAction::ProjectFlatPattern.enabled(&state),
        "expected Project Flat Pattern enabled on sheet-metal part"
    );
}

#[given("a base-face contour was projected in this scenario and Done was chosen")]
#[given("a base-face projection was completed in this scenario and Done was chosen")]
fn given_base_face_contour_projected(world: &mut ApplicationWorld) {
    h::set_base_face_view(world);
    h::invoke_project_flat_pattern(world);
    h::click_model_point(world, [6.0, 4.0, 0.1]);
    h::choose_done_from_context_menu(world);
    let segments = h::flat_pattern_projected_segments(world, "Projection Sketch");
    assert!(
        h::has_base_contour(&segments),
        "expected projected base-face contour in Projection Sketch, got {segments:?}"
    );
}

#[given("the existing contour remains in the active sketch")]
fn given_existing_contour_remains(world: &mut ApplicationWorld) {
    let segments = h::flat_pattern_projected_segments(world, "Projection Sketch");
    assert!(
        h::has_base_contour(&segments),
        "expected existing base-face contour in active sketch"
    );
}

#[given("the long folded flange is visible from BACK")]
fn given_long_folded_flange_visible_from_back(world: &mut ApplicationWorld) {
    h::set_back_flange_view(world);
}

#[when("the user selects Project Flat Pattern and clicks the broad base face")]
fn when_select_project_flat_pattern_and_click_base(world: &mut ApplicationWorld) {
    h::set_base_face_view(world);
    h::invoke_project_flat_pattern(world);
    h::click_model_point(world, [6.0, 4.0, 0.1]);
}

#[when("the user invokes Project Flat Pattern")]
fn when_invoke_project_flat_pattern(world: &mut ApplicationWorld) {
    h::invoke_project_flat_pattern(world);
}

#[when("the user invokes Project Flat Pattern and selects the broad flange face")]
fn when_invoke_project_flat_pattern_and_select_flange(world: &mut ApplicationWorld) {
    h::invoke_project_flat_pattern(world);
    h::click_model_point(world, [6.0, -0.1, 1.5]);
}

#[when("the user chooses Done from the context menu")]
fn when_choose_done(world: &mut ApplicationWorld) {
    h::choose_done_from_context_menu(world);
}

#[when("the user chooses Done and changes to TOP view")]
fn when_choose_done_and_top_view(world: &mut ApplicationWorld) {
    h::choose_done_from_context_menu(world);
    h::set_top_overview(world);
}

#[when("the user presses Escape before selecting another face")]
fn when_press_escape_before_face(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[when("the user clicks empty canvas")]
fn when_click_empty_canvas(world: &mut ApplicationWorld) {
    h::click_empty_canvas(world);
}

#[when("the user presses Ctrl+Z and clears face hover with an empty-canvas click")]
fn when_undo_and_clear_hover(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    h::click_empty_canvas(world);
}

#[then("the command returns to Ready")]
#[then("the status is Ready")]
fn then_status_ready(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_project_geometry.is_none(),
        "expected Project Flat Pattern command inactive"
    );
    world.expect_ready();
}

#[then("a yellow outline remains around the base face")]
#[then("the yellow contour returns")]
fn then_yellow_base_outline_present(world: &mut ApplicationWorld) {
    let segments = h::flat_pattern_projected_segments(world, "Projection Sketch");
    assert!(
        h::has_base_contour(&segments),
        "expected yellow projected base-face outline, got {segments:?}"
    );
}

#[then("the existing contour remains without an additional visible contour")]
fn then_only_base_contour_remains(world: &mut ApplicationWorld) {
    let segments = h::flat_pattern_projected_segments(world, "Projection Sketch");
    assert!(
        h::has_base_contour(&segments),
        "expected existing base-face contour to remain"
    );
    assert!(
        !h::has_flange_extension(&segments),
        "expected no additional projected contour after Escape"
    );
    assert_eq!(
        segments.len(),
        4,
        "expected exactly the 4 base-face projected edges, got {}",
        segments.len()
    );
}

#[then("a yellow rectangular contour extends beyond the folded base")]
#[then("the extension is restored")]
fn then_yellow_extension_present(world: &mut ApplicationWorld) {
    let segments = h::flat_pattern_projected_segments(world, "Projection Sketch");
    assert!(
        h::has_flange_extension(&segments),
        "expected unfolded flange yellow contour extending beyond folded base, got {segments:?}"
    );
}

#[then("the base-face contour remains")]
fn then_base_contour_remains(world: &mut ApplicationWorld) {
    let segments = h::flat_pattern_projected_segments(world, "Projection Sketch");
    assert!(
        h::has_base_contour(&segments),
        "expected base-face contour to remain, got {segments:?}"
    );
}

#[then("only the unfolded extension disappears")]
fn then_only_extension_disappears(world: &mut ApplicationWorld) {
    let segments = h::flat_pattern_projected_segments(world, "Projection Sketch");
    assert!(
        !h::has_flange_extension(&segments),
        "expected unfolded flange extension to disappear after Ctrl+Z, got {segments:?}"
    );
    assert!(
        h::has_base_contour(&segments),
        "expected base-face contour to remain after undoing flange projection"
    );
}

#[then("the yellow contour is absent")]
fn then_yellow_contour_absent(world: &mut ApplicationWorld) {
    let segments = h::flat_pattern_projected_segments(world, "Projection Sketch");
    assert!(
        segments.is_empty(),
        "expected yellow base-face contour absent after Ctrl+Z, got {segments:?}"
    );
}

#[then("the destination sketch remains active and Fully Constrained")]
fn then_destination_sketch_active_and_fully_constrained(world: &mut ApplicationWorld) {
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected destination sketch to remain active"
    );
    let state = world.state();
    assert!(
        state.sketch_at_ready,
        "expected destination sketch ready with no active tool"
    );
    assert_eq!(
        state.dimensions_needed,
        Some(0),
        "expected destination sketch Fully Constrained (0 DOF)"
    );
    world.expect_status("Fully Constrained");
}
