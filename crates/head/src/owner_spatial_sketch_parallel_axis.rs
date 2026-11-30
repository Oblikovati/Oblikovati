// SPDX-License-Identifier: GPL-2.0-only
//! Apply 3D Sketch axis/plane-parallel constraints (e.g. Parallel with X Axis).
use super::super::*;
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialAxis, SpatialSketchAxisConstraint, align_segment_parallel_to_axis},
};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn apply_spatial_parallel_axis(
        &mut self,
        document: u64,
        sketch_id: DocumentSketchId,
        line_id: SketchEntityId,
        axis: SpatialAxis,
    ) -> Result<(), String> {
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("3D Parallel Axis", |snapshot, ids| {
                let current = snapshot
                    .sketches
                    .spatial(sketch_id)
                    .ok_or_else(|| format!("3D sketch {sketch_id:?}: not found"))?
                    .clone();
                let mov_line = current
                    .line(line_id)
                    .ok_or_else(|| format!("line {line_id:?}: not found"))?;
                let (mov_a, mov_b) = current
                    .line_endpoints(mov_line)
                    .ok_or_else(|| format!("line {line_id:?}: missing endpoints"))?;
                let (new_a, new_b) = align_segment_parallel_to_axis(mov_a, mov_b, axis)?;
                let mut points = current.points().to_vec();
                if let Some(slot) = points.iter_mut().find(|p| p.id == mov_line.endpoints[0]) {
                    slot.position = new_a;
                }
                if let Some(slot) = points.iter_mut().find(|p| p.id == mov_line.endpoints[1]) {
                    slot.position = new_b;
                }
                let mut axes = current.axis_constraints().to_vec();
                if !axes.iter().any(|c| c.line == line_id && c.axis == axis) {
                    let cid = ids
                        .allocate_sketch_entity()
                        .map_err(|cause| cause.to_string())?;
                    axes.push(SpatialSketchAxisConstraint {
                        id: cid,
                        line: line_id,
                        axis,
                        hidden: false,
                    });
                }
                let updated = current.with_points_and_axis_constraints(points, axes)?;
                snapshot
                    .sketches
                    .replace_spatial(updated)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        self.part_scenes.invalidate_presentation();
        Ok(())
    }
}
