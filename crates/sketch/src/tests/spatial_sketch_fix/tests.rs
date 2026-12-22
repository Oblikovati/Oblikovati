// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::model_compat::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{
        SpatialSketch, SpatialSketchArc, SpatialSketchFixConstraint, SpatialSketchLine,
        SpatialSketchPoint,
    },
};

fn pt(id: u64, pos: [f64; 3]) -> SpatialSketchPoint {
    SpatialSketchPoint {
        id: SketchEntityId(id),
        position: pos,
    }
}

fn seg(id: u64, a: u64, b: u64) -> SpatialSketchLine {
    SpatialSketchLine {
        id: SketchEntityId(id),
        endpoints: [SketchEntityId(a), SketchEntityId(b)],
        construction: false,
    }
}

fn sample_sketch() -> SpatialSketch {
    let points = vec![
        pt(1, [-4.0, 2.0, 0.0]),
        pt(2, [-2.0, -1.0, 0.0]),
        pt(3, [1.0, -1.0, 0.0]),
        pt(4, [3.0, 0.0, 0.0]),
        pt(5, [4.0, 0.0, 0.0]),
        pt(6, [3.0, 1.0, 0.0]),
    ];
    let lines = vec![seg(10, 2, 3)];
    let (arc, _) = SpatialSketchArc::from_center_start_end(
        SketchEntityId(20),
        SketchEntityId(4),
        SketchEntityId(5),
        SketchEntityId(6),
        [3.0, 0.0, 0.0],
        [4.0, 0.0, 0.0],
        [3.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
    )
    .unwrap();
    SpatialSketch::with_complete_geometry(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        points,
        lines,
        vec![arc],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        true,
    )
    .unwrap()
}

#[test]
fn fix_constraint_validates_point_line_and_arc_and_round_trips() {
    let base = sample_sketch();
    let fixes = vec![
        SpatialSketchFixConstraint {
            id: SketchEntityId(100),
            entity: SketchEntityId(1),
            hidden: false,
        },
        SpatialSketchFixConstraint {
            id: SketchEntityId(101),
            entity: SketchEntityId(10),
            hidden: false,
        },
        SpatialSketchFixConstraint {
            id: SketchEntityId(102),
            entity: SketchEntityId(20),
            hidden: false,
        },
    ];
    let updated = base.with_fix_constraints(fixes.clone()).unwrap();
    assert!(updated.is_entity_fixed(SketchEntityId(1)));
    assert!(updated.is_entity_fixed(SketchEntityId(10)));
    assert!(updated.is_entity_fixed(SketchEntityId(20)));
    assert!(!updated.is_entity_fixed(SketchEntityId(2)));
    assert_eq!(updated.fix_constraints(), fixes.as_slice());

    let restored = SpatialSketch::from_recipe(&updated.recipe()).unwrap();
    assert!(updated.same_recipe(&restored));
    assert_eq!(restored.fix_constraints(), fixes.as_slice());
}

#[test]
fn fix_constraint_rejects_unknown_entity_and_duplicate_id() {
    let base = sample_sketch();
    let err = base
        .clone()
        .with_fix_constraints(vec![SpatialSketchFixConstraint {
            id: SketchEntityId(100),
            entity: SketchEntityId(999),
            hidden: false,
        }])
        .unwrap_err();
    assert!(err.contains("expected a point, line, or arc"), "got: {err}");

    let dup_err = base
        .with_fix_constraints(vec![SpatialSketchFixConstraint {
            id: SketchEntityId(10),
            entity: SketchEntityId(10),
            hidden: false,
        }])
        .unwrap_err();
    assert!(
        dup_err.contains("unique nonzero identity"),
        "got: {dup_err}"
    );
}
