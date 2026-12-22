// SPDX-License-Identifier: GPL-2.0-only
//! Per-feature runtime evaluation telemetry (`FeaturePerfRecord`).
//!
//! This telemetry is non-persisted runtime metadata stored on [`PartFeatureEvaluation`]
//! keyed by [`FeatureId`]. It is intentionally excluded from `.opd` serialization.

use super::{PartFeatureDefinition, PartFeatureEvaluation, PartFeatureFailure};
use crate::kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator};
use crate::{
    feature::{
        FeatureId,
        non_parametric_base::BrepBodyModel,
        surfacing_feature::{SurfaceTrimTool, SurfacingOperation},
    },
    history::DocumentSnapshot,
    surfacing::primary_surfaces::NurbsSurfacePatch,
};
use oblikovati_foundation::Instant;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Runtime performance and geometry-complexity record captured for one feature evaluation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FeaturePerfRecord {
    /// Wall-clock evaluation time in milliseconds.
    pub wall_ms: f64,
    /// Total control vertices / cage vertices / mesh vertices consumed by the feature.
    pub input_cv_count: usize,
    /// Number of B-rep faces produced by the feature.
    pub output_face_count: usize,
    /// Number of tessellated triangles/facets, or `0` if not yet tessellated.
    pub facet_count: usize,
}

impl FeaturePerfRecord {
    /// Format a single-line human-readable summary for UI tooltips.
    pub fn format_tooltip(&self) -> String {
        if self.facet_count > 0 {
            format!(
                "Recompute: {:.1} ms | CVs: {} | Faces: {} | Facets: {}",
                self.wall_ms, self.input_cv_count, self.output_face_count, self.facet_count
            )
        } else {
            format!(
                "Recompute: {:.1} ms | CVs: {} | Faces: {}",
                self.wall_ms, self.input_cv_count, self.output_face_count
            )
        }
    }
}

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    /// Inspect runtime performance telemetry for one evaluated feature.
    pub fn perf(&self, feature: FeatureId) -> Option<&FeaturePerfRecord> {
        self.perf.get(&feature)
    }

    /// Inspect all per-feature performance records captured in this evaluation.
    pub fn perf_records(&self) -> &BTreeMap<FeatureId, FeaturePerfRecord> {
        &self.perf
    }

    /// Update the tessellated facet count for an already-evaluated feature.
    pub fn set_facet_count(&mut self, feature: FeatureId, facet_count: usize) {
        if let Some(record) = self.perf.get_mut(&feature) {
            record.facet_count = facet_count;
        }
    }
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_entry_timed(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        id: FeatureId,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let input_cv_count = snapshot
            .work_geometry
            .get(id)
            .map(|feature| definition_input_cv_count(feature.definition()))
            .unwrap_or(0);
        let started = Instant::now();
        let outcome = self.evaluate_entry(snapshot, backend, id);
        let wall_ms = started.elapsed().as_secs_f64() * 1000.0;
        let (output_face_count, facet_count) = if outcome.is_ok() {
            self.bodies_for_feature(id)
                .fold((0usize, 0usize), |(faces, facets), body| {
                    (
                        faces.saturating_add(backend.body_face_count(body)),
                        facets.saturating_add(backend.body_facet_count(body)),
                    )
                })
        } else {
            (0, 0)
        };
        self.perf.insert(
            id,
            FeaturePerfRecord {
                wall_ms,
                input_cv_count,
                output_face_count,
                facet_count,
            },
        );
        outcome
    }
}

/// Count input control points / vertices for a part feature definition.
pub fn definition_input_cv_count(definition: &PartFeatureDefinition) -> usize {
    match definition {
        PartFeatureDefinition::Surfacing(def) => surfacing_input_cv_count(def.operation()),
        PartFeatureDefinition::NonParametricBase(def) => brep_cv_count(def.body_definition()),
        _ => 0,
    }
}

fn patch_cv_count(patch: &NurbsSurfacePatch) -> usize {
    patch.cv_grid.iter().map(Vec::len).sum()
}

fn brep_cv_count(body: &BrepBodyModel) -> usize {
    body.faces
        .iter()
        .filter_map(|face| face.surface.bspline.as_ref())
        .map(|bspline| bspline.poles.len())
        .sum()
}

/// Count input control points / cage vertices / mesh vertices for a surfacing operation.
pub fn surfacing_input_cv_count(operation: &SurfacingOperation) -> usize {
    match operation {
        SurfacingOperation::Skin { sections, .. } => {
            sections.iter().map(|c| c.control_points.len()).sum()
        }
        SurfacingOperation::Network {
            u_curves, v_curves, ..
        } => {
            let curves = u_curves.iter().chain(v_curves);
            curves.map(|curve| curve.control_points.len()).sum()
        }
        SurfacingOperation::Rail {
            profile,
            rail_1,
            rail_2,
            ..
        } => {
            profile.control_points.len()
                + rail_1.control_points.len()
                + rail_2.as_ref().map_or(0, |c| c.control_points.len())
        }
        SurfacingOperation::Square { c0, c1, d0, d1, .. } => {
            c0.control_points.len()
                + c1.control_points.len()
                + d0.control_points.len()
                + d1.control_points.len()
        }
        SurfacingOperation::Revolve { profile, .. } => profile.control_points.len(),
        SurfacingOperation::PrimitivePlane { .. }
        | SurfacingOperation::PrimitiveCylinder { .. }
        | SurfacingOperation::PrimitiveSphere { .. }
        | SurfacingOperation::PrimitiveCone { .. }
        | SurfacingOperation::PrimitiveTorus { .. }
        | SurfacingOperation::PrimitiveCube { .. } => 0,
        SurfacingOperation::SetPlanar { boundary, .. } => boundary.control_points.len(),
        SurfacingOperation::SurfaceOffset { base_surface, .. }
        | SurfacingOperation::ExtendSurface { base_surface, .. }
        | SurfacingOperation::RebuildSurface { base_surface, .. }
        | SurfacingOperation::FairSurface { base_surface, .. }
        | SurfacingOperation::DeformSurface { base_surface, .. } => patch_cv_count(base_surface),
        SurfacingOperation::FreeformBlend { spec } => {
            patch_cv_count(&spec.surface_a) + patch_cv_count(&spec.surface_b)
        }
        SurfacingOperation::Flange { spec } => patch_cv_count(&spec.base_surface),
        SurfacingOperation::SurfaceFillet { spec } => {
            patch_cv_count(&spec.surface_a) + patch_cv_count(&spec.surface_b)
        }
        SurfacingOperation::TrimSurface {
            base_surface, tool, ..
        } => {
            let tool_cvs = match tool {
                SurfaceTrimTool::UvLoop { uv_loop } => uv_loop.len(),
                SurfaceTrimTool::Curve3D { curve, .. } => curve.control_points.len(),
                SurfaceTrimTool::Plane { .. } => 0,
            };
            patch_cv_count(base_surface) + tool_cvs
        }
        SurfacingOperation::UntrimSurface { body, .. } => brep_cv_count(body),
        SurfacingOperation::AlignSurface {
            master_surface,
            slave_surface,
            ..
        } => patch_cv_count(master_surface) + patch_cv_count(slave_surface),
        SurfacingOperation::SubdSurface { vertices, .. } => vertices.len(),
        SurfacingOperation::Curve3D { curve, .. } => curve.control_points.len(),
        SurfacingOperation::MeshSurface { mesh, .. } => mesh.vertices.len(),
        SurfacingOperation::CvSculpt { base_surface, .. } => patch_cv_count(base_surface),
    }
}
