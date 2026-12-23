// SPDX-License-Identifier: GPL-2.0-only
//! Wrapped cylindrical face inspection and preview facade on [`EvaluatedPart`] (#4187, #4189).

use super::EvaluatedPart;
use crate::{
    document::PartDocument,
    feature::{
        sketch_prism::{SketchPrismDefinition, SketchPrismDirection},
        work_geometry::DatumLength,
    },
    kernel::{
        NamedSolid, PrismMeshOptions, certified_sketch_regions_with_policy,
        inspect_named_cylinder_face_with_policy, preview_wrapped_cylinder_extrusion,
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;

impl EvaluatedPart {
    /// Return `Ok(true)` if `face_key` names a cylindrical face on any live solid body,
    /// `Ok(false)` if it names a non-cylindrical face, or an error if the face is not found.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::EvaluatedPart;
    /// fn check(evaluated: &EvaluatedPart, face_key: &[u8]) {
    ///     let _ = evaluated.is_cylindrical_face(face_key, 0.0);
    /// }
    /// ```
    pub fn is_cylindrical_face(
        &self,
        face_key: &[u8],
        seam_angle: f64,
    ) -> Result<bool, DomainError> {
        if !seam_angle.is_finite() {
            return Err(wrapped_err(
                format!("seam angle {seam_angle}"),
                "finite radians",
            ));
        }
        let body = self.find_solid_owning_face(face_key)?;
        let policy = crate::eval::default_part_policy();
        let (scope, guid) = (self.scope(), self.document_guid());
        let info = inspect_named_cylinder_face_with_policy(
            body, scope, guid, face_key, seam_angle, policy,
        )
        .map_err(|e| wrapped_err("inspect cylindrical face", e))?;
        Ok(info.is_some())
    }

    /// Build a non-mutating wrapped cylindrical Boss or Pocket preview mesh and return its face count.
    ///
    /// # Example
    /// ```no_run
    /// use oblikovati_part::{EvaluatedPart, PartDocument};
    /// use oblikovati_sketch::DocumentSketchId;
    /// fn preview(evaluated: &EvaluatedPart, doc: &PartDocument, sketch_id: DocumentSketchId) {
    ///     let _ = evaluated.preview_wrapped_cylinder_extrusion(doc, sketch_id, 0, 2.0, false);
    /// }
    /// ```
    pub fn preview_wrapped_cylinder_extrusion(
        &self,
        doc: &PartDocument,
        sketch_id: DocumentSketchId,
        profile_index: usize,
        depth: f64,
        flipped: bool,
    ) -> Result<usize, DomainError> {
        let policy = crate::eval::default_part_policy();
        let snapshot = solved_preview_snapshot(doc)?;
        let def =
            build_wrapped_preview_def(&snapshot, sketch_id, profile_index, depth, flipped, policy)?;
        let resolved = def
            .resolve_wrapped_cylinder(&snapshot)
            .map_err(|e| wrapped_err("resolve wrapped preview", e))?;
        let support_body = self.find_solid_owning_face(resolved.support.face().key())?;
        self.count_wrapped_preview_faces(support_body, resolved, policy)
    }

    fn count_wrapped_preview_faces(
        &self,
        body: &NamedSolid,
        resolved: crate::feature::sketch_prism::ResolvedWrappedCylinderPrism<'_>,
        policy: crate::kernel::PrismResolutionPolicy,
    ) -> Result<usize, DomainError> {
        const OPTS: PrismMeshOptions = PrismMeshOptions {
            chord_error: 0.05,
            angular_error: 0.25,
        };
        let (scope, guid) = (self.scope(), self.document_guid());
        preview_wrapped_cylinder_extrusion(body, scope, guid, resolved, policy, OPTS, || false)
            .map(|preview| preview.faces.len())
            .map_err(|e| wrapped_err("wrapped preview build", e))
    }

    pub(super) fn find_solid_owning_face(
        &self,
        face_key: &[u8],
    ) -> Result<&NamedSolid, DomainError> {
        for body in self.evaluation().ordered_bodies() {
            if body.is_surface() {
                continue;
            }
            let keys = body
                .face_reference_keys(self.scope(), self.document_guid())
                .map_err(|e| wrapped_err("face_reference_keys", e))?;
            if keys.iter().any(|k| k.as_slice() == face_key) {
                return Ok(body);
            }
        }
        Err(wrapped_err(
            "wrapped cylinder face key",
            "an active solid face reference key in the evaluated part",
        ))
    }
}

fn build_wrapped_preview_def(
    snapshot: &crate::eval_source::PartEvalSnapshot,
    sketch_id: DocumentSketchId,
    profile_index: usize,
    depth: f64,
    flipped: bool,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<SketchPrismDefinition, DomainError> {
    let selection = select_preview_region(snapshot, sketch_id, profile_index, policy)?;
    let zero = DatumLength::Constant(0.0);
    let disp = [zero, zero, DatumLength::Constant(depth)];
    let def = SketchPrismDefinition::new(sketch_id, selection, disp)
        .map_err(|e| wrapped_err("wrapped preview definition", e))?;
    if !flipped {
        return Ok(def);
    }
    def.with_direction(SketchPrismDirection::Negative)
        .map_err(|e| wrapped_err("wrapped preview direction", e))
}

fn select_preview_region(
    snapshot: &crate::eval_source::PartEvalSnapshot,
    sketch_id: DocumentSketchId,
    profile_index: usize,
    policy: crate::kernel::PrismResolutionPolicy,
) -> Result<crate::feature::sketch_prism::SketchPrismSelection, DomainError> {
    let regions = certified_sketch_regions_with_policy(snapshot, sketch_id, policy)
        .map_err(|e| wrapped_err("discover wrapped preview profiles", e))?;
    regions
        .get(profile_index)
        .ok_or_else(|| wrapped_err("profileIndex", format!("0..{}", regions.len())))
        .map(|region| region.selection())
}

fn solved_preview_snapshot(
    doc: &PartDocument,
) -> Result<crate::eval_source::PartEvalSnapshot, DomainError> {
    let mut snapshot = doc.to_eval_snapshot();
    let datums = snapshot
        .effective_work_geometry()
        .evaluate_work_geometry(&snapshot.parameters)
        .map_err(|e| wrapped_err("evaluate datums", e))?;
    let solved =
        snapshot.solve_pending_document_sketches_with_datums(Default::default(), || false, &datums);
    snapshot.sketches = solved.candidate;
    Ok(snapshot)
}

fn wrapped_err(subject: impl Into<String>, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: detail.to_string(),
    }
}
