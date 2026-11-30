// SPDX-License-Identifier: GPL-2.0-only
//! Native Wayland BDD bindings for `viewport-feature-interaction.feature`.
use super::*;
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportNavigation, ViewportPhysicalKey};

const FILLET_WINDOW: &str = "Fillet";

#[given("the user opens Fillet with its edge selector empty")]
fn open_fillet_empty(world: &mut ApplicationWorld) {
    pan_clear_of_fillet_panel(world);
    click_ribbon_text(world, "Fillet");
    assert!(
        diagnostics::window_geometry(FILLET_WINDOW).is_some(),
        "expected Fillet panel to open, saw {}",
        world.text()
    );
    assert_eq!(world.state().selected_edge_count, 0);
    assert!(!world.state().extrude_preview_active);
    let text = world::squeezed(&world.window_text(FILLET_WINDOW));
    assert!(
        text.contains("SelectEdges"),
        "expected empty Fillet edge selector, saw {text}"
    );
}

#[given("the user opens Fillet with its edge selector empty and sets a 2 mm radius")]
fn open_fillet_empty_with_2mm_radius(world: &mut ApplicationWorld) {
    open_fillet_empty(world);
    replace_fillet_radius(world, "2 mm");
    let text = world::squeezed(&world.window_text(FILLET_WINDOW));
    assert!(
        text.contains("2mm"),
        "expected 2 mm radius in Fillet panel, saw {text}"
    );
}

#[given("the fixture's upper front edge is visible and eligible")]
fn upper_front_edge_is_visible_and_eligible(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected model browser");
    assert_eq!(browser.bodies.len(), 1, "expected one solid body");
    let (_, pixel) = upper_front_edge_target(world);
    assert!(
        !pixel_covered_by_windows(pixel, &diagnostics::window_occlusions()),
        "upper front edge pixel {pixel:?} is covered by a dialog window"
    );
}

#[when("the user clicks that edge")]
#[when("the user picks that edge")]
fn pick_upper_front_edge(world: &mut ApplicationWorld) {
    let (point, pixel) = upper_front_edge_target(world);
    motion_then_click(world, pixel);
    world.pump(Vec::new());
    assert_eq!(
        world.state().selected_edge_count,
        1,
        "expected clicking upper front edge at {point:?} ({pixel:?}) to select 1 edge"
    );
}

#[then("the field reports 1 Edge")]
fn field_reports_one_edge(world: &mut ApplicationWorld) {
    assert_eq!(world.state().selected_edge_count, 1);
    let text = world::squeezed(&world.window_text(FILLET_WINDOW));
    assert!(
        text.contains("1Edge"),
        "expected 1 Edge in Fillet panel, saw {text}"
    );
}

#[then("the selected region and preview are highlighted in the viewport")]
fn selected_region_and_preview_highlighted(world: &mut ApplicationWorld) {
    assert!(world.state().extrude_preview_active);
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(
        solid_visibility::visible_preview_fill(&capture, &windows)
            || solid_visibility::visible_replacement_preview_fill(&capture, &windows),
        "expected highlighted fillet preview pixels in the viewport"
    );
    world.save_capture("viewport-feature-interaction-fillet-preview");
}

#[given("the user opens Fillet, sets a 2 mm radius and selects the fixture's upper front edge")]
fn open_fillet_set_radius_and_pick_edge(world: &mut ApplicationWorld) {
    open_fillet_empty_with_2mm_radius(world);
    upper_front_edge_is_visible_and_eligible(world);
    pick_upper_front_edge(world);
}

#[given("Fillet displays a valid preview")]
fn fillet_displays_valid_preview(world: &mut ApplicationWorld) {
    assert!(world.state().extrude_preview_active);
    assert_eq!(world.state().selected_edge_count, 1);
    assert!(world.run_is_enabled("OK"), "expected Fillet OK enabled");
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    assert!(
        solid_visibility::visible_preview_fill(&capture, &windows)
            || solid_visibility::visible_replacement_preview_fill(&capture, &windows),
        "expected valid fillet preview fill in the viewport"
    );
}

fn pan_clear_of_fillet_panel(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.35 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([380, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

fn motion_then_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.click(position);
    world.pump(Vec::new());
}

fn click_ribbon_text(world: &mut ApplicationWorld, label: &str) {
    let pixel = diagnostics::pointer_pixels(world.run(label).center());
    motion_then_click(world, pixel);
    world.pump(Vec::new());
}

fn replace_fillet_radius(world: &mut ApplicationWorld, value: &str) {
    let row = world.run_in_window(FILLET_WINDOW, "Radius").clone();
    let (origin, size) = diagnostics::window_geometry(FILLET_WINDOW).unwrap();
    let field = diagnostics::pointer_pixels([origin[0] + size[0] * 0.72, row.center()[1]]);
    motion_then_click(world, field);
    world.key(ViewportPhysicalKey::A, true);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Backspace, false);
    world.pump(Vec::new());
    world.type_text(value);
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Tab, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn upper_front_edge_target(world: &mut ApplicationWorld) -> ([f64; 3], [i32; 2]) {
    let midpoints = upper_edge_midpoints(world);
    let windows = diagnostics::window_occlusions();
    midpoints
        .into_iter()
        .filter_map(|point| {
            let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point).ok()?;
            (!pixel_covered_by_windows(pixel, &windows)).then_some((point, pixel))
        })
        .max_by_key(|(_, pixel)| pixel[1])
        .expect("expected a visible unoccluded upper edge on the fixture solid")
}

fn upper_edge_midpoints(world: &mut ApplicationWorld) -> Vec<[f64; 3]> {
    let doc = world.active_id();
    let app = world.app();
    let ws = app.owner.documents().workspace();
    let session = ws.session(doc).unwrap();
    let guid = ws.identity(doc).unwrap().internal_name;
    let eval = app.owner.part_scenes_current(doc).unwrap();
    let body = eval.ordered_bodies().next().expect("expected solid body");
    let mut segments = Vec::new();
    for key in body.edge_reference_keys(session.history(), guid).unwrap() {
        if let Ok(segs) = body.edge_display_segments(session.history(), guid, &key, 0.02)
            && !segs.is_empty()
        {
            let start = segs[0][0];
            let end = segs[segs.len() - 1][1];
            let mid = segs[segs.len() / 2];
            let midpoint = [
                (mid[0][0] + mid[1][0]) * 0.5,
                (mid[0][1] + mid[1][1]) * 0.5,
                (mid[0][2] + mid[1][2]) * 0.5,
            ];
            segments.push((start, end, midpoint));
        }
    }
    let max_z = segments
        .iter()
        .flat_map(|(a, b, _)| [a[2], b[2]])
        .fold(f64::NEG_INFINITY, f64::max);
    segments
        .into_iter()
        .filter(|(a, b, _)| (a[2] - max_z).abs() < 1e-3 && (b[2] - max_z).abs() < 1e-3)
        .map(|(_, _, midpoint)| midpoint)
        .collect()
}

fn pixel_covered_by_windows(pixel: [i32; 2], windows: &[[f32; 4]]) -> bool {
    let x = pixel[0] as f32;
    let y = pixel[1] as f32;
    windows
        .iter()
        .any(|w| x >= w[0] && x < w[2] && y >= w[1] && y < w[3])
}
