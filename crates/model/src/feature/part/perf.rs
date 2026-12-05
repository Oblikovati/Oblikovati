// SPDX-License-Identifier: GPL-2.0-only
//! Per-feature runtime evaluation telemetry (`FeaturePerfRecord`).
//!
//! This telemetry is non-persisted runtime metadata stored on [`PartFeatureEvaluation`]
//! keyed by [`FeatureId`]. It is intentionally excluded from `.opd` serialization.

use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure,
};
use crate::{
    feature::{
        FeatureId,
        non_parametric_base::BrepBodyModel,
        surfacing_feature::{SurfaceTrimTool, SurfacingOperation},
    },
    history::DocumentSnapshot,
    surfacing::primary_surfaces::NurbsSurfacePatch,
};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, time::Instant};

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

    pub(super) fn evaluate_entry_timed<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        id: FeatureId,
    ) -> Result<(), PartFeatureFailure<Failure>> {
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        feature::{
            part::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure},
            sketch_prism::ResolvedSketchPrism,
            surfacing_feature::{ResolvedSurfacingFeature, SurfacingFeatureDefinition},
        },
        history::DocumentSnapshot,
        sketch::SketchPlane,
        surfacing::NurbsCurve3D,
    };

    #[derive(Clone, Debug)]
    struct FakeBody {
        faces: usize,
        facets: usize,
    }

    struct FakeSurfacingBackend {
        faces_per_surfacing: usize,
        facets_per_surfacing: usize,
    }

    impl PartFeatureEvaluator for FakeSurfacingBackend {
        type Body = FakeBody;
        type Failure = String;

        fn verify_body_reference(&self, _: &Self::Body, _: &[u8]) -> Result<(), String> {
            Ok(())
        }
        fn resolve_planar_face(&self, _: &Self::Body, _: &[u8]) -> Result<SketchPlane, String> {
            Err("unused".into())
        }
        fn evaluate_blend(
            &mut self,
            _: crate::feature::part::PartBlendKind,
            _: FeatureId,
            _: &Self::Body,
            _: &[Vec<u8>],
            _: f64,
        ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
            Err(PartFeatureFailure::Unsupported("unused".into()))
        }
        fn evaluate_prism(
            &mut self,
            _: FeatureId,
            _: ResolvedSketchPrism<'_>,
        ) -> Result<Self::Body, Self::Failure> {
            Ok(FakeBody {
                faces: 6,
                facets: 12,
            })
        }
        fn evaluate_surfacing_feature(
            &mut self,
            _: FeatureId,
            _: ResolvedSurfacingFeature,
        ) -> Result<Self::Body, PartFeatureFailure<Self::Failure>> {
            Ok(FakeBody {
                faces: self.faces_per_surfacing,
                facets: self.facets_per_surfacing,
            })
        }
        fn body_face_count(&self, body: &Self::Body) -> usize {
            body.faces
        }
        fn body_facet_count(&self, body: &Self::Body) -> usize {
            body.facets
        }
    }

    fn linear_curve(y: f64, count: usize) -> NurbsCurve3D {
        let control_points: Vec<[f64; 3]> = (0..count).map(|i| [i as f64, y, 0.0]).collect();
        let mut knots = vec![0.0, 0.0];
        let interior = count.saturating_sub(2);
        for i in 1..=interior {
            knots.push(i as f64 / (interior + 1) as f64);
        }
        knots.extend([1.0, 1.0]);
        NurbsCurve3D {
            degree: 1,
            control_points,
            weights: None,
            knots,
            periodic: false,
        }
    }

    fn empty_history() -> crate::history::DocumentEditHistory {
        let snap = DocumentSnapshot {
            work_geometry: Default::default(),
            sketches: Default::default(),
            attributes: Default::default(),
            attachments: Default::default(),
            interests: Default::default(),
            resources: Default::default(),
            assets: Default::default(),
            model_states: None,
            ipart_factory: None,
            assembly: None,
            drawing: None,
            body_names: Default::default(),
            origin_visibility: Default::default(),
            export_objects: Default::default(),
            design_views: Default::default(),
            part_design_views: None,
            sketch_settings: None,
            parameters: crate::parameter::ParameterCollection::new(
                crate::units::UnitsOfMeasure::default(),
            ),
            properties: Default::default(),
        };
        crate::history::DocumentEditHistory::new(
            snap,
            crate::identity::RecipeIdAllocator::default(),
        )
        .expect("empty history")
    }

    #[test]
    fn surfacing_perf_recorded_on_add_edit_and_recompute() {
        let mut history = empty_history();
        let skin = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
            sections: vec![linear_curve(0.0, 4), linear_curve(2.0, 4)],
            options: None,
        })
        .expect("valid skin");
        let tok = history.begin("Create Skin1").unwrap();
        let skin_id = history
            .edit(&tok, |snap, ids| {
                snap.create_surfacing_feature("Skin1", skin, ids)
            })
            .expect("create skin");
        history.commit(&tok, false).unwrap();

        let mut backend = FakeSurfacingBackend {
            faces_per_surfacing: 3,
            facets_per_surfacing: 0,
        };
        let mut eval: PartFeatureEvaluation<FakeBody, String> = history
            .snapshot()
            .evaluate_part_features(&mut backend)
            .expect("eval");
        let rec = eval.perf(skin_id).expect("perf record after add");
        assert!(rec.wall_ms.is_finite() && rec.wall_ms >= 0.0);
        assert_eq!(rec.input_cv_count, 8);
        assert_eq!(rec.output_face_count, 3);
        assert_eq!(rec.facet_count, 0);
        assert!(rec.format_tooltip().contains("CVs: 8 | Faces: 3"));

        // Updating facet count updates tooltip summary.
        eval.set_facet_count(skin_id, 64);
        let updated = eval.perf(skin_id).expect("updated perf");
        assert_eq!(updated.facet_count, 64);
        assert!(updated.format_tooltip().contains("Facets: 64"));

        // Edit the surfacing feature (more CVs, different face count) and recompute.
        let edited = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
            sections: vec![
                linear_curve(0.0, 5),
                linear_curve(1.0, 5),
                linear_curve(2.0, 5),
            ],
            options: None,
        })
        .expect("valid edited skin");
        let edit_tok = history.begin("Edit Skin1").unwrap();
        history
            .edit(&edit_tok, |snap, _| {
                snap.work_geometry.replace(
                    skin_id,
                    PartFeatureDefinition::Surfacing(Box::new(edited)),
                    Default::default(),
                )
            })
            .expect("replace definition");
        history.commit(&edit_tok, false).unwrap();
        backend.faces_per_surfacing = 5;
        let recomputed = history
            .snapshot()
            .evaluate_part_features(&mut backend)
            .expect("recompute");
        let rec2 = recomputed.perf(skin_id).expect("perf record after edit");
        assert!(rec2.wall_ms.is_finite() && rec2.wall_ms >= 0.0);
        assert_eq!(rec2.input_cv_count, 15);
        assert_eq!(rec2.output_face_count, 5);
    }
}
