// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for live Wayland BDD scenarios in viewport-feature-picking.feature.
use super::super::super::*;
use oblikovati_viewport::{ViewportCamera, ViewportEvent, ViewportInput, ViewportNavigation};

pub(super) const BEND_WINDOW: &str = "Bend Part";
pub(super) const FILLET_WINDOW: &str = "Fillet";

pub(super) fn click_with_motion(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.click(position);
    world.pump(Vec::new());
}

pub(super) fn right_click_with_motion(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.right_click(position);
    world.pump(Vec::new());
}

pub(super) fn click_window_control(world: &mut ApplicationWorld, window: &str, label: &str) {
    let squeezed = super::super::super::world::squeezed(label);
    let center = world.run_in_window(window, &squeezed).center();
    click_with_motion(
        world,
        super::super::super::diagnostics::pointer_pixels(center),
    );
    world.pump(Vec::new());
}

pub(super) fn open_fixture_copy(world: &mut ApplicationWorld, relative: &str) {
    let source = super::super::super::scenario_root().join(relative);
    let copy = world
        .scratch_folder()
        .join(source.file_name().expect("expected fixture filename"));
    std::fs::copy(&source, &copy).unwrap_or_else(|e| {
        panic!(
            "copy fixture {} -> {}: {e}",
            source.display(),
            copy.display()
        )
    });
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
}

pub(super) fn frame_isometric(world: &mut ApplicationWorld) {
    let (min, max) = scene_bounds(world);
    let center = [
        f64::from((min[0] + max[0]) * 0.5),
        f64::from((min[1] + max[1]) * 0.5),
        f64::from((min[2] + max[2]) * 0.5),
    ];
    let span = f64::from((max[0] - min[0]).max(max[1] - min[1]).max(max[2] - min[2])).max(1.0);
    let dist = span * 80.0;
    let camera = ViewportCamera {
        eye: [center[0] + dist, center[1] - dist, center[2] + dist],
        target: center,
        up: [0.0, 0.0, 1.0],
        scale: span * 2.4,
        near: 1.0,
        far: dist * 4.0,
        perspective: false,
    };
    world.app().window.set_view_camera(camera).unwrap();
    world.pump(Vec::new());
}

pub(super) fn frame_top_clear_of_panel(world: &mut ApplicationWorld) {
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.30 },
    )
    .unwrap();
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Pan([340, 0]),
    )
    .unwrap();
    world.pump(Vec::new());
}

pub(super) fn pan_clear_of_panel(world: &mut ApplicationWorld) {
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

pub(super) fn scene_bounds(world: &mut ApplicationWorld) -> ([f32; 3], [f32; 3]) {
    let mut min = [f32::INFINITY; 3];
    let mut max = [f32::NEG_INFINITY; 3];
    for tri in &world.app().window.scene_triangles {
        for vertex in tri.positions {
            for axis in 0..3 {
                min[axis] = min[axis].min(vertex[axis]);
                max[axis] = max[axis].max(vertex[axis]);
            }
        }
    }
    assert!(min[0].is_finite(), "expected non-empty solid scene bounds");
    (min, max)
}

pub(super) fn open_bend_part_from_ribbon(world: &mut ApplicationWorld) {
    super::super::super::ribbon_panel_expansion::click_expansion_arrow(world, "Modify");
    world.pump(Vec::new());
    world.pump(Vec::new());
    let run = world
        .run_in_window("##ribbon-additional-PartModify", "BendPart")
        .center();
    click_with_motion(world, super::super::super::diagnostics::pointer_pixels(run));
    world.pump(Vec::new());
    assert!(
        super::super::super::diagnostics::window_geometry(BEND_WINDOW).is_some(),
        "expected Bend Part panel to open, saw {}",
        world.text()
    );
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point)
        .unwrap_or_else(|e| panic!("project {point:?}: {e}"));
    click_with_motion(world, pixel);
    pixel
}

pub(super) fn expect_popup_item<'a>(
    world: &'a ApplicationWorld,
    label: &str,
) -> &'a super::super::super::diagnostics::RenderedRun {
    let wanted = super::super::super::world::squeezed(label);
    world
        .frame
        .runs
        .iter()
        .rev()
        .find(|row| world.frame.is_popup_row(row) && row.text == wanted)
        .unwrap_or_else(|| {
            panic!(
                "expected popup item {label:?} ({wanted:?}), saw {}",
                world.text()
            )
        })
}

pub(super) fn expect_face_selected_visuals(world: &mut ApplicationWorld) {
    use crate::{HeadWindow, HeadWork};
    assert!(world.state().model_face_chosen, "expected a selected face");
    let capture = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let windows = super::super::super::diagnostics::window_occlusions();
    assert!(
        super::super::super::solid_visibility::visible_selected_face_fill(&capture, &windows),
        "expected cyan/teal selected face fill"
    );
    let boundary = world.app().owner.selected_browser_outline();
    assert!(
        !boundary.is_empty(),
        "expected selected face boundary outline"
    );
    assert!(
        boundary.iter().any(|[first, last]| {
            let middle = std::array::from_fn(|axis| (first[axis] + last[axis]) * 0.5);
            world
                .app()
                .window
                .model_pixel(middle)
                .is_ok_and(|pt| near_highlight_pixel(&capture, &windows, pt))
        }),
        "expected highlighted pixel on the selected face boundary"
    );
}

pub(super) fn expect_edge_highlighted_visuals(world: &mut ApplicationWorld, hovered: bool) {
    use crate::{HeadWindow, HeadWork};
    assert_eq!(
        world.state().selected_edge_count,
        1,
        "expected 1 selected edge"
    );
    let capture = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let windows = super::super::super::diagnostics::window_occlusions();
    let outlines = world.app().owner.selected_edge_outlines();
    assert!(!outlines.is_empty(), "expected selected edge outline");
    let found = outlines.iter().flatten().any(|[first, last]| {
        let middle = std::array::from_fn(|axis| (first[axis] + last[axis]) * 0.5);
        world
            .app()
            .window
            .model_pixel(middle)
            .is_ok_and(|pt| near_edge_pixel(&capture, &windows, pt, hovered))
    });
    assert!(found, "expected highlighted edge pixel (hovered={hovered})");
}

fn near_highlight_pixel(
    capture: &oblikovati_viewport::ViewportCapture,
    windows: &[[f32; 4]],
    [x, y]: [i32; 2],
) -> bool {
    near_edge_pixel(capture, windows, [x, y], true)
}

fn near_edge_pixel(
    capture: &oblikovati_viewport::ViewportCapture,
    windows: &[[f32; 4]],
    [x, y]: [i32; 2],
    bright: bool,
) -> bool {
    let [width, height] = capture.extent.map(|side| side as i32);
    (y - 4..=y + 4)
        .filter(|row| (0..height).contains(row))
        .any(|row| {
            (x - 4..=x + 4)
                .filter(|col| (0..width).contains(col))
                .any(|col| {
                    if windows.iter().any(|&[l, t, r, b]| {
                        (l..r).contains(&(col as f32)) && (t..b).contains(&(row as f32))
                    }) {
                        return false;
                    }
                    let offset = ((row * width + col) * 4) as usize;
                    let [r, g, b] = capture.rgba[offset..offset + 3].try_into().unwrap();
                    if bright {
                        g > 120 && g > r.saturating_add(32) && b > r.saturating_add(20)
                    } else {
                        (g > 100 || b > 100) && b > r.saturating_add(20)
                    }
                })
        })
}
