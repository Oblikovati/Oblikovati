// SPDX-License-Identifier: GPL-2.0-only
//! Live native Wayland BDD steps for solid-model/viewport-feature-picking.feature (#4207).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use setup::{
    BEND_WINDOW, FILLET_WINDOW, click_model_point, click_window_control, click_with_motion,
    expect_edge_highlighted_visuals, expect_face_selected_visuals, expect_popup_item,
    frame_isometric, frame_top_clear_of_panel, open_bend_part_from_ribbon, open_fixture_copy,
    pan_clear_of_panel, right_click_with_motion, scene_bounds,
};

#[given("`fixtures/cad/body-properties-start.opd` is open in the part modeling workspace")]
fn open_body_properties_start(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/body-properties-start.opd");
    assert_eq!(world.state().browser.unwrap().bodies.len(), 1);
}

#[given("Bend Part is open with its Solid selector active")]
fn open_bend_part_with_solid_active(world: &mut ApplicationWorld) {
    open_bend_part_from_ribbon(world);
    click_window_control(world, BEND_WINDOW, "Solid");
    pan_clear_of_panel(world);
}

#[when("the user clicks the solid body")]
fn click_solid_body_for_bend_part(world: &mut ApplicationWorld) {
    let (min, max) = scene_bounds(world);
    let center = [
        f64::from((min[0] + max[0]) * 0.5),
        f64::from((min[1] + max[1]) * 0.5),
        f64::from(max[2]),
    ];
    click_model_point(world, center);
    world.pump(Vec::new());
}

#[then("the selector reports 1 Solid")]
fn bend_part_selector_reports_one_solid(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BEND_WINDOW));
    assert!(
        text.contains("1Solid"),
        "expected '1 Solid' in Bend Part panel, saw {text}"
    );
}

#[then("the Bend Line selector remains unfilled until a bend line is selected")]
fn bend_line_remains_unfilled(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(BEND_WINDOW));
    assert!(
        !text.contains("1Line"),
        "expected Bend Line unfilled, saw {text}"
    );
    assert!(
        world
            .state()
            .bend_part_preview
            .as_ref()
            .is_none_or(|p| p.request.sketch.is_none()),
        "expected no sketch line selected in Bend Part preview"
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled until a bend line is selected"
    );
}

#[given("`fixtures/cad/revolve/revolve-profile.opd` is open with its rectangular sketch visible")]
fn open_revolve_profile_fixture(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/revolve/revolve-profile.opd");
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser
            .sketches
            .iter()
            .any(|s| s.name == "Sketch1" && s.visible),
        "expected visible Sketch1 in revolve-profile.opd"
    );
    frame_top_clear_of_panel(world);
}

#[given("a rectangular boundary contains four connected edges")]
fn rectangular_boundary_has_four_edges(world: &mut ApplicationWorld) {
    let doc = world.active_id();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .unwrap();
    let sketch = session.snapshot().sketches.sketches().first().unwrap();
    assert_eq!(sketch.geometry().lines().len(), 4);
}

#[when("the user clicks one boundary edge")]
fn click_one_boundary_edge(world: &mut ApplicationWorld) {
    click_model_point(world, [0.0, 0.0, 0.0]);
    world.pump(Vec::new());
}

#[then("the selector collects four connected edges")]
fn boundary_patch_collects_four_edges(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .boundary_patch_preview
        .expect("expected boundary patch preview");
    assert_eq!(preview.request.edge_sets.len(), 1);
    assert_eq!(preview.request.edge_sets[0].edges.len(), 4);
    let text = super::super::world::squeezed(&world.window_text("Boundary Patch"));
    assert!(
        text.contains("Edges1:4Edges"),
        "expected Edges1: 4 Edges, saw {text}"
    );
}

#[then("the preview appears")]
fn boundary_patch_preview_appears(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .boundary_patch_preview
        .expect("expected boundary patch preview");
    assert_eq!(
        preview.result,
        oblikovati_gui::GuiBoundaryPatchPreview::Ready
    );
    assert!(world.state().extrude_preview_active);
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` is open")]
#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with no face selected")]
#[given("`fixtures/cad/new-sketch/solid-10.opd` is open with no edge selected")]
#[given("`fixtures/cad/new-sketch/solid-10.opd` is displayed in an isometric view")]
fn open_solid_10_isometric(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/new-sketch/solid-10.opd");
    frame_isometric(world);
    assert!(!world.state().model_face_chosen);
    assert_eq!(world.state().selected_edge_count, 0);
}

#[given("`fixtures/cad/new-sketch/solid-10.opd` has one edge selected")]
fn open_solid_10_with_one_edge_selected(world: &mut ApplicationWorld) {
    open_solid_10_isometric(world);
    click_upper_front_edge(world);
    assert_eq!(world.state().selected_edge_count, 1);
}

#[when("the user clicks its top face")]
fn click_top_face(world: &mut ApplicationWorld) {
    let (min, max) = scene_bounds(world);
    let top = [
        f64::from((min[0] + max[0]) * 0.5),
        f64::from((min[1] + max[1]) * 0.5),
        f64::from(max[2]),
    ];
    click_model_point(world, top);
    assert!(
        world.state().model_face_chosen,
        "expected top face selected"
    );
}

#[when("the user clicks its front face")]
fn click_front_face(world: &mut ApplicationWorld) {
    let (min, max) = scene_bounds(world);
    let front = [
        f64::from((min[0] + max[0]) * 0.5),
        f64::from(min[1]),
        f64::from((min[2] + max[2]) * 0.5),
    ];
    click_model_point(world, front);
    assert!(
        world.state().model_face_chosen,
        "expected front face selected"
    );
}

#[when("the user clicks the upper front edge")]
fn click_upper_front_edge(world: &mut ApplicationWorld) {
    let (min, max) = scene_bounds(world);
    let upper_front = [
        f64::from((min[0] + max[0]) * 0.5),
        f64::from(min[1]),
        f64::from(max[2]),
    ];
    click_model_point(world, upper_front);
    assert_eq!(
        world.state().selected_edge_count,
        1,
        "expected upper front edge selected"
    );
}

#[when("the user clicks its lower front edge")]
fn click_lower_front_edge(world: &mut ApplicationWorld) {
    let (min, max) = scene_bounds(world);
    let lower_front = [
        f64::from((min[0] + max[0]) * 0.5),
        f64::from(min[1]),
        f64::from(min[2]),
    ];
    click_model_point(world, lower_front);
    assert_eq!(
        world.state().selected_edge_count,
        1,
        "expected lower front edge selected"
    );
}

#[then("the face appears cyan with a bright green outline and a mini-toolbar appears")]
fn face_cyan_green_and_mini_toolbar(world: &mut ApplicationWorld) {
    expect_face_selected_visuals(world);
    assert!(
        diagnostics::window_geometry("##selection-toolbar").is_some(),
        "expected face mini-toolbar"
    );
}

#[then("the face shows a cyan fill with a bright green outline")]
fn face_shows_cyan_fill_and_green_outline(world: &mut ApplicationWorld) {
    expect_face_selected_visuals(world);
}

#[then("a nearby pick cue identifies 1 Face")]
fn nearby_pick_cue_identifies_one_face(world: &mut ApplicationWorld) {
    world.expect_text("1. Face");
}

#[then("a compact contextual toolbar appears beside the picked face")]
fn compact_toolbar_beside_picked_face(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("##selection-toolbar").is_some(),
        "expected contextual toolbar beside picked face"
    );
    world.run_in_window("##selection-toolbar", "ZoomSelected");
}

#[then("the edge appears bright green and a mini-toolbar appears")]
fn edge_bright_green_and_mini_toolbar(world: &mut ApplicationWorld) {
    expect_edge_highlighted_visuals(world, true);
    assert!(
        diagnostics::window_geometry("##selection-toolbar").is_some(),
        "expected edge mini-toolbar"
    );
}

#[then("the edge appears bright green while the pointer remains over it")]
fn edge_bright_green_while_hovered(world: &mut ApplicationWorld) {
    expect_edge_highlighted_visuals(world, true);
}

#[then("a compact contextual toolbar appears beside the picked edge")]
fn compact_toolbar_beside_picked_edge(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("##selection-toolbar").is_some(),
        "expected contextual toolbar beside picked edge"
    );
    world.run_in_window("##selection-toolbar", "Fillet");
}

#[when("the user right-clicks empty viewport space")]
fn right_click_empty_viewport_space(world: &mut ApplicationWorld) {
    let empty = viewport_entity_selection::empty_viewport_point(world);
    right_click_with_motion(world, empty);
    world.pump(Vec::new());
}

#[then("the face remains selected with a blue fill while the pointer is away")]
#[then("the selected face remains blue while the pointer is away")]
fn face_remains_selected_away(world: &mut ApplicationWorld) {
    assert!(
        world.state().model_face_chosen,
        "expected face to remain selected while pointer is away"
    );
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(
        solid_visibility::visible_selected_face_fill(&capture, &windows),
        "expected selected face fill to remain visible"
    );
}

#[then("the viewport context menu appears")]
fn viewport_context_menu_appears(world: &mut ApplicationWorld) {
    expect_popup_item(world, "Look At");
}

#[then("the edge remains highlighted blue while the pointer is away")]
#[then("the selected edge remains blue while the pointer is away")]
fn edge_remains_highlighted_away(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(!world.state().sketch_selection.entities.is_empty());
        return;
    }
    expect_edge_highlighted_visuals(world, false);
}

#[then("the selection indicator reports 1 Edge")]
fn selection_indicator_reports_one_edge(world: &mut ApplicationWorld) {
    assert_eq!(world.state().selected_edge_count, 1);
    world.run_in_window("##status-bar", "1Edge");
}

#[then("the marking menu offers Fillet")]
fn marking_menu_offers_fillet(world: &mut ApplicationWorld) {
    expect_popup_item(world, "Fillet");
}

#[then("the marking menu offers Extrude and Select Tangencies")]
fn marking_menu_offers_extrude_and_select_tangencies(world: &mut ApplicationWorld) {
    expect_popup_item(world, "Extrude");
    expect_popup_item(world, "Select Tangencies");
}

#[then("the context menu offers Export Face As")]
fn context_menu_offers_export_face_as(world: &mut ApplicationWorld) {
    expect_popup_item(world, "Export Face As...");
}

#[then("the context menu offers Look At and Home View")]
fn context_menu_offers_look_at_and_home_view(world: &mut ApplicationWorld) {
    expect_popup_item(world, "Look At");
    expect_popup_item(world, "Home View");
}

#[when("the user chooses Fillet from the marking menu")]
fn choose_fillet_from_marking_menu(world: &mut ApplicationWorld) {
    right_click_empty_viewport_space(world);
    let fillet = expect_popup_item(world, "Fillet").center();
    click_with_motion(world, diagnostics::pointer_pixels(fillet));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(FILLET_WINDOW).is_some(),
        "expected Fillet panel to open from marking menu, saw {}",
        world.text()
    );
}

#[then("the Fillet panel reports 1 Edge and a 2 mm constant radius")]
fn fillet_panel_reports_one_edge_and_2mm(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(FILLET_WINDOW));
    assert!(
        text.contains("1Edge") && text.contains("2mm"),
        "expected 1 Edge and 2 mm in Fillet panel, saw {text}"
    );
}

#[then("a fillet preview appears on the selected edge")]
fn fillet_preview_appears_on_edge(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected fillet preview active"
    );
    assert!(world.run_is_enabled("OK"));
}

#[when("the user cancels the Fillet panel")]
fn cancel_fillet_panel(world: &mut ApplicationWorld) {
    click_window_control(world, FILLET_WINDOW, "Cancel");
    world.pump(Vec::new());
}

#[then("the panel closes without creating a Fillet feature")]
fn fillet_panel_closes_without_feature(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry(FILLET_WINDOW).is_none(),
        "expected Fillet panel closed after Cancel"
    );
    assert!(!world.state().extrude_preview_active);
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        !browser
            .features
            .iter()
            .any(|f| f.name.starts_with("Fillet")),
        "expected no Fillet feature created, saw {:?}",
        browser.features
    );
}

#[then("the original solid remains visible")]
fn original_solid_remains_visible(world: &mut ApplicationWorld) {
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(
        solid_visibility::visible_solid_fill(&capture, &windows),
        "expected original solid visible after Cancel"
    );
}

#[then("the face returns to its neutral appearance")]
fn face_returns_neutral(world: &mut ApplicationWorld) {
    if !world.state().model_face_chosen
        && world
            .app()
            .owner
            .part_overlap_state_for_test()
            .hovered_face
            .is_none()
        && world.state().selected_face_appearances.is_empty()
    {
        return;
    }
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(solid_visibility::visible_fixture_bounds(&capture, &windows).is_some());
    assert!(!solid_visibility::visible_selected_face_fill(
        &capture, &windows
    ));
}

#[then("the face is no longer selected")]
fn face_no_longer_selected(world: &mut ApplicationWorld) {
    assert!(!world.state().model_face_chosen);
    assert!(diagnostics::window_geometry("##selection-toolbar").is_none());
}

#[then("the edge returns to its neutral appearance")]
fn edge_returns_neutral(world: &mut ApplicationWorld) {
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(solid_visibility::visible_solid_fill(&capture, &windows));
}

#[then("the edge is no longer selected")]
fn edge_no_longer_selected(world: &mut ApplicationWorld) {
    assert_eq!(world.state().selected_edge_count, 0);
    assert!(diagnostics::window_geometry("##selection-toolbar").is_none());
}
