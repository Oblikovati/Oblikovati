// SPDX-License-Identifier: GPL-2.0-only
use crate::tests::martensite_compat::planar_curve::sketch::{
    SketchDisplayPrimitive, SketchSamplingOptionsV1, sample_sketch_display, sample_sketch_entity,
};
// Linux CI provisions the native font runtime for glyph rendering checks.
#[cfg(target_os = "linux")]
#[path = "sketch_display/text.rs"]
mod text;
#[path = "sketch_display/text_font.rs"]
mod text_font;
use crate::tests::model_compat::sketch::{
    Sketch2D, SketchEllipse2D, SketchEntityId as Id, SketchSpline2D, SketchSplineKind,
};
fn options() -> SketchSamplingOptionsV1 {
    SketchSamplingOptionsV1 {
        working_scale: 1.,
        deflection: 0.01,
        maximum_curve_points: 4096,
    }
}
fn fixture() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, point) in [(100, [0., 0.]), (101, [3., 0.]), (102, [0., 3.])] {
        sketch.add_defining_point(Id(id), point).unwrap();
    }
    sketch.add_line(Id(9), [Id(100), Id(101)]).unwrap();
    sketch.add_circle(Id(8), Id(100), 3.).unwrap();
    sketch
        .add_arc(Id(7), Id(100), [Id(101), Id(102)], true)
        .unwrap();
    sketch
        .add_ellipse(SketchEllipse2D::new(Id(6), Id(100), [1., 0.], [4., 2.]).unwrap())
        .unwrap();
    sketch.add_point(Id(5), [8., 9.]).unwrap();
    sketch.set_line_centerline(Id(9), true).unwrap();
    sketch.set_curve_construction(&[Id(8)], true).unwrap();
    sketch
}
#[test]
fn native_display_preserves_order_roles_and_standalone_points() {
    let sketch = fixture();
    let before = sketch.clone();
    let report = sample_sketch_display(&sketch, options()).unwrap();
    assert!(report.declines.is_empty(), "{:?}", report.declines);
    assert_eq!(
        report.entities.iter().map(|e| e.entity).collect::<Vec<_>>(),
        sketch.entity_ids()
    );
    assert!(report.entities[0].construction && report.entities[0].centerline);
    assert!(report.entities[1].construction && !report.entities[1].centerline);
    assert_eq!(
        report.entities[4].primitive,
        SketchDisplayPrimitive::Point([8., 9.])
    );
    assert!(sketch.same_recipe(&before));
    assert_eq!(report, sample_sketch_display(&sketch, options()).unwrap());
    for entity in &report.entities[..4] {
        assert_analytic_samples(entity.entity, &entity.primitive);
    }
}
fn assert_analytic_samples(id: Id, primitive: &SketchDisplayPrimitive) {
    let SketchDisplayPrimitive::Curve(points) = primitive else {
        panic!("expected curve")
    };
    assert!(points.len() >= 2);
    match id.0 {
        9 => assert_eq!(points, &[[0., 0.], [3., 0.]]),
        8 | 7 => {
            for point in points {
                assert!((point[0].hypot(point[1]) - 3.).abs() < 1e-12);
            }
        }
        6 => {
            for point in points {
                assert!((point[0] * point[0] / 16. + point[1] * point[1] / 4. - 1.).abs() < 1e-12);
            }
        }
        _ => panic!("unexpected id {id:?}"),
    }
}
#[test]
fn degenerate_entities_are_named_without_hiding_released_splines() {
    let mut sketch = fixture();
    let spline = SketchSpline2D::new(
        Id(2),
        vec![Id(100), Id(101)],
        false,
        SketchSplineKind::Control,
    )
    .unwrap();
    sketch.add_spline(spline).unwrap();
    sketch.add_line(Id(1), [Id(100); 2]).unwrap();
    let report = sample_sketch_display(&sketch, options()).unwrap();
    assert_eq!(report.entities.len(), 6);
    assert_eq!(
        report.declines.iter().map(|d| d.entity).collect::<Vec<_>>(),
        [Id(1)]
    );
    assert!(!report.declines[0].cause.is_empty());
}
#[test]
fn invalid_policy_is_refused_even_for_an_empty_sketch() {
    let mut policy = options();
    policy.deflection = f64::NAN;
    assert!(sample_sketch_display(&Sketch2D::default(), policy).is_err());
}
#[test]
fn reduced_deflection_adds_samples_without_changing_the_model() {
    let sketch = fixture();
    let mut fine = options();
    fine.deflection *= 0.1;
    let report = sample_sketch_display(&sketch, fine).unwrap();
    let coarse = sample_sketch_display(&sketch, options()).unwrap();
    for index in 1..4 {
        let SketchDisplayPrimitive::Curve(a) = &report.entities[index].primitive else {
            panic!()
        };
        let SketchDisplayPrimitive::Curve(b) = &coarse.entities[index].primitive else {
            panic!()
        };
        assert!(a.len() > b.len());
    }
}

#[test]
fn excessive_conic_sampling_is_declined_before_native_allocation() {
    let mut policy = options();
    policy.deflection = f64::MIN_POSITIVE;
    let report = sample_sketch_display(&fixture(), policy).unwrap();
    assert_eq!(
        report
            .declines
            .iter()
            .map(|decline| decline.entity)
            .collect::<Vec<_>>(),
        [Id(8), Id(7), Id(6)]
    );
    assert_eq!(report.entities.len(), 2);
}

#[test]
fn circular_center_marker_keeps_the_defining_identity_and_position() {
    let report = sample_sketch_display(&fixture(), options()).unwrap();
    assert_eq!(report.center_markers.len(), 1);
    assert_eq!(report.center_markers[0].id, Id(100));
    assert_eq!(report.center_markers[0].position, [0., 0.]);
}

#[test]
fn single_entity_sampling_matches_the_full_display_and_reports_missing_ids() {
    let sketch = fixture();
    let report = sample_sketch_display(&sketch, options()).unwrap();
    for entity in &report.entities {
        assert_eq!(
            sample_sketch_entity(&sketch, entity.entity, options()).unwrap(),
            *entity
        );
    }
    assert!(sample_sketch_entity(&sketch, Id(999), options()).is_err());
    let mut invalid = options();
    invalid.deflection = f64::NAN;
    assert!(sample_sketch_entity(&sketch, Id(9), invalid).is_err());
}

#[test]
fn mirrored_quarter_arc_samples_the_reflected_sweep_for_both_windings() {
    use crate::tests::model_compat::{identity::RecipeIdAllocator, sketch::SketchCopyOperation};
    // #4202: mirroring a top-left 90° arc across x = 0 must sample the top-right 90° arc,
    // never the 270° complementary sweep.
    for (endpoints, ccw) in [
        ([-10., 15.], [-15., 10.], true),
        ([-15., 10.], [-10., 15.], false),
    ]
    .into_iter()
    .map(|(s, e, ccw)| ([s, e], ccw))
    {
        let mut sketch = Sketch2D::default();
        sketch.add_defining_point(Id(1), [0., 0.]).unwrap();
        sketch.add_defining_point(Id(2), [0., 20.]).unwrap();
        sketch.add_line(Id(3), [Id(1), Id(2)]).unwrap();
        sketch.add_defining_point(Id(4), [-10., 10.]).unwrap();
        sketch.add_defining_point(Id(5), endpoints[0]).unwrap();
        sketch.add_defining_point(Id(6), endpoints[1]).unwrap();
        sketch.add_arc(Id(7), Id(4), [Id(5), Id(6)], ccw).unwrap();

        let mut ids = RecipeIdAllocator::restore(Some(10), &[]).unwrap();
        let report = sketch
            .copy_selected_entities(&[Id(7)], SketchCopyOperation::Mirror(Id(3)), &mut || {
                ids.allocate().map(Id)
            })
            .unwrap();
        let mirrored_id = report.copies[0];
        let sampled = sample_sketch_entity(&sketch, mirrored_id, options()).unwrap();
        let SketchDisplayPrimitive::Curve(points) = sampled.primitive else {
            panic!("expected mirrored arc curve samples");
        };
        assert!(
            points.len() >= 3,
            "expected interior samples on mirrored arc"
        );
        for point in &points {
            assert!(
                point[0] >= 10. - 1e-9 && point[1] >= 10. - 1e-9,
                "ccw={ccw}: sampled point {point:?} fell outside top-right quadrant (opposite 270° sweep)"
            );
            let radius = (point[0] - 10.).hypot(point[1] - 10.);
            assert!((radius - 5.).abs() < 1e-9, "unexpected radius {radius}");
        }
    }
}
