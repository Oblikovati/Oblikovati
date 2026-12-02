// SPDX-License-Identifier: GPL-2.0-only
//! Shared UI, geometry, and framebuffer helpers for `features/sketch/explode-block`.
use super::super::super::{ApplicationWorld, diagnostics};
use oblikovati_model::{
    document_sketch::{SketchBlockDefinition, SketchBlockInstance},
    history::DocumentSnapshot,
};
use oblikovati_viewport::{ViewportCapture, ViewportNavigation};

#[derive(Clone, Copy, Debug)]
pub(super) enum ColorKind {
    Cyan,
    Purple,
    Red,
}

pub(super) fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn fit_view(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .navigate(ViewportNavigation::Fit { margin: 0.25 })
        .unwrap();
    settle(world);
}

pub(super) fn active_snapshot(
    world: &mut ApplicationWorld,
) -> (crate::HeadSketchEdit, DocumentSnapshot) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch edit");
    let snapshot = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("active session")
        .snapshot()
        .clone();
    (edit, snapshot)
}

pub(super) fn block_definition(world: &mut ApplicationWorld, name: &str) -> SketchBlockDefinition {
    let (_, snapshot) = active_snapshot(world);
    snapshot
        .sketches
        .block_definitions()
        .iter()
        .find(|def| def.name() == name)
        .unwrap_or_else(|| panic!("expected block definition {name:?}"))
        .clone()
}

pub(super) fn block_instance(world: &mut ApplicationWorld, label: &str) -> SketchBlockInstance {
    let (edit, snapshot) = active_snapshot(world);
    let id = world
        .state()
        .browser
        .as_ref()
        .expect("browser")
        .block_instances
        .iter()
        .find(|row| format!("{}:{}", row.definition, row.ordinal) == label)
        .unwrap_or_else(|| panic!("expected browser block instance {label:?}"))
        .id;
    snapshot
        .sketches
        .get(edit.sketch)
        .expect("edited sketch")
        .block_instances()
        .iter()
        .find(|inst| inst.id() == id)
        .unwrap_or_else(|| panic!("expected model block instance {label:?}"))
        .clone()
}

pub(super) fn explode_browser_instance(world: &mut ApplicationWorld, label: &str) {
    let row = world.run(label).center();
    world.right_click(diagnostics::pointer_pixels(row));
    world.click_text("Explode");
    settle(world);
}

pub(super) fn clear_canvas_selection(world: &mut ApplicationWorld) {
    world.click([1150, 650]);
    settle(world);
}

pub(super) fn capture_viewport(world: &mut ApplicationWorld) -> ViewportCapture {
    super::super::super::capture_framebuffer(&mut world.app().window.native)
}

pub(super) fn expect_color(world: &mut ApplicationWorld, pixel: [i32; 2], color: ColorKind) {
    let capture = capture_viewport(world);
    let found = (-4..=4).any(|dy| {
        (-4..=4).any(|dx| pixel_matches(&capture, [pixel[0] + dx, pixel[1] + dy], color))
    });
    assert!(found, "expected {color:?} near {pixel:?}");
}

pub(super) fn pixel_matches(capture: &ViewportCapture, [x, y]: [i32; 2], color: ColorKind) -> bool {
    let Some([r, g, b]) = sample_rgb(capture, [x, y]) else {
        return false;
    };
    match color {
        ColorKind::Cyan => g > 150 && b > 150 && r < 80,
        ColorKind::Purple => r > 80 && b > 80 && g < 60,
        ColorKind::Red => r > 150 && g < 80 && b < 80,
    }
}

pub(super) fn sample_rgb(capture: &ViewportCapture, [x, y]: [i32; 2]) -> Option<[u8; 3]> {
    let x = usize::try_from(x).ok()?;
    let y = usize::try_from(y).ok()?;
    if x >= capture.extent[0] as usize || y >= capture.extent[1] as usize {
        return None;
    }
    let at = (y * capture.extent[0] as usize + x) * 4;
    Some([capture.rgba[at], capture.rgba[at + 1], capture.rgba[at + 2]])
}

pub(super) fn pixel_area_changed(
    before: &ViewportCapture,
    after: &ViewportCapture,
    center: [i32; 2],
) -> bool {
    (-4..=4).any(|dy| {
        (-4..=4).any(|dx| {
            let p = [center[0] + dx, center[1] + dy];
            match (sample_rgb(before, p), sample_rgb(after, p)) {
                (Some(a), Some(b)) => {
                    a[0].abs_diff(b[0]) > 25 || a[1].abs_diff(b[1]) > 25 || a[2].abs_diff(b[2]) > 25
                }
                _ => false,
            }
        })
    })
}

pub(super) fn sample_rect_circle_pixels(world: &mut ApplicationWorld) -> [[i32; 2]; 2] {
    let geometry = world
        .observed_sketch
        .as_ref()
        .map(|s| s.geometry.clone())
        .unwrap_or_else(|| world.edited_geometry());
    let line = geometry.lines()[0];
    let [a, b] = line
        .endpoints
        .map(|id| geometry.point(id).expect("endpoint").position);
    let circle = geometry.circles()[0];
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    let points = [
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0],
        [center[0] + circle.radius, center[1]],
    ];
    points.map(|point| world.sketch_pixel_of(point))
}
