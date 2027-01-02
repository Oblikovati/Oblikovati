// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::{
    PartDocument, PartEvaluationService, PartFeatureDefinition, SketchDirectedCurve,
    SketchPrismSelection,
};
use martensite_tkbo::brep_algo_api::BRepAlgoAPIFuse;
use martensite_tkbrep::{topexp, toptools::IndexedMapOfShape};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::Axis2;
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeBox, BRepPrimAPIMakeCone};
use martensite_tktopalgo::brep_builder_api::BRepBuilderAPIMakeShape;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};

const HEIGHT: f64 = 2.0;

/// A cone of the taper that a sweep of 5 degrees along `along` gives.
fn cone(base: Point3, along: [f64; 3], radius: f64) -> Shape {
    let along = Direction3::new(along[0], along[1], along[2]).unwrap();
    let axes = Axis2::new(base, along).unwrap();
    let end = radius + HEIGHT * 5.0_f64.to_radians().tan();
    let mut cone = BRepPrimAPIMakeCone::with_axes(axes, radius, end, HEIGHT).unwrap();
    cone.shape().unwrap().clone()
}

fn faces(body: &Shape) -> Vec<Shape> {
    let mut faces = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(body, ShapeEnum::Face, &mut faces).unwrap();
    (1..=faces.extent())
        .map(|index| faces.find_key(index).unwrap().clone())
        .collect()
}

fn whole(reference: &FaceVolumeReference, faces: &[Shape]) -> GProps {
    let regions = faces.iter().map(|face| reference.properties(face).unwrap());
    reference.sum(regions.collect::<Vec<_>>().iter())
}

#[test]
fn the_faces_of_a_cone_give_its_volume_and_center() {
    let body = cone(Point3::new(3.0, -2.0, 0.5), [0.0, 0.0, 1.0], 1.0);
    let reference = FaceVolumeReference::outside(&body, None, "cone").unwrap();
    let sum = whole(&reference, &faces(&body));
    let end = 1.0 + HEIGHT * 5.0_f64.to_radians().tan();
    let squares = 1.0 + end + end * end;
    let volume = std::f64::consts::PI * HEIGHT / 3.0 * squares;
    let middle = HEIGHT * (1.0 + 2.0 * end + 3.0 * end * end) / (4.0 * squares);
    assert!((sum.mass() - volume).abs() < 1.0e-9, "{}", sum.mass()); // tol:approx
    let center = sum.centre_of_mass();
    let expected = Point3::new(3.0, -2.0, 0.5 + middle);
    assert!(center.distance(&expected) < 1.0e-9, "{center:?}"); // tol:approx
}

/// A wall like this one needed 2 to 6 s, because its first moments about its middle cancel
/// (#4432). Outside the bounds of the body they have one sign in each direction.
#[test]
fn the_point_of_the_first_moments_is_outside_the_body() {
    let body = cone(Point3::new(-1.3, 0.7, 0.2), [0.0, 1.0, 0.0], 0.5);
    let reference = FaceVolumeReference::outside(&body, None, "cone").unwrap();
    let regions = faces(&body);
    let regions = regions
        .iter()
        .map(|face| reference.properties(face).unwrap());
    // The two caps are vertical, thus only the wall has a volume above the plane.
    let walls: Vec<_> = regions.filter(|props| props.mass() != 0.0).collect();
    assert_eq!(walls.len(), 1);
    for props in walls {
        assert_eq!(props.loc, reference.outside);
        let arm = props.g;
        assert!(arm.x() > 1.0 && arm.y() > 1.0 && arm.z() > 1.0, "{arm:?}");
    }
}

/// A thin body far from the XY plane was the small difference of two large regions.
#[test]
fn the_plane_is_near_a_body_far_from_the_xy_plane() {
    let (least, most) = (Point3::new(0.0, 0.0, 30.0), Point3::new(20.05, 4.0, 30.03));
    let mut prism = BRepPrimAPIMakeBox::from_points(least, most).unwrap();
    let body = prism.shape().unwrap().clone();
    let reference = FaceVolumeReference::outside(&body, None, "thin").unwrap();
    assert!((reference.height() - 29.97).abs() < 1.0e-5); // tol:approx - the bounds have a gap
    let regions = faces(&body)
        .iter()
        .map(|face| reference.properties(face).unwrap())
        .collect::<Vec<_>>();
    let volume = 20.05 * 4.0 * 0.03;
    assert!(regions.iter().all(|it| it.mass().abs() < 2.1 * volume));
    let center = reference.sum(regions.iter()).centre_of_mass();
    let expected = Point3::new(10.025, 2.0, 30.015);
    assert!(center.distance(&expected) < 1.0e-12, "{center:?}"); // tol:approx
}

#[test]
fn the_plane_of_the_unchanged_faces_stays_while_it_is_near() {
    let body = cone(Point3::new(0.0, 0.0, 5.0), [0.0, 0.0, 1.0], 1.0);
    let height = |previous| {
        let reference = FaceVolumeReference::outside(&body, previous, "cone").unwrap();
        reference.height()
    };
    let own = height(None);
    assert_eq!(height(Some(-4.0)), -4.0);
    assert_eq!(height(Some(-40.0)), own);
    assert_eq!(height(Some(6.0)), own);
}

/// The bottom and one step of this body have regions of opposite volume, thus the sum of the
/// first faces is zero in some orders of the faces. The moments of these faces were then lost.
#[test]
fn each_order_of_the_faces_gives_the_center_of_a_stepped_body() {
    let prism = |least: [f64; 3], most: [f64; 3]| {
        let [least, most] = [least, most].map(|at| Point3::new(at[0], at[1], at[2]));
        let mut prism = BRepPrimAPIMakeBox::from_points(least, most).unwrap();
        prism.shape().unwrap().clone()
    };
    let (low, high) = (
        prism([0.0, 0.0, 1.0], [4.0, 2.0, 2.0]),
        prism([0.0, 0.0, 2.0], [2.0, 2.0, 3.0]),
    );
    let step = BRepAlgoAPIFuse::from_shapes(&low, &high).unwrap();
    let step = step.shape().to_shape();
    let reference = FaceVolumeReference {
        height: 0.0,
        outside: Point3::new(-5.0, -5.0, -5.0),
    };
    let regions = faces(&step);
    let regions = regions.iter().map(|face| reference.properties(face));
    let mut regions: Vec<_> = regions.map(Option::unwrap).collect();
    regions.retain(|region| region.mass() != 0.0);
    let expected = Point3::new(5.0 / 3.0, 1.0, 11.0 / 6.0);
    for _ in 0..2 {
        regions.reverse();
        for _ in 0..regions.len() {
            regions.rotate_left(1);
            let center = reference.sum(regions.iter()).centre_of_mass();
            assert!(center.distance(&expected) < 1.0e-12, "{center:?}"); // tol:approx
        }
    }
}

fn profile(curves: &[u64]) -> SketchPrismSelection {
    let curves = curves.iter().map(|&id| SketchDirectedCurve {
        curve: SketchEntityId(id),
        reversed: false,
    });
    SketchPrismSelection {
        outer: curves.collect(),
        holes: Vec::new(),
    }
}

/// Half a ring of 40 poles, and the line that closes it. It is symmetric about x = 10.025.
fn arch() -> (Sketch2D, SketchPrismSelection) {
    let mut sketch = Sketch2D::default();
    for index in 0..40 {
        let angle = f64::from(index) / 39.0 * std::f64::consts::PI;
        let at = [10.025 + 10.0 * angle.cos(), 1.0 + 3.0 * angle.sin()];
        let id = SketchEntityId(index as u64 + 1);
        sketch.add_point(id, at).unwrap();
    }
    let poles = (1..=40).map(SketchEntityId).collect();
    sketch.add_control_spline(101, poles, false).unwrap();
    let ends = [40, 1].map(SketchEntityId);
    sketch.add_line(SketchEntityId(102), ends).unwrap();
    (sketch, profile(&[101, 102]))
}

/// A square hole on the line of symmetry.
fn hole() -> (Sketch2D, SketchPrismSelection) {
    let mut sketch = Sketch2D::default();
    let corners = [[9.925, 1.5], [10.125, 1.5], [10.125, 1.7], [9.925, 1.7]];
    for (id, at) in (201..).zip(corners) {
        sketch.add_point(SketchEntityId(id), at).unwrap();
    }
    for side in 0..4 {
        let ends = [201 + side, 201 + (side + 1) % 4].map(SketchEntityId);
        sketch.add_line(SketchEntityId(211 + side), ends).unwrap();
    }
    (sketch, profile(&[211, 212, 213, 214]))
}

/// The error of the integration on a spline was 1.4e-4 cm in the center of this part of 20 cm.
#[test]
fn a_symmetric_spline_body_has_its_center_on_the_line_of_symmetry() {
    let mut part = PartDocument::new(DocumentId::new(5).unwrap(), "Arch");
    let ((outer, border), (inner, square)) = (arch(), hole());
    let outer = part.add_sketch("Arch", SketchPlane::xy(), outer).unwrap();
    let inner = part.add_sketch("Hole", SketchPlane::xy(), inner).unwrap();
    let base = PartFeatureDefinition::extrude_new_body(outer, border, 0.03, 0.0).unwrap();
    let base = part.append_feature("Arch", base).unwrap();
    let mut service = PartEvaluationService::new();
    let key = service.evaluate(&mut part).unwrap();
    let key = key.body_reference_key(base).unwrap();
    let cut = PartFeatureDefinition::extrude_cut(inner, square, 0.03, key).unwrap();
    let cut = part.append_feature("Hole", cut).unwrap();
    let evaluated = service.evaluate(&mut part).unwrap();
    let body = evaluated.evaluation().body(cut).expect("the body");
    let center = body.centroid(evaluated.scope(), evaluated.document_guid());
    let center = center.unwrap();
    assert!((center[0] - 10.025).abs() < 1.0e-6, "{center:?}"); // tol:approx
}

/// One of these bodies had x = 20.03 and not 10.025 (#4430).
#[test]
fn the_placed_prisms_have_the_centers_of_occt() {
    let bodies = crate::tests::prism::placement::placed_corpus();
    assert_eq!(bodies.len(), 135);
    for (index, (body, row)) in bodies.iter().enumerate() {
        let reference = FaceVolumeReference::outside(&body.shape, None, "placed").unwrap();
        let sum = whole(&reference, &faces(&body.shape));
        let center = sum.centre_of_mass();
        let expected = Point3::new(row[13], row[14], row[15]);
        let message = format!("body {index}: {center:?}, expected {expected:?}");
        assert!(
            center.distance(&expected) < 1.0e-10 * row[1].max(30.0),
            "{message}"
        ); // tol:approx
        assert!((sum.mass() / row[12] - 1.0).abs() < 1.0e-9, "{message}"); // tol:approx
    }
}

#[test]
fn a_body_without_bounds_is_refused() {
    let refused = FaceVolumeReference::outside(&Shape::default(), None, "empty");
    assert!(refused.err().unwrap().contains("empty"));
}
