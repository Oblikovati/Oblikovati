// SPDX-License-Identifier: GPL-2.0-only
//! Sketch strokes for a viewport, with frames from the current replay (#4308).

use super::{EvaluatedPart, default_part_policy};
use crate::{
    document::PartDocument, eval_source::PartEvalSnapshot,
    feature::work_geometry::WorkGeometryEvaluation,
    kernel::inspect_named_cylinder_face_with_policy,
};
use oblikovati_command_core::{SketchAnnotation, SketchOverlaySampler, WrappedCylinderFrame};
use oblikovati_sketch::{DocumentSketchId, SketchPlane, SketchPoint2D};
use std::sync::Arc;

type SketchFrame = (
    SketchPlane,
    Vec<SketchPoint2D>,
    Option<WrappedCylinderFrame>,
);

impl EvaluatedPart {
    /// Capture the visible sketches of `part`. `file_name` is the value of the file-name text field.
    ///
    /// # Example
    /// ```no_run
    /// fn strokes(evaluated: &oblikovati_part::EvaluatedPart, part: &oblikovati_part::PartDocument) {
    ///     let _ = evaluated.sketch_overlay_sampler(part, "Bracket.opd");
    /// }
    /// ```
    pub fn sketch_overlay_sampler(
        &self,
        part: &PartDocument,
        file_name: &str,
    ) -> Arc<dyn SketchOverlaySampler> {
        let snapshot = part.to_eval_snapshot();
        let datums = self.evaluation().datum_evaluation();
        snapshot.sketches.overlay_sampler(
            &snapshot.parameters,
            file_name,
            (part.curvature_combs(), part.curvature_comb_look()),
            |sketch| self.sketch_frame(&snapshot, &datums, sketch.id()),
        )
    }

    /// The dimension labels, relation marks, and freedom marks of the visible sketches of `part`.
    ///
    /// # Example
    /// ```no_run
    /// fn labels(evaluated: &oblikovati_part::EvaluatedPart, part: &oblikovati_part::PartDocument) {
    ///     let _ = evaluated.sketch_annotations(part);
    /// }
    /// ```
    pub fn sketch_annotations(&self, part: &PartDocument) -> Vec<SketchAnnotation> {
        let snapshot = part.to_eval_snapshot();
        let datums = self.evaluation().datum_evaluation();
        let frame = |id| self.sketch_frame(&snapshot, &datums, id);
        snapshot
            .sketches
            .annotations(&snapshot.parameters, |sketch| frame(sketch.id()))
    }

    /// The origin and the two axes of a planar sketch in model space. A mouse pick needs them.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{EvaluatedPart, PartDocument};
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn frame(evaluated: &EvaluatedPart, part: &PartDocument) {
    ///     let [origin, _x_axis, _y_axis] = evaluated.sketch_axes(part, DocumentSketchId(1)).unwrap();
    ///     assert_eq!(origin, [0.0; 3]);
    /// }
    /// ```
    pub fn sketch_axes(
        &self,
        part: &PartDocument,
        sketch: DocumentSketchId,
    ) -> Result<[[f64; 3]; 3], String> {
        let recipe = self.sketch_plane(part, sketch)?.recipe();
        Ok([recipe.origin, recipe.x_axis, recipe.y_axis])
    }

    /// The current plane of a planar sketch, on an origin plane, a work plane, or a face.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{EvaluatedPart, PartDocument};
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn normal(evaluated: &EvaluatedPart, part: &PartDocument) -> [f64; 3] {
    ///     evaluated.sketch_plane(part, DocumentSketchId(1)).unwrap().normal()
    /// }
    /// ```
    pub fn sketch_plane(
        &self,
        part: &PartDocument,
        sketch: DocumentSketchId,
    ) -> Result<SketchPlane, String> {
        let snapshot = part.to_eval_snapshot();
        let datums = self.evaluation().datum_evaluation();
        let (plane, _, wrapped) = self.sketch_frame(&snapshot, &datums, sketch)?;
        if wrapped.is_some() {
            return Err(format!(
                "sketch {}: expected a planar sketch, got one on a cylinder",
                sketch.0
            ));
        }
        Ok(plane)
    }

    fn sketch_frame(
        &self,
        snapshot: &PartEvalSnapshot,
        datums: &WorkGeometryEvaluation,
        id: DocumentSketchId,
    ) -> Result<SketchFrame, String> {
        let sketch = snapshot.sketches.get(id).map_err(|e| e.to_string())?;
        if sketch.is_wrapped_cylinder() {
            let cylinder = self.wrapped_frame(snapshot, id)?;
            return Ok((SketchPlane::xy(), Vec::new(), Some(cylinder)));
        }
        let plane = snapshot
            .resolve_sketch_plane_with_replay_datums(id, datums)
            .map_err(|e| e.to_string())?;
        // A lost projection must not hide the rest of the sketch; the solve reports it.
        let points = snapshot
            .resolve_sketch_projected_points_with_datums(id, datums)
            .unwrap_or_default();
        Ok((plane, points, None))
    }

    fn wrapped_frame(
        &self,
        snapshot: &PartEvalSnapshot,
        id: DocumentSketchId,
    ) -> Result<WrappedCylinderFrame, String> {
        let sketch = snapshot.sketches.get(id).map_err(|e| e.to_string())?;
        let missing = || format!("sketch {}: expected a cylindrical support face", id.0);
        let wrapped = sketch.wrapped_cylinder().ok_or_else(missing)?;
        let key = wrapped.face().key();
        let body = self
            .find_solid_owning_face(key)
            .map_err(|e| e.to_string())?;
        let (scope, guid, policy) = (self.scope(), self.document_guid(), default_part_policy());
        let angle = wrapped.seam_angle();
        let info = inspect_named_cylinder_face_with_policy(body, scope, guid, key, angle, policy)?
            .ok_or_else(missing)?;
        Ok(cylinder_info_to_frame(info))
    }
}

fn cylinder_info_to_frame(info: crate::kernel::WrappedCylinderSupportInfo) -> WrappedCylinderFrame {
    WrappedCylinderFrame {
        origin: info.origin,
        axis: info.axis,
        radial: info.radial,
        radius: info.radius,
        seam_angle: info.seam_angle,
        v_bounds: info.v_bounds,
        outward_normal_forward: info.outward_normal_forward,
    }
}
