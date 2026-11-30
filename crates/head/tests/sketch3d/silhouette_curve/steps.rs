// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Silhouette Curve (`sketch3d/silhouette-curve`).
#[path = "helpers.rs"]
mod helpers;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::{GuiSpatialSilhouettePickMode, GuiSpatialSketchAction};

#[given("the user creates and finishes empty 3D Sketch1 and 3D Sketch2")]
fn create_and_finish_sketch1_and_sketch2(world: &mut ApplicationWorld) {
    for expected in ["3D Sketch1", "3D Sketch2"] {
        dispatch_spatial(world, GuiSpatialSketchAction::Start);
        let sketch = active_spatial_sketch(world);
        assert_eq!(sketch.name(), Some(expected));
        dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    }
}

#[when("the user hovers over Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
fn hover_silhouette_curve_in_draw_panel(world: &mut ApplicationWorld) {
    hover_ribbon_silhouette_curve(world);
}

#[then(
    "the tooltip describes an associative 3D curve along the outer boundary determined by a direction vector"
)]
fn tooltip_describes_associative_outer_boundary(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.text()).to_ascii_lowercase();
    assert!(
        text.contains("associative3dcurve")
            && text.contains("outerboundary")
            && text.contains("directionvector"),
        "expected Silhouette Curve tooltip description, saw {text:?}"
    );
}

#[then("the tooltip lists work planes, planar faces, edges, and axes as direction inputs")]
fn tooltip_lists_direction_inputs(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.text()).to_ascii_lowercase();
    for term in ["workplanes", "planarfaces", "edges", "axes"] {
        assert!(
            text.contains(term),
            "expected {term:?} in Silhouette Curve tooltip, saw {text:?}"
        );
    }
}

#[then("the tooltip says faces in the pull direction are ignored")]
fn tooltip_says_faces_in_pull_direction_ignored(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.text()).to_ascii_lowercase();
    assert!(
        text.contains("facesinthepulldirectionareignored"),
        "expected pull-direction note in tooltip, saw {text:?}"
    );
}

#[given("Solid1 is selected")]
fn solid1_is_selected(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    let browser = world.state().browser.expect("expected part model browser");
    assert!(
        browser.bodies.iter().any(|b| b.name == "Solid1" && b.visible),
        "expected visible Solid1, saw {:?}",
        browser.bodies
    );
}

#[given("no body is selected in the part containing only Solid1")]
fn no_body_selected_in_single_solid_part(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    let browser = world.state().browser.expect("expected part model browser");
    assert_eq!(browser.bodies.len(), 1);
    assert_eq!(browser.bodies[0].name, "Solid1");
}

#[when("the user clicks Silhouette Curve in the 3D Sketch ribbon's Draw panel")]
fn click_silhouette_curve_in_draw_panel(world: &mut ApplicationWorld) {
    click_ribbon_silhouette_curve(world);
}

#[then("a Create Silhouette Curve dialog opens")]
#[then("the Create Silhouette Curve dialog reopens")]
fn create_silhouette_dialog_opens(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(DIALOG_TITLE).is_some(),
        "expected {DIALOG_TITLE} dialog to be open"
    );
    assert!(spatial_state(world).silhouette.active);
}

#[then("Body and Direction selectors are displayed")]
fn body_and_direction_selectors_displayed(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(DIALOG_TITLE));
    assert!(text.contains("Body"), "expected Body selector in {text}");
    assert!(
        text.contains("Direction"),
        "expected Direction selector in {text}"
    );
}

#[then("a Faces selector is displayed under Exclusion")]
fn faces_selector_under_exclusion(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(DIALOG_TITLE));
    assert!(
        text.contains("Exclusion") && text.contains("Faces"),
        "expected Exclusion + Faces selector in {text}"
    );
}

#[then("Exclude straight faces and Exclude internal faces are unchecked")]
fn both_exclusions_unchecked(world: &mut ApplicationWorld) {
    let sil = spatial_state(world).silhouette;
    assert!(!sil.exclude_straight_faces);
    assert!(!sil.exclude_internal_faces);
}

#[then("OK and Apply are disabled while Cancel is enabled")]
fn ok_and_apply_disabled_cancel_enabled(world: &mut ApplicationWorld) {
    let sil = spatial_state(world).silhouette;
    assert!(!sil.can_ok && !sil.can_apply);
    assert!(!button_enabled(world, DIALOG_TITLE, "OK"));
    assert!(!button_enabled(world, DIALOG_TITLE, "Apply"));
    assert!(button_enabled(world, DIALOG_TITLE, "Cancel"));
}

#[then("OK and Cancel are enabled while Apply is disabled")]
fn ok_and_cancel_enabled_apply_disabled(world: &mut ApplicationWorld) {
    let sil = spatial_state(world).silhouette;
    assert!(sil.can_ok && !sil.can_apply);
    assert!(button_enabled(world, DIALOG_TITLE, "OK"));
    assert!(button_enabled(world, DIALOG_TITLE, "Cancel"));
    assert!(!button_enabled(world, DIALOG_TITLE, "Apply"));
}

#[then("a help control is visible")]
fn help_control_visible(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(DIALOG_TITLE));
    assert!(text.contains('?'), "expected '?' help control in {text}");
}

#[when("the user clicks Z Axis in the model browser as the direction")]
fn click_z_axis_in_browser(world: &mut ApplicationWorld) {
    click_origin_axis_in_browser(world, "ZAxis");
}

#[when("the user clicks X Axis in the model browser")]
fn click_x_axis_in_browser(world: &mut ApplicationWorld) {
    click_origin_axis_in_browser(world, "XAxis");
}

#[then("the body remains highlighted cyan")]
#[then("Solid1 is highlighted cyan in the viewport")]
#[then("Solid1 remains highlighted cyan")]
fn body_highlighted_cyan(world: &mut ApplicationWorld) {
    let sil = spatial_state(world).silhouette;
    assert_eq!(sil.body_name.as_deref(), Some("Solid1"));
    assert!(sil.body_highlighted_cyan);
}

#[then("Direction is the active selector")]
fn direction_is_active_selector(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).silhouette.pick_mode,
        GuiSpatialSilhouettePickMode::Direction
    );
}

#[then("a blue direction line with yellow endpoint markers and green arrows appears across the body")]
#[then("a blue direction line with green arrows and yellow endpoint markers appears")]
fn direction_preview_appears(world: &mut ApplicationWorld) {
    let sil = spatial_state(world).silhouette;
    assert!(sil.direction_preview_visible);
    assert!(sil.direction_label.is_some());
}

#[then("a Silhouette Curve1 entry appears under 3D Sketch3")]
#[then("Silhouette Curve1 remains in the model browser")]
fn silhouette_curve1_in_browser(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(
        sketch
            .silhouette_curves()
            .iter()
            .any(|c| c.display_name() == "Silhouette Curve1"),
        "expected Silhouette Curve1 in 3D Sketch3"
    );
    let browser = world.state().browser.expect("expected model browser");
    assert!(
        browser
            .silhouette_curves
            .iter()
            .any(|row| row.sketch == sketch.id() && row.ordinal == 1),
        "expected Silhouette Curve1 browser row"
    );
    world.expect_text("Silhouette Curve1");
}

#[then("yellow curve geometry appears along the solid silhouette")]
#[then("yellow silhouette curve geometry appears on the solid")]
#[then("a yellow silhouette curve appears on the solid")]
#[then("the silhouette geometry remains visible in the viewport")]
#[then("the applied curve remains visible")]
fn yellow_silhouette_geometry_visible(world: &mut ApplicationWorld) {
    let sketch = active_spatial_sketch(world);
    assert!(sketch.visible());
    let curve = sketch
        .silhouette_curves()
        .last()
        .expect("expected a silhouette curve in 3D Sketch3");
    assert!(
        curve.segments.len() >= 4,
        "expected silhouette loop segments, saw {}",
        curve.segments.len()
    );
}

#[then("the dialog closes without creating a silhouette curve")]
fn dialog_closes_without_creating_curve(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(DIALOG_TITLE).is_none());
    assert!(active_spatial_sketch(world).silhouette_curves().is_empty());
}

#[given("the Create Silhouette Curve dialog has Solid1 selected and Direction active")]
#[given("the Create Silhouette Curve dialog is open with Direction active")]
fn dialog_open_with_solid1_and_direction_active(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    click_ribbon_silhouette_curve(world);
    let sil = spatial_state(world).silhouette;
    assert!(sil.active);
    assert_eq!(sil.body_name.as_deref(), Some("Solid1"));
    assert_eq!(sil.pick_mode, GuiSpatialSilhouettePickMode::Direction);
}

#[given(
    "the setup has created Silhouette Curve1 on this fixture's Solid1 using Z Axis, with the feature under 3D Sketch3"
)]
fn setup_created_silhouette_curve1(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    click_ribbon_silhouette_curve(world);
    click_origin_axis_in_browser(world, "ZAxis");
    click_dialog_control(world, "OK");
    assert_eq!(active_spatial_sketch(world).silhouette_curves().len(), 1);
}

#[when("the user double-clicks Silhouette Curve1 in the model browser")]
fn double_click_silhouette_curve1_in_browser(world: &mut ApplicationWorld) {
    let center = world
        .run_in_window("Model", "SilhouetteCurve1")
        .center();
    world.double_click(diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the body and direction are represented in the viewport")]
fn body_and_direction_represented(world: &mut ApplicationWorld) {
    let sil = spatial_state(world).silhouette;
    assert!(sil.body_highlighted_cyan && sil.direction_preview_visible);
}

#[when("the user clicks the Exclude straight faces checkbox")]
#[when("the user clicks Exclude straight faces to clear it")]
#[given("the user checks Exclude straight faces")]
fn toggle_exclude_straight_faces(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Excludestraightfaces");
}

#[when("the user clicks the Exclude internal faces checkbox")]
fn toggle_exclude_internal_faces(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Excludeinternalfaces");
}

#[when("the user clicks Faces in the Exclusion section")]
fn click_faces_in_exclusion(world: &mut ApplicationWorld) {
    click_dialog_control(world, "Faces");
    assert_eq!(
        spatial_state(world).silhouette.pick_mode,
        GuiSpatialSilhouettePickMode::Faces
    );
}

#[when("the user clicks the solid front face")]
fn click_solid_front_face(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    click_model_point(world, FRONT_FACE_PT_CM);
}

#[then("both exclusion checkboxes are checked")]
fn both_exclusions_checked(world: &mut ApplicationWorld) {
    let sil = spatial_state(world).silhouette;
    assert!(sil.exclude_straight_faces && sil.exclude_internal_faces);
}

#[then("the selected face shows a blue fill and green outline")]
fn selected_face_blue_fill_green_outline(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).silhouette.excluded_face_count, 1);
}

#[then("a nearby cue identifies \"1. Face\"")]
fn nearby_cue_identifies_one_face(world: &mut ApplicationWorld) {
    assert_eq!(spatial_state(world).pick_cue.as_deref(), Some("1. Face"));
    world.expect_text("1. Face");
}

#[then("the status prompt reads \"Select faces to exclude\"")]
fn status_prompt_select_faces_to_exclude(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).status_prompt.as_deref(),
        Some("Select faces to exclude")
    );
}

#[then("no silhouette curve is created")]
fn no_silhouette_curve_created(world: &mut ApplicationWorld) {
    assert!(active_spatial_sketch(world).silhouette_curves().is_empty());
}

#[given("the user opens Silhouette Curve, selects Solid1 and the X Axis")]
#[given("the Create Silhouette Curve dialog has Solid1 and X Axis selected")]
fn open_silhouette_select_solid1_and_x_axis(world: &mut ApplicationWorld) {
    frame_solid_isometric(world);
    click_ribbon_silhouette_curve(world);
    click_origin_axis_in_browser(world, "XAxis");
    let sil = spatial_state(world).silhouette;
    assert_eq!(sil.body_name.as_deref(), Some("Solid1"));
    assert_eq!(sil.direction_label.as_deref(), Some("X Axis"));
}

#[then("an update error reports \"Part1: Errors occurred during update\"")]
fn update_error_reports_part1_errors(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).silhouette.update_error.as_deref(),
        Some("Part1: Errors occurred during update")
    );
    assert!(diagnostics::window_geometry(ERROR_TITLE).is_some());
    world.expect_text("Part1: Errors occurred during update");
}

#[then("the error dialog offers Edit and Cancel")]
fn error_dialog_offers_edit_and_cancel(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text(ERROR_TITLE));
    assert!(
        text.contains("Edit") && text.contains("Cancel"),
        "expected Edit and Cancel in {text}"
    );
}

#[then("the definition dialog reopens with X Axis selected")]
fn definition_dialog_reopens_with_x_axis(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(ERROR_TITLE).is_none());
    assert!(diagnostics::window_geometry(DIALOG_TITLE).is_some());
    assert_eq!(
        spatial_state(world).silhouette.direction_label.as_deref(),
        Some("X Axis")
    );
}

#[then("Exclude straight faces remains checked")]
fn exclude_straight_faces_remains_checked(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).silhouette.exclude_straight_faces);
}

#[then("the newly created silhouette curve is removed")]
#[then("the applied silhouette curve is removed")]
fn created_silhouette_curve_removed(world: &mut ApplicationWorld) {
    assert!(active_spatial_sketch(world).silhouette_curves().is_empty());
}

#[then("the pre-existing solid and sketch geometry remain visible")]
fn preexisting_solid_and_sketch_remain_visible(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected model browser");
    assert!(browser.bodies.iter().any(|b| b.name == "Solid1" && b.visible));
    assert!(active_spatial_sketch(world).visible());
}

#[then("the definition dialog remains open")]
fn definition_dialog_remains_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(DIALOG_TITLE).is_some());
    assert!(spatial_state(world).silhouette.active);
}

#[then("Apply and OK become disabled")]
fn apply_and_ok_become_disabled(world: &mut ApplicationWorld) {
    let sil = spatial_state(world).silhouette;
    assert!(!sil.can_apply && !sil.can_ok);
    assert!(!button_enabled(world, DIALOG_TITLE, "Apply"));
    assert!(!button_enabled(world, DIALOG_TITLE, "OK"));
}

#[then("the definition dialog closes")]
fn definition_dialog_closes(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(DIALOG_TITLE).is_none());
    assert!(!spatial_state(world).silhouette.active);
}
