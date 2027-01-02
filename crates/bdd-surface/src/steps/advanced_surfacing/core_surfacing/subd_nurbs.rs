// SPDX-License-Identifier: GPL-2.0-only
//! The surfaces from a subdivision body are sources for the surface and sketch tools (#4405).

use super::section_sketches::{finish_sketch, plane_at, sketch_on};
use crate::{
    steps::{
        advanced_surfacing::{
            domain_checks::set_freeform_edge_crease,
            geometry_probe::{
                LiveFace, Point3, distance, dot, eval_keyed_face, feature_body, feature_id, gaps,
                live_faces, points,
            },
            ops::fillet::add_fillet_on,
            shared::add_named_feature,
            surfaces_ext::faces::volume_of,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{
    FACE_EVAL_CLOSEST_POINT, FreeformConvertToNurbsArgs, MoveFreeformVerticesArgs,
    ProjectCutEdgesArgs,
};
use serde_json::json;

const SUBD: &str = "FreeformSubD1";
const NURBS: &str = "ConvertedNurbs1";
/// The creased edge, and the vertex that Edit Form moves by this distance in cm.
const CREASED: [i64; 2] = [0, 1];
const MOVED: [f64; 3] = [-1.0, 0.0, 0.0];
/// The conversion fits its surfaces to the body in this distance.
const SHAPE_CM: f64 = 0.01;
/// The middles of two faces with a common edge are nearer than this distance.
const NEXT_FACE_CM: f64 = 2.0;

#[given("a Freeform subdivision body shaped with Edit Form and a creased edge")]
fn given_shaped_subd(world: &mut BddWorld) {
    let size = json!({ "sizeX": "10 cm", "sizeY": "10 cm", "sizeZ": "10 cm" });
    add_named_feature(world, "freeformBox", size, SUBD);
    let args = MoveFreeformVerticesArgs {
        id: feature_id(world, SUBD),
        vertices: Some(vec![CREASED[0]]),
        translation: MOVED,
    };
    let client = world.client().expect("wire client");
    let moved = client.freeform().move_vertices(&args);
    moved.unwrap_or_else(|cause| panic!("freeform.moveVertices({args:?}): {cause}"));
    set_freeform_edge_crease(world, CREASED, 1.0);
}

#[when("I run Convert to NURBS in the Freeform environment")]
fn when_convert_to_nurbs(world: &mut BddWorld) {
    let args = FreeformConvertToNurbsArgs {
        id: feature_id(world, SUBD),
        replace: false,
        name: NURBS.into(),
    };
    let client = world.client().expect("wire client");
    let made = client.freeform().convert_to_nurbs(&args);
    made.unwrap_or_else(|cause| panic!("freeform.convertToNurbs({args:?}): {cause}"));
}

/// Each face of the body is on the subdivision body.
#[then("a valid NURBS surface body appears under Surface Bodies in the Model Browser")]
fn then_nurbs_body_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &[NURBS], true);
    let source = feature_body(world, SUBD);
    let sides = source.face_keys.unwrap_or_default();
    let faces = faces(world);
    assert!(!faces.is_empty(), "{NURBS:?} has no face");
    let middles: Vec<Point3> = faces.into_iter().map(|face| face.point).collect();
    let near = |face: &String| gaps_to_face(world, (&source.key, face), &middles);
    let near: Vec<Vec<f64>> = sides.iter().map(near).collect();
    for (number, at) in middles.iter().enumerate() {
        let gap = near.iter().map(|gaps| gaps[number]);
        let gap = gap.fold(f64::INFINITY, f64::min);
        assert!(gap <= SHAPE_CM, "{at:?} cm is {gap} cm from {SUBD:?}");
    }
}

/// The distance of each place to one face. It is one request, because a body has many faces.
fn gaps_to_face(world: &BddWorld, (body, face): (&str, &str), places: &[Point3]) -> Vec<f64> {
    let hit = eval_keyed_face(world, body, face, FACE_EVAL_CLOSEST_POINT, places.concat());
    gaps(&points(hit.points), places)
}

/// The faces of the converted body.
fn faces(world: &BddWorld) -> Vec<LiveFace> {
    let keys = feature_body(world, NURBS).face_keys.unwrap_or_default();
    let live = live_faces(world).into_iter();
    live.filter(|face| keys.contains(&face.key)).collect()
}

#[then("Trim, Surface Fillet, Thicken and 2D Sketch Project Cut Edges accept its faces and edges")]
fn then_tools_accept_nurbs(world: &mut BddWorld) {
    let faces = faces(world);
    let face = faces.first().expect("a face of the NURBS body");
    let (first, at) = (&face.key, face.point);
    project_section(world, at);
    let plate = json!({
        "thickness": "1 mm", "direction": "positive", "operation": "newSolid", "faceRefs": [first]
    });
    add_named_feature(world, "thicken", plate, "ThickNurbs1");
    let body = feature_body(world, "ThickNurbs1");
    assert!(body.solid && volume_of(world, &body) > 0.0, "{body:?}");
    let cut = json!({
        "targetFaceKey": first, "origin": at, "normal": [0.0, 0.0, 1.0], "keepPositive": true
    });
    add_named_feature(world, "trim", cut, "TrimNurbs1");
    let radius = json!({ "radius": "2 mm", "flipNormalA": true, "flipNormalB": true });
    add_fillet_on(world, across_crease(&faces), radius, "FilletNurbs1");
}

/// The two faces at the crease. The other faces of the body go on without a corner, and a fillet
/// needs a corner.
fn across_crease(faces: &[LiveFace]) -> (String, String) {
    let angle = |(a, b): &(&LiveFace, &LiveFace)| dot(a.normal, b.normal);
    let pairs = faces.iter().flat_map(|a| faces.iter().map(move |b| (a, b)));
    let near = pairs.filter(|(a, b)| distance(a.point, b.point) < NEXT_FACE_CM);
    let sharpest = near.min_by(|a, b| angle(a).total_cmp(&angle(b)));
    let (a, b) = sharpest.expect("two faces of the NURBS body");
    assert!(
        angle(&(a, b)) < 0.5,
        "no crease: {:?} {:?}",
        a.point,
        b.point
    );
    (a.key.clone(), b.key.clone())
}

/// A horizontal plane through a place on the surface cuts the body.
fn project_section(world: &mut BddWorld, at: Point3) {
    let plane = plane_at(world, "origin/plane/xy", &format!("{} cm", at[2]));
    let sketch_index = sketch_on(world, &plane);
    let client = world.client().expect("wire client");
    let args = ProjectCutEdgesArgs { sketch_index };
    let made = client.sketch().project_cut_edges(&args);
    let made = made.unwrap_or_else(|cause| panic!("sketch.projectCutEdges({args:?}): {cause}"));
    assert!(!made.created.unwrap_or_default().is_empty(), "no section");
    finish_sketch(world, sketch_index);
}
