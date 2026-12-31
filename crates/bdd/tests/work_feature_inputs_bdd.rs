// SPDX-License-Identifier: GPL-2.0-only
//! Work features in the live window: the items of a coordinate system as inputs, and the points
//! and the axis that follow a face, with the preview of each (#4432).
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    json::JsonValue,
    types::ISO_TOP_RIGHT_VIEW_ORIENTATION,
    wire::{
        AddFeatureArgs, CreateSketchArgs, ExecuteCommandArgs, SetOrientationArgs,
        SketchRectangleArgs, WorkAxisInfo, WorkPlaneInfo, WorkPointInfo, featureargs,
    },
};
use oblikovati_bdd::{
    A11yNode, BddWorld,
    steps::{
        camera_view::{ScreenCamera, Space},
        drawing::frame_probe::colors_at,
        expect,
        part::{panel, shared_fixtures::new_part},
    },
};
use std::time::{Duration, Instant};

mod work_feature_view;

const PATIENCE: Duration = Duration::from_secs(8);
const NEAR: f64 = 1.0e-6; // tol:metric
/// The coordinate system is above the box, thus no face and no panel hides its items.
const FRAME: Space = [0.0, 0.0, 7.0];

#[test]
fn live_items_of_a_coordinate_system_are_inputs() {
    let mut world = live_box();
    let system = add_system(&world);
    fit_view(&world);
    unfold_system(&mut world);
    open(
        &mut world,
        "WorkPlane.Offset",
        "Work Plane: Offset from Plane",
    );
    panel::press(&mut world, "Base Plane / Face", "button");
    let middle = [FRAME[0], FRAME[1], FRAME[2] + 1.0];
    // The Z axis of the system goes through the center of the plane, thus look beside it.
    preview_changes(&mut world, [0.8, 0.5, middle[2]], |world| {
        click(world, "XY Plane (UCS1)");
        expect::field_value(world, "Base Plane / Face", "1/1");
    });
    accept(&mut world, "Work Plane: Offset from Plane");
    let plane = newest_plane(&world, "Work Plane");
    assert_near(plane.origin.as_deref(), middle);
    axis_from_the_view(&mut world);
    point_at_the_center(&mut world);
    sketch_on_the_system(&mut world, system);
    world.shutdown_app();
}

/// Click the X axis of the system and a corner of the box in the view.
fn axis_from_the_view(world: &mut BddWorld) {
    open(world, "WorkAxis.FromGeometry", "Work Axis from Geometry");
    panel::press(world, "Axis", "button");
    click_space(world, [1.6, FRAME[1], FRAME[2]]);
    expect::field_value(world, "Axis", "1/1");
    panel::press(world, "Points", "button");
    let corner = [4.0, 0.0, 4.0];
    click_space(world, corner);
    expect::field_value(world, "Points", "1/2");
    accept(world, "Work Axis from Geometry");
    let axis = newest_axis(world);
    assert_near(axis.direction.as_deref(), [1.0, 0.0, 0.0]);
    assert_near(axis.origin.as_deref(), corner);
}

fn point_at_the_center(world: &mut BddWorld) {
    open(world, "WorkPoint.AtReference", "Work Point at Reference");
    panel::press(world, "Point or Vertex", "button");
    click_space(world, FRAME);
    expect::field_value(world, "Point or Vertex", "1/1");
    accept(world, "Work Point at Reference");
    assert_near(newest_point(world).position.as_deref(), FRAME);
}

fn sketch_on_the_system(world: &mut BddWorld, system: u64) {
    execute(world, "Sketch.Create2D");
    click(world, "XZ Plane (UCS1)");
    wait_for(world, "Finish Sketch");
    let client = world.client().expect("client");
    let sketches = client.sketch().list().expect("sketch.list");
    assert_eq!(sketches.sketches.unwrap_or_default().len(), 2);
    let planes = own_planes(world);
    let names: Vec<_> = planes.iter().map(|plane| plane.name.as_str()).collect();
    assert!(
        names.contains(&"UCS1: XZ Plane"),
        "system {system}: {names:?}"
    );
    expect::browser_rows(world, &["UCS1: XZ Plane"], false);
}

#[test]
fn live_points_and_an_axis_follow_a_face() {
    let mut world = live_box();
    fit_view(&world);
    centroid_of_the_top(&mut world);
    meeting_of_an_edge_and_a_face(&mut world);
    normal_of_the_top(&mut world);
    world.shutdown_app();
}

/// The box goes from the origin to 4 cm on each axis.
const TOP: Space = [2.0, 2.0, 4.0];

fn centroid_of_the_top(world: &mut BddWorld) {
    open(world, "WorkPoint.AtReference", "Work Point at Reference");
    panel::press(world, "Face", "button");
    preview_changes(world, TOP, |world| {
        click_space(world, [1.2, 2.6, 4.0]);
        expect::field_value(world, "Face", "1/1");
    });
    accept(world, "Work Point at Reference");
    assert_near(newest_point(world).position.as_deref(), TOP);
}

fn meeting_of_an_edge_and_a_face(world: &mut BddWorld) {
    open(
        world,
        "WorkPoint.Intersection",
        "Work Point at Intersection",
    );
    panel::press(world, "Edges", "button");
    click_space(world, [4.0, 4.0, 2.0]);
    expect::field_value(world, "Edges", "1/2");
    panel::press(world, "Face", "button");
    let corner = [4.0, 4.0, 4.0];
    preview_changes(world, corner, |world| {
        click_space(world, [1.2, 2.6, 4.0]);
        expect::field_value(world, "Face", "1/1");
    });
    accept(world, "Work Point at Intersection");
    assert_near(newest_point(world).position.as_deref(), corner);
}

fn normal_of_the_top(world: &mut BddWorld) {
    open(world, "WorkAxis.FromGeometry", "Work Axis from Geometry");
    panel::press(world, "Points", "button");
    click_space(world, TOP);
    expect::field_value(world, "Points", "1/2");
    panel::press(world, "Face", "button");
    let above = [TOP[0], TOP[1], 5.0];
    preview_changes(world, above, |world| {
        click_space(world, [1.2, 2.6, 4.0]);
        expect::field_value(world, "Face", "1/1");
    });
    accept(world, "Work Axis from Geometry");
    let axis = newest_axis(world);
    assert_near(axis.direction.as_deref(), [0.0, 0.0, 1.0]);
}

/// A box of 4 cm with a corner at the origin.
fn live_box() -> BddWorld {
    let mut world = BddWorld::new();
    new_part(&mut world);
    let client = world.client().expect("client");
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
    world
}

fn add_system(world: &BddWorld) -> u64 {
    let args = serde_json::json!({ "origin": FRAME });
    let request = AddFeatureArgs {
        kind: "ucs".into(),
        args: JsonValue::parse(&args.to_string()).expect("args"),
    };
    let client = world.client().expect("client");
    let reply = client.features().add(&request).expect("features.add(ucs)");
    let reply = serde_json::to_value(&reply).expect("reply");
    let id = reply["id"].as_u64().or(reply["feature"]["id"].as_u64());
    id.expect("the identity of the system")
}

fn fit_view(world: &BddWorld) {
    let view = SetOrientationArgs {
        document: 0,
        orientation: ISO_TOP_RIGHT_VIEW_ORIENTATION,
        fit: true,
    };
    let client = world.client().expect("client");
    client.view().set_orientation(&view).expect("orientation");
}

fn execute(world: &BddWorld, id: &str) {
    let client = world.client().expect("client");
    let reply = client
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() });
    assert!(reply.expect("commands.execute").ok, "command {id}");
}

/// Start the command, and move its panel away from the model.
fn open(world: &mut BddWorld, command: &str, title: &str) {
    execute(world, command);
    wait_for(world, title);
    let window = world.shell.os_window.clone().expect("window").bounds;
    let goal = [window[0] + window[2] - 410, window[1] + window[3] - 560];
    let is_there = |[left, ..]: [i16; 4]| (left - (goal[0] - 80)).abs() < 40;
    for _ in 0..4 {
        let [x, y, ..] = dialog(world, title);
        world
            .drag_between([x + 80, y + 11], goal, 8)
            .expect("drag the panel");
        std::thread::sleep(Duration::from_millis(300));
        if is_there(dialog(world, title)) {
            return;
        }
    }
    panic!("panel {title:?}: expected it near {goal:?}");
}

fn dialog(world: &BddWorld, title: &str) -> [i16; 4] {
    let nodes = world.query_widgets().expect("widgets");
    let mut nodes = nodes.iter();
    let panel = nodes.find(|node| node.role == "dialog" && node.name == title);
    let bounds = panel.and_then(|node| node.bounds);
    bounds.unwrap_or_else(|| panic!("panel {title:?}: expected it on the screen"))
}

fn accept(world: &mut BddWorld, title: &str) {
    panel::press(world, "OK", "button");
    let deadline = Instant::now() + PATIENCE;
    loop {
        let nodes = world.query_widgets().expect("widgets");
        let is_open = nodes.iter().any(|node| node.name == title);
        if !is_open {
            return;
        }
        let is_late = Instant::now() > deadline;
        assert!(!is_late, "OK left {title:?} open: {:?}", texts(&nodes));
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn texts(nodes: &[A11yNode]) -> Vec<String> {
    let text = |node: &A11yNode| format!("{}={}", node.name, node.value);
    nodes.iter().map(text).collect()
}

fn pixel(world: &BddWorld, place: Space) -> [i16; 2] {
    let client = world.client().expect("client");
    let camera = client.view().camera().expect("view.camera");
    let window = world.shell.os_window.as_ref().expect("window");
    let camera = ScreenCamera::new(&camera, window.bounds).expect("camera");
    let at = camera.pixel(place).expect("a place in the view");
    at.map(|value| value.round() as i16)
}

fn click_space(world: &mut BddWorld, place: Space) {
    let at = pixel(world, place);
    world.click_at(at).expect("click in the view");
}

/// The view at `place` gets other colors when `select` completes the inputs: that is the preview.
fn preview_changes(world: &mut BddWorld, place: Space, select: impl Fn(&mut BddWorld)) {
    let [x, y] = pixel(world, place);
    let area = [x - 6, y - 6, 12, 12];
    let before = colors_at(world, area);
    select(world);
    let deadline = Instant::now() + PATIENCE;
    while colors_at(world, area) == before {
        let is_late = Instant::now() > deadline;
        assert!(
            !is_late,
            "{place:?} at {area:?}: expected a preview, got {before:?}"
        );
    }
}

/// The arrow of the row of the system is at its left border.
fn unfold_system(world: &mut BddWorld) {
    let [left, top, _, height] = row(world, "UCS1");
    let arrow = [left + 8, top + height / 2];
    world.click_at(arrow).expect("click the arrow");
    wait_for(world, "XY Plane (UCS1)");
}

/// The place of the browser row `name`.
fn row(world: &BddWorld, name: &str) -> [i16; 4] {
    wait_for(world, name);
    let nodes = world.query_widgets().expect("widgets");
    let mut rows = nodes.iter().filter(|node| node.role == "tree item");
    let row = rows.find(|node| node.name == name);
    let bounds = row.and_then(|node| node.bounds);
    bounds.unwrap_or_else(|| panic!("browser row {name:?}: expected it on the screen"))
}

fn click(world: &mut BddWorld, name: &str) {
    wait_for(world, name);
    let clicked = world.click_widget(name);
    clicked.unwrap_or_else(|cause| panic!("click {name:?}: {cause}"));
}

fn wait_for(world: &BddWorld, name: &str) {
    let deadline = Instant::now() + PATIENCE;
    loop {
        let nodes = world.query_widgets().unwrap_or_default();
        if nodes.iter().any(|node| node.name == name) {
            return;
        }
        if Instant::now() > deadline {
            let shown: Vec<_> = nodes.into_iter().map(|node| node.name).collect();
            panic!("expected {name:?}; the window shows {shown:?}");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn own_planes(world: &BddWorld) -> Vec<WorkPlaneInfo> {
    let client = world.client().expect("client");
    let planes = client.work_planes().list().expect("workPlanes.list");
    let planes = planes.planes.unwrap_or_default().into_iter();
    planes.filter(|plane| !plane.is_origin).collect()
}

fn newest_plane(world: &BddWorld, name: &str) -> WorkPlaneInfo {
    let mut planes = own_planes(world).into_iter();
    let plane = planes.rfind(|plane| plane.name.starts_with(name));
    plane.expect("a work plane")
}

fn newest_axis(world: &BddWorld) -> WorkAxisInfo {
    let client = world.client().expect("client");
    let axes = client.work_axes().list().expect("workAxes.list");
    let mut axes = axes.axes.unwrap_or_default().into_iter();
    let axis = axes.rfind(|axis| axis.name.starts_with("Work Axis"));
    axis.expect("a work axis")
}

fn newest_point(world: &BddWorld) -> WorkPointInfo {
    let client = world.client().expect("client");
    let points = client.work_points().list().expect("workPoints.list");
    let points = points.points.unwrap_or_default();
    points.into_iter().next_back().expect("a work point")
}

fn assert_near(got: Option<&[f64]>, wanted: Space) {
    let got = got.expect("geometry of a healthy work feature");
    let mut pairs = got.iter().zip(wanted);
    let is_near = pairs.all(|(got, wanted)| (got - wanted).abs() < NEAR);
    assert!(is_near, "expected {wanted:?}, got {got:?}");
}
