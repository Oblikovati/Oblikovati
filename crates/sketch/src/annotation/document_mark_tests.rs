// SPDX-License-Identifier: GPL-2.0-only
//! The marks that a document gives for each relation of its sketches (#4308).

use crate::document_sketch::{DocumentSketchId, DocumentSketches};
use crate::sketch::{Sketch2D, SketchConstraintId, SketchPlane};
use crate::slices::SketchConstraintSlice;
use crate::tests::shape_fixture::*;
use oblikovati_api::wire::AddConstraintArgs;
use oblikovati_command_core::{SketchAnnotation, WrappedCylinderFrame};

const SKETCH: DocumentSketchId = DocumentSketchId(500);

type Mark = (&'static str, Vec<[f64; 3]>, Vec<u64>, bool);

fn related(kind: &str, entities: &[u64]) -> Sketch2D {
    let mut sketch = sketch_of_each_shape();
    let request = AddConstraintArgs {
        kind: kind.into(),
        entities: Some(entities.to_vec()),
        ..Default::default()
    };
    SketchConstraintSlice::add_constraint(&mut sketch, &request, 90, &no_parameters(), &[])
        .unwrap_or_else(|cause| panic!("{kind}: {cause}"));
    sketch
}

fn document(sketch: Sketch2D) -> DocumentSketches {
    let mut sketches = DocumentSketches::default();
    let added = sketches.add(SKETCH, "Sketch1", SketchPlane::xy(), sketch);
    added.expect("sketch");
    sketches
}

fn annotations(sketches: &DocumentSketches) -> Vec<SketchAnnotation> {
    let frame = |_: &_| Ok((SketchPlane::xy(), Vec::new(), None));
    sketches.annotations(&no_parameters(), frame)
}

/// All places of the one mark, which can stand at more than one entity.
fn mark(sketches: &DocumentSketches) -> Mark {
    let mut mark: Option<Mark> = None;
    for annotation in annotations(sketches) {
        let SketchAnnotation::Relation {
            at,
            text,
            related,
            shown,
            constraint,
            ..
        } = annotation
        else {
            panic!("{annotation:?}: expected a relation mark")
        };
        assert_eq!(constraint, 90);
        let mark = mark.get_or_insert((text, Vec::new(), related, shown));
        mark.1.push(at);
    }
    mark.expect("a mark")
}

#[test]
fn each_relation_has_its_text_beside_its_entities() {
    let cases: [(&str, &[u64], &str, usize); 24] = [
        ("ground", &[FLAT_LINE], "Fix", 1),
        ("fix", &[FREE_POINT], "Fix", 1),
        ("fix", &[CIRCLE], "Fix", 1),
        ("horizontal", &[FLAT_LINE], "H", 1),
        ("vertical", &[STEEP_LINE], "V", 1),
        ("horizontal", &[ELLIPSE], "H", 1),
        ("vertical", &[ELLIPSE], "V", 1),
        ("horizontalAlign", &[FREE_POINT, 5], "H", 1),
        ("verticalAlign", &[FREE_POINT, 5], "V", 1),
        ("symmetry", &[CIRCLE, BIG_CIRCLE, STEEP_LINE], "Sym", 3),
        ("smooth", &[SPLINE, SPLINE_LINE], "G2", 1),
        ("concentric", &[CIRCLE, ELLIPSE], "Con", 2),
        ("tangent", &[CIRCLE, BIG_CIRCLE], "T", 1),
        ("coincident", &[FREE_POINT, 5], "C", 1),
        ("midpoint", &[FREE_POINT, UPPER_LINE], "Mid", 1),
        ("midpoint", &[FREE_POINT, ARC], "Mid", 1),
        ("pointOnLine", &[FREE_POINT, UPPER_LINE], "C", 1),
        ("pointOnCircle", &[FREE_POINT, ARC], "C", 1),
        ("equalRadius", &[CIRCLE, ARC], "=", 2),
        ("equalLength", &[FLAT_LINE, STEEP_LINE], "=", 2),
        ("parallel", &[ELLIPSE, OTHER_ELLIPSE], "//", 2),
        ("perpendicular", &[ELLIPSE, FLAT_LINE], "Perp", 2),
        ("collinear", &[FLAT_LINE, ELLIPSE], "Col", 2),
        ("collinear", &[FLAT_LINE, UPPER_LINE], "Col", 2),
    ];
    for (kind, entities, text, places) in cases {
        let (found, at, related, shown) = mark(&document(related(kind, entities)));
        assert_eq!((found, at.len()), (text, places), "{kind}");
        // Only a fix shows without a request from the user.
        assert_eq!(shown, text == "Fix", "{kind}");
        assert_eq!(related, entities, "{kind}");
    }
}

/// Smooth-11: the user sees each point of the spline that cannot move.
#[test]
fn a_fixed_spline_has_a_mark_at_each_point() {
    let (text, at, related, _) = mark(&document(related("ground", &[SPLINE])));
    assert_eq!((text, at.len(), related.len()), ("Fix", 4, 4));
}

#[test]
fn a_mark_stands_on_its_geometry() {
    let near = |actual: [f64; 3], [x, y]: [f64; 2]| {
        let miss = (actual[0] - x).hypot(actual[1] - y).hypot(actual[2]);
        assert!(miss < 1e-9, "{actual:?}, expected {x}, {y}");
    };
    let places = |kind: &str, entities: &[u64]| mark(&document(related(kind, entities))).1;
    near(places("horizontal", &[FLAT_LINE])[0], [2.0, 0.1]);
    // The first point moved onto the anchor point's horizontal line.
    near(places("horizontalAlign", &[FREE_POINT, 5])[0], [2.9, 2.5]);
    near(places("smooth", &[SPLINE, SPLINE_LINE])[0], [4.0, -5.0]);
    let equal = places("equalRadius", &[CIRCLE, ARC]);
    let half = 0.5_f64.sqrt();
    // The relation already gave the circle the radius of the arc.
    near(equal[0], [12.0 - 2.0 * half, 2.0 * half]);
    near(equal[1], [2.0 * half, 8.0 + 2.0 * half]);
    // Both circles move the same distance until they touch, and the mark is on the contact.
    let contact = places("tangent", &[CIRCLE, BIG_CIRCLE])[0];
    let reach = 4.0_f64.hypot(0.5);
    let from_first = 1.0 + (reach - 2.5) / 2.0;
    let place = [12.0 + from_first * 4.0 / reach, from_first * 0.5 / reach];
    near(contact, place);
}

#[test]
fn the_user_shows_all_marks_and_hides_one() {
    let mut sketches = document(related("horizontal", &[FLAT_LINE]));
    sketches.set_constraints_shown(SKETCH, true).expect("show");
    assert!(mark(&sketches).3);
    let hidden = sketches.set_constraint_glyph_visible(SKETCH, SketchConstraintId(90), false);
    hidden.expect("hide");
    assert!(!mark(&sketches).3);
    sketches.set_visible(SKETCH, false).expect("invisible");
    assert_eq!(annotations(&sketches), []);
}

#[test]
fn freedom_marks_show_only_on_request() {
    let mut sketch = Sketch2D::default();
    sketch
        .add_point(crate::sketch::SketchEntityId(1), [1., 2.])
        .expect("point");
    let mut sketches = document(sketch);
    assert_eq!(annotations(&sketches), []);
    sketches
        .set_degrees_of_freedom_shown(SKETCH, true)
        .expect("show");
    let marks = annotations(&sketches);
    let [
        SketchAnnotation::Freedom {
            at, tips, rotation, ..
        },
    ] = marks.as_slice()
    else {
        panic!("{marks:?}: expected one freedom mark")
    };
    assert_eq!(
        (*at, *rotation, tips.is_empty()),
        ([1., 2., 0.], false, false)
    );
}

#[test]
fn a_sketch_without_a_frame_tells_the_cause() {
    let sketches = document(related("horizontal", &[FLAT_LINE]));
    let lost = sketches.annotations(&no_parameters(), |_| Err("the face is lost".into()));
    let cause = "the face is lost".to_owned();
    assert_eq!(lost, [SketchAnnotation::Declined { sketch: 500, cause }]);
}

#[test]
fn a_mark_of_a_wrapped_sketch_is_on_the_cylinder() {
    let sketches = document(related("fix", &[1]));
    let cylinder = WrappedCylinderFrame {
        origin: [0.; 3],
        axis: [0., 0., 1.],
        radial: [1., 0., 0.],
        radius: 2.,
        seam_angle: 0.,
        v_bounds: [0., 1.],
        outward_normal_forward: true,
    };
    let frame = |_: &_| Ok((SketchPlane::xy(), Vec::new(), Some(cylinder)));
    let marks = sketches.annotations(&no_parameters(), frame);
    let [SketchAnnotation::Relation { at, .. }] = marks.as_slice() else {
        panic!("{marks:?}: expected one mark")
    };
    assert_eq!(*at, [2., 0., 0.]);
}
