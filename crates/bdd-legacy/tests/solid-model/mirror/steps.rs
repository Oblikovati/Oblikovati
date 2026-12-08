// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Pattern Mirror scenarios (mirror-01..11, #3918, #4228).
mod priority;
mod priority_fixtures;
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiMirrorComputeMethod, GuiMirrorMode, GuiMirrorOriginPlane, GuiMirrorPreview,
};
use setup::{
    FAILURE_WINDOW, MIRROR_WINDOW, accept_mirror_and_wait, assert_mirror_mode, assert_mirror_ready,
    assert_origin_plane_selected, click_browser_item, click_mirror_control,
    create_offset_surface_1mm, create_thickened_disk_new_solid, open_mirror_ribbon, reopen_mirror1,
};

pub(in super::super) fn accept_mirror_from_shared(world: &mut ApplicationWorld) {
    accept_mirror_and_wait(world);
}

#[when("the user opens Mirror and selects Chamfer1")]
fn open_mirror_and_select_chamfer1(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    click_browser_item(world, "Chamfer1");
}

#[when("the user chooses the YZ origin plane shortcut")]
#[when("the user chooses the YZ Plane shortcut")]
fn choose_yz_origin_plane_shortcut(world: &mut ApplicationWorld) {
    click_mirror_control(world, "YZ Plane");
}

#[then("a mirror-plane preview appears and OK is enabled")]
fn mirror_plane_preview_and_ok_enabled(world: &mut ApplicationWorld) {
    assert_origin_plane_selected(world, GuiMirrorOriginPlane::Yz);
    assert_mirror_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    let planes = world.app().owner.datum_planes().unwrap();
    assert!(
        !planes.planes.is_empty(),
        "expected mirror-plane datum overlay preview"
    );
}

#[then("Mirror1 appears in the browser")]
fn mirror1_appears_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Mirror1"),
        "expected Mirror1 in browser: {:?}",
        browser.features
    );
    world.expect_text("Mirror1");
}

#[given("the feature Mirror dialog is open with Chamfer1 selected")]
fn feature_mirror_open_with_chamfer1(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    assert_mirror_mode(world, GuiMirrorMode::Features);
    click_browser_item(world, "Chamfer1");
}

#[when("the user expands its options")]
fn expand_mirror_options(world: &mut ApplicationWorld) {
    click_mirror_control(world, ">> More");
}

#[then("Identical is selected")]
fn identical_is_selected(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .mirror_preview
        .expect("expected mirror preview");
    assert_eq!(
        preview.request.compute_method,
        GuiMirrorComputeMethod::Identical
    );
}

#[given(
    "the user creates a separate disk by thickening the exposed circular end face by 1 mm as a New Solid"
)]
fn create_separate_disk_by_thickening(world: &mut ApplicationWorld) {
    create_thickened_disk_new_solid(world);
}

#[given("the user opens Mirror")]
fn given_user_opens_mirror(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
}

#[when("the user switches Mirror to solid-body mode")]
fn switch_mirror_to_solid_mode(world: &mut ApplicationWorld) {
    click_mirror_control(world, "Mirror Solid");
    assert_mirror_mode(world, GuiMirrorMode::Solid);
}

#[then("the dialog shows a Solids selector, mirror-plane shortcuts, and removes Original")]
fn dialog_shows_solids_planes_and_remove_original(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(MIRROR_WINDOW));
    for expected in ["Solids", "YZPlane", "XZPlane", "XYPlane", "RemoveOriginal"] {
        assert!(
            text.contains(expected),
            "expected {expected} in solid-body Mirror panel, saw {text}"
        );
    }
}

#[when("the user selects the solid and the XZ plane with Remove Original unchecked")]
fn select_solid_and_xz_retain_original(world: &mut ApplicationWorld) {
    click_browser_item(world, "Thicken1");
    click_mirror_control(world, "XZ Plane");
    let preview = world
        .state()
        .mirror_preview
        .expect("expected mirror preview");
    assert!(!preview.request.remove_original);
    assert_mirror_ready(world);
}

#[then(
    "Mirror1 appears in the browser and a separate mirrored disk is visible on the opposite side of the XZ plane"
)]
fn mirror1_and_separate_mirrored_disk_visible(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser.features.iter().any(|f| f.name == "Mirror1"),
        "expected Mirror1 in browser: {:?}",
        browser.features
    );
    assert_eq!(
        browser.bodies.len(),
        4,
        "expected 4 solid bodies (2 original + Thicken1 + mirrored disk), saw {:?}",
        browser.bodies
    );
    let min_y = world
        .app()
        .window
        .scene_triangles
        .iter()
        .flat_map(|t| t.positions)
        .filter(|p| p[2] > 2.95)
        .map(|p| p[1])
        .fold(f32::INFINITY, f32::min);
    assert!(
        min_y < -1.0,
        "expected separate mirrored disk on opposite side of XZ plane (Y < -1.0), saw min_y={min_y}"
    );
}

#[given("the user creates OffsetSrf1 by offsetting a planar block face by 1 mm")]
fn create_offsetsrf1_1mm(world: &mut ApplicationWorld) {
    create_offset_surface_1mm(world);
}

#[given(
    "the user mirrors the disk across the XZ plane with Remove Original unchecked, creating Mirror1"
)]
fn mirror_disk_across_xz_creating_mirror1(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    click_mirror_control(world, "Mirror Solid");
    click_browser_item(world, "Thicken1");
    click_mirror_control(world, "XZ Plane");
    assert_mirror_ready(world);
    accept_mirror_and_wait(world);
}

#[when("the user edits Mirror1 and activates Include Work/Surface Features")]
fn edit_mirror1_and_activate_include_surfaces(world: &mut ApplicationWorld) {
    reopen_mirror1(world);
    click_mirror_control(world, "Include Work/Surface Features");
}

#[when("the user selects OffsetSrf1 in the browser")]
fn select_offsetsrf1_in_browser(world: &mut ApplicationWorld) {
    click_browser_item(world, "OffsetSrf1");
}

#[then("OffsetSrf1 is highlighted and OK is available")]
fn offsetsrf1_highlighted_and_ok_available(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let offset_id = browser
        .features
        .iter()
        .find(|f| f.name == "OffsetSrf1")
        .expect("expected OffsetSrf1 in browser")
        .id;
    assert_eq!(
        browser.selected_feature,
        Some(offset_id),
        "expected OffsetSrf1 highlighted in browser"
    );
    let preview = world
        .state()
        .mirror_preview
        .expect("expected mirror preview");
    assert!(
        preview.request.included_surfaces.contains(&offset_id),
        "expected OffsetSrf1 in included_surfaces: {:?}",
        preview.request.included_surfaces
    );
    assert_mirror_ready(world);
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

#[then("the dialog closes and the part is displayed with Mirror1 in the browser")]
fn dialog_closes_and_part_displayed_with_mirror1(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MIRROR_WINDOW).is_none(),
        "expected Mirror dialog closed"
    );
    let browser = world.state().browser.expect("expected browser");
    assert!(browser.features.iter().any(|f| f.name == "Mirror1"));
    assert_eq!(
        browser.surface_bodies.len(),
        2,
        "expected original + mirrored surface body, saw {:?}",
        browser.surface_bodies
    );
    assert!(!world.app().window.scene_triangles.is_empty());
}

#[given("the user creates Mirror1 from Emboss1 across the YZ plane")]
fn create_mirror1_from_emboss1_yz(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    click_browser_item(world, "Emboss1");
    click_mirror_control(world, "YZ Plane");
    assert_mirror_ready(world);
    accept_mirror_and_wait(world);
    mirror1_appears_in_browser(world);
}

#[when("the user edits Mirror1, expands Creation Method, selects Adjust, and accepts")]
fn edit_mirror1_select_adjust_and_accept(world: &mut ApplicationWorld) {
    reopen_mirror1(world);
    click_mirror_control(world, ">> More");
    click_mirror_control(world, "Adjust");
    let preview = world
        .state()
        .mirror_preview
        .expect("expected mirror preview");
    assert!(
        matches!(preview.result, GuiMirrorPreview::Failed(_)),
        "expected Adjust failure preview, got {preview:?}"
    );
    click_mirror_control(world, "OK");
    world.pump(Vec::new());
}

#[then("an Edit Mirror Pattern Failure window reports that the edit failed")]
fn edit_mirror_pattern_failure_reports_failed(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(FAILURE_WINDOW).is_some(),
        "expected Edit Mirror Pattern Failure modal, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(FAILURE_WINDOW));
    assert!(
        text.contains("EditMirrorPatternfailed"),
        "expected failure headline in modal, saw {text}"
    );
}

#[when("the user expands the error tree through Part16 and Mirror1")]
fn expand_error_tree_part16_and_mirror1(world: &mut ApplicationWorld) {
    let part_label = world
        .state()
        .browser
        .map(|b| super::super::world::squeezed(&b.name))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "Part16".to_string());
    let root_center = world.run_in_window(FAILURE_WINDOW, &part_label).center();
    world.click(super::super::diagnostics::pointer_pixels(root_center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let mirror_center = world.run_in_window(FAILURE_WINDOW, "Mirror1").center();
    world.click(super::super::diagnostics::pointer_pixels(mirror_center));
    for _ in 0..3 {
        world.pump(Vec::new());
    }
}

#[then("it reports that one or more feature occurrences failed to execute")]
fn error_tree_reports_occurrences_failed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(FAILURE_WINDOW));
    assert!(
        text.contains("Oneormorefeatureoccurrencesfailedtoexecute"),
        "expected occurrence failure message in modal, saw {text}"
    );
}

#[when("the user cancels the failure window")]
fn cancel_failure_window(world: &mut ApplicationWorld) {
    let center = world.run_in_window(FAILURE_WINDOW, "Cancel").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the MCAD Software returns to the part display")]
fn returns_to_part_display(world: &mut ApplicationWorld) {
    assert!(super::super::diagnostics::window_geometry(FAILURE_WINDOW).is_none());
    assert!(super::super::diagnostics::window_geometry(MIRROR_WINDOW).is_none());
    assert!(
        super::super::diagnostics::window_geometry("Edit Sketch Driven Pattern Failure").is_none()
    );
    assert!(super::super::diagnostics::window_geometry("Sketch Driven Pattern").is_none());
    let browser = world.state().browser.expect("expected browser");
    assert!(
        browser
            .features
            .iter()
            .any(|f| f.name == "Mirror1" || f.name == "Sketch Driven Pattern1")
    );
    assert!(!world.app().window.scene_triangles.is_empty());
}

#[given("the user creates Mirror1 from Chamfer1 across the YZ origin plane")]
fn create_mirror1_from_chamfer1_yz(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    click_browser_item(world, "Chamfer1");
    click_mirror_control(world, "YZ Plane");
    assert_mirror_ready(world);
    accept_mirror_and_wait(world);
}

#[given("Mirror1 is open and its YZ Plane is highlighted")]
fn mirror1_open_with_yz_highlighted(world: &mut ApplicationWorld) {
    reopen_mirror1(world);
    assert_origin_plane_selected(world, GuiMirrorOriginPlane::Yz);
}

#[when("the user chooses the XZ Plane shortcut")]
fn choose_xz_plane_shortcut(world: &mut ApplicationWorld) {
    click_mirror_control(world, "XZ Plane");
}

#[then("the plane highlight and mirror preview change")]
fn plane_highlight_and_preview_change(world: &mut ApplicationWorld) {
    assert_origin_plane_selected(world, GuiMirrorOriginPlane::Xz);
    assert_mirror_ready(world);
    let planes = world.app().owner.datum_planes().unwrap();
    assert!(
        planes.planes.iter().any(|p| {
            // XZ plane lies at y == 0 (all corners have y ≈ 0).
            p.corners.iter().all(|c| c[1].abs() < 1e-4)
        }),
        "expected XZ plane preview overlay, saw {:?}",
        planes.planes
    );
}

#[when("the user accepts and reopens Mirror1")]
fn accept_and_reopen_mirror1(world: &mut ApplicationWorld) {
    accept_mirror_and_wait(world);
    reopen_mirror1(world);
}

#[then("XZ Plane is highlighted and its plane preview is displayed")]
fn xz_highlighted_and_preview_displayed(world: &mut ApplicationWorld) {
    plane_highlight_and_preview_change(world);
}

#[given("a new Mirror dialog is open in feature mode with no selections")]
fn new_mirror_dialog_open_no_selections(world: &mut ApplicationWorld) {
    open_mirror_ribbon(world);
    assert_mirror_mode(world, GuiMirrorMode::Features);
    let preview = world
        .state()
        .mirror_preview
        .expect("expected initial mirror preview state");
    assert!(preview.request.sources.is_empty());
    assert!(preview.request.plane_ref.is_none());
}

#[then("the plane is highlighted and OK remains disabled")]
#[then("the plane remains highlighted and OK is disabled")]
fn plane_highlighted_and_ok_disabled(world: &mut ApplicationWorld) {
    assert_origin_plane_selected(world, GuiMirrorOriginPlane::Yz);
    assert!(!world.run_is_enabled("OK"), "expected OK disabled");
}

#[when("the user selects Chamfer1")]
fn select_chamfer1_in_browser(world: &mut ApplicationWorld) {
    click_browser_item(world, "Chamfer1");
}

#[then("OK becomes enabled")]
fn ok_becomes_enabled(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry("Load Line Types").is_some() {
        assert_eq!(
            world.run_in_window("Load Line Types", "OK").alpha,
            u8::MAX,
            "expected Load Line Types OK enabled"
        );
        return;
    }
    if super::super::diagnostics::window_geometry("Uncrease").is_some()
        || super::super::diagnostics::window_geometry("Crease").is_some()
        || super::super::diagnostics::window_geometry("Fillet").is_some()
        || super::super::diagnostics::window_geometry("Break Out").is_some()
        || super::super::diagnostics::window_geometry("3D Intersection Curve").is_some()
    {
        assert!(world.run_is_enabled("OK"), "expected OK enabled");
        return;
    }
    if diagnostics::window_geometry("Flatten").is_some() {
        let flatten = world
            .state()
            .freeform_flatten
            .expect("expected active freeform_flatten state");
        assert!(flatten.preview_ready, "expected Flatten preview ready");
    } else {
        assert_mirror_ready(world);
    }
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
}

#[when("the user switches to solid-body mode and then back to feature mode")]
fn switch_solid_and_back_to_feature_mode(world: &mut ApplicationWorld) {
    click_mirror_control(world, "Mirror Solid");
    assert_mirror_mode(world, GuiMirrorMode::Solid);
    click_mirror_control(world, "Mirror Features");
    assert_mirror_mode(world, GuiMirrorMode::Features);
}
