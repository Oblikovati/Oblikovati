// SPDX-License-Identifier: GPL-2.0-only
//! Behavioral coverage for analytic/freeform face promotion, rename-resilient surfacing geometry
//! resolution, 2D/3D sketch curve extraction, parameter expressions, and surfacing feature replay.

use crate::eval_source::PartEvalSnapshot;
use crate::feature::{
    AuthoredFeature, FeatureId, FeatureReadKey,
    boundary_patch::{
        BoundaryCondition, BoundaryCurveRef, BoundaryEdgeSet, BoundaryPatchDefinition,
        BoundaryPatchRecipe,
    },
    freeform::{
        FreeformBoxDirection, FreeformBoxSpec, FreeformCylinderDirection, FreeformCylinderSpec,
        FreeformDefinition, FreeformPlaneSpec, FreeformPrimitive, FreeformQuadballSpec,
        FreeformRecipe, FreeformSphereSpec, FreeformTorusSpec,
    },
    non_parametric_base::{
        BrepBodyModel, BrepFaceModel, BrepLoopModel, BrepSurfaceModel, BrepVertexModel,
        NonParametricBaseDefinition, NonParametricBaseOutputType,
    },
    part::PartFeatureDefinition,
    ruled_surface::{RuledSurfaceDefinition, RuledSurfaceRecipe, RuledSurfaceType},
    sketch_loft::{SketchLoftDefinition, SketchLoftSection},
    sketch_prism::{
        SketchDirectedCurve, SketchPrismDefinition, SketchPrismDirection, SketchPrismSelection,
    },
    sketch_revolve::{SketchRevolveDefinition, SketchRevolveDirection},
    sketch_sweep::SketchSweepDefinition,
    stitch::{StitchDefinition, StitchRecipe},
    surfacing_feature::{
        SurfaceTrimTool, SurfacingCurveKind, SurfacingDeformKind, SurfacingFeatureDefinition,
        SurfacingGeometryRef, SurfacingInputRefs, SurfacingOperation,
        analytic_promote::{extrude_curve_to_nurbs_patch, promote_feature_face},
        apply_parameter_expressions, freeform_to_subd_cage,
        inputs::resolve_surface_body_ref,
        inputs::{resolve_curve_ref_before, resolve_surface_body_ref_before},
        resolve_curve_ref, resolve_surface_ref, resolve_work_plane_ref,
    },
    work_geometry::{DatumAngle, DatumLength},
    work_plane::{WorkPlaneOrigin, WorkPlaneReference},
};
use crate::identity::{DocumentGuid, RecipeIdAllocator, SemanticReferenceName};
use crate::kernel::{CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy};
use crate::sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use crate::spatial_sketch::SpatialSketch;
use crate::surfacing::{
    ContinuityOrder, NurbsCurve3D,
    fillets_blends::{FlangeDirection, FlangeSpec, SurfaceEdgeSide},
    primary_surfaces::{NurbsSurfacePatch, SkinCrownMode, SkinOptions, primitive_plane},
    symmetry::SurfaceBoundaryEdge,
    trim_extend::{ExtendMode, TrimKeepRegion},
};
use crate::tests::harness::{TestHistory, document_snapshot::empty_snapshot};
use crate::vec3;
use oblikovati_sketch::DocumentSketchId;
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;

fn append_feat(
    snap: &mut PartEvalSnapshot,
    id: u64,
    name: &str,
    def: PartFeatureDefinition,
) -> FeatureId {
    let fid = FeatureId(id);
    let reads = def.reads();
    snap.work_geometry
        .append(AuthoredFeature::new(fid, name, def, reads))
        .unwrap();
    fid
}

fn body_key(doc: DocumentGuid, feat: FeatureId) -> Vec<u8> {
    SemanticReferenceName::new(doc, feat.0, 4, "surfacing", "body", &[1])
        .unwrap()
        .encode()
        .unwrap()
}

fn edge_key(doc: DocumentGuid, feat: FeatureId, idx: u64) -> Vec<u8> {
    SemanticReferenceName::new(doc, feat.0, 2, "surfacing", "edge", &[idx])
        .unwrap()
        .encode()
        .unwrap()
}

fn sample_patch(z: f64) -> NurbsSurfacePatch {
    primitive_plane([0.0, 0.0, z], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap()
}

fn add_rich_2d_and_3d_sketches(snap: &mut PartEvalSnapshot) {
    // Sketch 1 (XY): line(0), control spline(1), CCW arc(2), CW arc(3), circle(4)
    let mut s1 = Sketch2D::default();
    for (id, pos) in [
        (1, [0.0, 0.0]),
        (2, [4.0, 0.0]),
        (3, [0.0, 1.0]),
        (4, [2.0, 2.0]),
        (5, [4.0, 1.0]),
        (6, [0.0, 0.0]),
        (7, [2.0, 0.0]),
        (8, [0.0, 2.0]),
        (9, [5.0, 5.0]),
    ] {
        s1.add_point(SketchEntityId(id), pos).unwrap();
        s1.add_fix_constraint(id, SketchEntityId(id), pos).unwrap();
    }
    s1.add_line(SketchEntityId(20), [SketchEntityId(1), SketchEntityId(2)])
        .unwrap();
    s1.add_control_spline(
        21,
        vec![SketchEntityId(3), SketchEntityId(4), SketchEntityId(5)],
        false,
    )
    .unwrap();
    s1.add_arc(
        SketchEntityId(22),
        SketchEntityId(6),
        [SketchEntityId(7), SketchEntityId(8)],
        true,
    )
    .unwrap();
    s1.add_arc(
        SketchEntityId(23),
        SketchEntityId(6),
        [SketchEntityId(7), SketchEntityId(8)],
        false,
    )
    .unwrap();
    s1.add_circle(SketchEntityId(24), SketchEntityId(9), 1.5)
        .unwrap();
    snap.sketches
        .add(DocumentSketchId(1), "Rich2D", SketchPlane::xy(), s1)
        .unwrap();

    // SpatialSketch 10: line(0) + CV spline(1) + 3D arc(2) + 3D circle(3)
    let spatial_json = r#"{"id":10,"name":"Spatial3D","points":[{"id":101,"position":[0,0,0]},{"id":102,"position":[4,0,0]},{"id":103,"position":[0,2,0]},{"id":104,"position":[2,3,1]},{"id":105,"position":[4,2,2]},{"id":106,"position":[0,0,1]},{"id":107,"position":[2,0,1]},{"id":108,"position":[0,2,1]}],"lines":[{"id":110,"endpoints":[101,102]}],"splines":[{"id":111,"control_vertices":[103,104,105]}],"arcs":[{"id":112,"center":106,"start":107,"end":108,"normal":[0,0,1],"radius":2.0,"sweep_radians":1.5707963267948966}],"circles":[{"id":113,"center":[0,0,3],"normal":[0,0,1],"x_axis":[1,0,0],"radius":1.5}]}"#;
    snap.sketches
        .add_spatial(
            SpatialSketch::from_recipe(&serde_json::from_str(spatial_json).unwrap()).unwrap(),
        )
        .unwrap();
    snap.sketches = snap
        .solve_document_sketches(Default::default(), || false)
        .candidate;
}

mod cases_1;
mod cases_2;
mod cases_3;
