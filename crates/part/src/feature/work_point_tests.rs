// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::{
    AuthoredFeature, FeatureId, FeatureSequence, work_geometry::WorkGeometryDefinition,
    work_plane::WorkPlaneOrigin,
};
use crate::units::UnitsOfMeasure;

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    (0..3).all(|i| (a[i] - b[i]).abs() < 1.0e-9)
}

#[test]
fn two_lines_plane_line_and_three_planes_intersect_exactly() {
    let params = ParameterCollection::new(UnitsOfMeasure::default());
    let mut seq = FeatureSequence::<WorkGeometryDefinition>::default();
    seq.append(AuthoredFeature::datum(
        FeatureId(1),
        "Work Point1",
        WorkGeometryDefinition::WorkPoint(Box::new(
            WorkPointDefinition::new(WorkPointConstruction::TwoLines {
                first: WorkPlaneEdgeReference::OriginX,
                second: WorkPlaneEdgeReference::OriginY,
            })
            .unwrap(),
        )),
    ))
    .unwrap();
    seq.append(AuthoredFeature::datum(
        FeatureId(2),
        "Work Point2",
        WorkGeometryDefinition::WorkPoint(Box::new(
            WorkPointDefinition::new(WorkPointConstruction::PlaneAndLine {
                plane: WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
                line: WorkPlaneEdgeReference::OriginZ,
            })
            .unwrap(),
        )),
    ))
    .unwrap();
    seq.append(AuthoredFeature::datum(
        FeatureId(3),
        "Work Point3",
        WorkGeometryDefinition::WorkPoint(Box::new(
            WorkPointDefinition::new(WorkPointConstruction::ThreePlanes([
                WorkPlaneReference::Origin(WorkPlaneOrigin::YZ),
                WorkPlaneReference::Origin(WorkPlaneOrigin::XZ),
                WorkPlaneReference::Origin(WorkPlaneOrigin::XY),
            ]))
            .unwrap(),
        )),
    ))
    .unwrap();
    let evaluated = seq.evaluate_work_geometry(&params).unwrap();
    assert!(close(evaluated.point(FeatureId(1)).unwrap(), [0.0; 3]));
    assert!(close(evaluated.point(FeatureId(2)).unwrap(), [0.0; 3]));
    assert!(close(evaluated.point(FeatureId(3)).unwrap(), [0.0; 3]));

    let recipe = seq.work_geometry_recipe().unwrap();
    assert_eq!(recipe.version, 66);
    let restored = FeatureSequence::from_work_geometry_recipe(&recipe).unwrap();
    assert!(seq.same_work_geometry_recipe(&restored));
}

#[test]
fn offset_three_planes_and_degenerate_intersections() {
    let p_xy =
        SketchPlane::from_origin_normal([0.0, 0.0, 3.0], [0.0, 0.0, 1.0], Default::default())
            .unwrap();
    let p_xz =
        SketchPlane::from_origin_normal([0.0, 2.0, 0.0], [0.0, 1.0, 0.0], Default::default())
            .unwrap();
    let p_yz =
        SketchPlane::from_origin_normal([1.0, 0.0, 0.0], [1.0, 0.0, 0.0], Default::default())
            .unwrap();
    assert!(close(
        intersect_three_planes([p_yz, p_xz, p_xy]).unwrap(),
        [1.0, 2.0, 3.0]
    ));
    assert!(intersect_three_planes([p_xy, p_xy, p_yz]).is_err());

    let l1 = WorkAxisLine::new([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]).unwrap();
    let l2 = WorkAxisLine::new([0.0, 0.0, 1.0], [0.0, 1.0, 0.0]).unwrap();
    assert!(intersect_two_lines(l1, l2).is_err());
    assert!(intersect_two_lines(l1, l1).is_err());
    assert!(intersect_plane_and_line(p_xy, l1).is_err());
    let l3 = WorkAxisLine::new([4.0, 5.0, 0.0], [0.0, 0.0, 1.0]).unwrap();
    assert!(close(
        intersect_plane_and_line(p_xy, l3).unwrap(),
        [4.0, 5.0, 3.0]
    ));
}

#[test]
fn grounded_point_roundtrips_and_rejects_non_finite() {
    assert!(
        WorkPointDefinition::new(WorkPointConstruction::Grounded([
            DatumLength::Constant(f64::NAN),
            DatumLength::Constant(0.0),
            DatumLength::Constant(0.0),
        ]))
        .is_err()
    );
    let def = WorkPointDefinition::new(WorkPointConstruction::Grounded([
        DatumLength::Constant(1.5),
        DatumLength::Constant(-2.0),
        DatumLength::Constant(3.25),
    ]))
    .unwrap();
    let restored = WorkPointDefinition::from_recipe(def.recipe()).unwrap();
    assert!(def.same_recipe(&restored));
}

/// A part of an earlier version has "Feature" for a work axis in the recipe of a point (#4432).
#[test]
fn an_older_recipe_with_a_work_axis_opens() {
    let saved = r#"{"TwoLines":{"first":{"Feature":4},"second":"OriginY"}}"#;
    let point: WorkPointConstruction = serde_json::from_str(saved).expect("older recipe");
    let first = WorkPlaneEdgeReference::WorkAxis(FeatureId(4));
    let second = WorkPlaneEdgeReference::OriginY;
    assert_eq!(point, WorkPointConstruction::TwoLines { first, second });
}
