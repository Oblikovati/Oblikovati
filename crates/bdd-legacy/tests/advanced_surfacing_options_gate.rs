// SPDX-License-Identifier: GPL-2.0-only
//! Value-level integration tests proving all 6 previously-dead surfacing options (Section 5o),
//! partial-mapping fixes (`ExtendMode::Circular`, Skin `rebuild_spans`, Fillet `section_mode`),
//! Deform `axis`/`range`, and `NurbsToMesh` creation produce measurably different operations
//! and geometry through the real `DesktopOwner` GUI pipeline.

use super::new_seeded_part_owner;
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_head::HeadWork;
use oblikovati_model::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingMeshKind, SurfacingOperation},
    },
    surfacing::{
        ContinuityOrder,
        align_rebuild::{AlignModifyMode, rebuild_surface_with_options},
        fillets_blends::SurfaceFilletMode,
        primary_surfaces::{NurbsSurfacePatch, primitive_sphere},
        trim_extend::ExtendMode,
    },
};

fn run_gui_tool(
    open: Act,
    picks: &[&str],
    params: &[(&str, f64)],
) -> (SurfacingOperation, NurbsSurfacePatch) {
    let mut owner = new_seeded_part_owner();
    let doc_id = owner.documents().workspace().active_document().unwrap();
    owner.advanced_surfacing_action_from_gui(open).unwrap();
    for key in picks {
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate((*key).into()))
            .unwrap();
    }
    for (key, value) in params {
        owner
            .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
                key: (*key).into(),
                value: *value,
            })
            .unwrap();
    }
    owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .unwrap();
    let snap = owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    let op = match snap.work_geometry.features().last().unwrap().definition() {
        PartFeatureDefinition::Surfacing(def) => def.operation().clone(),
        other => panic!("expected Surfacing feature, got {other:?}"),
    };
    let patch = op.build_patch().expect("build_patch");
    (op, patch)
}

fn max_cv_delta(a: &NurbsSurfacePatch, b: &NurbsSurfacePatch) -> f64 {
    assert_eq!(a.poles_u(), b.poles_u());
    assert_eq!(a.poles_v(), b.poles_v());
    let mut max_d = 0.0_f64;
    for iu in 0..a.poles_u() {
        for iv in 0..a.poles_v() {
            let pa = a.cv_grid[iu][iv];
            let pb = b.cv_grid[iu][iv];
            let d = ((pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2) + (pa[2] - pb[2]).powi(2))
                .sqrt();
            max_d = max_d.max(d);
        }
    }
    max_d
}

#[test]
fn skin_explicit_control_and_configurable_rebuild_spans_change_operation_and_geometry() {
    let (op_auto, patch_auto) = run_gui_tool(
        Act::CreateSkin,
        &["sketch:Sketch1", "sketch:Sketch2"],
        &[("explicit_control", 0.0), ("rebuild", 0.0)],
    );
    let (op_explicit, patch_explicit) = run_gui_tool(
        Act::CreateSkin,
        &["sketch:Sketch1", "sketch:Sketch2"],
        &[("explicit_control", 1.0)],
    );
    assert_eq!(patch_auto.u_degree, 1);
    assert_eq!(patch_explicit.u_degree, 3);
    assert!(patch_explicit.poles_u() > patch_auto.poles_u());
    match op_explicit {
        SurfacingOperation::Skin {
            options: Some(opts),
            ..
        } => assert!(opts.explicit_control),
        other => panic!("expected Skin with explicit_control=true, got {other:?}"),
    }
    assert!(matches!(
        op_auto,
        SurfacingOperation::Skin { options: None, .. }
    ));

    let (op_reb, patch_reb) = run_gui_tool(
        Act::CreateSkin,
        &["sketch:Sketch1", "sketch:Sketch2"],
        &[("rebuild", 1.0), ("rebuild_spans", 7.0)],
    );
    match op_reb {
        SurfacingOperation::Skin {
            options: Some(opts),
            ..
        } => assert_eq!(opts.rebuild_spans, Some(7)),
        other => panic!("expected Skin with rebuild_spans=Some(7), got {other:?}"),
    }
    assert_eq!(patch_reb.poles_u(), patch_reb.u_degree + 7);
}

#[test]
fn align_modify_tangent_scale_and_curvature_scale_measurably_change_cvs() {
    let picks = &["surface:FloorPlane", "surface:WallPlane"];
    let (op_proj, patch_proj) = run_gui_tool(
        Act::CreateAlignSurface,
        picks,
        &[
            ("continuity", 2.0),
            ("modify", 0.0),
            ("tangent_scale", 1.0),
            ("curvature_scale", 1.0),
        ],
    );
    let (op_edge, patch_edge) = run_gui_tool(
        Act::CreateAlignSurface,
        picks,
        &[
            ("continuity", 2.0),
            ("modify", 1.0),
            ("tangent_scale", 1.0),
            ("curvature_scale", 1.0),
        ],
    );
    match (&op_proj, &op_edge) {
        (
            SurfacingOperation::AlignSurface {
                options: Some(p), ..
            },
            SurfacingOperation::AlignSurface {
                options: Some(e), ..
            },
        ) => {
            assert_eq!(p.modify, AlignModifyMode::Project);
            assert_eq!(e.modify, AlignModifyMode::Edge);
        }
        other => panic!("expected AlignSurface with options, got {other:?}"),
    }
    assert!(
        max_cv_delta(&patch_proj, &patch_edge) > 1e-2,
        "Project vs Edge modify mode must produce measurably different CVs"
    );

    let (_, patch_t2) = run_gui_tool(
        Act::CreateAlignSurface,
        picks,
        &[
            ("continuity", 2.0),
            ("modify", 1.0),
            ("tangent_scale", 2.0),
            ("curvature_scale", 1.0),
        ],
    );
    assert!(
        max_cv_delta(&patch_edge, &patch_t2) > 1e-2,
        "tangent_scale must measurably change aligned CVs"
    );

    let (_, patch_c2) = run_gui_tool(
        Act::CreateAlignSurface,
        picks,
        &[
            ("continuity", 2.0),
            ("modify", 1.0),
            ("tangent_scale", 1.0),
            ("curvature_scale", 2.5),
        ],
    );
    assert!(
        max_cv_delta(&patch_edge, &patch_c2) > 1e-2,
        "curvature_scale must measurably change aligned CVs"
    );
}

#[test]
fn rebuild_non_rational_and_max_deviation_control_weights_and_adaptive_spans() {
    let sphere = primitive_sphere([0.0; 3], 3.0).expect("rational sphere");
    assert!(sphere.weights.is_some());

    let kept_rational =
        rebuild_surface_with_options(&sphere, 3, 3, 2, 2, false, None).expect("rational rebuild");
    let forced_non_rational = rebuild_surface_with_options(&sphere, 3, 3, 2, 2, true, None)
        .expect("non-rational rebuild");
    assert!(
        kept_rational.patch.weights.is_some(),
        "non_rational=false should preserve rational weights"
    );
    assert!(
        forced_non_rational.patch.weights.is_none(),
        "non_rational=true must force unit weights (None)"
    );

    let coarse =
        rebuild_surface_with_options(&sphere, 3, 3, 1, 1, true, None).expect("coarse rebuild");
    let adaptive = rebuild_surface_with_options(&sphere, 3, 3, 1, 1, true, Some(0.02))
        .expect("adaptive rebuild");
    assert!(
        adaptive.patch.poles_u() > coarse.patch.poles_u(),
        "max_deviation tolerance must trigger adaptive span refinement"
    );
    assert!(adaptive.max_deviation < coarse.max_deviation);

    let (op, _) = run_gui_tool(
        Act::CreateRebuildSurface,
        &["surface:FloorPlane"],
        &[("non_rational", 1.0), ("max_deviation", 0.005)],
    );
    match op {
        SurfacingOperation::RebuildSurface {
            non_rational,
            max_deviation,
            ..
        } => {
            assert!(non_rational);
            assert_eq!(max_deviation, Some(0.005));
        }
        other => panic!("expected RebuildSurface, got {other:?}"),
    }
}

#[test]
fn extend_circular_fillet_modes_deform_axis_range_and_nurbs_to_mesh_are_live() {
    let (op_lin, patch_lin) = run_gui_tool(
        Act::CreateExtendSurface,
        &["surface:FloorPlane"],
        &[("mode", 0.0), ("distance", 3.0)],
    );
    let (op_circ, patch_circ) = run_gui_tool(
        Act::CreateExtendSurface,
        &["surface:FloorPlane"],
        &[("mode", 2.0), ("distance", 3.0)],
    );
    assert!(matches!(
        op_lin,
        SurfacingOperation::ExtendSurface {
            mode: ExtendMode::Linear,
            ..
        }
    ));
    assert!(matches!(
        op_circ,
        SurfacingOperation::ExtendSurface {
            mode: ExtendMode::Circular,
            ..
        }
    ));
    assert!(
        max_cv_delta(&patch_lin, &patch_circ) > 0.1,
        "ExtendMode::Circular must produce a distinct curved arc extension vs Linear"
    );

    // SurfaceFillet: independent section_mode and continuity.
    let mut owner = new_seeded_part_owner();
    let doc_id = owner.documents().workspace().active_document().unwrap();
    owner
        .advanced_surfacing_action_from_gui(Act::CreateSurfaceFillet)
        .unwrap();
    for key in ["surface:FloorPlane", "surface:WallPlane"] {
        owner
            .advanced_surfacing_action_from_gui(Act::AddSurfacingPickCandidate(key.into()))
            .unwrap();
    }
    owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "section_mode".into(),
            value: 3.0,
        })
        .unwrap();
    owner
        .advanced_surfacing_action_from_gui(Act::SetSurfacingToolParam {
            key: "continuity".into(),
            value: 2.0,
        })
        .unwrap();
    owner
        .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
        .unwrap();
    let snap = owner
        .documents()
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot();
    match snap.work_geometry.features().last().unwrap().definition() {
        PartFeatureDefinition::Surfacing(def) => match def.operation() {
            SurfacingOperation::SurfaceFillet { spec } => {
                assert_eq!(spec.mode, SurfaceFilletMode::Chordal);
                assert_eq!(spec.continuity, ContinuityOrder::G2Curvature);
            }
            other => panic!("expected SurfaceFillet, got {other:?}"),
        },
        other => panic!("expected Surfacing feature, got {other:?}"),
    }

    // Deform Bend: changing axis (X vs Y) and range measurably changes deformed patch.
    let (_, bend_x) = run_gui_tool(
        Act::DeformBend,
        &["surface:FloorPlane"],
        &[
            ("angle_deg", 35.0),
            ("axis", 0.0),
            ("range_min", 0.0),
            ("range_max", 1.0),
        ],
    );
    let (_, bend_y) = run_gui_tool(
        Act::DeformBend,
        &["surface:FloorPlane"],
        &[
            ("angle_deg", 35.0),
            ("axis", 1.0),
            ("range_min", 0.0),
            ("range_max", 1.0),
        ],
    );
    let (_, bend_half) = run_gui_tool(
        Act::DeformBend,
        &["surface:FloorPlane"],
        &[
            ("angle_deg", 35.0),
            ("axis", 0.0),
            ("range_min", 0.5),
            ("range_max", 1.0),
        ],
    );
    assert!(
        max_cv_delta(&bend_x, &bend_y) > 0.1,
        "Deform axis X vs Y must differ"
    );
    assert!(
        max_cv_delta(&bend_x, &bend_half) > 0.1,
        "Deform range_min/range_max must differ"
    );

    // NurbsToMesh: tessellates picked surface into a real mesh whose density tracks resolution.
    let (mesh_low, _) = run_gui_tool(
        Act::NurbsToMesh,
        &["surface:FloorPlane"],
        &[("resolution", 4.0), ("max_edge_length", 10.0)],
    );
    let (mesh_high, _) = run_gui_tool(
        Act::NurbsToMesh,
        &["surface:FloorPlane"],
        &[("resolution", 10.0), ("max_edge_length", 10.0)],
    );
    match (mesh_low, mesh_high) {
        (
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::NurbsToMesh,
                mesh: low,
                ..
            },
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::NurbsToMesh,
                mesh: high,
                ..
            },
        ) => {
            assert!(!low.triangles.is_empty());
            assert!(
                high.triangles.len() > low.triangles.len(),
                "higher resolution must produce more triangles (low={}, high={})",
                low.triangles.len(),
                high.triangles.len()
            );
        }
        other => panic!("expected NurbsToMesh MeshSurface ops, got {other:?}"),
    }
}
