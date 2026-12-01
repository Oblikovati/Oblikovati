// SPDX-License-Identifier: GPL-2.0-only
//! Dotted control polygon segments and vertex markers for planar control-vertex splines.
use super::{SketchDisplayOverlay, sketch_structure};
use crate::ViewportSketchDisplay;
use martensite_tkservice::aspect::AspectTypeOfLine;
use martensite_tkv3d::v3d::V3dViewer;
use oblikovati_model::sketch::{SketchSpline2D, SketchSplineKind};

impl SketchDisplayOverlay {
    pub(super) fn append_spline_polygons(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
    ) {
        for spline in sketch.geometry.splines() {
            if spline.kind() != SketchSplineKind::Control {
                continue;
            }
            if self
                .selected
                .hidden_spline_polygons
                .contains(&(sketch.sketch, spline.id()))
            {
                continue;
            }
            self.append_control_polygon(viewer, sketch, spline);
            self.append_control_vertices(viewer, sketch, spline);
        }
    }

    fn append_control_polygon(
        &mut self,
        viewer: &V3dViewer,
        sketch: &ViewportSketchDisplay,
        spline: &SketchSpline2D,
    ) {
        let points = spline.points();
        if points.len() < 2 {
            return;
        }
        let seg_count = if spline.closed() {
            points.len()
        } else {
            points.len() - 1
        };
        for seg_idx in 0..seg_count {
            let (Ok(a), Ok(b)) = (
                sketch.geometry.point(points[seg_idx]),
                sketch.geometry.point(points[(seg_idx + 1) % points.len()]),
            ) else {
                continue;
            };
            let selected = self.selected.spline_polygon_segments.contains(&(
                sketch.sketch,
                spline.id(),
                seg_idx,
            ));
            let color = if selected {
                &self.palette.selected
            } else {
                &self.palette.construction
            };
            if let Ok(line) = sketch_structure::curve(
                viewer,
                sketch.plane,
                &[a.position, b.position],
                color,
                AspectTypeOfLine::Dot,
                true,
            ) {
                self.structures.push(line);
            }
        }
    }

    fn append_control_vertices(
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
}
