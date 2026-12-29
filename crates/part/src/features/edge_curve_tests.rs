// SPDX-License-Identifier: GPL-2.0-only
//! Edit Curve on an edge of a solid (#4432).
use super::test_args_fixture::{Fixture, fixture};
use crate::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    },
    surfacing::NurbsCurve3D,
    vec3,
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::json;

const RADIUS: f64 = 2.0;
const HEIGHT: f64 = 1.0;
// The curve is exact, so only the rounding of its evaluation stays.
const EXACT: f64 = 1e-9; // tol:approx

/// A cylinder of 4 cm diameter and 1 cm height about the Z axis.
fn cylinder() -> Fixture {
    let mut part = fixture();
    let mut sketch = Sketch2D::default();
    let [center, circle] = [901, 902].map(SketchEntityId);
    sketch.add_point(center, [0.0, 0.0]).unwrap();
    sketch.add_circle(circle, center, RADIUS).unwrap();
    let sketch = part.doc.add_sketch("Round", SketchPlane::xy(), sketch);
    let sketch = part.position(sketch.unwrap().0);
    let args = json!({ "sketchIndex": sketch, "distance": "10 mm" });
    part.add("extrude", args);
    part
}

/// The key of the circle at the top. Its middle parameter is opposite to its start.
fn top_edge(part: &mut Fixture) -> String {
    let is_top = |point: &[f64; 3]| (point[2] - HEIGHT).abs() < EXACT;
    let edges = part.edges();
    edges.into_iter().find(|(_, at)| is_top(at)).unwrap().0
}

fn surfacing(part: &Fixture) -> &SurfacingFeatureDefinition {
    match part.last() {
        PartFeatureDefinition::Surfacing(surface) => surface,
        other => panic!("{other:?}"),
    }
}

fn curve_of(operation: &SurfacingOperation) -> &NurbsCurve3D {
    match operation {
        SurfacingOperation::Curve3D { curve, .. } => curve,
        other => panic!("{other:?}"),
    }
}

fn assert_full_circle(curve: &NurbsCurve3D, radius: f64) {
    let (start, end) = curve.domain();
    for step in 0..=16 {
        let at = curve.eval(start + (end - start) * f64::from(step) / 16.0);
        let gap = vec3::dist(at, [0.0, 0.0, HEIGHT]) - radius;
        assert!(
            gap.abs() < EXACT && (at[2] - HEIGHT).abs() < EXACT,
            "{at:?}"
        );
    }
    let middle = curve.eval(0.5 * (start + end));
    let across = vec3::dist(curve.eval(start), middle);
    assert!((across - 2.0 * radius).abs() < EXACT, "{across}");
}

#[test]
fn the_reverse_of_a_circular_edge_is_the_circle_and_keeps_the_solid() {
    let mut part = cylinder();
    let edge = top_edge(&mut part);
    let args = json!({ "curve": { "referenceKey": edge }, "operation": "reverse" });
    part.add("editCurve", args);
    assert_full_circle(curve_of(surfacing(&part).operation()), RADIUS);
    let volume = std::f64::consts::PI * RADIUS * RADIUS * HEIGHT;
    part.assert_volume(volume);
    assert_eq!(part.body_count(), 2);
}

#[test]
fn a_rebuilt_circular_edge_stays_round() {
    let mut part = cylinder();
    let edge = top_edge(&mut part);
    let args = json!({
        "curve": { "referenceKey": edge },
        "operation": "rebuild", "degree": 5, "spans": 12,
    });
    part.add("editCurve", args);
    let curve = curve_of(surfacing(&part).operation());
    let middle = curve.eval(0.5 * (curve.domain().0 + curve.domain().1));
    let across = vec3::dist(curve.eval(curve.domain().0), middle);
    assert!((across - 2.0 * RADIUS).abs() < 1e-2, "{across}"); // tol:approx
}

#[test]
fn the_recompute_takes_the_curve_from_the_live_edge() {
    let mut part = cylinder();
    let edge = top_edge(&mut part);
    let args = json!({ "curve": { "referenceKey": edge }, "operation": "reverse" });
    part.add("editCurve", args);
    let curve = part.doc.features().features().last().unwrap().id();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let place = (evaluated.scope(), evaluated.document_guid());
    let slots = evaluated.evaluation().ordered_body_slots();
    let ((_, _), body) = slots.into_iter().find(|((id, _), _)| *id == curve).unwrap();
    let keys = body.edge_reference_keys(place.0, place.1).unwrap();
    let key = crate::kernel::body_queries::hex_key(&keys[0]);
    let made = crate::feature::surfacing_feature::edge_nurbs(body, (place.0, place.1), &key);
    assert_full_circle(&made.unwrap(), RADIUS);
}
