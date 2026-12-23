// SPDX-License-Identifier: GPL-2.0-only
//! The toolbar of the selected items, and Start 2D Sketch on a face, in the live window (#4439).
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    types::ISO_TOP_RIGHT_VIEW_ORIENTATION,
    wire::{
        CreateDocumentArgs, CreateSketchArgs, SetOrientationArgs, SketchRectangleArgs, featureargs,
    },
};
use oblikovati_bdd::{BddWorld, find_widget_by_name};
use std::time::{Duration, Instant};

/// A point on the right face of the box after Zoom All, as a part of the window size.
const ON_THE_MODEL: [f64; 2] = [0.57, 0.61];
const PATIENCE: Duration = Duration::from_secs(4);

#[test]
fn live_selected_items_have_a_toolbar_and_a_face_takes_a_sketch() {
    let mut world = live_box();
    click(&mut world, "Extrusion1");
    wait_for(&world, "Edit Feature");
    click(&mut world, "Edit Feature");
    wait_for(&world, "Cancel");
    click(&mut world, "Cancel");
    click_on_the_model(&mut world);
    wait_for(&world, "Zoom Selected");
    click(&mut world, "Start 2D Sketch");
    click_on_the_model(&mut world);
    wait_for(&world, "Finish Sketch");
    let sketches = world
        .client()
        .unwrap()
        .sketch()
        .list()
        .expect("sketch.list");
    let sketches = sketches.sketches.unwrap_or_default();
    assert_eq!(sketches.len(), 2, "{sketches:?}");
    world.shutdown_app();
}

fn live_box() -> BddWorld {
    let mut world = BddWorld::new();
    world.launch_app(&[]).expect("launch the live window");
    let client = world.client().expect("client");
    let part = CreateDocumentArgs {
        type_: "part".into(),
        name: "Toolbar".into(),
        ..Default::default()
    };
    client.documents().create(&part).expect("documents.create");
    let plane = CreateSketchArgs {
        plane: "XY".into(),
        ..Default::default()
    };
    let sketch = client.sketch().create(&plane).expect("sketch.create");
    let rectangle = SketchRectangleArgs {
        sketch_index: sketch.sketch_index,
        width: "40 mm".into(),
        height: "40 mm".into(),
    };
    client.sketch().rectangle(&rectangle).expect("rectangle");
    let extrude = featureargs::Extrude {
        sketch_index: sketch.sketch_index,
        distance: "40 mm".into(),
        operation: "new".into(),
        ..Default::default()
    };
    client.features().add_feature(&extrude).expect("extrude");
    let view = SetOrientationArgs {
        document: 0,
        orientation: ISO_TOP_RIGHT_VIEW_ORIENTATION,
        fit: true,
    };
    client.view().set_orientation(&view).expect("orientation");
    world
}

fn click(world: &mut BddWorld, name: &str) {
    wait_for(world, name);
    world
        .click_widget(name)
        .unwrap_or_else(|cause| panic!("click {name:?}: {cause}"));
    std::thread::sleep(Duration::from_millis(150));
}

fn click_on_the_model(world: &mut BddWorld) {
    let window = world.shell.os_window.clone().expect("window");
    let [left, top, width, height] = window.bounds.map(f64::from);
    let [x, y] = ON_THE_MODEL;
    let at = [left + width * x, top + height * y].map(|value| value as i16);
    world.click_at(at).expect("click on the model");
    std::thread::sleep(Duration::from_millis(150));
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
