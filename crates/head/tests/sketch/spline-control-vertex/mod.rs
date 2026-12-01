// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `features/sketch/spline-control-vertex` BDD step definitions.
use super::super::{ApplicationWorld, diagnostics};
use oblikovati_model::{
    quantity::Dimension,
    sketch::{SketchEntityId, SketchSpline2D, SketchSplineKind},
    units::UnitsOfMeasure,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

#[path = "creation.rs"]
mod creation;
#[path = "fixtures.rs"]
mod fixtures;
#[path = "insert_vertex.rs"]
mod insert_vertex;
#[path = "menu_and_visibility.rs"]
mod menu_and_visibility;
#[path = "move_steps.rs"]
mod move_steps;
#[path = "region_steps.rs"]
mod region_steps;
#[path = "selection.rs"]
mod selection;
#[path = "shared_2d.rs"]
pub(in crate::native::gui_loop_tests::application_bdd) mod shared_2d;

pub(super) const EMPTY_CANVAS: [i32; 2] = [1120, 620];

pub(super) fn syn_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
}

pub(super) fn syn_right_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn syn_drag(world: &mut ApplicationWorld, from: [i32; 2], to: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: from,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: from,
            modifiers,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: to,
        modifiers,
    })]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: to,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: to,
            modifiers,
        }),
    ]);
}

pub(super) fn syn_escape(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

pub(super) fn syn_enter(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

pub(super) fn syn_f8(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

pub(super) fn mm_to_working(point: [f64; 2]) -> [f64; 2] {
    let units = UnitsOfMeasure::default();
    point.map(|v| units.from_preferred(v, Dimension::Length).value)
}

pub(super) fn mm_pixel(world: &mut ApplicationWorld, mm: [f64; 2]) -> [i32; 2] {
    world.sketch_pixel_of(mm_to_working(mm))
}

pub(super) fn start_spline_cv(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Line", "Spline Control Vertex");
    world.pump(Vec::new());
}

pub(super) fn click_run(world: &mut ApplicationWorld, label: &str) {
    let center = diagnostics::pointer_pixels(world.run(label).center());
    syn_click(world, center);
    world.pump(Vec::new());
}

pub(super) fn first_cv_spline(world: &mut ApplicationWorld) -> SketchSpline2D {
    let g = world.edited_geometry();
    g.splines()
        .iter()
        .find(|s| s.kind() == SketchSplineKind::Control)
        .or_else(|| g.splines().first())
        .cloned()
        .expect("expected at least one spline in edited sketch")
}

pub(super) fn last_cv_spline(world: &mut ApplicationWorld) -> SketchSpline2D {
    let g = world.edited_geometry();
    g.splines()
        .iter()
        .rev()
        .find(|s| s.kind() == SketchSplineKind::Control)
        .or_else(|| g.splines().last())
        .cloned()
        .expect("expected at least one spline in edited sketch")
}

pub(super) fn vertex_pixel(
    world: &mut ApplicationWorld,
    spline: &SketchSpline2D,
    index: usize,
) -> [i32; 2] {
    let g = world.edited_geometry();
    let id = spline.points()[index];
    let pos = g.point(id).unwrap().position;
    world.sketch_pixel_of(pos)
}

pub(super) fn spline_sample_pixel(
    world: &mut ApplicationWorld,
    spline: &SketchSpline2D,
    fraction: f64,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let entity = oblikovati_martensite::planar_curve::sketch::sample_sketch_entity(
        &geometry,
        spline.id(),
        oblikovati_martensite::planar_curve::sketch::SketchSamplingOptionsV1 {
            working_scale: 1.0,
            deflection: 0.0005,
            maximum_curve_points: 512,
        },
    )
    .expect("expected sampled spline curve");
    if let oblikovati_martensite::planar_curve::sketch::SketchDisplayPrimitive::Curve(pts) =
        entity.primitive
        && !pts.is_empty()
    {
        let idx = ((pts.len() - 1) as f64 * fraction.clamp(0.0, 1.0)).round() as usize;
        return world.sketch_pixel_of(pts[idx.min(pts.len() - 1)]);
    }
    vertex_pixel(world, spline, 0)
}

pub(super) fn spline_curve_pixel(
    world: &mut ApplicationWorld,
    spline: &SketchSpline2D,
) -> [i32; 2] {
    spline_sample_pixel(world, spline, 0.5)
}

pub(super) fn is_polygon_visible(world: &mut ApplicationWorld, spline_id: SketchEntityId) -> bool {
    let edit = world.app().owner.active_sketch_edit().unwrap();
    !world
        .state()
        .sketch_selection
        .hidden_spline_polygons
        .contains(&(edit.sketch, spline_id))
}
