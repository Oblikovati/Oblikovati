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
        NamedSolid, PrismMeshOptions, PrismResolution, PrismResolutionPolicy,
        inspect_named_cylinder_face_with_policy, preview_wrapped_cylinder_extrusion,
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;

impl EvaluatedPart {
    /// Return `Ok(true)` if `face_key` names a cylindrical face on any live solid body,
    /// `Ok(false)` if it names a non-cylindrical face, or an error if the face is not found.
    /// Example: `evaluated.is_cylindrical_face(&face_key, 0.0)?`.
    pub fn is_cylindrical_face(
        &self,
        face_key: &[u8],
        seam_angle: f64,
    ) -> Result<bool, DomainError> {
        if !seam_angle.is_finite() {
            return Err(wrapped_err(
                format!("seam angle {seam_angle}"),
                "finite radian value",
            ));
        }
        let body = self.find_solid_owning_face(face_key)?;
        let info = inspect_named_cylinder_face_with_policy(
            body,
            self.scope(),
            self.document_guid(),
            face_key,
            seam_angle,
            default_wrapped_policy(),
        )
        .map_err(|e| wrapped_err("inspect cylindrical face", e))?;
        Ok(info.is_some())
    }

    /// Build a non-mutating wrapped cylindrical Boss or Pocket preview mesh and return its face count.
    /// Example: `evaluated.preview_wrapped_cylinder_extrusion(&doc, sketch_id, 0, 2.0, false)?`.
    pub fn preview_wrapped_cylinder_extrusion(
        &self,
        doc: &PartDocument,
        sketch_id: DocumentSketchId,
        profile_index: usize,
        depth: f64,
        flipped: bool,
    ) -> Result<usize, DomainError> {
        let policy = default_wrapped_policy();
        let regions = doc.discover_sketch_profiles(sketch_id, policy)?;
        let selection = regions
            .get(profile_index)
            .ok_or_else(|| wrapped_err("profileIndex", format!("0..{}", regions.len())))?
            .selection();
        let mut def = SketchPrismDefinition::new(
            sketch_id,
            selection,
            [
                DatumLength::Constant(0.0),
                DatumLength::Constant(0.0),
                DatumLength::Constant(depth),
            ],
        )
        .map_err(|e| wrapped_err("wrapped preview definition", e))?;
        if flipped {
            def = def
                .with_direction(SketchPrismDirection::Negative)
                .map_err(|e| wrapped_err("wrapped preview direction", e))?;
        }
        let mut snapshot = doc.to_eval_snapshot();
        let solved = snapshot.solve_pending_document_sketches_with_datums(
            Default::default(),
            || false,
            &Default::default(),
        );
        snapshot.sketches = solved.candidate;
        let resolved = def
            .resolve_wrapped_cylinder(&snapshot)
            .map_err(|e| wrapped_err("resolve wrapped preview", e))?;
        let support_body = self.find_solid_owning_face(resolved.support.face().key())?;
        let preview = preview_wrapped_cylinder_extrusion(
            support_body,
            self.scope(),
            self.document_guid(),
            resolved,
            policy,
            PrismMeshOptions {
                chord_error: 0.05,
                angular_error: 0.25,
            },
            || false,
        )
        .map_err(|e| wrapped_err("wrapped preview build", e))?;
        Ok(preview.faces.len())
    }

    fn find_solid_owning_face(&self, face_key: &[u8]) -> Result<&NamedSolid, DomainError> {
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

fn default_wrapped_policy() -> PrismResolutionPolicy {
    let reference = PrismResolution {
        version: 1,
        weld: crate::tolerances::COARSE_SOLVER_TOL,
        sew: crate::tolerances::COARSE_SOLVER_TOL,
        angular: crate::tolerances::GEOMETRIC_COINCIDENCE_TOL,
        display_chordal: 1.0e-2,
        display_angular: 0.25,
        maximum_tolerance: 1.0e-2,
    };
    PrismResolutionPolicy::ModelRelative {
        reference,
        reference_size: 10.0,
        minimum_size: 1.0e-2,
    }
}

fn wrapped_err(subject: impl Into<String>, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: detail.to_string(),
    }
}
