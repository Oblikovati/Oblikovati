// SPDX-License-Identifier: GPL-2.0-only
//! The type of the curve keys stays the same in an edit.
use super::*;
use crate::{
    feature::surfacing_feature::{SectionCurve, SectionPlanes},
    surfacing::NurbsCurve3D,
};

fn sections(parents: Option<CurveParents>) -> SurfacingOperation {
    let curve = NurbsCurve3D::from_cvs(1, vec![[0.0; 3], [1.0, 0.0, 0.0]], None).unwrap();
    SurfacingOperation::ContourSections {
        planes: SectionPlanes {
            origin: [0.0; 3],
            normal: [0.0, 0.0, 1.0],
            step: 1.0,
            count: 1,
            range: None,
        },
        curves: vec![SectionCurve {
            plane: 0,
            surface: 0,
            curve,
            parents,
        }],
    }
}

#[test]
fn an_old_feature_keeps_the_keys_from_the_order() {
    let parents = Some(CurveParents::on_body(FeatureId(3), 0));
    let mut edited = sections(parents.clone());
    edited.keep_key_type_of(&sections(parents));
    assert!(edited.curve_parents().is_some());
    edited.keep_key_type_of(&sections(None));
    assert!(edited.curve_parents().is_none());
    let saved = serde_json::to_string(&edited).unwrap();
    assert!(!saved.contains("parents"), "{saved}");
}

#[test]
fn a_source_gives_its_feature_and_its_key() {
    let source = SurfacingGeometryRef::SurfaceBody {
        feature: "Skin".into(),
        feature_id: Some(FeatureId(4)),
        face_index: 0,
        reference_key: Some(String::new()),
    };
    let parents = CurveParents::on_source(&source, -2);
    assert_eq!(
        (parents.feature, parents.surface, parents.place),
        (4, None, -2)
    );
}
