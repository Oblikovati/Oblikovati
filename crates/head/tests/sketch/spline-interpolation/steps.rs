// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `features/sketch/spline-interpolation` BDD step definitions.
use super::super::{ApplicationWorld, diagnostics};
use oblikovati_model::{
    quantity::Dimension,
    sketch::{SketchEntityId, SketchSpline2D},
    units::UnitsOfMeasure,
};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

#[path = "creation.rs"]
mod creation;
#[path = "editing.rs"]
mod editing;
#[path = "endpoint_drag.rs"]
mod endpoint_drag;
#[path = "fixtures.rs"]
mod fixtures;
#[path = "handle_selection.rs"]
mod handle_selection;
#[path = "handles.rs"]
mod handles;
#[path = "selection.rs"]
mod selection;
#[path = "tension.rs"]
mod tension;

pub(super) const EMPTY_VIEWPORT: [i32; 2] = [1100, 650];

/// Focus-resilient synthetic left click: pairs Motion + Press in one pump and Motion + Release next.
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

/// Focus-resilient synthetic right click: pairs Motion + Press then Motion + Release.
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

/// Focus-resilient synthetic drag from `from` to `to`.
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

/// Focus-resilient synthetic double-click.
pub(super) fn syn_double_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    syn_click(world, position);
    syn_click(world, position);
}

pub(super) fn syn_hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers,
    })]);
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

pub(super) fn syn_f9(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::F9, false);
    world.pump(Vec::new());
}

pub(super) fn mm_to_working(point: [f64; 2]) -> [f64; 2] {
    let units = UnitsOfMeasure::default();
    point.map(|v| units.from_preferred(v, Dimension::Length).value)
}

pub(super) fn mm_pixel(world: &mut ApplicationWorld, mm: [f64; 2]) -> [i32; 2] {
    world.sketch_pixel_of(mm_to_working(mm))
}

pub(super) fn start_spline_interpolation(world: &mut ApplicationWorld) {
    world.choose_from_flyout("Line", "Spline Interpolation");
    world.pump(Vec::new());
}

pub(super) fn first_spline(world: &mut ApplicationWorld) -> SketchSpline2D {
    world
        .edited_geometry()
        .splines()
        .first()
        .cloned()
        .expect("expected at least one spline in edited sketch")
}

pub(super) fn last_spline(world: &mut ApplicationWorld) -> SketchSpline2D {
    world
        .edited_geometry()
        .splines()
        .last()
        .cloned()
        .expect("expected at least one spline in edited sketch")
}

pub(super) fn fit_point_pixel(
    world: &mut ApplicationWorld,
    spline: &SketchSpline2D,
    fit_index: usize,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let id = spline.points()[fit_index];
    let pos = geometry.point(id).unwrap().position;
    world.sketch_pixel_of(pos)
}

pub(super) fn spline_curve_pixel(
    world: &mut ApplicationWorld,
    spline: &SketchSpline2D,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let entity = oblikovati_martensite::planar_curve::sketch::sample_sketch_entity(
        &geometry,
        spline.id(),
        oblikovati_martensite::planar_curve::sketch::SketchSamplingOptionsV1 {
            working_scale: 1.0,
            deflection: 0.02,
            maximum_curve_points: 512,
        },
    )
    .expect("expected sampled spline curve");
    if let oblikovati_martensite::planar_curve::sketch::SketchDisplayPrimitive::Curve(pts) =
        entity.primitive
        && !pts.is_empty()
    {
        let avoid: Vec<[i32; 2]> = geometry
            .points()
            .iter()
            .map(|p| world.sketch_pixel_of(p.position))
            .collect();
        let candidates: Vec<[f64; 2]> = if pts.len() < 4 {
            let mut dense = Vec::with_capacity(pts.len() * 2);
            for pair in pts.windows(2) {
                dense.push(pair[0]);
                dense.push([
                    (pair[0][0] + pair[1][0]) * 0.5,
                    (pair[0][1] + pair[1][1]) * 0.5,
                ]);
            }
            if let Some(&last) = pts.last() {
                dense.push(last);
            }
            dense
        } else {
            pts
        };
        let mut best_px = world.sketch_pixel_of(candidates[candidates.len() / 2]);
        let mut best_dist = -1.0_f64;
        for pt in candidates {
            let px = world.sketch_pixel_of(pt);
            let min_d = avoid
                .iter()
                .map(|a| ((px[0] - a[0]) as f64).hypot((px[1] - a[1]) as f64))
                .fold(f64::INFINITY, f64::min);
            if min_d > best_dist {
                best_dist = min_d;
                best_px = px;
            }
        }
        return best_px;
    }
    fit_point_pixel(world, spline, 0)
}

pub(super) fn handle_line_pixel(
    world: &mut ApplicationWorld,
    parent: SketchEntityId,
    fit_index: usize,
) -> [i32; 2] {
    let geometry = world.edited_geometry();
    let spline = geometry.spline(parent).unwrap();
    let fit = geometry.point(spline.points()[fit_index]).unwrap().position;
    let handle = geometry.spline_handle(parent, fit_index).unwrap();
    let end = geometry.point(handle.end()).unwrap().position;
    let at = [
        fit[0] + (end[0] - fit[0]) * 0.75,
        fit[1] + (end[1] - fit[1]) * 0.75,
    ];
    world.sketch_pixel_of(at)
}

pub(super) fn click_run(world: &mut ApplicationWorld, label: &str) {
    let center = diagnostics::pointer_pixels(world.run(label).center());
    syn_click(world, center);
    world.pump(Vec::new());
}

pub(super) fn hover_run(world: &mut ApplicationWorld, label: &str) {
    let center = diagnostics::pointer_pixels(world.run(label).center());
    syn_hover(world, center);
    world.pump(Vec::new());
}

pub(super) fn open_fit_method_submenu(world: &mut ApplicationWorld) {
    hover_run(world, "Fit Method");
    world.pump(Vec::new());
}
