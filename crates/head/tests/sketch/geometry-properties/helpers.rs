// SPDX-License-Identifier: GPL-2.0-only
//! Shared helpers for `features/sketch/geometry-properties`.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use oblikovati_model::sketch::{Sketch2D, SketchEntityId};
use oblikovati_session::selection::SketchPickTarget;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
    ViewportPhysicalKey,
};

pub(super) const FORMAT_EXPANSION_WINDOW: &str = "##ribbon-additional-Format";
pub(super) const COLOR_WINDOW: &str = "Color";

pub(super) fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Left);
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn synthetic_button(world: &mut ApplicationWorld, position: [i32; 2], button: ViewportButton) {
    let modifiers = ViewportModifiers::default();
    for events in [
        vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
        ],
        vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed: true,
                position,
                modifiers,
            }),
        ],
        vec![
            ViewportEvent::Focus(true),
            ViewportEvent::Input(ViewportInput::Motion {
                position,
                modifiers,
            }),
            ViewportEvent::Input(ViewportInput::Button {
                button,
                pressed: false,
                position,
                modifiers,
            }),
        ],
    ] {
        world.pump(events);
    }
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
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn open_start_fixture(world: &mut ApplicationWorld) {
    let path = scenario_root().join("fixtures/cad/geometry-properties/start.opd");
    world.open_fixture(&path);
    world.previous_document = Some(world.active_id());
    for _ in 0..4 {
        if world.app().owner.active_sketch_edit().is_some() {
            break;
        }
        let target = diagnostics::pointer_pixels(world.run("Sketch1").center());
        synthetic_right_click(world, target);
        if world.text().contains("EditSketch") {
            let edit = diagnostics::pointer_pixels(world.run("Edit Sketch").center());
            synthetic_click(world, edit);
            world.pump(Vec::new());
        }
    }
    assert!(
        world.app().owner.active_sketch_edit().is_some(),
        "expected Sketch1 to be active"
    );
    fit_view(world);
    world.expect_ready();
}

pub(super) fn line_endpoints(geometry: &Sketch2D, id: SketchEntityId) -> [[f64; 2]; 2] {
    let line = geometry.line(id).expect("expected line");
    [
        geometry.point(line.endpoints[0]).expect("p0").position,
        geometry.point(line.endpoints[1]).expect("p1").position,
    ]
}

fn line_midpoint(geometry: &Sketch2D, id: SketchEntityId) -> [f64; 2] {
    let [a, b] = line_endpoints(geometry, id);
    [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]
}

fn is_horizontal(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    let [a, b] = line_endpoints(geometry, id);
    (a[1] - b[1]).abs() < 1e-4 && (a[0] - b[0]).abs() > 1e-4
}

pub(super) fn first_rect_edges(geometry: &Sketch2D) -> Vec<SketchEntityId> {
    let mut xs: Vec<f64> = geometry
        .lines()
        .iter()
        .map(|l| line_midpoint(geometry, l.id)[0])
        .collect();
    xs.sort_by(f64::total_cmp);
    // First rectangle is the leftmost 4 edges; its max x is strictly below the second rectangle.
    let min_x = xs.first().copied().expect("non-empty sketch");
    let max_x = xs.last().copied().expect("non-empty sketch");
    let cutoff = min_x + (max_x - min_x) * 0.32;
    geometry
        .lines()
        .iter()
        .filter(|l| line_midpoint(geometry, l.id)[0] <= cutoff)
        .map(|l| l.id)
        .collect()
}

pub(super) fn first_rect_top_edge(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    first_rect_edges(&geometry)
        .into_iter()
        .filter(|&id| is_horizontal(&geometry, id))
        .max_by(|&a, &b| line_midpoint(&geometry, a)[1].total_cmp(&line_midpoint(&geometry, b)[1]))
        .expect("expected first rectangle top edge")
}

pub(super) fn first_rect_other_edge(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    let top = first_rect_top_edge(world);
    first_rect_edges(&geometry)
        .into_iter()
        .find(|&id| id != top && is_horizontal(&geometry, id))
        .expect("expected first rectangle bottom edge")
}

pub(super) fn upper_and_lower_segments(
    world: &mut ApplicationWorld,
) -> (SketchEntityId, SketchEntityId) {
    let geometry = world.edited_geometry();
    let mut rightmost: Vec<SketchEntityId> = geometry
        .lines()
        .iter()
        .filter(|l| is_horizontal(&geometry, l.id))
        .map(|l| l.id)
        .collect();
    rightmost.sort_by(|&a, &b| {
        line_midpoint(&geometry, b)[0].total_cmp(&line_midpoint(&geometry, a)[0])
    });
    let mut pair = vec![rightmost[0], rightmost[1]];
    pair.sort_by(|&a, &b| {
        line_midpoint(&geometry, b)[1].total_cmp(&line_midpoint(&geometry, a)[1])
    });
    (pair[0], pair[1])
}

pub(super) fn select_line_away_from_glyphs(world: &mut ApplicationWorld, id: SketchEntityId) {
    let geometry = world.edited_geometry();
    let [a, b] = line_endpoints(&geometry, id);
    for t in [0.28, 0.72, 0.35, 0.65] {
        let pt = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        let px = world.sketch_pixel_of(pt);
        synthetic_click(world, px);
        if selected_picks(world) == vec![SketchPickTarget::Entity(id)] {
            return;
        }
    }
    panic!(
        "expected entity {id:?} to be selected, got {:?}",
        selected_picks(world)
    );
}

pub(super) fn selected_picks(world: &mut ApplicationWorld) -> Vec<SketchPickTarget> {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active sketch");
    world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .selected_sketch_picks(edit.sketch)
        .into_iter()
        .map(|pick| pick.target())
        .collect()
}

pub(super) fn clear_selection(world: &mut ApplicationWorld) {
    let bounds = world.viewport_bounds();
    let empty = [
        (bounds[0] + bounds[2]).saturating_sub(40) as i32,
        (bounds[1] + bounds[3]).saturating_sub(40) as i32,
    ];
    for _ in 0..3 {
        synthetic_click(world, empty);
        if selected_picks(world).is_empty() {
            break;
        }
    }
    assert!(
        selected_picks(world).is_empty(),
        "expected cleared sketch selection"
    );
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: [10, 10],
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
}

pub(super) fn expand_format(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry(FORMAT_EXPANSION_WINDOW).is_some() {
        return;
    }
    for _ in 0..3 {
        if !world.frame.runs.iter().any(|run| run.text == "FORMAT")
            && let Some(collapsed) = world.frame.runs.iter().find(|run| run.text == "Format")
        {
            let at = diagnostics::pointer_pixels(collapsed.center());
            synthetic_click(world, at);
        }
        if let Some(title) = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|run| run.text == "FORMAT")
        {
            let at = diagnostics::pointer_pixels(title.center());
            synthetic_click(world, at);
        }
        if diagnostics::window_geometry(FORMAT_EXPANSION_WINDOW).is_some() {
            return;
        }
    }
    panic!(
        "expected Format expansion panel to open; visible text={:?}",
        world.text()
    );
}

/// Return the 3 combo preview text runs inside `##ribbon-additional-Format` sorted top-to-bottom:
/// 0 = line pattern, 1 = color, 2 = line weight.
pub(super) fn format_selector_runs(world: &ApplicationWorld) -> Vec<[f32; 2]> {
    let list = diagnostics::window_draw_list(FORMAT_EXPANSION_WINDOW)
        .expect("expected Format expansion window");
    let mut runs: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == list && run.text != "Pin" && run.text != "Format")
        .collect();
    runs.sort_by(|a, b| a.center()[1].total_cmp(&b.center()[1]));
    assert!(
        runs.len() >= 3,
        "expected 3 Format selectors, found {:?}",
        runs.iter().map(|r| &r.text).collect::<Vec<_>>()
    );
    runs.into_iter().take(3).map(|r| r.center()).collect()
}

pub(super) fn format_selector_texts(world: &ApplicationWorld) -> Vec<String> {
    let list = diagnostics::window_draw_list(FORMAT_EXPANSION_WINDOW)
        .expect("expected Format expansion window");
    let mut runs: Vec<_> = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == list && run.text != "Pin" && run.text != "Format")
        .collect();
    runs.sort_by(|a, b| a.center()[1].total_cmp(&b.center()[1]));
    runs.into_iter().take(3).map(|r| r.text.clone()).collect()
}

pub(super) fn open_format_selector(world: &mut ApplicationWorld, index: usize) {
    expand_format(world);
    let centers = format_selector_runs(world);
    let at = diagnostics::pointer_pixels(centers[index]);
    synthetic_click(world, at);
}

pub(super) fn click_combo_item(world: &mut ApplicationWorld, label: &str) {
    let needle = label.replace(' ', "");
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == needle)
        .or_else(|| {
            world
                .frame
                .runs
                .iter()
                .rev()
                .find(|run| run.text.contains(&needle))
        })
        .unwrap_or_else(|| panic!("expected combo item {label:?} in {:?}", world.text()));
    let at = diagnostics::pointer_pixels(run.center());
    synthetic_click(world, at);
}

pub(super) fn click_color_dialog_button(world: &mut ApplicationWorld, label: &str) {
    let squeezed = label.replace(' ', "");
    let center = world.run_in_window(COLOR_WINDOW, &squeezed).center();
    let at = diagnostics::pointer_pixels(center);
    synthetic_click(world, at);
}

pub(super) fn color_dialog_field_value(world: &ApplicationWorld, label: &str) -> String {
    let label_run = world.run_in_window(COLOR_WINDOW, label);
    let list = label_run.list;
    let ly = label_run.center()[1];
    let lx = label_run.minimum[0];
    world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == list && (run.center()[1] - ly).abs() < 6. && run.minimum[0] < lx)
        .min_by(|a, b| a.minimum[0].total_cmp(&b.minimum[0]))
        .map(|run| run.text.clone())
        .unwrap_or_default()
}

pub(super) fn set_color_dialog_field(world: &mut ApplicationWorld, label: &str, value: &str) {
    let label_run = world.run_in_window(COLOR_WINDOW, label);
    let target = diagnostics::pointer_pixels([label_run.minimum[0] - 35., label_run.center()[1]]);
    synthetic_click(world, target);
    world.key(ViewportPhysicalKey::A, true);
    world.type_text(value);
    world.pump(Vec::new());
}

pub(super) fn color_dialog_spectrum_origin(
    world: &ApplicationWorld,
) -> ([f32; 2], [f32; 2], [f32; 2]) {
    let preview = world.run_in_window(COLOR_WINDOW, "Preview");
    let top = preview.minimum[1] - 193. * 0.5;
    let lum_left = preview.minimum[0] - 8. - 16.;
    let spec_left = lum_left - 8. - 176.;
    let preview_center = [preview.minimum[0] + 35., top + 48.];
    ([spec_left, top], [lum_left, top], preview_center)
}

pub(super) fn sample_framebuffer_rgb(world: &mut ApplicationWorld, pt: [i32; 2]) -> [u8; 3] {
    let frame = super::super::super::super::capture_framebuffer(&mut world.app().window.native);
    let w = frame.extent[0] as i32;
    let h = frame.extent[1] as i32;
    let x = pt[0].clamp(0, w - 1);
    let y = pt[1].clamp(0, h - 1);
    let offset = ((y * w + x) * 4) as usize;
    [
        frame.rgba[offset],
        frame.rgba[offset + 1],
        frame.rgba[offset + 2],
    ]
}

pub(super) fn assert_line_pixel_near_rgb(
    world: &mut ApplicationWorld,
    id: SketchEntityId,
    expected: [u8; 3],
    label: &str,
) {
    let geometry = world.edited_geometry();
    let [a, b] = line_endpoints(&geometry, id);
    let mid = world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    let frame = super::super::super::super::capture_framebuffer(&mut world.app().window.native);
    let w = frame.extent[0] as i32;
    let h = frame.extent[1] as i32;
    let target = expected.map(|c| f32::from(c) / 255.);
    let mut best_err = f32::MAX;
    let mut best_px = [0u8; 3];
    for dy in -6..=6 {
        for dx in -6..=6 {
            let x = mid[0] + dx;
            let y = mid[1] + dy;
            if x < 0 || y < 0 || x >= w || y >= h {
                continue;
            }
            let off = ((y * w + x) * 4) as usize;
            let px = [frame.rgba[off], frame.rgba[off + 1], frame.rgba[off + 2]];
            let err: f32 = px
                .iter()
                .zip(&target)
                .map(|(c, t)| (f32::from(*c) / 255. - t).powi(2))
                .sum();
            if err < best_err {
                best_err = err;
                best_px = px;
            }
        }
    }
    assert!(
        best_err < 0.04,
        "expected {label} color {expected:?} near {mid:?}, closest pixel was {best_px:?} (err {best_err:.4})"
    );
}

pub(super) fn default_geometry_rgb(world: &mut ApplicationWorld) -> [u8; 3] {
    let palette = world
        .state()
        .theme
        .as_ref()
        .expect("theme")
        .sketch_palette()
        .clone();
    let c = palette.geometry();
    [
        (c.r * 255.).round() as u8,
        (c.g * 255.).round() as u8,
        (c.b * 255.).round() as u8,
    ]
}

pub(super) fn assert_both_rectangles_remain(world: &mut ApplicationWorld) {
    assert_eq!(
        world.edited_geometry().lines().len(),
        10,
        "expected both rectangles (8 edges) and 2 comparison segments to remain"
    );
}
