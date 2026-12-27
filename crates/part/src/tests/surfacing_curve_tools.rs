// SPDX-License-Identifier: GPL-2.0-only
//! Martensite ADR-0044 B-Rep certification tests for M49 Step 6B-2 curve & keypoint tools
//! (`curve_fillet`, `combine_curves`, `keypoint_arc_tangent`, `keypoint_join_curves`, #4250, #4254, #4261).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::feature::non_parametric_base::{
    BrepBodyModel, BrepEdgeModel, BrepLumpModel, BrepVertexModel, BrepWireModel,
};
use crate::tests::harness::oblikovati_model::surfacing::curve_tools::{
    curve_fillet, keypoint_join_curves,
};
use crate::tests::harness::oblikovati_model::surfacing::keypoint_curves::{
    keypoint_arc_three_point, keypoint_line,
};

#[test]
fn curve_fillet_trimmed_chain_builds_certified_martensite_wire() {
    let line_a = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).expect("line_a");
    let line_b = keypoint_line([10.0, 0.0, 0.0], [10.0, 10.0, 0.0]).expect("line_b");
    let fillet = curve_fillet(&line_a, &line_b, 2.0, true).expect("curve_fillet");
    let seg_a = fillet.trimmed_a.expect("trimmed_a");
    let seg_b = fillet.trimmed_b.expect("trimmed_b");

    let (ta0, ta1) = seg_a.domain();
    let (tb0, tb1) = seg_b.domain();
    let body = BrepBodyModel {
        solid: false,
        vertices: vec![
            BrepVertexModel {
                position: seg_a.eval(ta0).to_vec(),
                associative_id: 0,
            },
            BrepVertexModel {
                position: seg_a.eval(ta1).to_vec(),
                associative_id: 0,
            },
            BrepVertexModel {
                position: seg_b.eval(tb0).to_vec(),
                associative_id: 0,
            },
            BrepVertexModel {
                position: seg_b.eval(tb1).to_vec(),
                associative_id: 0,
            },
        ],
        edges: vec![
            BrepEdgeModel {
                curve: seg_a.to_brep_curve_definition(),
                start_vertex: 0,
                end_vertex: 1,
                associative_id: 0,
            },
            BrepEdgeModel {
                curve: fillet.fillet_arc.to_brep_curve_definition(),
                start_vertex: 1,
                end_vertex: 2,
                associative_id: 0,
            },
            BrepEdgeModel {
                curve: seg_b.to_brep_curve_definition(),
                start_vertex: 2,
                end_vertex: 3,
                associative_id: 0,
            },
        ],
        faces: Vec::new(),
        lumps: vec![BrepLumpModel {
            shells: Vec::new(),
            wires: vec![BrepWireModel {
                edges: vec![0, 1, 2],
            }],
        }],
    };

    let mut reg = TransientBrepRegistry::new();
    let res = reg
        .create_from_model_definition(&body)
        .expect("fillet wire body");
    assert!(res.issues.is_none(), "fillet wire issues: {:?}", res.issues);
    assert!(res.handle > 0);
    assert_eq!(res.stats.edges, 3);
    assert_eq!(res.stats.wires, 1);
}

#[test]
fn keypoint_join_curves_builds_certified_martensite_edge() {
    let arc =
        keypoint_arc_three_point([0.0, 0.0, 0.0], [2.5, 0.8, 0.0], [4.0, 4.0, 0.0]).expect("arc");
    let lead_in = keypoint_line([-6.0, 0.0, 0.0], [0.0, 0.0, 0.0]).expect("lead_in");
    let joined = keypoint_join_curves(&lead_in, &arc, 1e-6).expect("keypoint_join_curves");

    let mut reg = TransientBrepRegistry::new();
    let body = joined.to_brep_body_model();
    let res = reg
        .create_from_model_definition(&body)
        .expect("keypoint_join_curves failed");
    assert!(res.issues.is_none(), "issues: {:?}", res.issues);
    assert!(res.handle > 0);
    assert_eq!(res.stats.edges, 1);
    assert_eq!(res.stats.wires, 1);
}
