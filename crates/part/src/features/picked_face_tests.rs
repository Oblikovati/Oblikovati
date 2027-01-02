// SPDX-License-Identifier: GPL-2.0-only
//! A surface tool uses the face that the user picked (#4405).
use super::{
    test_args_fixture::{AXIS, Fixture, fixture},
    wire_surfacing_refs::resolve_surface_input,
};
use crate::{
    PartCodec,
    eval::PartEvaluationService,
    feature::{part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    kernel::body_queries::hex_key,
    surfacing::{primary_surfaces::NurbsSurfacePatch, trim_extend::cos::closest_point_on_patch},
    vec3,
};
use oblikovati_api::wire::{METHOD_FREEFORM_CONVERT_TO_NURBS, featureargs::SurfacingEntityRef};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};

/// A place of another face is much farther away than this.
const SAME_FACE_CM: f64 = 1e-3;

/// The key and the middle of each face of the newest body.
fn picked_faces(part: &mut Fixture) -> Vec<(String, [f64; 3])> {
    let newest = part.doc.features().features().last().unwrap().id();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let body = evaluated.evaluation().body(newest).unwrap();
    let keys = body.face_reference_keys(scope, guid).unwrap();
    let middle = |key: &Vec<u8>| {
        let key = hex_key(key);
        let face = body.body_face_geometry(scope, guid, &key, true).unwrap();
        let surface = face.surface.bspline.unwrap();
        let surface = NurbsSurfacePatch::from_bspline_surface_model(&surface).unwrap();
        (key, middle_of(&surface))
    };
    keys.iter().map(middle).collect()
}

fn middle_of(surface: &NurbsSurfacePatch) -> [f64; 3] {
    let ((u0, u1), (v0, v1)) = (surface.u_domain(), surface.v_domain());
    surface.eval(u0.midpoint(u1), v0.midpoint(v1))
}

fn used_surface(part: &mut Fixture, key: &str) -> Result<NurbsSurfacePatch, String> {
    let picked = SurfacingEntityRef {
        reference_key: key.to_owned(),
        ..Default::default()
    };
    let used = resolve_surface_input(&mut part.doc, &mut part.eval, &picked, "test");
    used.map(|used| used.patch)
        .map_err(|cause| cause.to_string())
}

/// What is wrong with the surfaces that a tool gets for the picked faces.
fn wrong_faces(part: &mut Fixture) -> Vec<String> {
    let mut wrong = Vec::new();
    for (number, (key, at)) in picked_faces(part).into_iter().enumerate() {
        match used_surface(part, &key) {
            Ok(used) => {
                let [u, v] = closest_point_on_patch(&used, at, None);
                let gap = vec3::dist(used.eval(u, v), at);
                if gap > SAME_FACE_CM {
                    wrong.push(format!(
                        "face {number} at {at:?}: the tool is {gap} cm away"
                    ));
                }
            }
            Err(cause) => wrong.push(format!("face {number}: {cause}")),
        }
    }
    wrong
}

fn sweep(part: &mut Fixture) {
    let mut path = Sketch2D::default();
    for (id, at) in (21..).zip([[1.0, 0.0], [1.0, 3.0]]) {
        path.add_point(SketchEntityId(id), at).unwrap();
    }
    let ends = [SketchEntityId(21), SketchEntityId(22)];
    path.add_line(SketchEntityId(23), ends).unwrap();
    part.doc
        .add_sketch("Path", SketchPlane::xz(), path)
        .unwrap();
    let args = json!({ "sketchIndex": 0, "profileIndex": 0, "pathSketchIndex": 1, "pathIndex": 0 });
    part.add("sweep", args);
}

fn revolve(part: &mut Fixture) {
    let args = json!({ "sketchIndex": 0, "profileIndex": 0, "axisRef": AXIS, "angle": "90 deg" });
    part.add("revolve", args);
}

fn primitive(shape: Value) -> impl Fn(&mut Fixture) {
    move |part| {
        part.add("surfacePrimitive", shape.clone());
    }
}

fn converted_form(part: &mut Fixture) {
    let size = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" });
    let form = part.add("freeformBox", size);
    let convert = json!({ "id": form["id"], "replace": false, "name": "Converted" });
    part.request(METHOD_FREEFORM_CONVERT_TO_NURBS, &convert)
        .unwrap();
}

fn evaluated_body_key(part: &mut Fixture, slot: usize) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let (_, body) = evaluated
        .evaluation()
        .ordered_body_slots()
        .nth(slot)
        .unwrap();
    hex_key(body.body_reference_key(scope, guid).unwrap())
}

fn stitch(part: &mut Fixture) {
    part.add_surface(0.0, 0.0);
    part.add_wall();
    let keys = [0, 1].map(|slot| evaluated_body_key(part, slot));
    part.add("stitch", json!({ "targetBodyKeys": keys }));
}

fn assert_uses_picked_faces(count: usize, make: impl Fn(&mut Fixture)) {
    let mut part = fixture();
    make(&mut part);
    assert_eq!(picked_faces(&mut part).len(), count);
    assert_eq!(wrong_faces(&mut part), Vec::<String>::new());
}

#[test]
fn a_tool_uses_the_picked_face_of_a_form() {
    assert_uses_picked_faces(96, |part| {
        part.add("freeformBox", json!({}));
    });
    assert_uses_picked_faces(96, converted_form);
}

#[test]
fn a_tool_uses_the_picked_face_of_a_sketch_feature() {
    assert_uses_picked_faces(6, Fixture::add_box);
    assert_uses_picked_faces(6, revolve);
    assert_uses_picked_faces(6, sweep);
}

#[test]
fn a_tool_uses_the_picked_face_of_a_primitive() {
    let cylinder =
        json!({ "shape": "cylinder", "radius": "1 cm", "height": "5 cm", "capped": true });
    assert_uses_picked_faces(3, primitive(cylinder));
    let cube = json!({ "shape": "cube", "width": "2 cm", "depth": "3 cm", "height": "4 cm" });
    assert_uses_picked_faces(6, primitive(cube));
}

#[test]
fn a_tool_uses_the_picked_face_of_a_stitched_body() {
    assert_uses_picked_faces(2, stitch);
}

/// The middle of the surface that the newest feature offsets.
fn offset_source(part: &Fixture) -> [f64; 3] {
    let PartFeatureDefinition::Surfacing(offset) = part.last() else {
        panic!("expected an offset");
    };
    let SurfacingOperation::SurfaceOffset { base_surface, .. } = offset.operation() else {
        panic!("expected an offset");
    };
    middle_of(base_surface)
}

fn add_offset(part: &mut Fixture, key: &str) {
    part.add(
        "surfaceOffset",
        json!({ "surfaceKeys": [key], "distance": "1 mm" }),
    );
}

#[test]
fn an_offset_starts_from_the_picked_face_and_stays_there() {
    for make in [revolve, converted_form] {
        let mut part = fixture();
        make(&mut part);
        for (key, at) in picked_faces(&mut part).into_iter().take(6) {
            let mut part = part.clone_of();
            add_offset(&mut part, &key);
            assert!(vec3::dist(offset_source(&part), at) < SAME_FACE_CM);
        }
    }
}

/// The health of the newest feature when the file comes from a version without named faces.
fn health_from_old_file(part: &Fixture) -> String {
    let file = String::from_utf8(PartCodec::save_opd(&part.doc).unwrap()).unwrap();
    let old: Vec<&str> = file
        .lines()
        .filter(|line| !line.contains("namedFaces"))
        .collect();
    assert_eq!(old.len() + 1, file.lines().count());
    let mut doc = PartCodec::load_opd(format!("{}\n", old.join("\n")).as_bytes()).unwrap();
    let newest = doc.features().features().last().unwrap().id();
    let evaluated = PartEvaluationService::new().evaluate(&mut doc).unwrap();
    evaluated.feature_health_summary(newest)
}

/// The old version used the surface of another face. That must not change without a message. It gave
/// no surface for two faces of the revolution, thus a file has no feature on them.
#[test]
fn an_old_file_with_another_face_gets_a_message() {
    let message = "an earlier version used another face";
    for (make, refused) in [
        (revolve as fn(&mut Fixture), 4),
        (converted_form, 51),
        (Fixture::add_box, 0),
    ] {
        let mut part = fixture();
        make(&mut part);
        let keys = picked_faces(&mut part).into_iter().map(|(key, _)| key);
        let is_refused = |key: String| {
            let mut part = part.clone_of();
            add_offset(&mut part, &key);
            let health = health_from_old_file(&part);
            assert!(health.is_empty() || health.contains(message), "{health}");
            !health.is_empty()
        };
        assert_eq!(
            keys.map(is_refused)
                .filter(|is_refused| *is_refused)
                .count(),
            refused
        );
    }
}
