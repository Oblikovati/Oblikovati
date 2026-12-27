// SPDX-License-Identifier: GPL-2.0-only
//! The window commands that the live desktop refused before, in the live window (#4422).
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    CaptureWindowArgs, CreateDocumentArgs, CreateSketchArgs, METHOD_BREP_CREATE_PRIMITIVE,
    METHOD_DOCUMENTS_LIST, METHOD_FEATURES_ADD, METHOD_SKETCH_GET_FORMAT_MODES,
    METHOD_WORK_PLANES_CREATE,
};
use oblikovati_bdd::{BddWorld, find_widget_by_name};
use serde_json::{Value, json};
use std::{
    path::Path,
    time::{Duration, Instant},
};

const PATIENCE: Duration = Duration::from_secs(6);

#[test]
fn live_4422_document_windows_share_the_area_and_a_click_brings_one_to_the_front() {
    let mut world = BddWorld::new();
    world.launch_app(&[]).expect("launch the live window");
    let behind = part_with_block(&world, "Behind");
    let plane = json!({"kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "30 mm"});
    call(&world, METHOD_WORK_PLANES_CREATE, &plane);
    let front = part_with_block(&world, "Front");
    for arrangement in ["Vertical Tile", "Horizontal Tile"] {
        choose(&mut world, arrangement);
        wait_until(&world, "View of Behind", true);
        picture(&world, arrangement);
    }
    choose(&mut world, "Arrange");
    wait_until(&world, "View of Behind", false);
    picture(&world, "Arrange");
    assert_eq!(active(&world), front);
    click(&mut world, "Window Behind");
    wait_active(&world, behind);
    choose(&mut world, "Restore All");
    wait_until(&world, "Window Front", false);
    picture(&world, "Restore All");
    world.shutdown_app();
}

#[test]
fn live_4422_the_sketch_ribbon_opens_the_inference_scope_and_sets_center_points() {
    let mut world = BddWorld::new();
    world.launch_app(&[]).expect("launch the live window");
    create_part(&world, "Points");
    let plane = CreateSketchArgs {
        plane: "XY".into(),
        ..Default::default()
    };
    let client = world.client().expect("client");
    client.sketch().create(&plane).expect("sketch.create");
    let is_center =
        |world: &BddWorld| call(world, METHOD_SKETCH_GET_FORMAT_MODES, &json!({}))["modes"].clone();
    let before = is_center(&world);
    // The Model Browser has a row with the same name.
    click(&mut world, "Format");
    let pressed = world.click_widget_with_role("Center Point", "button");
    pressed.expect("the Center Point button of the ribbon");
    wait_for(&world, "the center point mode", |world| {
        is_center(world) != before
    });
    click(&mut world, "Constrain");
    click(&mut world, "More Constrain commands");
    click(&mut world, "Constraint Inference Scope");
    click(&mut world, "Lines of the current command");
    picture(&world, "Inference Scope");
    world.shutdown_app();
}

fn part_with_block(world: &BddWorld, name: &str) -> u64 {
    let id = create_part(world, name);
    let block = json!({"kind": "block", "min": [-2, -1, 0], "max": [2, 1, 1]});
    let handle = call(world, METHOD_BREP_CREATE_PRIMITIVE, &block)["handle"].clone();
    let base = json!({"kind": "nonParametricBaseFeature", "args": {"bodyHandle": handle}});
    call(world, METHOD_FEATURES_ADD, &base);
    id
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
    let app = world.app().expect("application");
    let reply = app.call_wire(method, &request);
    let reply = reply.unwrap_or_else(|cause| panic!("{method}: {cause}"));
    serde_json::from_slice(&reply).unwrap_or_default()
}

fn active(world: &BddWorld) -> u64 {
    let listed = call(world, METHOD_DOCUMENTS_LIST, &json!({}));
    let rows = listed["documents"].as_array().expect("documents");
    let front = rows.iter().find(|row| row["active"] == true);
    let id = front.and_then(|row| row["id"].as_u64());
    id.unwrap_or_else(|| panic!("expected an active document: {listed}"))
}

fn wait_active(world: &BddWorld, id: u64) {
    wait_for(world, "the clicked window in front", |world| {
        active(world) == id
    });
}

/// Choose a row of the menu that lists the document windows.
fn choose(world: &mut BddWorld, row: &str) {
    click(world, "Documents");
    click(world, row);
}

fn click(world: &mut BddWorld, name: &str) {
    wait_until(world, name, true);
    let clicked = world.click_widget(name);
    clicked.unwrap_or_else(|cause| panic!("click {name:?}: {cause}"));
    std::thread::sleep(Duration::from_millis(150));
}

fn wait_until(world: &BddWorld, name: &str, shown: bool) {
    wait_for(world, &format!("{name:?} shown: {shown}"), |world| {
        let nodes = world.query_widgets().unwrap_or_default();
        find_widget_by_name(&nodes, name).is_some() == shown
    });
}

fn wait_for(world: &BddWorld, what: &str, done: impl Fn(&BddWorld) -> bool) {
    let deadline = Instant::now() + PATIENCE;
    while !done(world) {
        assert!(
            Instant::now() < deadline,
            "expected {what}; {}",
            seen(world)
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn seen(world: &BddWorld) -> String {
    let nodes = world.query_widgets().unwrap_or_default().into_iter();
    let names: Vec<_> = nodes.map(|node| node.name).collect();
    format!("the window shows {names:?}")
}

/// Keep a picture of the window for a person to look at.
fn picture(world: &BddWorld, name: &str) {
    // The host renders the pictures of the windows behind the front one after the first frame.
    std::thread::sleep(Duration::from_millis(400));
    let file = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("{name}.png"));
    let args = CaptureWindowArgs {
        path: file.to_string_lossy().into_owned(),
    };
    let taken = world.client().expect("client").view().capture_window(&args);
    let taken = taken.unwrap_or_else(|cause| panic!("picture {name:?}: {cause}"));
    assert!(taken.width > 0 && taken.height > 0, "{name}: {taken:?}");
}
