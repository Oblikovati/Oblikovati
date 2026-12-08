// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for `features/sketch/constraint-state-display` native BDD scenarios.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use oblikovati_model::sketch::{SketchEntityConstraintState, SketchEntityId};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
    ViewportPhysicalKey, ViewportSketchPalette,
};

pub(super) fn synthetic_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Left);
}

pub(super) fn synthetic_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    synthetic_button(world, position, ViewportButton::Right);
}

fn synthetic_button(world: &mut ApplicationWorld, position: [i32; 2], button: ViewportButton) {
    let modifiers = ViewportModifiers::default();
    for event in [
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
        world.pump(event);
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

pub(super) fn open_fixture_and_edit_sketch(
    world: &mut ApplicationWorld,
    relative: &str,
    sketch_name: &str,
) {
    let path = scenario_root().join(relative);
    world.open_fixture(&path);
    world.previous_document = Some(world.active_id());
    for _ in 0..4 {
        if world.state().active_sketch.is_some() {
            break;
        }
        let target = diagnostics::pointer_pixels(world.run(sketch_name).center());
        synthetic_right_click(world, target);
        if world.text().contains("EditSketch") {
            let edit = diagnostics::pointer_pixels(world.run("Edit Sketch").center());
            synthetic_click(world, edit);
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    assert!(
        world.state().active_sketch.is_some(),
        "expected {sketch_name} to be active for {relative}"
    );
    world.expect_ready();
}

pub(super) fn active_palette(world: &mut ApplicationWorld) -> ViewportSketchPalette {
    world
        .state()
        .theme
        .as_ref()
        .expect("active theme")
        .sketch_palette()
        .clone()
}

pub(super) fn draw_circle_at(world: &mut ApplicationWorld, center: [f64; 2], radius: f64) {
    let btn = diagnostics::pointer_pixels(world.run("Circle").center());
    synthetic_click(world, btn);
    world.pump(Vec::new());
    let center_px = world.sketch_pixel_of(center);
    let edge_px = world.sketch_pixel_of([center[0] + radius, center[1]]);
    synthetic_click(world, center_px);
    synthetic_click(world, edge_px);
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        !world.edited_geometry().circles().is_empty(),
        "expected circle to be drawn"
    );
}

pub(super) fn ensure_constrain_panel_open(world: &mut ApplicationWorld) {
    if !world.text().contains("ShowConstraints") {
        let btn = diagnostics::pointer_pixels(world.run("Constrain").center());
        synthetic_click(world, btn);
        world.pump(Vec::new());
    }
}

pub(super) fn constrain_circle_center_to_origin(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().last().expect("expected a circle");
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    let center_px = world.sketch_pixel_of(center);
    let origin_px = world.sketch_pixel_of([0.0, 0.0]);
    ensure_constrain_panel_open(world);
    let btn = diagnostics::pointer_pixels(world.run("Coincident").center());
    synthetic_click(world, btn);
    world.pump(Vec::new());
    synthetic_click(world, center_px);
    synthetic_click(world, origin_px);
    world.escape();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn exit_to_ready(world: &mut ApplicationWorld) {
    for _ in 0..4 {
        if world.state().sketch_at_ready {
            break;
        }
        world.escape();
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
}

pub(super) fn add_diameter_dimension_to_circle(
    world: &mut ApplicationWorld,
    accept_default: bool,
    place_offset: [f64; 2],
) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().last().expect("expected a circle");
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    let radius = circle.radius;
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let hit = world.sketch_pixel_of([center[0] + radius, center[1]]);
    let place = world.sketch_pixel_of([
        center[0] + radius * place_offset[0],
        center[1] + radius * place_offset[1],
    ]);
    synthetic_click(world, hit);
    synthetic_click(world, place);
    world.pump(Vec::new());
    if accept_default {
        world.key(ViewportPhysicalKey::Enter, false);
        world.pump(Vec::new());
        exit_to_ready(world);
    }
}

pub(super) fn fix_circle_center(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().last().expect("expected a circle");
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    let center_px = world.sketch_pixel_of(center);
    ensure_constrain_panel_open(world);
    let btn = diagnostics::pointer_pixels(world.run("Fix").center());
    synthetic_click(world, btn);
    world.pump(Vec::new());
    synthetic_click(world, center_px);
    exit_to_ready(world);
}

pub(super) fn setup_fully_constrained_circle(world: &mut ApplicationWorld) {
    open_fixture_and_edit_sketch(world, "fixtures/cad/planar-sketch-empty-xy.opd", "Sketch1");
    draw_circle_at(world, [2.0, 1.5], 1.0);
    fit_view(world);
    constrain_circle_center_to_origin(world);
    add_diameter_dimension_to_circle(world, true, [1.8, 1.2]);
    fit_view(world);
    world.expect_status("Fully Constrained");
}

pub(super) fn circle_circumference_pixel(world: &mut ApplicationWorld, angle: f64) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let circle = geometry.circles().last().expect("expected a circle");
    let center = geometry
        .point(circle.center)
        .expect("circle center")
        .position;
    world.sketch_pixel_of([
        center[0] + circle.radius * angle.cos(),
        center[1] + circle.radius * angle.sin(),
    ])
}

pub(super) fn line_midpoint_pixel(world: &mut ApplicationWorld, id: SketchEntityId) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let line = geometry.line(id).expect("expected line");
    let a = geometry
        .point(line.endpoints[0])
        .expect("line start")
        .position;
    let b = geometry
        .point(line.endpoints[1])
        .expect("line end")
        .position;
    world.sketch_pixel_of([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5])
}

pub(super) fn clear_hover_and_selection(world: &mut ApplicationWorld) {
    world.escape();
    let bounds = world.viewport_bounds();
    let empty = [
        bounds[0] as i32 + 40,
        (bounds[1] + bounds[3]).saturating_sub(40) as i32,
    ];
    synthetic_click(world, empty);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: [10, 10],
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn assert_pixel_matches_color(
    world: &mut ApplicationWorld,
    point: [i32; 2],
    expected: &oblikovati_model::theme::Rgba,
    label: &str,
) {
    clear_hover_and_selection(world);
    let frame = super::super::super::super::capture_framebuffer(&mut world.app().window.native);
    let width = frame.extent[0] as i32;
    let height = frame.extent[1] as i32;
    let target = [expected.r, expected.g, expected.b];
    let mut best_err = f32::MAX;
    let mut best_px = [0u8; 4];
    for dy in -6..=6 {
        for dx in -6..=6 {
            let x = point[0] + dx;
            let y = point[1] + dy;
            if x < 0 || y < 0 || x >= width || y >= height {
                continue;
            }
            let offset = ((y * width + x) * 4) as usize;
            let error: f32 = frame.rgba[offset..offset + 3]
                .iter()
                .zip(&target)
                .map(|(channel, t)| (f32::from(*channel) / 255.0 - t).powi(2))
                .sum();
            if error < best_err {
                best_err = error;
                best_px.copy_from_slice(&frame.rgba[offset..offset + 4]);
            }
        }
    }
    if best_err >= 0.035 {
        let cx = point[0].clamp(0, width - 1);
        let cy = point[1].clamp(0, height - 1);
        let offset = ((cy * width + cx) * 4) as usize;
        panic!(
            "expected {label} color {target:?} near {point:?}; center pixel {:?}, closest pixel {best_px:?} (err {best_err:.4})",
            &frame.rgba[offset..offset + 4]
        );
    }
}

pub(super) fn entity_constraint_states(
    world: &mut ApplicationWorld,
) -> std::collections::BTreeMap<SketchEntityId, SketchEntityConstraintState> {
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
        .snapshot();
    snapshot
        .sketch_entity_constraint_states(edit.sketch, None)
        .expect("entity constraint states")
}
