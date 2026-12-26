// SPDX-License-Identifier: GPL-2.0-only
//! `interaction.beginPick` on the faces of the components of an assembly (#4378).

use super::{
    assembly_panel_picks_tests::{Runtime, SECOND, runtime_over_two_boxes},
    call_wire,
    part_panel_picks_tests::{click_at, frame},
};
use oblikovati_api::wire::*;
use serde_json::json;

const BESIDE: [f64; 2] = [2.25, 1.8];

fn pick(rt: &mut Runtime, accepts: &[&str], at: [f64; 2]) -> Vec<ViewportPickedEvent> {
    let args = json!({"pickId": "p", "accepts": accepts});
    call_wire(rt, METHOD_INTERACTION_BEGIN_PICK, args);
    click_at(rt, at);
    rt.take_viewport_pick_events()
}

fn show_triangle(rt: &mut Runtime, z: f64) {
    let corners = [-9.0, -9.0, z, 9.0, -9.0, z, 3.0, 9.0, z];
    let primitive = json!({"kind": "triangles", "coordinates": corners});
    let node = json!({"id": "mesh", "selectable": true, "primitives": [primitive]});
    let group = json!({"clientId": "fea", "nodes": [node]});
    call_wire(rt, METHOD_CLIENT_GRAPHICS_SET, group);
}

#[test]
fn a_face_of_a_component_answers_at_its_place_in_the_assembly() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let events = pick(&mut rt, &["face"], SECOND);
    let [event] = events.as_slice() else {
        panic!(
            "expected one event, got {events:?}: {}",
            rt.status_message()
        )
    };
    let near = |at: usize, expected: f64| (event.point[at] - expected).abs() < 0.02;
    assert!(near(0, 3.0) && near(1, 1.5) && near(2, 0.5), "{event:?}");
    assert_eq!(event.normal, [0.0, 0.0, 1.0]);
    assert!(
        event.body_key.starts_with("occurrence/2/body:"),
        "{event:?}"
    );
    assert!(
        event.face_key.starts_with("occurrence/2/face:"),
        "{event:?}"
    );

    // The keys after the component are those that the part gives itself.
    activate_the_part(&mut rt);
    let part = pick(&mut rt, &["face"], [1.0, 0.5]);
    let own = |key: &str| key.rsplit_once(':').map(|(_, key)| key.to_owned());
    assert_eq!(own(&event.face_key), Some(part[0].face_key.clone()));
    assert_eq!(own(&event.body_key), Some(part[0].body_key.clone()));
}

/// The box alone, below the same camera.
fn activate_the_part(rt: &mut Runtime) {
    let camera = call_wire(rt, METHOD_VIEW_GET_CAMERA, json!({}));
    let documents = call_wire(rt, METHOD_DOCUMENTS_LIST, json!({}));
    let rows = documents["documents"].as_array().unwrap();
    let part = rows.iter().find(|row| row["type"] == "part").unwrap();
    call_wire(rt, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part["id"]}));
    frame(rt);
    call_wire(rt, METHOD_VIEW_SET_CAMERA, camera);
    frame(rt);
}

#[test]
fn a_click_beside_the_components_keeps_the_session() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    assert!(pick(&mut rt, &["face"], BESIDE).is_empty());
    assert_eq!(rt.status_message(), "No face at this point. Select a face.");
    click_at(&mut rt, SECOND);
    assert_eq!(rt.take_viewport_pick_events().len(), 1);
}

#[test]
fn a_component_covers_a_graphic_behind_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    show_triangle(&mut rt, 0.1);
    let faces = pick(&mut rt, &[], SECOND);
    assert!(faces[0].face_key.starts_with("occurrence/2/"), "{faces:?}");
    show_triangle(&mut rt, 0.9);
    let graphics = pick(&mut rt, &[], SECOND);
    assert_eq!(graphics[0].node_id, "mesh", "{graphics:?}");
}

#[test]
fn a_drawing_tells_that_it_has_no_face() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let drawing = json!({"type": "drawing", "name": "Sheets"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, drawing);
    frame(&mut rt);
    let session = BeginPickArgs {
        pick_id: "p".into(),
        ..BeginPickArgs::default()
    };
    let refusal = rt.pick_accepted_at(&session, [960, 400]).unwrap_err();
    assert!(refusal.contains("Drawing"), "{refusal}");
    assert!(refusal.contains("a Part or an Assembly"), "{refusal}");
}
