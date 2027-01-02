// SPDX-License-Identifier: GPL-2.0-only
//! The offset of a trimmed surface has the trims of its source (#4405).

use crate::{
    PartCodec,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition, surfacing_feature::SurfacingOperation},
    features::test_args_fixture::{Fixture, fixture},
};
use oblikovati_api::wire::METHOD_FEATURES_EDIT;
use serde_json::{Value, json};

const UP: [f64; 3] = [0.0, 0.0, 1.0];

fn newest(part: &Fixture) -> u64 {
    part.doc.features().features().last().unwrap().id().0
}

/// The API key of the face with this centre.
fn face_key(part: &mut Fixture, centre: [f64; 3]) -> String {
    let face = part.face(centre, UP);
    face.trim_start_matches("face:").to_owned()
}

/// Offset the face with this centre by 1 cm; gives the feature.
fn offset(part: &mut Fixture, centre: [f64; 3]) -> u64 {
    let key = face_key(part, centre);
    let args = json!({ "surfaceKeys": [key], "distance": "10 mm" });
    part.add("surfaceOffset", args);
    newest(part)
}

/// A 6 x 6 cm surface that a line along Y at X = 3 cm cuts; gives the surface and the line.
fn cut_surface(keep: &str) -> (Fixture, [u64; 2]) {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    let surface = newest(&part);
    let points = [[3.0, -1.0, 0.0], [3.0, 7.0, 0.0]];
    part.add(
        "keypointCurve",
        json!({ "shape": "line", "points": points }),
    );
    let line = newest(&part);
    let args = json!({
        "targetFaceKey": face_key(&mut part, [3.0, 3.0, 0.0]),
        "toolRef": part.edge([3.0, 3.0, 0.0]),
        "trimMode": keep
    });
    part.add("trim", args);
    (part, [surface, line])
}

fn edit(part: &mut Fixture, id: u64, args: &Value) {
    let request = json!({ "id": id, "args": args });
    part.request(METHOD_FEATURES_EDIT, &request).unwrap();
}

/// The reach along X, in 0.001 cm, of the edges of the evaluated bodies at the height `z`.
fn reach(part: &mut Fixture, z: f64) -> [i64; 2] {
    let edges = part.edges().into_iter().map(|(_, middle)| middle);
    let level = edges.filter(|middle| (middle[2] - z).abs() < 1e-6);
    let along: Vec<i64> = level.map(|m| (m[0] * 1e3).round() as i64).collect();
    [*along.iter().min().unwrap(), *along.iter().max().unwrap()]
}

fn base_body(part: &Fixture) -> bool {
    let PartFeatureDefinition::Surfacing(surface) = part.last() else {
        panic!("{:?}", part.last());
    };
    let SurfacingOperation::SurfaceOffset { base_body, .. } = surface.operation() else {
        panic!("{:?}", surface.operation());
    };
    base_body.is_some()
}

#[test]
fn an_offset_is_trimmed_like_its_source() {
    let (mut part, _) = cut_surface("keepInside");
    let source = reach(&mut part, 0.0);
    let middle = (source[0] + source[1]) as f64 / 2e3;
    offset(&mut part, [middle, 3.0, 0.0]);
    assert!(base_body(&part));
    assert_eq!(source[1] - source[0], 3000);
    assert_eq!(reach(&mut part, 1.0), source);
}

#[test]
fn an_offset_of_one_part_of_a_divided_surface_has_only_that_part() {
    for (centre, sides) in [(1.5, [0, 3000]), (4.5, [3000, 6000])] {
        let (mut part, _) = cut_surface("divide");
        offset(&mut part, [centre, 3.0, 0.0]);
        assert_eq!(reach(&mut part, 1.0), sides, "{centre}");
    }
}

#[test]
fn an_offset_follows_an_edit_of_the_trim_and_of_the_surface() {
    let (mut part, [surface, line]) = cut_surface("divide");
    offset(&mut part, [1.5, 3.0, 0.0]);
    let points = json!({ "points": [[2.0, -1.0, 0.0], [2.0, 7.0, 0.0]] });
    edit(&mut part, line, &points);
    assert_eq!(reach(&mut part, 1.0), [0, 2000]);
    let mut other = fixture();
    other.add_surface(-1.0, 0.5);
    let moved = part
        .doc
        .replace_feature(FeatureId(surface), other.last().clone());
    moved.unwrap();
    assert_eq!(reach(&mut part, 1.5), [-1000, 2000]);
}

#[test]
fn a_trimmed_offset_stays_after_a_save_and_follows_its_trim() {
    let (mut part, [_, line]) = cut_surface("divide");
    offset(&mut part, [1.5, 3.0, 0.0]);
    let file = PartCodec::save_opd(&part.doc).unwrap();
    let mut reopened = Fixture {
        doc: PartCodec::load_opd(&file).unwrap(),
        eval: PartEvaluationService::new(),
    };
    assert_eq!(reach(&mut reopened, 1.0), [0, 3000]);
    let points = json!({ "points": [[4.0, -1.0, 0.0], [4.0, 7.0, 0.0]] });
    edit(&mut reopened, line, &points);
    assert_eq!(reach(&mut reopened, 1.0), [0, 4000]);
}

/// A file from before the trims has no such field, and an offset without a trim has none now.
#[test]
fn an_offset_without_a_trim_is_written_as_before_and_opens() {
    let mut part = fixture();
    part.add_surface(0.0, 0.0);
    offset(&mut part, [3.0, 3.0, 0.0]);
    assert!(!base_body(&part));
    let PartFeatureDefinition::Surfacing(surface) = part.last() else {
        panic!("{:?}", part.last());
    };
    let text = serde_json::to_string(surface.operation()).unwrap();
    assert!(!text.contains("baseBody") && !text.contains("base_body"));
    let old: SurfacingOperation = serde_json::from_str(&text).unwrap();
    assert_eq!(&old, surface.operation());
    assert_eq!(reach(&mut part, 1.0), [0, 6000]);
}

/// FUNCTIONAL.md of the offset: "Shrink to Trim: offsets only the trimmed region".
#[test]
fn shrink_to_trim_offsets_only_the_trimmed_region() {
    for (shrinks, sides) in [(true, [0, 3000]), (false, [0, 6000])] {
        let (mut part, _) = cut_surface("divide");
        let key = face_key(&mut part, [1.5, 3.0, 0.0]);
        let args = json!({ "surfaceKeys": [key], "distance": "10 mm", "shrinkToTrim": shrinks });
        part.add("surfaceOffset", args);
        assert_eq!(reach(&mut part, 1.0), sides, "shrinkToTrim {shrinks}");
    }
}
