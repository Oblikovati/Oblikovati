// SPDX-License-Identifier: GPL-2.0-only
//! Screen-space overlay projection for 2D Sketch Rectangular Pattern boundaries, markers, and outlines.
use super::super::*;
use crate::HeadWindow;
use oblikovati_gui::GuiSketchPatternOverlay;
use oblikovati_model::sketch::{
    Sketch2D, SketchEntityId, SketchPatternBoundaryInclusion, SketchPlane,
    SketchRectangularPatternBoundary, SketchRectangularPatternLayout, compute_boundary_excluded,
};
use std::collections::BTreeSet;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn projected_sketch_pattern_overlay(
        &self,
        window: &dyn HeadWindow,
    ) -> GuiSketchPatternOverlay {
        let mut overlay = GuiSketchPatternOverlay::default();
        let Ok((edit, _)) = self.capture_sketch_tool_context() else {
            return overlay;
        };
        let Ok(session) = self.files.workspace().session(edit.document) else {
            return overlay;
        };
        let snapshot = session.snapshot();
        let Ok(placed) = snapshot.sketches.get(edit.sketch) else {
            return overlay;
        };
        let geometry = placed.geometry();

        // 1. Committed patterns: spacing annotations + suppressed/excluded outlines
        // (skip omitted outlines for a pattern currently open in Edit Pattern preview).
        for pattern in geometry.rectangular_patterns() {
            let def = &pattern.definition;
            let editing_this = self
                .pattern_ui
                .preview_request
                .as_ref()
                .is_some_and(|req| req.seed == def.seed);
            let s0 = snapshot
                .parameters
                .get(def.spacing[0])
                .and_then(|p| p.current_value())
                .map_or(1.0, |q| q.value);
            let s1 = snapshot
                .parameters
                .get(def.spacing[1])
                .and_then(|p| p.current_value())
                .map_or(1.0, |q| q.value);
            let layout = SketchRectangularPatternLayout {
                counts: def.counts,
                vectors: [
                    def.directions[0].map(|v| v * s0),
                    def.directions[1].map(|v| v * s1),
                ],
                fitted: def.fitted,
                symmetric: def.options.symmetric,
                suppressed: def.suppressed.clone(),
                boundary_excluded: def.options.boundary_excluded.clone(),
                preview_counts: None,
            };
            if !editing_this {
                project_omitted_outlines(
                    window,
                    edit.plane,
                    geometry,
                    &def.seed,
                    &layout,
                    &def.suppressed,
                    &def.options.boundary_excluded,
                    &mut overlay,
                );
            }
            project_spacing_annotations(
                window,
                edit.plane,
                geometry,
                &def.seed,
                def,
                [s0, s1],
                &mut overlay,
            );
        }

        // 2. Active preview dialog: shaded boundaries, occurrence markers, preview suppressed/excluded outlines.
        if let Some(req) = &self.pattern_ui.preview_request {
            let s0 = snapshot
                .parameters
                .evaluate_expression(&req.spacing[0])
                .map_or(1.0, |q| q.value);
            let s1 = snapshot
                .parameters
                .evaluate_expression(&req.spacing[1])
                .map_or(1.0, |q| q.value);
            let layout = SketchRectangularPatternLayout {
                counts: req.counts,
                vectors: [
                    req.directions[0].map(|v| v * s0),
                    req.directions[1].map(|v| v * s1),
                ],
                fitted: req.fitted,
                symmetric: req.options.symmetric,
                suppressed: req.suppressed.clone(),
                boundary_excluded: BTreeSet::new(),
                preview_counts: req.options.count_values,
            };
            let all_offsets = layout.all_grid_offsets().unwrap_or_default();
            let excluded = req
                .options
                .boundary
                .as_ref()
                .map(|b| compute_boundary_excluded(geometry, &req.seed, b, &all_offsets))
                .unwrap_or_default();
            project_omitted_outlines(
                window,
                edit.plane,
                geometry,
                &req.seed,
                &layout,
                &req.suppressed,
                &excluded,
                &mut overlay,
            );
            if let Some(boundary) = &req.options.boundary {
                project_boundaries(window, edit.plane, geometry, boundary, &mut overlay);
                if boundary.inclusion == SketchPatternBoundaryInclusion::OccurrenceBasePoints
                    && let Some(base) = boundary.base_point
                {
                    if let Ok(px) = window.sketch_pixel(edit.plane, base) {
                        overlay.occurrence_markers.push(px);
                    }
                    for &(_, offset) in &all_offsets {
                        let pt = [base[0] + offset[0], base[1] + offset[1]];
                        if let Ok(px) = window.sketch_pixel(edit.plane, pt) {
                            overlay.occurrence_markers.push(px);
                        }
                    }
                }
            }
        }
        overlay
    }
}

#[allow(clippy::too_many_arguments)]
fn project_omitted_outlines(
    window: &dyn HeadWindow,
    plane: SketchPlane,
    geometry: &Sketch2D,
    seed: &[SketchEntityId],
    layout: &SketchRectangularPatternLayout,
    suppressed: &BTreeSet<[u32; 2]>,
    excluded: &BTreeSet<[u32; 2]>,
    overlay: &mut GuiSketchPatternOverlay,
) {
    for &idx in suppressed {
        if let Ok(offset) = layout.offset_for(idx) {
            project_seed_outline(
                window,
                plane,
                geometry,
                seed,
                offset,
                &mut overlay.suppressed_outlines,
            );
        }
    }
    for &idx in excluded {
        if !suppressed.contains(&idx)
            && let Ok(offset) = layout.offset_for(idx)
        {
            project_seed_outline(
                window,
                plane,
                geometry,
                seed,
                offset,
                &mut overlay.excluded_outlines,
            );
        }
    }
}

fn project_seed_outline(
    window: &dyn HeadWindow,
    plane: SketchPlane,
    geometry: &Sketch2D,
    seed: &[SketchEntityId],
    offset: [f64; 2],
    target: &mut Vec<Vec<[i32; 2]>>,
) {
    for &id in seed {
        if let Ok(circle) = geometry.circle(id)
            && let Ok(center) = geometry.point(circle.center)
        {
            let c = [
                center.position[0] + offset[0],
                center.position[1] + offset[1],
            ];
            let mut pts = Vec::with_capacity(33);
            for i in 0..=32 {
                let a = std::f64::consts::TAU * (i as f64) / 32.0;
                let p = [
                    c[0] + circle.radius * a.cos(),
                    c[1] + circle.radius * a.sin(),
                ];
                if let Ok(px) = window.sketch_pixel(plane, p) {
                    pts.push(px);
                }
            }
            if pts.len() >= 2 {
                target.push(pts);
            }
        } else if let Ok(line) = geometry.line(id)
            && let (Ok(a), Ok(b)) = (
                geometry.point(line.endpoints[0]),
                geometry.point(line.endpoints[1]),
            )
        {
            let mut pts = Vec::with_capacity(9);
            for i in 0..=8 {
                let t = (i as f64) / 8.0;
                let p = [
                    a.position[0] + t * (b.position[0] - a.position[0]) + offset[0],
                    a.position[1] + t * (b.position[1] - a.position[1]) + offset[1],
                ];
                if let Ok(px) = window.sketch_pixel(plane, p) {
                    pts.push(px);
                }
            }
            if pts.len() >= 2 {
                target.push(pts);
            }
        }
    }
}

fn project_boundaries(
    window: &dyn HeadWindow,
    plane: SketchPlane,
    geometry: &Sketch2D,
    boundary: &SketchRectangularPatternBoundary,
    overlay: &mut GuiSketchPatternOverlay,
) {
    for region in &boundary.regions {
        if region.len() == 1
            && let Ok(circle) = geometry.circle(region[0])
            && let Ok(center) = geometry.point(circle.center)
        {
            let mut poly = Vec::with_capacity(32);
            for i in 0..32 {
                let a = std::f64::consts::TAU * (i as f64) / 32.0;
                let p = [
                    center.position[0] + circle.radius * a.cos(),
                    center.position[1] + circle.radius * a.sin(),
                ];
                if let Ok(px) = window.sketch_pixel(plane, p) {
                    poly.push(px);
                }
            }
            if poly.len() >= 3 {
                overlay.shaded_boundaries.push(poly);
            }
        } else if !region.is_empty() {
            let mut poly = Vec::new();
            for &id in region {
                if let Ok(line) = geometry.line(id)
                    && let Ok(pt) = geometry.point(line.endpoints[0])
                    && let Ok(px) = window.sketch_pixel(plane, pt.position)
                {
                    poly.push(px);
                }
            }
            if poly.len() >= 3 {
                overlay.shaded_boundaries.push(poly);
            }
        }
    }
}

fn project_spacing_annotations(
    window: &dyn HeadWindow,
    plane: SketchPlane,
    geometry: &Sketch2D,
    seed: &[SketchEntityId],
    def: &oblikovati_model::sketch::SketchRectangularPatternDefinition,
    spacing_cm: [f64; 2],
    overlay: &mut GuiSketchPatternOverlay,
) {
    let origin = seed
        .first()
        .and_then(|&id| {
            geometry
                .circle(id)
                .ok()
                .and_then(|c| geometry.point(c.center).ok().map(|p| p.position))
                .or_else(|| {
                    geometry
                        .line(id)
                        .ok()
                        .and_then(|l| geometry.point(l.endpoints[0]).ok().map(|p| p.position))
                })
        })
        .unwrap_or([0.0, 0.0]);
    for (axis, &spacing) in spacing_cm.iter().enumerate() {
        if def.counts[axis] <= 1 {
            continue;
        }
        let mid = [
            origin[0] + 0.5 * def.directions[axis][0] * spacing,
            origin[1] + 0.5 * def.directions[axis][1] * spacing,
        ];
        if let Ok(px) = window.sketch_pixel(plane, mid) {
            let mm = spacing * 10.0;
            let text = if (mm - mm.round()).abs() < 1e-6 {
                format!("{}", mm.round() as i64)
            } else {
                format!("{mm:.3}")
            };
            overlay.spacing_annotations.push((px, text));
        }
    }
}
