// SPDX-License-Identifier: GPL-2.0-only
//! Decal from the API, from its panel, and through an edit (#4424).
use super::{
    PartFeatureKind as Kind,
    test_args_fixture::{Fixture, OFF, ON, selected},
    test_modify_fixture::block,
};
use crate::{
    document_sketch::SketchImage,
    feature::{part::PartFeatureDefinition, sketch_decal::SketchDecalRecipe},
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions, SketchPlaneRecipe},
};
use serde_json::{Value, json};

const BOX: f64 = 2.0;

fn decal_recipe(part: &Fixture) -> SketchDecalRecipe {
    match part.last() {
        PartFeatureDefinition::SketchDecal(decal) => decal.recipe(),
        other => panic!("{other:?}"),
    }
}

fn block_with_image() -> (Fixture, String, u64, u64) {
    let (mut part, top) = block();
    let plane = SketchPlane::from_recipe(
        SketchPlaneRecipe {
            origin: [0.0, 0.0, 2.0],
            x_axis: [1.0, 0.0, 0.0],
            y_axis: [0.0, 1.0, 0.0],
        },
        SketchPlaneOptions::default(),
    )
    .unwrap();
    let sketch = part
        .doc
        .add_sketch("DecalSketch", plane, Sketch2D::default())
        .unwrap();
    let image_id = SketchEntityId(30);
    let image = SketchImage::new(
        image_id,
        "fixtures/cad/decal/decal-pattern.png".into(),
        [0.2, 0.2],
        0.5,
        0.5,
        0.0,
        1.0,
    );
    part.doc
        .edit_sketches(|sketches, _, _| {
            sketches.add_image(sketch, image).map_err(|e| {
                oblikovati_foundation::DomainError::Validation {
                    subject: "image".into(),
                    expected: e.to_string(),
                }
            })
        })
        .unwrap();
    (part, top, sketch.0, image_id.0)
}

#[test]
fn decal_creates_evaluates_and_edits_via_wire() {
    let (mut part, top, sketch_id, image_id) = block_with_image();
    let idx = part
        .doc
        .sketches()
        .wire_index(crate::document_sketch::DocumentSketchId(sketch_id))
        .unwrap();
    let added = part.add(
        "decal",
        json!({
            "sketchIndex": idx,
            "imageId": image_id,
            "faceRef": top,
            "chainFaces": true,
            "wrapToFace": false,
        }),
    );
    assert_eq!(added["name"], "Decal1");
    part.assert_volume(BOX);
    let r = decal_recipe(&part);
    assert_eq!(r.image, SketchEntityId(image_id));
    assert!(r.chain_faces);
    assert!(!r.wrap_to_face);

    part.edit_last(json!({ "args": { "chainFaces": false } }))
        .unwrap();
    assert!(!decal_recipe(&part).chain_faces);
}

#[test]
fn decal_refuses_bad_arguments() {
    let (mut part, top, sketch_id, image_id) = block_with_image();
    let idx = part
        .doc
        .sketches()
        .wire_index(crate::document_sketch::DocumentSketchId(sketch_id))
        .unwrap();
    let base = json!({
        "sketchIndex": idx,
        "imageId": image_id,
        "faceRef": top,
    });
    for (key, value) in [
        ("sketchIndex", json!(99)),
        ("imageId", json!(0)),
        ("faceRef", Value::Null),
        ("chainFaces", json!("yes")),
        ("wrapToFace", json!("no")),
    ] {
        part.assert_refused("decal", &base, key, value);
    }
}

#[test]
fn the_decal_panel_makes_and_hydrates_the_feature() {
    let (mut part, top, sketch_id, image_id) = block_with_image();
    part.panel(
        Kind::Decal,
        &[
            (
                "image",
                selected([&format!("sketch:{sketch_id}/image/{image_id}")]),
            ),
            ("face", selected([&format!("face:{top}")])),
            ("chain_faces", OFF),
            ("wrap_to_face", OFF),
        ],
    );
    part.assert_volume(BOX);
    let r = decal_recipe(&part);
    assert_eq!(r.image, SketchEntityId(image_id));
    assert!(!r.chain_faces);
    assert!(!r.wrap_to_face);

    let hydrated = (super::decal::SPEC.hydrate_edit)(part.last(), &part.doc);
    assert_eq!(hydrated.get("chain_faces"), Some(&OFF));
    assert_eq!(hydrated.get("wrap_to_face"), Some(&OFF));
    assert!(hydrated.contains_key("image"));
    assert!(hydrated.contains_key("face"));
    let _ = ON;
}
