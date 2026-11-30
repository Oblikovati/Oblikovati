// SPDX-License-Identifier: GPL-2.0-only
//! Fit-point markers and tangent handle graphics for planar interpolation splines.
use super::{SketchDisplayOverlay, sketch_structure};
use crate::ViewportSketchDisplay;
use martensite_tkservice::aspect::AspectTypeOfLine;
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_martensite::planar_curve::sketch::natural_fit_tangent;
use oblikovati_model::sketch::{SketchEntityId, SketchSpline2D, SketchSplineKind};

impl SketchDisplayOverlay {
    pub(super) fn append_spline_handles(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
    ) {
        for spline in sketch.geometry.splines() {
            if !matches!(spline.kind(), SketchSplineKind::Fit { .. }) {
                continue;
            }
            self.append_fit_points(viewer, sketch, spline);
            if self.selected.spline_handles_hidden {
                continue;
            }
            self.append_active_handles(viewer, sketch, spline);
            self.append_selected_inactive_handles(viewer, sketch, spline);
        }
    }

    fn append_fit_points(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        spline: &SketchSpline2D,
    ) {
        for &point_id in spline.points() {
            let Ok(point) = sketch.geometry.point(point_id) else {
                continue;
            };
            let selected = self.selected.entities.contains(&(sketch.sketch, point_id));
            let color = if selected {
                &self.palette.selected
            } else {
                &self.palette.geometry
            };
            if let Ok(structure) = sketch_structure::point(
                viewer,
                sketch.plane,
                point.position,
                super::super::sketch_marker::SketchPointGlyph::Dot,
                color,
                true,
            ) {
                self.structures.push(structure);
            }
        }
    }

    fn append_active_handles(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        spline: &SketchSpline2D,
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
            let selected = self.selected.spline_handles.contains(&(
                sketch.sketch,
                spline.id(),
                handle.fit_index(),
            ));
            let color = if selected {
                self.palette.selected.clone()
            } else {
                self.palette.geometry.clone()
            };
            let opp = [
                2.0 * fit.position[0] - end.position[0],
                2.0 * fit.position[1] - end.position[1],
            ];
            self.push_handle_graphics(viewer, sketch, fit.position, opp, end.position, &color);
        }
    }

    fn append_selected_inactive_handles(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        spline: &SketchSpline2D,
    ) {
        let curve_selected = self
            .selected
            .entities
            .contains(&(sketch.sketch, spline.id()));
        let positions: Vec<[f64; 2]> = spline
            .points()
            .iter()
            .filter_map(|&id| sketch.geometry.point(id).ok().map(|p| p.position))
            .collect();
        if positions.len() != spline.points().len() || positions.len() < 2 {
            return;
        }
        let span = fit_span(&positions);
        let reach = (span * 0.14).max(0.15);
        for (fit_index, &fit_pos) in positions.iter().enumerate() {
            if sketch
                .geometry
                .spline_handle(spline.id(), fit_index)
                .is_ok()
            {
                continue;
            }
            let handle_selected =
                self.selected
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
            if len <= 1e-12 {
                continue;
            }
            let dir = [tangent[0] / len * reach, tangent[1] / len * reach];
            let end = [fit_pos[0] + dir[0], fit_pos[1] + dir[1]];
            let opp = [fit_pos[0] - dir[0], fit_pos[1] - dir[1]];
            let color = if handle_selected {
                self.palette.selected.clone()
            } else {
                self.palette.geometry.clone()
            };
            self.push_handle_graphics(viewer, sketch, fit_pos, opp, end, &color);
        }
    }

    fn push_handle_graphics(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        fit: [f64; 2],
        opp: [f64; 2],
        end: [f64; 2],
        color: &oblikovati_model::theme::Rgba,
    ) {
        if let Ok(line) = sketch_structure::curve(
            viewer,
            sketch.plane,
            &[opp, end],
            color,
            AspectTypeOfLine::Dash,
            true,
        ) {
            self.structures.push(line);
        }
        for marker in [opp, end] {
            if let Ok(pt) = sketch_structure::point(
                viewer,
                sketch.plane,
                marker,
                super::super::sketch_marker::SketchPointGlyph::Dot,
                color,
                true,
            ) {
                self.structures.push(pt);
            }
        }
        // Small circular ring around the fit point indicating an active/shown handle.
        let radius = (end[0] - fit[0]).hypot(end[1] - fit[1]) * 0.12;
        if radius > 1e-6 {
            let circle: Vec<[f64; 2]> = (0..=16)
                .map(|step| {
                    let angle = std::f64::consts::TAU * (step as f64) / 16.0;
                    [fit[0] + radius * angle.cos(), fit[1] + radius * angle.sin()]
                })
                .collect();
            if let Ok(ring) = sketch_structure::curve(
                viewer,
                sketch.plane,
                &circle,
                color,
                AspectTypeOfLine::Solid,
                true,
            ) {
                self.structures.push(ring);
            }
        }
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

#[allow(dead_code)]
fn _keep_entity_id(_: SketchEntityId) {}
