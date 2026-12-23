// SPDX-License-Identifier: GPL-2.0-only
//! Fit-point markers and tangent handle graphics for planar interpolation splines (#4308).

use super::types::{
    SketchLineStyle, SketchOverlayPalette, SketchPointStyle, SketchRenderBatch, SketchRenderItem,
    SketchRenderPrimitive, ViewportSketchDisplay, ViewportSketchSelection,
};
use crate::kernel::planar_curve::sketch::natural_fit_tangent;
use crate::sketch::{SketchSpline2D, SketchSplineKind};
use oblikovati_api::types::Rgba;

const MIN_TANGENT_LENGTH: f64 = 1e-12; // tol:parametric
const MIN_HANDLE_RING_RADIUS: f64 = 1e-6; // tol:parametric

pub(super) fn append_spline_handles(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    for spline in sketch.geometry.splines() {
        if !matches!(spline.kind(), SketchSplineKind::Fit { .. }) {
            continue;
        }
        append_fit_points(batch, sketch, spline, palette, selected);
        if selected.spline_handles_hidden {
            continue;
        }
        append_active_handles(batch, sketch, spline, palette, selected);
        append_selected_inactive_handles(batch, sketch, spline, palette, selected);
    }
}

fn append_fit_points(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    spline: &SketchSpline2D,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    for &point_id in spline.points() {
        let Ok(point) = sketch.geometry.point(point_id) else {
            continue;
        };
        let is_selected = selected.entities.contains(&(sketch.sketch, point_id));
        let color = if is_selected {
            &palette.selected
        } else {
            &palette.geometry
        };
        batch.items.push(SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive: SketchRenderPrimitive::Point2D {
                plane: sketch.plane.into(),
                position: point.position,
                style: SketchPointStyle::Dot,
                color: color.clone(),
                transient: true,
            },
        });
    }
}

fn append_active_handles(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    spline: &SketchSpline2D,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    for handle in sketch.geometry.spline_handles() {
        if handle.parent() != spline.id() {
            continue;
        }
        let Some(&fit_id) = spline.points().get(handle.fit_index()) else {
            continue;
        };
        let (Ok(fit), Ok(end)) = (
            sketch.geometry.point(fit_id),
            sketch.geometry.point(handle.end()),
        ) else {
            continue;
        };
        let is_selected =
            selected
                .spline_handles
                .contains(&(sketch.sketch, spline.id(), handle.fit_index()));
        let color = if is_selected {
            &palette.selected
        } else {
            &palette.geometry
        };
        let opp = [
            2.0 * fit.position[0] - end.position[0],
            2.0 * fit.position[1] - end.position[1],
        ];
        push_handle_graphics(batch, sketch, fit.position, opp, end.position, color);
    }
}

fn append_selected_inactive_handles(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    spline: &SketchSpline2D,
    palette: &SketchOverlayPalette,
    selected: &ViewportSketchSelection,
) {
    let curve_selected = selected.entities.contains(&(sketch.sketch, spline.id()));
    let positions: Vec<[f64; 2]> = spline
        .points()
        .iter()
        .filter_map(|&id| sketch.geometry.point(id).ok().map(|p| p.position))
        .collect();
    if positions.len() != spline.points().len() || positions.len() < 2 {
        return;
    }
    let reach = (fit_span(&positions) * 0.14).max(0.15);
    for (fit_index, &fit_pos) in positions.iter().enumerate() {
        if sketch
            .geometry
            .spline_handle(spline.id(), fit_index)
            .is_ok()
        {
            continue;
        }
        let handle_selected =
            selected
                .spline_handles
                .contains(&(sketch.sketch, spline.id(), fit_index));
        if !curve_selected && !handle_selected {
            continue;
        }
        let Ok(tangent) =
            natural_fit_tangent(&positions, spline.closed(), fit_index, spline.kind())
        else {
            continue;
        };
        let len = tangent[0].hypot(tangent[1]);
        if len <= MIN_TANGENT_LENGTH {
            continue;
        }
        let dir = [tangent[0] / len * reach, tangent[1] / len * reach];
        let end = [fit_pos[0] + dir[0], fit_pos[1] + dir[1]];
        let opp = [fit_pos[0] - dir[0], fit_pos[1] - dir[1]];
        let color = if handle_selected {
            &palette.selected
        } else {
            &palette.geometry
        };
        push_handle_graphics(batch, sketch, fit_pos, opp, end, color);
    }
}

fn push_handle_graphics(
    batch: &mut SketchRenderBatch,
    sketch: &ViewportSketchDisplay,
    fit: [f64; 2],
    opp: [f64; 2],
    end: [f64; 2],
    color: &Rgba,
) {
    batch.items.push(SketchRenderItem {
        entity_key: None,
        is_text: false,
        primitive: SketchRenderPrimitive::Paths2D {
            plane: sketch.plane.into(),
            paths: vec![vec![opp, end]],
            color: color.clone(),
            line_style: SketchLineStyle::Dash,
            width: 1.0,
            transient: true,
        },
    });
    for marker in [opp, end] {
        batch.items.push(SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive: SketchRenderPrimitive::Point2D {
                plane: sketch.plane.into(),
                position: marker,
                style: SketchPointStyle::Dot,
                color: color.clone(),
                transient: true,
            },
        });
    }
    let radius = (end[0] - fit[0]).hypot(end[1] - fit[1]) * 0.12;
    if radius > MIN_HANDLE_RING_RADIUS {
        let circle: Vec<[f64; 2]> = (0..=16)
            .map(|step| {
                let angle = std::f64::consts::TAU * (step as f64) / 16.0;
                [fit[0] + radius * angle.cos(), fit[1] + radius * angle.sin()]
            })
            .collect();
        batch.items.push(SketchRenderItem {
            entity_key: None,
            is_text: false,
            primitive: SketchRenderPrimitive::Paths2D {
                plane: sketch.plane.into(),
                paths: vec![circle],
                color: color.clone(),
                line_style: SketchLineStyle::Solid,
                width: 1.0,
                transient: true,
            },
        });
    }
}

fn fit_span(points: &[[f64; 2]]) -> f64 {
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    for &[x, y] in points {
        min_x = min_x.min(x);
        min_y = min_y.min(y);
        max_x = max_x.max(x);
        max_y = max_y.max(y);
    }
    (max_x - min_x).hypot(max_y - min_y)
}
