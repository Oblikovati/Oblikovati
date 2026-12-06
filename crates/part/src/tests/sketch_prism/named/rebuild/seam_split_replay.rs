// SPDX-License-Identifier: GPL-2.0-only
//! Verify exact-topology naming and replay when a boss crosses a cylinder seam edge (#4188).
use super::*;
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        AuthoredFeature,
        sketch_prism::{PrismBoolean, SketchDirectedCurve, SketchPrismSelection},
        work_plane::WorkPlaneOrigin,
    },
    identity::{DerivedReferenceName, ReferenceEnvelope, SemanticReferenceName},
    sketch::{Sketch2D, SketchEntityId},
};

fn cylinder_with_seam_crossing_boss() -> DocumentSnapshot {
    let mut snapshot = selected_prism_document();
    snapshot.work_geometry = Default::default();
    snapshot.sketches = Default::default();

    let mut circle_sketch = Sketch2D::default();
    circle_sketch
        .add_point(SketchEntityId(1), [0.0, 0.0])
        .unwrap();
    circle_sketch
        .add_circle(SketchEntityId(2), SketchEntityId(1), 2.0)
        .unwrap();
    let cyl_sketch = DocumentSketchId(1);
    snapshot
        .sketches
        .add_on_origin_plane(
            cyl_sketch,
            "CylinderSketch",
            WorkPlaneOrigin::XY,
            circle_sketch,
        )
        .unwrap();
    let cyl_sel = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(2),
            reversed: false,
        }],
        holes: vec![],
    };
    let cyl_def = SketchPrismDefinition::new(
        cyl_sketch,
        cyl_sel,
        [0.0, 0.0, 4.0].map(DatumLength::Constant),
    )
    .unwrap();
    let cyl_reads = cyl_def.reads(&snapshot).unwrap();
    snapshot
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(1),
            "Cylinder",
            PartFeatureDefinition::SketchPrism(Box::new(cyl_def)),
            cyl_reads,
        ))
        .unwrap();

    // Boss sketch on YZ (normal +X) crossing the cylinder seam at (x = +2, y = 0, z in [1.5, 2.5]).
    let mut boss_sketch = Sketch2D::default();
    let pts = [
        (11, [-0.5, 1.5]),
        (12, [0.5, 1.5]),
        (13, [0.5, 2.5]),
        (14, [-0.5, 2.5]),
    ];
    for (id, pt) in pts {
        boss_sketch.add_point(SketchEntityId(id), pt).unwrap();
    }
    let segs = [(15, 11, 12), (16, 12, 13), (17, 13, 14), (18, 14, 11)];
    for (id, a, b) in segs {
        boss_sketch
            .add_line(SketchEntityId(id), [SketchEntityId(a), SketchEntityId(b)])
            .unwrap();
    }
    let boss_sketch_id = DocumentSketchId(2);
    snapshot
        .sketches
        .add_on_origin_plane(
            boss_sketch_id,
            "BossSketch",
            WorkPlaneOrigin::YZ,
            boss_sketch,
        )
        .unwrap();
    let boss_sel = SketchPrismSelection {
        outer: segs
            .iter()
            .map(|(id, _, _)| SketchDirectedCurve {
                curve: SketchEntityId(*id),
                reversed: false,
            })
            .collect(),
        holes: vec![],
    };
    let cyl_body_key = SemanticReferenceName::new(document(), 1, 4, "sketch-prism", "body", &[1])
        .unwrap()
        .encode()
        .unwrap();
    let boss_def = SketchPrismDefinition::new(
        boss_sketch_id,
        boss_sel,
        [0.0, 0.0, 3.0].map(DatumLength::Constant),
    )
    .unwrap()
    .with_boolean_target(PrismBoolean::Join, cyl_body_key)
    .unwrap();
    let boss_reads = boss_def.reads(&snapshot).unwrap();
    snapshot
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(2),
            "SeamBoss",
            PartFeatureDefinition::SketchPrism(Box::new(boss_def)),
            boss_reads,
        ))
        .unwrap();
    solve_selected_sketches(&mut snapshot);
    snapshot
}

fn contains_ordinal_fallback(key: &[u8]) -> bool {
    if let Ok(semantic) = SemanticReferenceName::decode(key) {
        return format!("{semantic:?}").contains("\"ordinal\"");
    }
    if let Ok(derived) = DerivedReferenceName::decode(key) {
        return derived
            .parents()
            .iter()
            .any(|parent| contains_ordinal_fallback(parent));
    }
    false
}

#[test]
fn boss_crossing_cylinder_seam_names_both_split_edges_from_exact_topology_and_replays() {
    let snapshot = cylinder_with_seam_crossing_boss();
    let mut cyl_only = snapshot.clone();
    cyl_only.work_geometry.remove(FeatureId(2)).unwrap();
    let cyl_history = owner(cyl_only);
    let mut cyl_eval =
        CertifiedNamedSolidEvaluator::new(&cyl_history, document(), certified_resolution());
    let cyl_res = cyl_history
        .snapshot()
        .evaluate_part_features(&mut cyl_eval)
        .expect("evaluate cylinder");
    let cyl_face_keys = cyl_res
        .body(FeatureId(1))
        .expect("cylinder body")
        .face_reference_keys(&cyl_history, document())
        .expect("cylinder face keys");
    assert!(cyl_face_keys.len() >= 3);

    let history = owner(snapshot);
    let mut evaluator =
        CertifiedNamedSolidEvaluator::new(&history, document(), certified_resolution());
    let first_eval = history
        .snapshot()
        .evaluate_part_features(&mut evaluator)
        .expect("evaluate cylinder and seam-crossing boss");

    let joined_body = first_eval.body(FeatureId(2)).expect("joined boss body");

    // Analytic volume: cylinder (r=2, h=4) + boss [0..3] x [-0.5..0.5] x [1.5..2.5] outside cylinder.
    let cyl_vol = std::f64::consts::PI * 4.0 * 4.0;
    let overlap_area = 0.5 * (3.75_f64).sqrt() + 4.0 * (0.25_f64).asin();
    let expected_vol = cyl_vol + (3.0 - overlap_area);
    let actual_vol = joined_body
        .volume(&history, document())
        .expect("joined volume");
    assert!(
        (actual_vol - expected_vol).abs() < 1e-4,
        "expected volume {expected_vol:.6}, got {actual_vol:.6}"
    );

    let NamedSolid::Derived(joined_blend) = joined_body else {
        panic!("expected derived solid for seam-crossing boss");
    };

    // Find the original cylinder seam edge that was split into two pieces by the boss.
    let split_edges: Vec<_> = joined_blend
        .split_keys()
        .iter()
        .filter(|(parent, children)| {
            ReferenceEnvelope::decode(parent)
                .map(|env| env.kind == 2)
                .unwrap_or(false)
                && children.len() == 2
        })
        .collect();
    assert!(
        !split_edges.is_empty(),
        "expected the cylinder seam edge to split into 2 named edges; splits={:?}",
        joined_blend.split_keys()
    );
    let (seam_parent, split_children) = split_edges[0];
    assert_ne!(split_children[0], split_children[1]);
    for child in split_children {
        assert!(
            joined_blend
                .contains(&history, document(), child, 2)
                .expect("split edge resolves live"),
            "split edge must be live in joined body"
        );
        assert!(
            !contains_ordinal_fallback(child),
            "split seam edge must be named from exact topology, not geometric ordinal fallback"
        );
    }

    // Other cylinder faces (caps and lateral) remain preserved live.
    for face in &cyl_face_keys {
        assert!(
            joined_blend
                .contains(&history, document(), face, 1)
                .expect("preserved face resolves"),
            "cylinder face must remain live after seam boss"
        );
    }

    // Fresh replay resolves both split edges with identical names.
    let expected_parent = seam_parent.clone();
    let expected_children = split_children.clone();
    let replay_history = owner(history.snapshot().clone());
    let mut replay_eval =
        CertifiedNamedSolidEvaluator::new(&replay_history, document(), certified_resolution());
    let replayed = replay_history
        .snapshot()
        .evaluate_part_features(&mut replay_eval)
        .expect("replay cylinder and seam-crossing boss");
    let NamedSolid::Derived(replayed_blend) = replayed.body(FeatureId(2)).expect("replayed joined")
    else {
        panic!("expected derived solid on replay");
    };
    assert_eq!(
        replayed_blend.split_keys().get(&expected_parent),
        Some(&expected_children)
    );
    for child in &expected_children {
        assert!(
            replayed_blend
                .contains(&replay_history, document(), child, 2)
                .expect("replayed split edge resolves")
        );
    }
}
