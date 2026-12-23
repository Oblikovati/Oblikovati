// SPDX-License-Identifier: GPL-2.0-only
//! Exact surface picks: point, normal, UV, section caps, and hidden parts of the view line.
use super::{
    EvaluatedPart, PartEvaluationService,
    surface_pick::{SurfacePick, VisibleSpan},
};
use crate::{
    PartFeatureSlice,
    document::PartDocument,
    kernel::{BlendNamedTopology, NamedSolid},
};
use martensite_tkmath::gp::Axis2;
use martensite_tkprim::brep_prim_api::{BRepPrimAPIMakeCylinder, BRepPrimAPIMakeOneAxis};
use oblikovati_api::wire::{METHOD_BREP_CREATE_PRIMITIVE, METHOD_FEATURES_ADD};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

pub(super) fn part_with(primitive: &Value) -> (PartDocument, EvaluatedPart) {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Pick");
    let mut eval = PartEvaluationService::new();
    let mut call = |method, request: Value| -> Value {
        let reply =
            PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, method, &request.to_string());
        serde_json::from_str(&reply.unwrap()).unwrap()
    };
    let handle = call(METHOD_BREP_CREATE_PRIMITIVE, primitive.clone())["handle"].clone();
    let args = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call(METHOD_FEATURES_ADD, args);
    let evaluated = eval.evaluate(&mut doc).unwrap();
    (doc, evaluated)
}

fn block() -> (PartDocument, EvaluatedPart) {
    part_with(&json!({"kind": "block", "min": [0, 0, 0], "max": [2, 2, 2]}))
}

const fn span(enter: f64, leave: f64, capped: bool) -> VisibleSpan {
    ([enter, leave], capped)
}

/// Look down on the point (0.5, 1.5) from z = 10.
fn look_down(
    (doc, part): &(PartDocument, EvaluatedPart),
    spans: &[VisibleSpan],
) -> Option<SurfacePick> {
    let line = [[0.5, 1.5, 10.0], [0.0, 0.0, -1.0]];
    part.nearest_pick(doc, line, spans).unwrap()
}

fn close(a: [f64; 3], b: [f64; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-9)
}

#[test]
fn nearest_face_gives_its_point_outward_normal_and_keys() {
    let part = block();
    let pick = look_down(&part, &[span(0.0, f64::INFINITY, false)]).unwrap();
    assert!(close(pick.hit.point, [0.5, 1.5, 2.0]), "{pick:?}");
    assert!(close(pick.hit.normal.unwrap(), [0.0, 0.0, 1.0]), "{pick:?}");
    let miss = [[5.0, 5.0, 10.0], [0.0, 0.0, -1.0]];
    let all = [span(0.0, f64::INFINITY, false)];
    let line = [[0.5, 1.5, 10.0], [0.0, 0.0, -1.0]];
    let event = part.1.pick_surface(&part.0, line, &all).unwrap().unwrap();
    assert!(!event.body_key.is_empty() && !event.face_key.is_empty());
    assert_ne!(event.body_key, event.face_key);
    assert!(part.1.pick_surface(&part.0, miss, &all).unwrap().is_none());
}

#[test]
fn clipped_view_picks_the_inner_side_and_a_cap_hides_it() {
    let part = block();
    // The view line enters the block at 8 and leaves it at 10; the cut is at 9.
    let open = look_down(&part, &[span(9.0, f64::INFINITY, false)]).unwrap();
    assert!(close(open.hit.point, [0.5, 1.5, 0.0]), "{open:?}");
    assert!(
        close(open.hit.normal.unwrap(), [0.0, 0.0, -1.0]),
        "{open:?}"
    );
    assert!(look_down(&part, &[span(9.0, f64::INFINITY, true)]).is_none());
    assert!(look_down(&part, &[span(0.0, 7.0, false)]).is_none());
    let second = look_down(&part, &[span(0.0, 7.0, false), span(7.5, 9.0, true)]).unwrap();
    assert!(close(second.hit.point, [0.5, 1.5, 2.0]), "{second:?}");
}

#[test]
fn cylinder_uv_is_the_native_angle_and_height() {
    let (_, part) = block();
    let shape = BRepPrimAPIMakeCylinder::with_axes(Axis2::default(), 1.0, 4.0)
        .solid()
        .unwrap();
    let (scope, document) = (part.scope(), part.document_guid());
    let feature = part.health()[0].feature;
    let topology =
        BlendNamedTopology::from_derived(scope, document, feature, shape.into(), None).unwrap();
    let body = NamedSolid::Derived(Box::new(topology));
    let line = [[0.0, 10.0, 3.0], [0.0, -1.0, 0.0]];
    let hit = body.surface_hit_on_line(scope, document, line, [0.0, f64::INFINITY]);
    let hit = hit.unwrap().unwrap();
    assert!(close(hit.point, [0.0, 1.0, 3.0]), "{hit:?}");
    assert!(close(hit.normal.unwrap(), [0.0, 1.0, 0.0]), "{hit:?}");
    assert!((hit.distance - 9.0).abs() < 1e-9);
    let expected = [std::f64::consts::FRAC_PI_2, 3.0];
    assert!((hit.uv[0] - expected[0]).abs() < 1e-9, "{hit:?}");
    assert!((hit.uv[1] - expected[1]).abs() < 1e-9, "{hit:?}");
}
