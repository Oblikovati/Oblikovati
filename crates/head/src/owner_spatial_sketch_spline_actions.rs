// SPDX-License-Identifier: GPL-2.0-only
//! Construction, curvature, and polygon-visibility toggle commands for 3D Sketch splines and curves.
use super::super::*;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(in crate::owner) fn toggle_spatial_construction(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line;
        if let Some((sketch_id, line_id)) = st.selected_line {
            let now_construction = self
                .files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Construction", |snapshot, _| {
                    let current = snapshot
                        .sketches
                        .spatial(sketch_id)
                        .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                        .clone();
                    let points = current.points().to_vec();
                    let mut lines = current.lines().to_vec();
                    let constraints = current.constraints().to_vec();
                    let annotations = current.length_annotations().to_vec();
                    let mut flag = false;
                    if let Some(slot) = lines.iter_mut().find(|l| l.id == line_id) {
                        slot.construction = !slot.construction;
                        flag = slot.construction;
                    }
                    let updated = current.with_lines_and_constraints(
                        points,
                        lines,
                        constraints,
                        annotations,
                    )?;
                    snapshot
                        .sketches
                        .replace_spatial(updated)
                        .map_err(|cause| cause.to_string())?;
                    Ok::<_, String>(flag)
                })
                .map_err(|cause| cause.to_string())?;
            self.create_features
                .spatial_sketch
                .line
                .spline
                .construction_just_enabled = now_construction;
            self.part_scenes.invalidate_presentation();
            return Ok(true);
        }
        if let Some((sketch_id, arc_id)) = st.arc.selected_arc {
            let now_construction = self
                .files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Construction", |snapshot, _| {
                    let current = snapshot
                        .sketches
                        .spatial(sketch_id)
                        .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                        .clone();
                    let points = current.points().to_vec();
                    let mut arcs = current.arcs().to_vec();
                    let center_points = current.center_points().to_vec();
                    let mut flag = false;
                    if let Some(slot) = arcs.iter_mut().find(|a| a.id == arc_id) {
                        slot.construction = !slot.construction;
                        flag = slot.construction;
                    }
                    let updated = current.with_arcs_and_points(points, arcs, center_points)?;
                    snapshot
                        .sketches
                        .replace_spatial(updated)
                        .map_err(|cause| cause.to_string())?;
                    Ok::<_, String>(flag)
                })
                .map_err(|cause| cause.to_string())?;
            self.create_features
                .spatial_sketch
                .line
                .spline
                .construction_just_enabled = now_construction;
            self.part_scenes.invalidate_presentation();
            return Ok(true);
        }
        if let Some((sketch_id, spline_id)) = st.spline.selected_spline {
            let now_construction = self
                .files
                .commands(document)
                .map_err(|cause| cause.to_string())?
                .run("Construction", |snapshot, _| {
                    let current = snapshot
                        .sketches
                        .spatial(sketch_id)
                        .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                        .clone();
                    let points = current.points().to_vec();
                    let mut splines = current.splines().to_vec();
                    let mut flag = false;
                    if let Some(slot) = splines.iter_mut().find(|s| s.id == spline_id) {
                        slot.construction = !slot.construction;
                        flag = slot.construction;
                    }
                    let updated = current.with_splines_and_points(points, splines)?;
                    snapshot
                        .sketches
                        .replace_spatial(updated)
                        .map_err(|cause| cause.to_string())?;
                    Ok::<_, String>(flag)
                })
                .map_err(|cause| cause.to_string())?;
            self.create_features
                .spatial_sketch
                .line
                .spline
                .construction_just_enabled = now_construction;
            self.part_scenes.invalidate_presentation();
            return Ok(true);
        }
        Ok(false)
    }

    pub(in crate::owner) fn toggle_selected_spline_curvature(&mut self) -> bool {
        let Some((sid, spid)) = self
            .create_features
            .spatial_sketch
            .line
            .spline
            .selected_spline
        else {
            return false;
        };
        let key = (sid.0, spid.0);
        let set = &mut self
            .create_features
            .spatial_sketch
            .line
            .spline
            .curvature_splines;
        if !set.remove(&key) {
            set.insert(key);
        }
        true
    }

    pub(in crate::owner) fn toggle_selected_spline_polygon_visibility(
        &mut self,
        document: u64,
    ) -> Result<bool, String> {
        let st = &self.create_features.spatial_sketch.line;
        let target = st
            .spline
            .selected_spline
            .or_else(|| {
                st.spline
                    .selected_polygon_segment
                    .map(|(sk, sp, _)| (sk, sp))
            })
            .or_else(|| {
                let (sketch_id, pt_id) = st.arc.selected_point?;
                let session = self.files.workspace().session(document).ok()?;
                let spatial = session.snapshot().sketches.spatial(sketch_id)?;
                spatial
                    .splines()
                    .iter()
                    .find(|s| s.control_vertices.contains(&pt_id))
                    .map(|s| (sketch_id, s.id))
            });
        let Some((sketch_id, spline_id)) = target else {
            return Ok(false);
        };
        let now_visible = self
            .files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Polygon Visibility", |snapshot, _| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let points = current.points().to_vec();
                let mut splines = current.splines().to_vec();
                let mut vis = true;
                if let Some(slot) = splines.iter_mut().find(|s| s.id == spline_id) {
                    slot.polygon_visible = !slot.polygon_visible;
                    vis = slot.polygon_visible;
                }
                let updated = current.with_splines_and_points(points, splines)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())?;
                Ok::<_, String>(vis)
            })
            .map_err(|cause| cause.to_string())?;
        if !now_visible {
            let st = &mut self.create_features.spatial_sketch.line;
            if st
                .spline
                .selected_polygon_segment
                .is_some_and(|(sk, sp, _)| sk == sketch_id && sp == spline_id)
            {
                st.spline.selected_polygon_segment = None;
            }
            if st.arc.selected_point.is_some() {
                st.arc.selected_point = None;
            }
        }
        self.part_scenes.invalidate_presentation();
        Ok(true)
    }
}
