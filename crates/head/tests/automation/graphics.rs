// SPDX-License-Identifier: GPL-2.0-only
//! The result mesh of a client in the real window: draw it, read it, pick it, and remove it with
//! its client (#4389).
use super::{
    STARTUP_LIMIT, Window,
    pictures::{Area, Pictures},
};
use serde_json::{Value, json};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpStream,
    time::{Duration, Instant},
};

/// Half of the width and half of the height of the mesh in centimeters.
const HALF: [f64; 2] = [4., 3.];

/// A smaller mesh of a different client is behind the mesh, thus the pick has a choice.
fn show_other_client(window: &mut Window) {
    let plate = json!({"kind": "triangles", "coordinates": [-3, -2, -2, 3, -2, -2, 0, 2, -2]});
    let nodes = json!([{"id": "plate", "selectable": true, "primitives": [plate]}]);
    let legend = json!({"id": "s", "title": "Stress", "unit": "MPa", "min": 0, "max": 250,
        "mapperName": "stress", "showPeak": true, "peakValue": 250});
    let mapper = json!({"values": [0, 250], "colors": [0, 0, 1, 1, 1, 0, 0, 1]});
    let view = json!({"eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5});
    let calls = [
        (
            "clientGraphics.registerColorMapper",
            json!({"name": "stress", "mapper": mapper}),
        ),
        (
            "clientGraphics.set",
            json!({"clientId": "other", "nodes": nodes}),
        ),
        ("clientGraphics.setLegend", json!({"legend": legend})),
        ("view.setCamera", view),
    ];
    for (method, request) in calls {
        window.call(method, request).unwrap();
    }
}

fn mesh_of(client: &str) -> Value {
    let [x, y] = HALF;
    let corners = [-x, -y, 0., x, -y, 0., x, y, 0., -x, y, 0.];
    let mesh = json!({"kind": "triangles", "coordinates": corners, "indices": [0, 1, 2, 0, 2, 3],
        "scalars": [0, 80, 250, 120], "mapperName": "stress"});
    let nodes = json!([{"id": "mesh", "selectable": true, "primitives": [mesh]}]);
    json!({"clientId": client, "nodes": nodes})
}

fn clients(window: &mut Window) -> Vec<String> {
    let listed = window.call("clientGraphics.list", json!({})).unwrap();
    let groups = listed["groups"].as_array().unwrap().iter();
    groups
        .map(|one| one["clientId"].as_str().unwrap().to_owned())
        .collect()
}

#[test]
fn the_window_draws_and_picks_client_graphics() {
    let folder = tempfile::tempdir().unwrap();
    let mut window = Window::open();
    let part = json!({"type": "part", "name": "Study"});
    window.call("documents.create", part).unwrap();
    show_other_client(&mut window);
    let pictures = Pictures::new(&mut window, folder.path());
    let before = pictures.take(&mut window, "before.png");
    window.call("clientGraphics.set", mesh_of("fea")).unwrap();
    let listed = window.call("clientGraphics.list", json!({})).unwrap();
    let group = json!({"clientId": "fea", "lane": "persistent", "visible": true,
        "nodeCount": 1, "primitiveCount": 1});
    let groups = listed["groups"].as_array().unwrap();
    assert!(groups.contains(&group), "{listed}");
    let after = pictures.take(&mut window, "after.png");
    if let Some(target) = std::env::var_os("OBK_GRAPHICS_CAPTURE") {
        std::fs::copy(folder.path().join("after.png"), target).unwrap();
    }
    pick_the_mesh(&mut window, pictures.changed(&before, &after));
}

/// The view looks straight at the mesh, thus its rectangle in the picture gives each point.
fn pick_the_mesh(window: &mut Window, [left, top, right, bottom]: Area) {
    let pick = json!({"pickId": "probe", "accepts": ["clientGraphics"]});
    window.call("interaction.beginPick", pick).unwrap();
    let [x, y] = [left + (right - left) * 3 / 4, top + (bottom - top) / 4];
    let click = json!({"x": x, "y": y, "button": "left"});
    window.call("viewport.click", click).unwrap();
    let line = window.next_line();
    let event = &line["event"];
    let named = ["type", "pickId", "clientGraphicsId", "nodeId"].map(|name| event[name].as_str());
    let expected = ["viewport.picked", "probe", "fea", "mesh"].map(Some);
    assert_eq!(named, expected, "{line}");
    // The outline of the picture is exact to some pixels.
    let tolerance = 4. * 2. * HALF[0] / (right - left) as f64; // tol:display
    for (axis, wanted) in [HALF[0] / 2., HALF[1] / 2., 0.].into_iter().enumerate() {
        let picked = event["point"][axis].as_f64().unwrap();
        assert!((picked - wanted).abs() < tolerance, "axis {axis}: {line}");
    }
}

/// The graphics of a client that is gone would stay in the view of the person for all time.
#[test]
fn the_graphics_of_a_closed_client_leave_the_window() {
    let mut window = Window::open();
    let part = json!({"type": "part", "name": "Study"});
    window.call("documents.create", part).unwrap();
    show_other_client(&mut window);
    let address = window.lines.get_ref().peer_addr().unwrap();
    let mut second = BufReader::new(TcpStream::connect(address).unwrap());
    let request = json!({"id": 1, "method": "clientGraphics.set", "params": mesh_of("gone")});
    writeln!(second.get_mut(), "{request}").unwrap();
    second.read_line(&mut String::new()).unwrap();
    assert_eq!(clients(&mut window), ["gone", "other"]);
    drop(second);
    let limit = Instant::now() + STARTUP_LIMIT;
    while clients(&mut window) != ["other"] {
        assert!(Instant::now() < limit, "the graphics are still there");
        std::thread::sleep(Duration::from_millis(20));
    }
}
