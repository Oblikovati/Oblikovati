// SPDX-License-Identifier: GPL-2.0-only
//! Shared live-window helpers for `section-view.feature` (#4207).
use super::super::{ApplicationWorld, diagnostics};
use crate::HeadWork;
use oblikovati_viewport::{
    SECTION_CAP_COLOR, ViewportCamera, ViewportCapture, ViewportEvent, ViewportInput,
    ViewportPhysicalKey,
};
use std::path::PathBuf;
use std::sync::OnceLock;

pub(super) const TOOLBAR_WINDOW: &str = "Section View Toolbar##section-view-toolbar";
pub(super) const PROMPT_TITLE: &str = "Section View";
const FIXTURE_REL: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";
static SOLID_BOUNDS: OnceLock<[[f64; 3]; 2]> = OnceLock::new();

pub(super) fn fixture_source_path() -> PathBuf {
    let root = std::env::var_os("OBK_BDD_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/mnt/vininas-projects/MCAD-Scenarios"));
    root.join(FIXTURE_REL)
}

pub(super) fn open_disposable_extrusion_copy(world: &mut ApplicationWorld) -> PathBuf {
    let src = fixture_source_path();
    let dest = world.scratch_folder().join("extrusion-rect-8mm.opd");
    std::fs::copy(&src, &dest)
        .unwrap_or_else(|err| panic!("copy fixture {}: {err}", src.display()));
    world.open_fixture(&dest);
    world.pump(Vec::new());
    set_isometric_camera(world);
    dest
}

pub(super) fn set_isometric_camera(world: &mut ApplicationWorld) {
    let [lo, hi] = solid_bounds(world);
    let mid = std::array::from_fn(|i| (lo[i] + hi[i]) * 0.5);
    let span = (hi[0] - lo[0])
        .max(hi[1] - lo[1])
        .max(hi[2] - lo[2])
        .max(1.0);
    world
        .app()
        .window
        .native
        .view
        .set_camera(ViewportCamera {
            eye: [
                mid[0] - span * 2.2,
                mid[1] - span * 2.2,
                mid[2] + span * 1.8,
            ],
            target: mid,
            up: [0.0, 0.0, 1.0],
            scale: span * 2.2,
            ..Default::default()
        })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn solid_bounds(world: &mut ApplicationWorld) -> [[f64; 3]; 2] {
    *SOLID_BOUNDS.get_or_init(|| {
        world
            .app()
            .window
            .native
            .view
            .visible_presentation_bounds()
            .ok()
            .flatten()
            .unwrap_or([[-2.0, -1.25, 0.0], [2.0, 1.25, 0.8]])
    })
}

pub(super) fn top_face_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let [lo, hi] = solid_bounds(world);
    let mid = [(lo[0] + hi[0]) * 0.5, (lo[1] + hi[1]) * 0.5, hi[2]];
    world.app().window.native.view.model_pixel(mid).unwrap()
}

pub(super) fn side_face_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let [lo, hi] = solid_bounds(world);
    let pt = [lo[0], (lo[1] + hi[1]) * 0.5, (lo[2] + hi[2]) * 0.5];
    world.app().window.native.view.model_pixel(pt).unwrap()
}

/// Pump 1 motion frame before clicking so concurrent Wayland windows cannot steal focus.
pub(super) fn click_position(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.click(position);
    world.pump(Vec::new());
}

pub(super) fn click_label(world: &mut ApplicationWorld, label: &str) {
    let pos = diagnostics::pointer_pixels(world.run(label).center());
    click_position(world, pos);
}

pub(super) fn click_in_window(world: &mut ApplicationWorld, window: &str, label: &str) {
    let needle = super::super::world::squeezed(label);
    let pos = diagnostics::pointer_pixels(world.run_in_window(window, &needle).center());
    click_position(world, pos);
}

pub(super) fn expect_in_window(world: &ApplicationWorld, window: &str, label: &str) {
    let needle = super::super::world::squeezed(label);
    world.run_in_window(window, &needle);
}

pub(super) fn select_view_ribbon(world: &mut ApplicationWorld) {
    click_label(world, "View");
    world.expect_text("Section View");
}

pub(super) fn open_section_menu(world: &mut ApplicationWorld) {
    click_label(world, "Section View");
    world.expect_text("Half Section View");
}

pub(super) fn choose_section_mode(world: &mut ApplicationWorld, label: &str) {
    open_section_menu(world);
    click_label(world, label);
    world.pump(Vec::new());
}

pub(super) fn enter_toolbar_value(world: &mut ApplicationWorld, text: &str) {
    let (pos, size) = diagnostics::window_geometry(TOOLBAR_WINDOW)
        .expect("expected section-view toolbar geometry");
    let max = [pos[0] + size[0], pos[1] + size[1]];
    let field_run = world
        .frame
        .runs
        .iter()
        .find(|r| {
            r.minimum[0] >= pos[0] - 2.0
                && r.maximum[0] <= max[0] + 2.0
                && r.minimum[1] >= pos[1] - 2.0
                && r.maximum[1] <= max[1] + 2.0
                && r.text.contains('.')
                && (r.text.ends_with("mm") || r.text.ends_with("deg"))
        })
        .expect("expected numeric value field in section-view toolbar");
    let click_at = diagnostics::pointer_pixels(field_run.center());
    click_position(world, click_at);
    world.key(ViewportPhysicalKey::A, true);
    let events: Vec<_> = text
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn create_and_accept_half_section(world: &mut ApplicationWorld) {
    choose_section_mode(world, "Half Section View");
    let pt = top_face_pixel(world);
    click_position(world, pt);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(TOOLBAR_WINDOW).is_some(),
        "expected section toolbar after picking planar face"
    );
    click_in_window(world, TOOLBAR_WINDOW, "OK");
    world.pump(Vec::new());
}

pub(super) fn create_and_accept_quarter_section(world: &mut ApplicationWorld) {
    choose_section_mode(world, "Quarter Section View");
    let p1 = top_face_pixel(world);
    click_position(world, p1);
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(TOOLBAR_WINDOW).is_some(),
        "expected section toolbar after picking first face"
    );
    click_in_window(world, TOOLBAR_WINDOW, "Next >");
    world.pump(Vec::new());
    let p2 = side_face_pixel(world);
    click_position(world, p2);
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_in_window(world, TOOLBAR_WINDOW, "OK");
    world.pump(Vec::new());
}

pub(super) fn reopen_existing_section(world: &mut ApplicationWorld, mode_label: &str) {
    choose_section_mode(world, mode_label);
    world.expect_text("already exists");
    click_in_window(world, PROMPT_TITLE, "Yes");
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(TOOLBAR_WINDOW).is_some(),
        "expected section toolbar after choosing Yes"
    );
}

pub(super) fn capture_viewport(world: &mut ApplicationWorld) -> ViewportCapture {
    super::super::capture_framebuffer(&mut world.app().window.native)
}

pub(super) fn count_cap_pixels(world: &mut ApplicationWorld) -> usize {
    let bounds = world.viewport_bounds();
    let capture = capture_viewport(world);
    let _ = SECTION_CAP_COLOR;
    let width = capture.extent[0] as usize;
    let height = capture.extent[1] as usize;
    let x0 = (bounds[0] as usize + 120).min(width);
    let y0 = (bounds[1] as usize + 20).min(height);
    let x1 = ((bounds[0] + bounds[2]) as usize)
        .saturating_sub(140)
        .min(width);
    let y1 = ((bounds[1] + bounds[3]) as usize)
        .saturating_sub(120)
        .min(height);
    let mut count = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = (y * width + x) * 4;
            let px = &capture.rgba[idx..idx + 4];
            let (r, g, b) = (i32::from(px[0]), i32::from(px[1]), i32::from(px[2]));
            // Distinct unlit magenta-rose cut surface (even behind translucent blue plane overlays).
            if r > 110 && b > 80 && r > g + 45 && b > g + 35 {
                count += 1;
            }
        }
    }
    count
}

pub(super) fn count_section_plane_overlays(world: &mut ApplicationWorld) -> usize {
    world.app().owner.datum_planes().unwrap().planes.len()
}

pub(super) fn browser_feature_names(world: &mut ApplicationWorld) -> Vec<String> {
    world
        .state()
        .browser
        .map(|b| b.features.into_iter().map(|f| f.name).collect())
        .unwrap_or_default()
}
