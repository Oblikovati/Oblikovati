// SPDX-License-Identifier: GPL-2.0-only
//! Viewport picking, boundary region detection, and preview construction for 2D Sketch Circular Pattern.
use super::super::super::*;
use super::SketchCircularPatternState;
use crate::{
    HeadWindow,
    owner::sketch_interaction::sketch_copy::{copy_pointer, is_cancel},
    sketch_tool::SketchToolState,
};
use oblikovati_gui::GuiSketchCircularPatternStage;
use oblikovati_model::sketch::{
    Sketch2D, SketchEntityId, SketchPatternBoundary, SketchPatternBoundaryRegion,
};
use oblikovati_session::selection::SelectionClickMode;
use oblikovati_viewport::{ViewportEvent, ViewportSketchPreview};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner::sketch_interaction) fn process_sketch_circular_pattern(
        &mut self,
        mut tool: Box<SketchCircularPatternState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if is_cancel(event) {
            self.sketch_alias.clear();
            self.command_notice = Some(match self.clear_geometric_picks(tool.edit) {
                Ok(()) => DesktopCommandNotice::Ready,
                Err(cause) => DesktopCommandNotice::AuthoringFailed { cause },
            });
            return true;
        }
        let outcome = self.circular_pattern_event(&mut tool, event, window);
        let changed = !matches!(outcome, Ok(false));
        if let Err(cause) = outcome {
            self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
        }
        self.sketch_tool = Some(SketchToolState::CircularPattern(tool));
        changed
    }

    fn circular_pattern_event(
        &mut self,
        tool: &mut SketchCircularPatternState,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        if window.navigation_active() {
            return Ok(false);
        }
        let Some((pixel, click)) = copy_pointer(event) else {
            return Ok(false);
        };
        if !click {
            return Ok(false);
        }
        let changed = match tool.stage {
            GuiSketchCircularPatternStage::Geometry => {
                self.circular_pattern_pick_geometry(tool, pixel, window)?
            }
            GuiSketchCircularPatternStage::Axis => {
                self.circular_pattern_pick_axis(tool, pixel, window)?
            }
            GuiSketchCircularPatternStage::Boundary => {
                self.circular_pattern_pick_boundary(tool, pixel, window)?
            }
            GuiSketchCircularPatternStage::BasePoint => {
                self.circular_pattern_pick_base_point(tool, pixel, window)?
            }
            GuiSketchCircularPatternStage::Suppress => {
                self.circular_pattern_pick_suppress(tool, pixel, window)?
            }
        };
        if changed {
            self.rebuild_circular_pattern_preview(tool);
        }
        Ok(changed)
    }

    fn circular_pattern_pick_geometry(
        &mut self,
        tool: &mut SketchCircularPatternState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let hit = match self.resolve_sketch_hit(
            tool.edit,
            pixel,
            window,
            super::super::super::sketch_picking::SketchPickFilter::Curves,
        )? {
            Some(hit) => hit,
            None => {
                let Some(hit) = self.resolve_sketch_hit(
                    tool.edit,
                    pixel,
                    window,
                    super::super::super::sketch_picking::SketchPickFilter::Any,
                )?
                else {
                    return Ok(false);
                };
                hit
            }
        };
        self.store_sketch_click(tool.edit, Some(hit.entity), SelectionClickMode::Toggle)?;
        if let Some(pos) = tool.seed.iter().position(|id| *id == hit.entity) {
            tool.seed.remove(pos);
        } else {
            tool.seed.push(hit.entity);
        }
        Ok(true)
    }

    fn circular_pattern_pick_axis(
        &mut self,
        tool: &mut SketchCircularPatternState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(pos) = self.snap_sketch_point_pick(tool.edit, pixel, window)? else {
            return Ok(false);
        };
        tool.axis = Some(pos);
        Ok(true)
    }

    fn circular_pattern_pick_base_point(
        &mut self,
        tool: &mut SketchCircularPatternState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(pos) = self.snap_sketch_point_pick(tool.edit, pixel, window)? else {
            return Ok(false);
        };
        tool.base_point = Some(pos);
        if let Some(boundary) = tool.boundary.as_mut() {
            boundary.base_point = Some(pos);
        }
        Ok(true)
    }

    fn circular_pattern_pick_boundary(
        &mut self,
        tool: &mut SketchCircularPatternState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(click_pt) = window.sketch_point(pixel, tool.edit.plane)? else {
            return Ok(false);
        };
        let region = self.detect_boundary_region(tool, click_pt)?;
        let Some(region) = region else {
            return Ok(false);
        };
        tool.boundary = Some(SketchPatternBoundary {
            region,
            mode: tool.boundary_mode,
            base_point: tool.base_point,
        });
        Ok(true)
    }

    fn circular_pattern_pick_suppress(
        &mut self,
        tool: &mut SketchCircularPatternState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(click_pt) = window.sketch_point(pixel, tool.edit.plane)? else {
            return Ok(false);
        };
        let Some(def) = tool.current_definition() else {
            return Ok(false);
        };
        let geometry = {
            let session = self
                .files
                .workspace()
                .session(tool.edit.document)
                .map_err(|cause| cause.to_string())?;
            session
                .snapshot()
                .sketches
                .get(tool.edit.sketch)
                .map_err(|cause| cause.to_string())?
                .geometry()
                .clone()
        };
        let Some(seed_center) = seed_representative_point(&geometry, &def.seed) else {
            return Ok(false);
        };
        let mut best: Option<(u32, f64)> = None;
        for (index, theta) in def.occurrence_angles() {
            let occ_center = rotate_2d(seed_center, def.center, theta);
            let dist = (occ_center[0] - click_pt[0]).hypot(occ_center[1] - click_pt[1]);
            if best.is_none_or(|(_, d)| dist < d) {
                best = Some((index, dist));
            }
        }
        let Some((index, _)) = best else {
            return Ok(false);
        };
        if !tool.suppressed.remove(&index) {
            tool.suppressed.insert(index);
        }
        Ok(true)
    }

    fn snap_sketch_point_pick(
        &self,
        edit: crate::HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<[f64; 2]>, String> {
        let Some(raw) = window.sketch_point(pixel, edit.plane)? else {
            return Ok(None);
        };
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let geometry = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        let mut best: Option<(f64, [f64; 2])> = None;
        let snap_tol = 0.25;
        let d_origin = raw[0].hypot(raw[1]);
        if d_origin <= snap_tol {
            best = Some((d_origin, [0.0, 0.0]));
        }
        for pt in geometry.points() {
            let d = (pt.position[0] - raw[0]).hypot(pt.position[1] - raw[1]);
            if d <= snap_tol && best.is_none_or(|(best_d, _)| d < best_d) {
                best = Some((d, pt.position));
            }
        }
        Ok(Some(best.map_or(raw, |(_, pos)| pos)))
    }

    fn detect_boundary_region(
        &self,
        tool: &SketchCircularPatternState,
        click_pt: [f64; 2],
    ) -> Result<Option<SketchPatternBoundaryRegion>, String> {
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let snapshot = session.snapshot();
        let geometry = snapshot
            .sketches
            .get(tool.edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry();
        // 1. Check non-seed circles in active sketch containing the click point.
        for circle in geometry.circles() {
            if tool.seed.contains(&circle.id) {
                continue;
            }
            if let Ok(center) = geometry.point(circle.center) {
                let d = (click_pt[0] - center.position[0]).hypot(click_pt[1] - center.position[1]);
                if d <= circle.radius + 1e-4 {
                    return Ok(Some(SketchPatternBoundaryRegion::Circle {
                        center: center.position,
                        radius: circle.radius,
                    }));
                }
            }
        }
        // 2. Check closed polygon loop (e.g. rectangle) in active sketch.
        if let Some(poly) = closed_line_polygon(geometry, &tool.seed) {
            let region = SketchPatternBoundaryRegion::Polygon(poly);
            if region.contains_point(click_pt) {
                return Ok(Some(region));
            }
        }
        // 3. Check concentric circles in another sketch (e.g. annular solid face coplanar with this sketch).
        for other in snapshot.sketches.sketches() {
            if other.id() == tool.edit.sketch {
                continue;
            }
            let other_geom = other.geometry();
            if other_geom.circles().len() >= 2 {
                let mut concentric: Vec<([f64; 2], f64)> = other_geom
                    .circles()
                    .iter()
                    .filter_map(|c| Some((other_geom.point(c.center).ok()?.position, c.radius)))
                    .collect();
                concentric.sort_by(|a, b| b.1.total_cmp(&a.1));
                if let (Some((c0, r_out)), Some((c1, r_in))) =
                    (concentric.first(), concentric.get(1))
                    && (c0[0] - c1[0]).hypot(c0[1] - c1[1]) < 1e-4
                {
                    let region = SketchPatternBoundaryRegion::Annulus {
                        center: *c0,
                        outer_radius: *r_out,
                        inner_radius: *r_in,
                    };
                    if region.contains_point(click_pt) {
                        return Ok(Some(region));
                    }
                }
            }
        }
        Ok(None)
    }

    pub(super) fn rebuild_circular_pattern_preview(&self, tool: &mut SketchCircularPatternState) {
        tool.preview = None;
        tool.preview_occurrence_count = 0;
        tool.excluded_indices.clear();
        let Some(def) = tool.current_definition() else {
            return;
        };
        let Ok(session) = self.files.workspace().session(tool.edit.document) else {
            return;
        };
        let Ok(placed) = session.snapshot().sketches.get(tool.edit.sketch) else {
            return;
        };
        let mut preview_def = def.clone();
        // Preview displays boundary-excluded occurrences as red/dashed rather than hiding them.
        preview_def.boundary = None;
        let mut base = placed.geometry().clone();
        // When editing an existing pattern, replace its old members in the preview clone.
        if let Some(pattern_id) = tool.editing_pattern
            && base.circular_patterns().iter().any(|p| p.id == pattern_id)
        {
            let mut stripped = base.clone();
            let mut next_id = 900_000u64;
            let _ =
                stripped.edit_circular_pattern(pattern_id, preview_def.clone(), true, &mut || {
                    next_id += 1;
                    Ok(SketchEntityId(next_id))
                });
            base = stripped;
        }
        let angles = def.occurrence_angles();
        if def.is_boundary_excluded(placed.geometry(), 0.0) {
            tool.excluded_indices.push(0);
        }
        let mut distinct_angles: Vec<f64> = vec![0.0];
        for (index, theta) in &angles {
            if def.is_boundary_excluded(placed.geometry(), *theta) {
                tool.excluded_indices.push(*index);
            }
            if def.suppressed.contains(index) {
                continue;
            }
            let norm = theta.rem_euclid(std::f64::consts::TAU);
            let norm = if (norm - std::f64::consts::TAU).abs() < 1e-4 {
                0.0
            } else {
                norm
            };
            if !distinct_angles.iter().any(|a| (a - norm).abs() < 1e-4) {
                distinct_angles.push(norm);
            }
        }
        tool.preview_occurrence_count = distinct_angles.len();
        let mut preview_geom = placed.geometry().clone();
        let mut next_id = 950_000u64;
        let members = if tool.editing_pattern.is_some() {
            base.circular_patterns()
                .iter()
                .find(|p| Some(p.id) == tool.editing_pattern)
                .map(|p| {
                    p.members
                        .iter()
                        .flat_map(|m| m.entities.iter().copied())
                        .collect()
                })
                .unwrap_or_default()
        } else {
            let created =
                preview_geom.add_circular_pattern_nonassociative(&preview_def, &mut || {
                    next_id += 1;
                    Ok(SketchEntityId(next_id))
                });
            created
                .map(|list| {
                    list.into_iter()
                        .flat_map(|m| m.entities)
                        .collect::<Vec<_>>()
                })
                .unwrap_or_default()
        };
        let final_geom = if tool.editing_pattern.is_some() {
            base
        } else {
            preview_geom
        };
        tool.preview = Some(ViewportSketchPreview::Resolved {
            plane: tool.edit.plane,
            geometry: Box::new(final_geom),
            members,
        });
    }
}

fn closed_line_polygon(geometry: &Sketch2D, seed: &[SketchEntityId]) -> Option<Vec<[f64; 2]>> {
    let lines: Vec<([f64; 2], [f64; 2])> = geometry
        .lines()
        .iter()
        .filter(|line| !seed.contains(&line.id))
        .filter_map(|line| {
            let a = geometry.point(line.endpoints[0]).ok()?.position;
            let b = geometry.point(line.endpoints[1]).ok()?.position;
            Some((a, b))
        })
        .collect();
    if lines.len() < 3 {
        return None;
    }
    let mut visited = vec![false; lines.len()];
    for start in 0..lines.len() {
        if visited[start] {
            continue;
        }
        let mut chain = vec![lines[start].0, lines[start].1];
        visited[start] = true;
        loop {
            let Some(&tail) = chain.last() else {
                break;
            };
            if chain.len() >= 4 && (tail[0] - chain[0][0]).hypot(tail[1] - chain[0][1]) < 1e-4 {
                chain.pop();
                return Some(chain);
            }
            let mut found = None;
            for (idx, &(a, b)) in lines.iter().enumerate() {
                if visited[idx] {
                    continue;
                }
                if (a[0] - tail[0]).hypot(a[1] - tail[1]) < 1e-4 {
                    found = Some((idx, b));
                    break;
                }
                if (b[0] - tail[0]).hypot(b[1] - tail[1]) < 1e-4 {
                    found = Some((idx, a));
                    break;
                }
            }
            match found {
                Some((idx, next_pt)) => {
                    visited[idx] = true;
                    chain.push(next_pt);
                }
                None => break,
            }
        }
    }
    None
}

fn seed_representative_point(geometry: &Sketch2D, seed: &[SketchEntityId]) -> Option<[f64; 2]> {
    let &first = seed.first()?;
    if let Ok(circle) = geometry.circle(first) {
        return Some(geometry.point(circle.center).ok()?.position);
    }
    if let Ok(line) = geometry.line(first) {
        let a = geometry.point(line.endpoints[0]).ok()?.position;
        let b = geometry.point(line.endpoints[1]).ok()?.position;
        return Some([(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5]);
    }
    if let Ok(ellipse) = geometry.ellipse(first) {
        return Some(geometry.point(ellipse.center()).ok()?.position);
    }
    if let Ok(arc) = geometry.arc(first) {
        return Some(geometry.point(arc.center).ok()?.position);
    }
    geometry.point(first).ok().map(|p| p.position)
}

fn rotate_2d(point: [f64; 2], center: [f64; 2], theta: f64) -> [f64; 2] {
    let dx = point[0] - center[0];
    let dy = point[1] - center[1];
    let (sin, cos) = theta.sin_cos();
    [
        center[0] + dx * cos - dy * sin,
        center[1] + dx * sin + dy * cos,
    ]
}
