// SPDX-License-Identifier: GPL-2.0-only
//! The contract moves, copies, and scales images together with geometry (#4430).

use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use oblikovati_api::{
    Error,
    client::Caller,
    wire::{
        METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_ADD_IMAGE,
        METHOD_SKETCH_COMMIT_MOVE, METHOD_SKETCH_CREATE, METHOD_SKETCH_PLAN_MOVE,
        METHOD_SKETCH_TRANSFORM, METHOD_TRANSACTION_UNDO,
    },
};
use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};
use serde_json::{Value, json};

struct ImageTestGuids(u64);

impl GuidSource for ImageTestGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        let text = format!("4f424c4b-5654-4000-8000-{:012x}", self.0);
        text.parse()
            .map_err(|cause| IdentityTransitionError::Randomness(format!("{cause}")))
    }
}

type Files = Workspace<MemoryDocumentFiles>;

fn try_call(ws: &mut Files, method: &str, args: Value) -> Result<Value, Error> {
    let mut guids = ImageTestGuids(1);
    let host = WorkspaceHost::new(ws, &mut guids, "0.170.0");
    let reply = host.call(method, args.to_string().as_bytes())?;
    Ok(serde_json::from_slice(&reply).expect("a JSON reply"))
}

fn call(ws: &mut Files, method: &str, args: Value) -> Value {
    try_call(ws, method, args).unwrap_or_else(|cause| panic!("{method}: {cause:?}"))
}

/// A sketch with a line and with an image of 2 cm by 1 cm at 1, 1; also their numbers.
fn with_line_and_image() -> (Files, u64, u64) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let part = json!({"type": "part", "name": "Images"});
    call(&mut ws, METHOD_DOCUMENTS_CREATE, part);
    call(&mut ws, METHOD_SKETCH_CREATE, json!({"plane": "XY"}));
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, -1.0], [3.0, -1.0]]});
    let line = call(&mut ws, METHOD_SKETCH_ADD_ENTITY, line)["entityId"].clone();
    let image = json!({"sketchIndex": 0, "ref": "a.png", "anchor": [1.0, 1.0],
        "width": "2 cm", "height": "1 cm"});
    let image = call(&mut ws, METHOD_SKETCH_ADD_IMAGE, image)["entityId"].clone();
    let id = |value: Value| value.as_u64().expect("an identity");
    (ws, id(line), id(image))
}

/// The lower left corner and the size of each image.
fn images(ws: &Files) -> Vec<([f64; 2], [f64; 2])> {
    let images = ws.sketch_images().into_iter();
    images
        .map(|(_, image)| (image.anchor, [image.width, image.height]))
        .collect()
}

fn start_of_line(ws: &Files, line: u64) -> [f64; 2] {
    let part = ws.active_document().unwrap().as_part().unwrap().document();
    let sketch = part.sketches().at_wire_index(0).unwrap().geometry();
    let mut lines = sketch.lines().iter();
    let line = lines.find(|it| it.id.0 == line).expect("the line");
    sketch.point(line.endpoints[0]).unwrap().position
}

fn planned(ws: &mut Files, entities: &[u64], by: [f64; 2]) -> String {
    let plan = json!({"sketchIndex": 0, "entities": entities, "vector": by,
        "dimensionPolicy": "never", "geometricPolicy": "never"});
    let plan = call(ws, METHOD_SKETCH_PLAN_MOVE, plan);
    plan["token"].as_str().expect("a token").to_owned()
}

fn commit(ws: &mut Files, token: &str) {
    let body = json!({"token": token, "approveDimensions": true, "approveGeometric": true});
    call(ws, METHOD_SKETCH_COMMIT_MOVE, body);
}

const AS_INSERTED: ([f64; 2], [f64; 2]) = ([1.0, 1.0], [2.0, 1.0]);

#[test]
fn a_planned_move_takes_the_image_and_the_line_in_one_step_of_undo() {
    let (mut ws, line, image) = with_line_and_image();
    let token = planned(&mut ws, &[line, image], [0.5, 2.0]);
    assert_eq!(images(&ws), [AS_INSERTED], "a plan changes nothing");
    commit(&mut ws, &token);
    assert_eq!(images(&ws), [([1.5, 3.0], [2.0, 1.0])]);
    assert_eq!(start_of_line(&ws, line), [0.5, 1.0]);
    call(&mut ws, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(images(&ws), [AS_INSERTED]);
    assert_eq!(start_of_line(&ws, line), [0.0, -1.0]);
}

#[test]
fn a_planned_move_of_only_an_image_leaves_the_geometry() {
    let (mut ws, line, image) = with_line_and_image();
    let token = planned(&mut ws, &[image], [0.0, 2.0]);
    let preview = ws.preview_pending_sketch_move(&token).expect("a plan");
    assert!(preview.changed);
    commit(&mut ws, &token);
    assert_eq!(images(&ws), [([1.0, 3.0], [2.0, 1.0])]);
    assert_eq!(start_of_line(&ws, line), [0.0, -1.0]);
    let token = planned(&mut ws, &[image], [0.0, 0.0]);
    let preview = ws.preview_pending_sketch_move(&token).expect("a plan");
    assert!(!preview.changed, "a move by zero");
}

#[test]
fn transform_moves_copies_and_scales_an_image() {
    let (mut ws, _, image) = with_line_and_image();
    let shift = json!({"sketchIndex": 0, "op": "move", "entities": [image], "vector": [1.0, 0.0]});
    call(&mut ws, METHOD_SKETCH_TRANSFORM, shift);
    let copy = json!({"sketchIndex": 0, "op": "copy", "entities": [image], "vector": [0.0, 3.0]});
    let made = call(&mut ws, METHOD_SKETCH_TRANSFORM, copy);
    assert_eq!(made["created"].as_array().map(Vec::len), Some(1));
    let scale = json!({"sketchIndex": 0, "op": "scale", "entities": [image],
        "vector": [2.0], "center": [1.0, 1.0]});
    call(&mut ws, METHOD_SKETCH_TRANSFORM, scale);
    let wanted = [([3.0, 1.0], [4.0, 2.0]), ([2.0, 4.0], [2.0, 1.0])];
    assert_eq!(images(&ws), wanted);
    let names = ws.sketch_images().into_iter();
    let names: Vec<_> = names.map(|(_, image)| image.display_name()).collect();
    assert_eq!(names, ["Image1", "Image2"]);
}

#[test]
fn an_operation_that_an_image_does_not_have_is_refused() {
    let (mut ws, _, image) = with_line_and_image();
    let turn = json!({"sketchIndex": 0, "op": "rotate", "entities": [image],
        "center": [0.0, 0.0], "angle": "90 deg"});
    let refused = try_call(&mut ws, METHOD_SKETCH_TRANSFORM, turn).unwrap_err();
    assert!(refused.0.contains("move, copy, or scale"), "{refused:?}");
    assert_eq!(images(&ws), [AS_INSERTED]);
}
