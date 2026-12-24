// SPDX-License-Identifier: GPL-2.0-only
//! A user makes a drawing of a part with real clicks: a base view, a projected view, a section,
//! a dimension, and a table; then the tab of the drawing moves into its own window (#4399, #4395).
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_SAVE_AS, METHOD_DRAWING_DIMENSIONS_LIST,
    METHOD_DRAWING_VIEWS_LIST, METHOD_FEATURES_ADD, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
    METHOD_SKETCH_RECTANGLE,
};
use oblikovati_bdd::{A11yNode, BddWorld, pump_until};
use serde_json::{Value, json};
use std::{path::Path, time::Duration};
use tempfile::TempDir;

const POLL: Duration = Duration::from_millis(50);
const FRAMES: usize = 60;
const CANVAS: &str = "Drawing Sheet Canvas";

#[test]
fn a_user_makes_a_drawing_with_clicks_on_the_sheet() {
    let dir = TempDir::new().expect("a directory for the part");
    let mut world = BddWorld::new();
    world.launch_app(&[]).expect("launch the application");
    save_block_with_hole(&world, &dir.path().join("block.opd"));
    call(
        &world,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "drawing", "name": "Sheets"}),
    );
    wait_for(&world, CANVAS);

    run_view_command(&mut world, "Base", &[[120.0, 160.0]]);
    assert_views(&world, 1);
    run_view_command(&mut world, "Projected", &[[120.0, 160.0], [260.0, 162.0]]);
    assert_views(&world, 2);
    let section = [
        [120.0, 160.0],
        [120.0, 120.0],
        [120.0, 200.0],
        [330.0, 150.0],
    ];
    run_view_command(&mut world, "Section", &section);
    assert_views(&world, 3);
    dimension_the_lower_edge(&mut world);
    edit_a_table(&mut world);
    move_the_drawing_to_its_own_window(&mut world);
    world.shutdown_app();
}

fn call(world: &BddWorld, method: &str, args: Value) -> Value {
    let app = world.app().expect("a running application");
    let reply = app.call_wire(method, args.to_string().as_bytes());
    let reply = reply.unwrap_or_else(|cause| panic!("{method} {args}: {cause}"));
    serde_json::from_slice(&reply).expect("a JSON reply")
}

/// A block of 80 x 60 x 40 mm with a hole of 24 mm from the front to the back.
fn save_block_with_hole(world: &BddWorld, path: &Path) {
    call(
        world,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Block"}),
    );
    let sketch = call(world, METHOD_SKETCH_CREATE, json!({"plane": "xz"}));
    let sketch = &sketch["sketchIndex"];
    let size = json!({"sketchIndex": sketch, "width": "80 mm", "height": "60 mm"});
    call(world, METHOD_SKETCH_RECTANGLE, size);
    let block = json!({"sketchIndex": sketch, "distance": "40 mm"});
    call(
        world,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": block}),
    );
    let round = call(world, METHOD_SKETCH_CREATE, json!({"plane": "xz"}));
    let round = &round["sketchIndex"];
    let circle =
        json!({"sketchIndex": round, "kind": "circle", "points": [[4.0, 3.0]], "radius": "12 mm"});
    call(world, METHOD_SKETCH_ADD_ENTITY, circle);
    let hole = json!({"sketchIndex": round, "distance": "40 mm", "operation": "cut"});
    call(
        world,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": hole}),
    );
    let name = path.to_string_lossy();
    call(
        world,
        METHOD_DOCUMENTS_SAVE_AS,
        json!({"newFullDocumentName": name}),
    );
}

fn run_view_command(world: &mut BddWorld, command: &str, clicks: &[[f64; 2]]) {
    wait_for(world, command);
    world
        .click_widget(command)
        .expect("the command is in the ribbon");
    wait_for(world, "OK");
    for click in clicks {
        click_sheet(world, *click);
    }
    world
        .click_widget("OK")
        .expect("the panel has an OK button");
    let closed = || Ok(world.find_widget("OK").is_err());
    pump_until("the panel is closed", FRAMES, POLL, |_| Ok(()), closed)
        .unwrap_or_else(|cause| panic!("{command}: {cause}"));
}

fn click_sheet(world: &mut BddWorld, at: [f64; 2]) {
    let pixel = sheet_pixel(world, at);
    world.click_at(pixel).expect("a click on the sheet");
    // Two clicks at a short distance in time are a double-click.
    std::thread::sleep(Duration::from_millis(600));
}

fn double_click_sheet(world: &mut BddWorld, at: [f64; 2]) {
    let pixel = sheet_pixel(world, at);
    world.click_at(pixel).expect("the first click on the sheet");
    world
        .click_at(pixel)
        .expect("the second click on the sheet");
}

fn sheet_pixel(world: &BddWorld, at: [f64; 2]) -> [i16; 2] {
    let [left, top, width, height] = wait_for(world, CANVAS)
        .bounds
        .expect("the canvas has bounds");
    let x = f64::from(left) + f64::from(width) * at[0] / 420.0;
    let y = f64::from(top) + f64::from(height) * (1.0 - at[1] / 297.0);
    [x, y].map(|value| value.round() as i16)
}

fn wait_for(world: &BddWorld, name: &str) -> A11yNode {
    let shown = || Ok(world.find_widget(name).is_ok());
    pump_until(name, FRAMES, POLL, |_| Ok(()), shown)
        .unwrap_or_else(|cause| panic!("{name}: {cause}"));
    world
        .find_widget(name)
        .expect("the widget is in the window")
}

fn assert_views(world: &BddWorld, count: usize) {
    let listed = call(world, METHOD_DRAWING_VIEWS_LIST, json!({}));
    let views = listed["views"].as_array().map_or(&[][..], Vec::as_slice);
    assert_eq!(views.len(), count, "{listed}");
    let last = &views[count - 1];
    assert!(last["visibleCount"].as_i64().unwrap() > 3, "{last}");
}

/// The front view has its lower edge 30 mm below its centre.
fn dimension_the_lower_edge(world: &mut BddWorld) {
    world.click_widget("Annotate").expect("the Annotate tab");
    wait_for(world, "Dimension");
    world
        .click_widget("Dimension")
        .expect("the Dimension command");
    click_sheet(world, [105.0, 130.0]);
    click_sheet(world, [120.0, 112.0]);
    let listed = call(world, METHOD_DRAWING_DIMENSIONS_LIST, json!({}));
    assert_eq!(listed["dimensions"][0]["valueMm"], 80.0, "{listed}");
    wait_for(world, "Edit Dimension");
    world
        .click_widget("OK")
        .expect("the panel has an OK button");
}

fn edit_a_table(world: &mut BddWorld) {
    wait_for(world, "General Table");
    world
        .click_widget("General Table")
        .expect("the Table command");
    wait_for(world, "OK");
    click_sheet(world, [220.0, 280.0]);
    // The second pair of clicks is a double-click on the table.
    double_click_sheet(world, [230.0, 262.0]);
    wait_for(world, "Edit Table TABLE");
    wait_for(world, "Heading 1");
    std::thread::sleep(Duration::from_secs(2));
    world
        .click_widget("Cancel")
        .expect("the panel has a Cancel button");
}

fn move_the_drawing_to_its_own_window(world: &mut BddWorld) {
    let app = world.app().expect("a running application");
    let before = app.wait_for_os_window(FRAMES).expect("the main window");
    let tab = wait_for(world, "Sheets")
        .bounds
        .expect("the tab has bounds");
    let start = [tab[0] + 20, tab[1] + tab[3] / 2];
    let [left, top, width, height] = before.bounds;
    let middle = [left + width / 2, top + height / 2];
    world.drag_between(start, middle, 20).expect("drag the tab");
    // The harness reads the widgets of the main window only.
    let moved = || Ok(world.find_widget(CANVAS).is_err());
    pump_until(
        "the main window without the sheet",
        FRAMES,
        POLL,
        |_| Ok(()),
        moved,
    )
    .unwrap_or_else(|cause| panic!("the drawing stays docked: {cause}"));
}
