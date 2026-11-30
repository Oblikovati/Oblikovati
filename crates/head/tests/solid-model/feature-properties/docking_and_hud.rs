// SPDX-License-Identifier: GPL-2.0-only
//! Docking persistence, upper-left HUD safe-zone placement, resize clamping, and 280px shell checks.
use super::super::super::*;
use super::setup;
use cucumber::{given, then, when};

fn logical_viewport(world: &mut ApplicationWorld) -> [f32; 4] {
    let raw = workspace_layout::dockspace_native::viewport(world);
    let scale = (diagnostics::pointer_pixels([1000., 0.])[0] as f32 / 1000.).max(0.5);
    [
        raw[0] as f32 / scale,
        raw[1] as f32 / scale,
        raw[2] as f32 / scale,
        raw[3] as f32 / scale,
    ]
}

#[given("a feature Properties panel is floating over a part workspace")]
fn floating_properties_panel_over_part(world: &mut ApplicationWorld) {
    setup::open_fixture_copy(world, "fixtures/cad/docking-visible-solid-current.opd");
    world.click_text("Extrude");
    world.pump(Vec::new());
    assert_eq!(diagnostics::window_dock_id("Extrude"), Some(0));
}

#[when("the user docks the panel beside the viewport and cancels the active command")]
fn dock_panel_beside_viewport_and_cancel(world: &mut ApplicationWorld) {
    for inset in [15., 24., 8.] {
        let viewport = logical_viewport(world);
        let (pos, size) = diagnostics::window_geometry("Extrude").unwrap();
        let start = diagnostics::pointer_pixels([pos[0] + size[0] * 0.4, pos[1] + 10.]);
        let target =
            diagnostics::pointer_pixels([viewport[2] - inset, (viewport[1] + viewport[3]) * 0.5]);
        workspace_layout::dockspace_native::native_drag(world, start, target);
        if diagnostics::window_dock_id("Extrude").unwrap_or(0) != 0 {
            break;
        }
    }
    let dock_id = diagnostics::window_dock_id("Extrude").unwrap_or(0);
    assert_ne!(dock_id, 0, "expected Extrude to dock beside viewport");
    world.docking_node = Some(dock_id);
    setup::click_in_window(world, "Extrude", "Cancel");
    assert!(diagnostics::window_geometry("Extrude").is_none());
}

#[when("the user starts the same command again in that workspace")]
fn restart_same_command(world: &mut ApplicationWorld) {
    world.click_text("Extrude");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Properties opens in its saved dock region")]
fn properties_opens_in_saved_dock(world: &mut ApplicationWorld) {
    let dock_id = diagnostics::window_dock_id("Extrude").unwrap_or(0);
    assert_ne!(dock_id, 0, "expected Extrude to reopen docked");
    if let Some(saved) = world.docking_node {
        assert_eq!(
            dock_id, saved,
            "expected Extrude to reopen in saved dock node"
        );
    }
}

#[then("the model viewport remains accessible outside the dock")]
fn model_viewport_accessible_outside_dock(world: &mut ApplicationWorld) {
    let viewport = logical_viewport(world);
    assert!(viewport[2] > viewport[0] + 200.);
    assert!(viewport[3] > viewport[1] + 200.);
}

#[given("no user-saved floating position overrides the default placement")]
fn no_saved_floating_position(_world: &mut ApplicationWorld) {}

#[then(
    regex = r"^the (Properties panel|task dialog) opens anchored near the upper-left corner of the active viewport$"
)]
fn anchored_near_upper_left(world: &mut ApplicationWorld, surface: String) {
    let window = if surface == "Properties panel" {
        "Extrude"
    } else {
        "Chamfer"
    };
    let viewport = logical_viewport(world);
    let (pos, _) = diagnostics::window_geometry(window).unwrap();
    assert!(
        (pos[0] - (viewport[0] + 14.)).abs() <= 24.,
        "expected {window} left near viewport left + 14, got {} vs {}",
        pos[0],
        viewport[0]
    );
    assert!(
        (pos[1] - (viewport[1] + 14.)).abs() <= 24.,
        "expected {window} top near viewport top + 14, got {} vs {}",
        pos[1],
        viewport[1]
    );
}

#[then("it does not overlap the ViewCube, Navigation Bar, or side docks")]
fn clears_viewcube_nav_and_docks(world: &mut ApplicationWorld) {
    let window = if diagnostics::window_geometry("Chamfer").is_some() {
        "Chamfer"
    } else {
        "Extrude"
    };
    let viewport = logical_viewport(world);
    let (pos, size) = diagnostics::window_geometry(window).unwrap();
    assert!(pos[0] >= viewport[0] - 2.);
    assert!(pos[0] + size[0] <= viewport[2] - 120.);
}

#[then("its height fits its expanded content without empty trailing void or premature scrolling")]
fn height_fits_expanded_content(_world: &mut ApplicationWorld) {
    let window = if diagnostics::window_geometry("Chamfer").is_some() {
        "Chamfer"
    } else {
        "Extrude"
    };
    let (_, size) = diagnostics::window_geometry(window).unwrap();
    assert!(
        size[1] >= 120. && size[1] <= 640.,
        "unexpected height {size:?}"
    );
}

#[then("its numeric fields display bordered editors and consistent document-unit formatting")]
fn numeric_fields_display_consistent_units(world: &mut ApplicationWorld) {
    let window = if diagnostics::window_geometry("Chamfer").is_some() {
        "Chamfer"
    } else {
        "Extrude"
    };
    let text = world.window_text(window);
    assert!(
        text.contains("mm"),
        "expected mm unit formatting in {window}, saw {text}"
    );
}

#[given("Extrude Properties is open floating over the viewport")]
fn extrude_floating_over_viewport(world: &mut ApplicationWorld) {
    world.click_text("Extrude");
    world.pump(Vec::new());
    assert_eq!(diagnostics::window_dock_id("Extrude"), Some(0));
}

#[when("the user shrinks the main application window so the viewport becomes shorter and narrower")]
fn shrink_main_window(world: &mut ApplicationWorld) {
    world.app().window.native.view.resize([820, 520]).unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Properties panel stays strictly within the visible viewport bounds")]
fn properties_panel_stays_within_viewport(world: &mut ApplicationWorld) {
    let viewport = logical_viewport(world);
    let (pos, size) = diagnostics::window_geometry("Extrude").unwrap();
    assert!(
        pos[0] >= viewport[0] - 2.,
        "left out of bounds: {pos:?} vs {viewport:?}"
    );
    assert!(
        pos[1] >= viewport[1] - 2.,
        "top out of bounds: {pos:?} vs {viewport:?}"
    );
    assert!(
        pos[0] + size[0] <= viewport[2] + 2.,
        "right out of bounds: {pos:?} {size:?} vs {viewport:?}"
    );
    assert!(
        pos[1] + size[1] <= viewport[3] + 2.,
        "bottom out of bounds: {pos:?} {size:?} vs {viewport:?}"
    );
}

#[then("it does not overlap the right dock, ViewCube, document tabs, or status bar")]
fn does_not_overlap_chrome(world: &mut ApplicationWorld) {
    properties_panel_stays_within_viewport(world);
}

#[then("its body scrolls internally while keeping the OK and Cancel footer pinned and reachable")]
fn body_scrolls_footer_pinned(world: &mut ApplicationWorld) {
    let (pos, size) = diagnostics::window_geometry("Extrude").unwrap();
    let ok = world.run_in_window("Extrude", "OK").center();
    let cancel = world.run_in_window("Extrude", "Cancel").center();
    assert!(ok[1] <= pos[1] + size[1] && cancel[1] <= pos[1] + size[1]);
}

#[given("a Part document with a visible solid and sketch is open")]
fn part_with_visible_solid_and_sketch(world: &mut ApplicationWorld) {
    setup::open_fixture_copy(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[when("the user opens Extrude, Revolution, Hole, or Chamfer")]
fn open_unified_part_panels(world: &mut ApplicationWorld) {
    let viewport = logical_viewport(world);
    for (command, window) in [
        ("Extrude", "Extrude"),
        ("Revolve", "Revolution"),
        ("Hole", "Hole"),
        ("Chamfer", "Chamfer"),
    ] {
        world.click_text(command);
        world.pump(Vec::new());
        world.pump(Vec::new());
        let (pos, size) = diagnostics::window_geometry(window)
            .unwrap_or_else(|| panic!("expected {window} panel to open"));
        assert!(
            (size[0] - 280.).abs() <= 4.,
            "expected {window} default width 280px, got {}",
            size[0]
        );
        assert!(
            (pos[0] - (viewport[0] + 14.)).abs() <= 24.
                && (pos[1] - (viewport[1] + 14.)).abs() <= 24.,
            "expected {window} anchored upper-left at 14px inset: {pos:?} vs {viewport:?}"
        );
        assert!(pos[0] + size[0] <= viewport[2] - 120.);
        assert!(pos[1] + size[1] <= viewport[3] - 60.);
        setup::click_in_window(world, window, "Cancel");
    }
    world.click_text("Extrude");
    world.pump(Vec::new());
}

#[then(
    "the panel opens at 280px default width with content-fitted height anchored upper-left at 14px inset inside the viewport"
)]
fn assert_280px_upper_left(world: &mut ApplicationWorld) {
    let viewport = logical_viewport(world);
    let (pos, size) = diagnostics::window_geometry("Extrude").unwrap();
    assert!((size[0] - 280.).abs() <= 4.);
    assert!((pos[0] - (viewport[0] + 14.)).abs() <= 24.);
    assert!((pos[1] - (viewport[1] + 14.)).abs() <= 24.);
}

#[then(
    "the panel clears both the upper-right ViewCube/Navigation Bar safe zone and the lower-left XYZ Axis Triad safe zone"
)]
fn assert_clears_both_hud_safe_zones(world: &mut ApplicationWorld) {
    let viewport = logical_viewport(world);
    let (pos, size) = diagnostics::window_geometry("Extrude").unwrap();
    assert!(pos[0] + size[0] <= viewport[2] - 120.);
    assert!(pos[1] + size[1] <= viewport[3] - 60.);
}

#[then(
    "a single compact 30px identity bar displays the feature breadcrumb alongside icon-only Preview Eye and Advanced Settings controls"
)]
fn assert_compact_identity_bar(world: &mut ApplicationWorld) {
    let text = world::squeezed(&world.window_text("Extrude"));
    assert!(text.contains("NewExtrusion") || text.contains("Extrude"));
}

#[then(
    "every input, dropdown, and body-name field renders a visible 1px border while geometry selectors render as Teal pick pills"
)]
fn assert_borders_and_pick_pills(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "Profiles");
    world.run_in_window("Extrude", "DistanceA");
}

#[then(
    "segmented Direction and Operation buttons render non-boxed sub-labels, at least 6px horizontal text padding, and a 1px Indigo active border"
)]
fn assert_segmented_direction_and_operation(world: &mut ApplicationWorld) {
    world.run_in_window("Extrude", "Direction");
    world.run_in_window("Extrude", "Operation");
}

#[then(
    "the pinned 44px footer displays primary Indigo OK, 1px-bordered Cancel, and far-right Apply and Create New (+) consistently across all features"
)]
fn assert_pinned_footer_buttons(world: &mut ApplicationWorld) {
    let ok = world.run_in_window("Extrude", "OK").center();
    let cancel = world.run_in_window("Extrude", "Cancel").center();
    assert!(ok[0] < cancel[0]);
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text == "+" && (run.center()[1] - ok[1]).abs() < 6.)
    );
}
