// SPDX-License-Identifier: GPL-2.0-only
//! The menus of the sketch dimensions and the templates of a project, in the live window (#4439).
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    CreateDocumentArgs, CreateSketchArgs, METHOD_DOCUMENTS_CLOSE, METHOD_DOCUMENTS_SAVE_AS,
    METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_DIMENSIONS,
};
use oblikovati_bdd::{BddWorld, find_widget_by_name};
use serde_json::{Value, json};
use std::time::{Duration, Instant};

const PATIENCE: Duration = Duration::from_secs(4);

#[test]
fn live_4439_new_window_makes_a_part_from_a_template_of_the_project() {
    let folder = tempfile::tempdir().expect("folder");
    std::fs::create_dir(folder.path().join("templates")).expect("templates");
    let project = folder.path().join("shop.opj");
    let text = "schemaVersion: 1\nname: Shop\ntemplates: templates\n";
    std::fs::write(&project, text).expect("project");
    let mut world = BddWorld::new();
    world
        .launch_app(&[project])
        .expect("launch the live window");
    let id = create_part(&world, "Plate");
    call(
        &world,
        "parameters.add",
        &json!({"name": "width", "expression": "12 mm"}),
    );
    let file = folder.path().join("templates/Plate.opd");
    call(
        &world,
        METHOD_DOCUMENTS_SAVE_AS,
        &json!({"document": id, "newFullDocumentName": file}),
    );
    call(
        &world,
        METHOD_DOCUMENTS_CLOSE,
        &json!({"id": id, "force": true}),
    );
    click(&mut world, "New");
    click(&mut world, "Plate.opd");
    click(&mut world, "Create");
    wait_for(&world, "Start 2D Sketch");
    let parameters = call(&world, "parameters.list", &json!({}));
    assert!(parameters.to_string().contains("width"), "{parameters}");
    let documents = call(&world, "documents.list", &json!({}));
    assert_eq!(
        documents["documents"].as_array().map(Vec::len),
        Some(1),
        "{documents}"
    );
    world.shutdown_app();
}

#[test]
fn live_4439_right_button_chooses_what_the_dimension_tool_measures() {
    let mut world = BddWorld::new();
    world.launch_app(&[]).expect("launch the live window");
    create_sloped_line(&world);
    let on_line = place(&world, [0.56, 0.5]);
    click(&mut world, "Constrain");
    click(&mut world, "Dimension");
    world.click_at(on_line).expect("pick the line");
    wait_for(&world, "Measure");
    world
        .right_click_at(place(&world, [0.6, 0.8]))
        .expect("menu");
    click(&mut world, "Vertical");
    click(&mut world, "OK");
    // The line goes from (-4, -2) to (4, 2), thus only its height is 4 cm.
    let made = first_dimension(&world);
    assert_eq!(made["value"].as_f64().map(f64::round), Some(4.0), "{made}");
    world.shutdown_app();
}

/// The right mouse button on a 2D line opens its properties and its measured length.
#[test]
fn live_4430_the_menu_of_a_sketch_line_opens_properties_and_measure() {
    let mut world = BddWorld::new();
    world.launch_app(&[]).expect("launch the live window");
    create_sloped_line(&world);
    let on_line = place(&world, [0.56, 0.5]);
    world.right_click_at(on_line).expect("menu");
    click(&mut world, "Properties");
    wait_for(&world, "Geometry Properties");
    click(&mut world, "Cancel");
    world.right_click_at(on_line).expect("menu");
    click(&mut world, "Measure");
    // The line goes from (-4, -2) to (4, 2) centimeters.
    wait_for(&world, "Length 89.443 mm");
    world.shutdown_app();
}

/// AT-SPI, UI Automation, and macOS each have a different way to read the content of a field.
#[test]
fn live_4401_a_field_tells_its_value_and_not_only_its_name() {
    let mut world = BddWorld::new();
    world.launch_app(&[]).expect("launch the live window");
    create_part(&world, "Plate");
    let started = json!({"id": "Part.Extrude"});
    call(&world, "commands.execute", &started);
    wait_for(&world, "Distance");
    let nodes = world.query_widgets().expect("widgets");
    let value = |name: &str| {
        let node = nodes.iter().find(|node| node.name == name);
        node.unwrap_or_else(|| panic!("{name}: {nodes:?}"))
            .value
            .clone()
    };
    assert_eq!(value("Distance"), "10 mm");
    assert_eq!(value("Profiles").split(['/', ' ']).next(), Some("0"));
    world.shutdown_app();
}

fn first_dimension(world: &BddWorld) -> Value {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let found = call(world, METHOD_SKETCH_DIMENSIONS, &json!({"sketchIndex": 0}));
        if let Some(first) = found["dimensions"].get(0) {
            return first.clone();
        }
        assert!(Instant::now() < deadline, "expected one dimension: {found}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// A part with an open sketch of one line from (-4, -2) to (4, 2) centimeters.
fn create_sloped_line(world: &BddWorld) {
    create_part(world, "Slope");
    let plane = CreateSketchArgs {
        plane: "XY".into(),
        ..Default::default()
    };
    let client = world.client().expect("client");
    client.sketch().create(&plane).expect("sketch.create");
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[-4.0, -2.0], [4.0, 2.0]]});
    call(world, METHOD_SKETCH_ADD_ENTITY, &line);
}

fn create_part(world: &BddWorld, name: &str) -> u64 {
    let part = CreateDocumentArgs {
        type_: "part".into(),
        name: name.into(),
        ..Default::default()
    };
    let made = world.client().expect("client").documents().create(&part);
    made.expect("documents.create").id
}

fn call(world: &BddWorld, method: &str, request: &Value) -> Value {
    let request = serde_json::to_vec(request).expect("request");
    let reply = world
        .app()
        .expect("application")
        .call_wire(method, &request);
    let reply = reply.unwrap_or_else(|cause| panic!("{method}: {cause}"));
    serde_json::from_slice(&reply).unwrap_or_default()
}

fn click(world: &mut BddWorld, name: &str) {
    wait_for(world, name);
    world
        .click_widget(name)
        .unwrap_or_else(|cause| panic!("click {name:?}: {cause}"));
    std::thread::sleep(Duration::from_millis(150));
}

/// The position in the window of a place that is given as a part of the window size.
fn place(world: &BddWorld, [x, y]: [f64; 2]) -> [i16; 2] {
    let window = world.shell.os_window.clone().expect("window");
    let [left, top, width, height] = window.bounds.map(f64::from);
    [left + width * x, top + height * y].map(|value| value as i16)
}

fn wait_for(world: &BddWorld, name: &str) {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let nodes = world.query_widgets().unwrap_or_default();
        if find_widget_by_name(&nodes, name).is_some() {
            return;
        }
        if Instant::now() > deadline {
            let shown: Vec<_> = nodes.into_iter().map(|node| node.name).collect();
            panic!("expected the widget {name:?}; the window shows {shown:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
