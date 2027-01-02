// SPDX-License-Identifier: GPL-2.0-only
//! A client picks a face of a component of an assembly in the real window (#4378).
use super::{
    Window,
    pictures::{Area, Pictures},
};
use serde_json::{Value, json};

/// The place of the component, and the half of its width, in centimeters.
const PLACE: [f64; 3] = [6., -2., 1.];
const HALF: f64 = 2.;

fn make_block(window: &mut Window) -> Value {
    let part = json!({"type": "part", "name": "Block"});
    let part = window.call("documents.create", part).unwrap()["id"].take();
    let block = json!({"kind": "block", "min": [-HALF, -HALF, 0], "max": [HALF, HALF, 3]});
    let handle = window.call("brep.createPrimitive", block).unwrap()["handle"].take();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    window.call("features.add", base).unwrap();
    part
}

/// The rectangle of the top face in the picture of the window. A graphic on that face shows it,
/// because a change of the component also changes its row in the browser.
fn place_block(window: &mut Window, part: &Value) -> Area {
    let folder = tempfile::tempdir().unwrap();
    let assembly = json!({"type": "assembly", "name": "Pair"});
    window.call("documents.create", assembly).unwrap();
    let [x, y, z] = PLACE;
    let cells = [1., 0., 0., x, 0., 1., 0., y, 0., 0., 1., z, 0., 0., 0., 1.];
    let place = json!({"document": part, "name": "Block:1", "transform": cells});
    window.call("assembly.place", place).unwrap();
    let view = json!({"eye": [x, y, 40], "target": [x, y, 0], "up": [0, 1, 0], "fov": 0.5});
    window.call("view.setCamera", view).unwrap();
    let pictures = Pictures::new(window, folder.path());
    let plain = pictures.take(window, "plain.png");
    let corners = [[-HALF, -HALF], [HALF, -HALF], [HALF, HALF], [-HALF, HALF]];
    let corners = corners.map(|[across, up]| [x + across, y + up, z + 3.1]);
    let cover = json!({"kind": "triangles", "coordinates": corners.concat(),
        "indices": [0, 1, 2, 0, 2, 3]});
    show(window, &json!([{"id": "cover", "primitives": [cover]}]));
    let covered = pictures.take(window, "covered.png");
    show(window, &json!([]));
    pictures.changed(&plain, &covered)
}

fn show(window: &mut Window, nodes: &Value) {
    let group = json!({"clientId": "probe", "nodes": nodes});
    window.call("clientGraphics.set", group).unwrap();
}

#[test]
fn the_window_picks_a_face_of_a_component() {
    let mut window = Window::open();
    let part = make_block(&mut window);
    let [left, top, right, bottom] = place_block(&mut window, &part);
    let pick = json!({"pickId": "probe", "accepts": ["face"]});
    window.call("interaction.beginPick", pick).unwrap();
    let click = json!({"x": (left + right) / 2, "y": (top + bottom) / 2, "button": "left"});
    window.events.clear();
    window.call("viewport.click", click).unwrap();
    let event = window.next_event();
    assert_eq!(event["type"], "viewport.picked", "{event}");
    for (name, start) in [
        ("faceKey", "occurrence/1/face:"),
        ("bodyKey", "occurrence/1/body:"),
    ] {
        assert!(event[name].as_str().unwrap().starts_with(start), "{event}");
    }
    assert_eq!(event["normal"], json!([0., 0., 1.]), "{event}");
    let tolerance = 4. * 2. * HALF / (right - left) as f64; // tol:display
    for (axis, wanted) in [PLACE[0], PLACE[1], PLACE[2] + 3.].into_iter().enumerate() {
        let picked = event["point"][axis].as_f64().unwrap();
        assert!((picked - wanted).abs() < tolerance, "axis {axis}: {event}");
    }
}
