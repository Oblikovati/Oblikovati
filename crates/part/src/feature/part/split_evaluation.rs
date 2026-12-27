// SPDX-License-Identifier: GPL-2.0-only
//! Evaluate Part Modify Split features (face splits and multi-body solid splits, #3918).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        FeatureId,
        hole::HoleOriginPlane,
        split::{
            ResolvedSplit, ResolvedSplitCurve, ResolvedSplitTarget, ResolvedSplitTool,
            SplitDefinition, SplitKeepSide, SplitMode, SplitTarget, SplitTool,
        },
        work_plane::WorkPlaneResolver,
    },
    history::DocumentSnapshot,
    sketch::{SketchEntityId, SketchPlane},
};
use std::collections::BTreeSet;

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_split(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &SplitDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slot = self.resolve_slot(backend, definition.body_source(), definition.body())?;
        let tool = self
            .resolve_split_tool(snapshot, backend, definition.tool())
            .map_err(PartFeatureFailure::SplitInput)?;
        let input = build_resolved_split(definition, tool);
        let body = self.require_body(slot, "split body slot")?;
        let results = backend.evaluate_split(feature, body, input)?;
        self.commit_split_results(backend, slot, feature, definition, results)
    }

    fn commit_split_results(
        &mut self,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        slot: BodySlot,
        feature: FeatureId,
        definition: &SplitDefinition,
        mut results: Vec<crate::kernel::NamedSolid>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let expected = expected_split_count(definition);
        if results.len() != expected {
            return Err(PartFeatureFailure::SplitInput(format!(
                "split outputs {}: expected {expected} bodies",
                results.len()
            )));
        }
        if expected == 1 {
            let body = results.remove(0);
            return self.verify_and_commit_replaced(
                backend,
                slot,
                feature,
                definition.body(),
                body,
            );
        }
        self.commit_two_split_bodies(slot, feature, results)
    }

    fn commit_two_split_bodies(
        &mut self,
        slot: BodySlot,
        feature: FeatureId,
        results: Vec<crate::kernel::NamedSolid>,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let slots: Vec<_> = (0..results.len())
            .map(|i| BodySlot {
                feature,
                output: i as u32,
            })
            .collect();
        let slot_set: BTreeSet<_> = slots.iter().copied().collect();
        self.body_lineage
            .replace_with_outputs(slot, feature, slot_set)
            .map_err(PartFeatureFailure::BodyReference)?;
        self.bodies.remove(&slot);
        self.bodies.extend(slots.into_iter().zip(results));
        Ok(())
    }

    fn resolve_split_tool(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        tool: &SplitTool,
    ) -> Result<ResolvedSplitTool, String> {
        match tool {
            SplitTool::OriginPlane(origin) => Ok(ResolvedSplitTool::Plane(origin_plane(*origin))),
            SplitTool::WorkPlane(plane_id) => self
                .datums
                .plane(*plane_id)
                .map(ResolvedSplitTool::Plane)
                .map_err(|cause| format!("split work plane {plane_id:?}: {cause}")),
            SplitTool::SketchCurve { sketch, entity } => self
                .resolve_sketch_curve(snapshot, backend, *sketch, *entity)
                .map(ResolvedSplitTool::Curve),
        }
    }

    fn resolve_sketch_curve(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &crate::kernel::PartKernelEvaluator<'_>,
        sketch_id: DocumentSketchId,
        entity: SketchEntityId,
    ) -> Result<ResolvedSplitCurve, String> {
        let resolved =
            self.resolve_converged_sketch_with_face(snapshot, backend, sketch_id, "split")?;
        let (geometry, plane) = (resolved.sketch.geometry(), resolved.plane);
        if let Ok(line) = geometry.line(entity) {
            let (start, end, plane_normal) =
                Self::resolve_sketch_line_3d(geometry, plane, line.endpoints)?;
            return Ok(ResolvedSplitCurve::Line {
                start,
                end,
                plane_normal,
            });
        }
        resolve_split_arc_or_circle(geometry, plane, sketch_id, entity)
    }
}

fn expected_split_count(definition: &SplitDefinition) -> usize {
    match (definition.mode(), definition.keep_side()) {
        (SplitMode::Solid, SplitKeepSide::Both) => 2,
        _ => 1,
    }
}

fn resolve_split_arc_or_circle(
    geometry: &crate::sketch::Sketch2D,
    plane: SketchPlane,
    sketch_id: DocumentSketchId,
    entity: SketchEntityId,
) -> Result<ResolvedSplitCurve, String> {
    if let Ok(arc) = geometry.arc(entity) {
        return resolve_split_arc(
            geometry,
            plane,
            [arc.center, arc.start, arc.end],
            arc.counter_clockwise,
        );
    }
    if let Ok(circle) = geometry.circle(entity) {
        return resolve_split_circle(geometry, plane, circle.center, circle.radius);
    }
    Err(format!(
        "split sketch {sketch_id:?}, entity {entity:?}: expected a line, arc, or circle"
    ))
}

fn build_resolved_split(definition: &SplitDefinition, tool: ResolvedSplitTool) -> ResolvedSplit {
    let target = match definition.target() {
        SplitTarget::AllFaces { .. } => ResolvedSplitTarget::AllFaces,
        SplitTarget::Faces { faces, .. } => ResolvedSplitTarget::Faces(faces.clone()),
        SplitTarget::Solid { .. } => ResolvedSplitTarget::Solid,
    };
    ResolvedSplit {
        mode: definition.mode(),
        tool,
        target,
        keep_side: definition.keep_side(),
    }
}

fn resolve_split_arc(
    geometry: &crate::sketch::Sketch2D,
    plane: SketchPlane,
    [center, start, end]: [SketchEntityId; 3],
    counter_clockwise: bool,
) -> Result<ResolvedSplitCurve, String> {
    let pt = |id| {
        let p = geometry.point(id).map_err(|c| c.to_string())?.position;
        plane.to_model(p).map_err(|e| e.to_string())
    };
    Ok(ResolvedSplitCurve::Arc {
        center: pt(center)?,
        start: pt(start)?,
        end: pt(end)?,
        counter_clockwise,
        plane,
    })
}

fn resolve_split_circle(
    geometry: &crate::sketch::Sketch2D,
    plane: SketchPlane,
    center: SketchEntityId,
    radius: f64,
) -> Result<ResolvedSplitCurve, String> {
    let p = geometry.point(center).map_err(|c| c.to_string())?.position;
    Ok(ResolvedSplitCurve::Circle {
        center: plane.to_model(p).map_err(|e| e.to_string())?,
        radius,
        plane,
    })
}

fn origin_plane(plane: HoleOriginPlane) -> SketchPlane {
    match plane {
        HoleOriginPlane::Xy => SketchPlane::xy(),
        HoleOriginPlane::Xz => SketchPlane::xz(),
        HoleOriginPlane::Yz => SketchPlane::yz(),
    }
}
