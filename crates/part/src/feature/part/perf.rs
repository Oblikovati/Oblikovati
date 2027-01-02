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
    surfacing::{fillets_blends::edge_roll::RolledEdgeSpec, primary_surfaces::NurbsSurfacePatch},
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
            .map_or(0, |f| definition_input_cv_count(f.definition()));
        let started = Instant::now();
        let outcome = self.evaluate_entry(snapshot, backend, id);
        let wall_ms = started.elapsed().as_secs_f64() * 1000.0;
        let metrics = self.output_metrics_if_ok(&outcome, backend, id);
        self.record_perf(id, wall_ms, input_cv_count, metrics);
        outcome
    }

    fn record_perf(
        &mut self,
        id: FeatureId,
        wall_ms: f64,
        input_cv_count: usize,
        (output_face_count, facet_count): (usize, usize),
    ) {
        self.perf.insert(
            id,
            FeaturePerfRecord {
                wall_ms,
                input_cv_count,
                output_face_count,
                facet_count,
            },
        );
    }

    fn output_metrics_if_ok(
        &self,
        outcome: &Result<(), PartFeatureFailure<EvaluationFailure>>,
        backend: &PartKernelEvaluator<'_>,
        id: FeatureId,
    ) -> (usize, usize) {
        if outcome.is_err() {
            return (0, 0);
        }
        self.count_output_metrics(backend, id)
    }

    fn count_output_metrics(
        &self,
        backend: &PartKernelEvaluator<'_>,
        id: FeatureId,
    ) -> (usize, usize) {
        self.bodies_for_feature(id)
            .fold((0usize, 0usize), |(faces, facets), body| {
                (
                    faces.saturating_add(backend.body_face_count(body)),
                    facets.saturating_add(backend.body_facet_count(body)),
                )
            })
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
    curve_based_cv_count(operation)
        .or_else(|| patch_based_cv_count(operation))
        .unwrap_or(0)
}

fn curve_cv(c: &crate::surfacing::NurbsCurve3D) -> usize {
    c.control_points.len()
}

fn sum_curve_cvs(cs: &[crate::surfacing::NurbsCurve3D]) -> usize {
    cs.iter().map(curve_cv).sum()
}

fn curve_based_cv_count(operation: &SurfacingOperation) -> Option<usize> {
    use SurfacingOperation as Op;
    Some(match operation {
        Op::Skin { sections, .. } => sum_curve_cvs(sections),
        Op::CurvePieces { curves, .. } => sum_curve_cvs(curves),
        Op::SetPlanar { .. } => sum_curve_cvs(&operation.planar_loops()?),
        Op::ContourSections { curves, .. } => curves.iter().map(|it| curve_cv(&it.curve)).sum(),
        Op::Network {
            u_curves, v_curves, ..
        } => sum_curve_cvs(u_curves) + sum_curve_cvs(v_curves),
        Op::Rail { .. } => rail_cv_count(operation)?,
        Op::Square { c0, c1, d0, d1, .. } => [c0, c1, d0, d1].into_iter().map(curve_cv).sum(),
        _ => return single_curve(operation).map(curve_cv),
    })
}

fn rail_cv_count(operation: &SurfacingOperation) -> Option<usize> {
    let SurfacingOperation::Rail {
        profile,
        more_profiles,
        rail_1,
        rail_2,
        ..
    } = operation
    else {
        return None;
    };
    let rails = curve_cv(rail_1) + rail_2.as_ref().map_or(0, curve_cv);
    Some(curve_cv(profile) + sum_curve_cvs(more_profiles) + rails)
}

fn single_curve(operation: &SurfacingOperation) -> Option<&crate::surfacing::NurbsCurve3D> {
    use SurfacingOperation as Op;
    match operation {
        Op::Revolve { profile: curve, .. }
        | Op::Curve3D { curve, .. }
        | Op::CurveOnSurface { curve, .. } => Some(curve),
        _ => None,
    }
}

fn patch_based_cv_count(operation: &SurfacingOperation) -> Option<usize> {
    single_patch_cv_count(operation)
        .or_else(|| copied_cv_count(operation))
        .or_else(|| pair_or_mesh_cv_count(operation))
}

fn copied_cv_count(operation: &SurfacingOperation) -> Option<usize> {
    let (SurfacingOperation::PlacedCopy { body, .. }
    | SurfacingOperation::ScaledObject { body, .. }) = operation
    else {
        return None;
    };
    let surfaces = body.faces.iter();
    let surfaces = surfaces.filter_map(|face| face.surface.bspline.as_ref());
    Some(surfaces.map(|surface| surface.poles.len()).sum())
}

fn single_patch_cv_count(operation: &SurfacingOperation) -> Option<usize> {
    use SurfacingOperation as Op;
    Some(match operation {
        Op::SurfaceOffset { base_surface, .. }
        | Op::ExtendSurface { base_surface, .. }
        | Op::RebuildSurface { base_surface, .. }
        | Op::FairSurface { base_surface, .. }
        | Op::ReverseUv { base_surface, .. }
        | Op::SymmetryPlaneAlign { base_surface, .. }
        | Op::DeformSurface { base_surface, .. }
        | Op::CvSculpt { base_surface, .. } => patch_cv_count(base_surface),
        Op::SymmetryAlignCurve { base_curve, .. } => base_curve.control_points.len(),
        Op::Flange { spec } => patch_cv_count(&spec.base_surface),
        Op::TrimSurface { .. } => return trim_cv_count(operation),
        _ => return None,
    })
}

fn pair_cv_count(first: &NurbsSurfacePatch, second: &NurbsSurfacePatch) -> usize {
    patch_cv_count(first) + patch_cv_count(second)
}

fn panels_cv_count(spec: &RolledEdgeSpec) -> usize {
    let panels = spec.sides.iter();
    panels.map(|side| patch_cv_count(&side.panel)).sum()
}

fn pair_or_mesh_cv_count(operation: &SurfacingOperation) -> Option<usize> {
    use SurfacingOperation as Op;
    Some(match operation {
        Op::FreeformBlend { spec } => pair_cv_count(&spec.surface_a, &spec.surface_b),
        Op::SurfaceFillet { spec } => pair_cv_count(&spec.surface_a, &spec.surface_b),
        Op::AlignSurface {
            master_surface,
            slave_surface,
            ..
        } => pair_cv_count(master_surface, slave_surface),
        Op::RolledEdge { spec } => panels_cv_count(spec),
        Op::UntrimSurface { body, .. } => brep_cv_count(body),
        Op::SubdSurface { vertices, .. } => vertices.len(),
        Op::MeshSurface { mesh, .. } => mesh.vertices.len(),
        _ => return None,
    })
}

fn trim_cv_count(operation: &SurfacingOperation) -> Option<usize> {
    let SurfacingOperation::TrimSurface {
        base_surface,
        tool,
        regions,
        ..
    } = operation
    else {
        return None;
    };
    let later = regions.stages.iter().flat_map(|stage| &stage.tools);
    let tools = std::iter::once(tool).chain(later).map(trim_tool_cv_count);
    Some(patch_cv_count(base_surface) + tools.sum::<usize>())
}

fn trim_tool_cv_count(tool: &SurfaceTrimTool) -> usize {
    match tool {
        SurfaceTrimTool::UvLoop { uv_loop } => uv_loop.len(),
        SurfaceTrimTool::Curve3D { curve, .. } => curve.control_points.len(),
        SurfaceTrimTool::Plane { .. } => 0,
    }
}
