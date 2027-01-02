// SPDX-License-Identifier: GPL-2.0-only
//! Start 2D Sketch in the live window (#4430): the ribbon starts the command, and the browser or
//! the view gives the plane.

use super::ops;
use crate::{
    a11y::A11yNode,
    steps::{
        drawing::{frame_probe::pictures_at, panel_fields},
        expect,
        shell::{
            browser_tree::tree,
            live_controls::{click, click_node, eventually, nodes},
            live_shell::open_pinned_in_live_window,
        },
        sketch::{
            assertions, model_checks,
            pick::{self, Target},
            view_colors,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::wire::{BodyRangeBoxArgs, SketchInfo};
use oblikovati_bdd_core::steps::camera_view::ScreenCamera;
use std::time::Duration;

const START: &str = "Start 2D Sketch";
pub(super) const FINISH: &str = "Finish Sketch";
const SETTLE_TIME: Duration = Duration::from_secs(5);
/// The number of color probes on each side of the picture.
const PROBES: usize = 24;
/// The number of probes that also finds thin lines.
const FINE_PROBES: usize = 200;
const PICTURE: &str = "new_sketch_picture";
/// The label of the plane for the sketch of a new part.
const STARTUP: &str = "New part sketch";
const CIRCULAR: &str = "Circular Pattern";
/// A place on the oblique line of `pattern-candidate.opd`, in centimeters.
const SEPARATE_LINE: [f64; 2] = [2.3, 0.3];
/// The share of the probes that the filled planes change at minimum.
const PLANES_SHARE: f64 = 0.1;

/// Press the ribbon button that starts the command.
///
/// # Example
/// `new_sketch_tool::start(world)`
pub(super) fn start(world: &mut BddWorld) {
    ops::open_ribbon_tool(world, "3D Model", START);
}

/// Start the command, then click the row of an origin plane in the browser.
///
/// # Example
/// `new_sketch_tool::start_on(world, "XZ Plane")`
pub(in crate::steps::sketch) fn start_on(world: &mut BddWorld, plane: &str) {
    show_origin(world);
    start(world);
    tree::choose(world, plane);
    is_in_edit(world, true);
}

/// Make the later steps read the sketch in edit, and not the first one of the document.
///
/// # Example
/// `new_sketch_tool::note_open_sketch(world)`
pub(in crate::steps::sketch) fn note_open_sketch(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list").sketches;
    let rows = listed.unwrap_or_default();
    let open = rows.iter().find(|row| row.editing);
    let open = open.unwrap_or_else(|| panic!("sketches: expected one in edit, got {rows:?}"));
    world.sketch.active_sketch_index = Some(open.index);
}

/// Click a plane in the browser, then start the command. The user gives no plane after it.
///
/// # Example
/// `new_sketch_tool::start_with_selected(world, "Work Plane1")`
pub(super) fn start_with_selected(world: &mut BddWorld, plane: &str) {
    tree::choose(world, plane);
    start(world);
    is_in_edit(world, true);
}

/// Open the Origin branch of the browser.
///
/// # Example
/// `new_sketch_tool::show_origin(world)`
pub(super) fn show_origin(world: &mut BddWorld) {
    tree::set_open(world, ["Origin", "YZ Plane"], true);
}

/// Start the command, then click a place of the model, in centimeters.
///
/// # Example
/// `new_sketch_tool::start_on_place(world, [0.5, 0.5, 1.0])`
pub(super) fn start_on_place(world: &mut BddWorld, place: [f64; 3]) {
    start(world);
    let pixel = model_pixel(world, place);
    world.click_at(pixel).expect("click the face");
    is_in_edit(world, true);
}

/// The pixel of a place of the model in the window.
///
/// # Example
/// `new_sketch_tool::model_pixel(world, [0.0, 0.0, 1.0])`
pub(super) fn model_pixel(world: &BddWorld, place: [f64; 3]) -> [i16; 2] {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.getCamera");
    let window = world.window_bounds().expect("bounds of the window");
    let screen = ScreenCamera::new(&camera, window).expect("a camera of the view");
    let pixel = screen.pixel(place);
    let pixel = pixel.unwrap_or_else(|| panic!("place {place:?}: expected it in the view"));
    [pixel[0].round() as i16, pixel[1].round() as i16]
}

/// The commands of a sketch are in the ribbon, or they are not there.
///
/// # Example
/// `new_sketch_tool::is_in_edit(world, true)`
pub(super) fn is_in_edit(world: &BddWorld, editing: bool) {
    match editing {
        true => expect::text_shown(world, &[FINISH]),
        false => expect::text_absent(world, &[FINISH]),
    }
}

/// Press Finish Sketch in the ribbon.
///
/// # Example
/// `new_sketch_tool::finish(world)`
pub(in crate::steps::sketch) fn finish(world: &mut BddWorld) {
    ops::open_ribbon_tool(world, "Sketch", FINISH);
    is_in_edit(world, false);
}

/// The sketch named `name` is in edit and has no geometry.
///
/// # Example
/// `new_sketch_tool::is_new(world, "Sketch2")`
pub(in crate::steps::sketch) fn is_new(world: &BddWorld, name: &str) {
    is_in_edit(world, true);
    expect::browser_rows(world, &[name], true);
    model_checks::edited_sketch_is(world, name);
    let lines = assertions::sketch_entities(world, ops::sketch_index_named(world, name));
    let lines = lines.iter().filter(|row| row.kind != "point").count();
    assert_eq!(lines, 0, "{name}: expected no curves");
    expect::dimensions_needed(world, 0);
}

/// The names of the sketches of the part.
///
/// # Example
/// `new_sketch_tool::names(world)`
pub(super) fn names(world: &BddWorld) -> Vec<String> {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let rows: Vec<SketchInfo> = listed.sketches.unwrap_or_default();
    rows.into_iter().map(|row| row.name).collect()
}

/// The part has these sketches and no other ones.
///
/// # Example
/// `new_sketch_tool::has_only(world, &["Sketch1"])`
pub(super) fn has_only(world: &BddWorld, wanted: &[&str]) {
    let settled = wait_for(SETTLE_TIME, || (names(world) == wanted).then_some(()));
    let found = names(world);
    assert!(
        settled.is_some(),
        "sketches: expected {wanted:?}, got {found:?}"
    );
    expect::browser_rows(world, wanted, true);
}

/// The view turns to the side of the view cube with this name.
///
/// # Example
/// `new_sketch_tool::faces(world, "top")`
pub(super) fn faces(world: &BddWorld, side: &str) {
    wait_until_view_is_still(world);
    expect::standard_view(world, side);
}

fn wait_until_view_is_still(world: &BddWorld) {
    let mut last = None;
    let still = wait_for(SETTLE_TIME, || {
        let client = world.client().ok()?;
        let camera = client.view().camera().ok()?;
        let now = [camera.eye.x, camera.eye.y, camera.eye.z];
        (last.replace(now) == Some(now)).then_some(())
    });
    still.expect("camera: expected a view that does not move");
}

/// Start the command and stop it with Escape. The filled planes come into the view and leave it.
///
/// # Example
/// `new_sketch_tool::start_and_escape(world)`
pub(super) fn start_and_escape(world: &mut BddWorld) {
    let empty = picture(world, PROBES);
    start(world);
    planes_are_shown(world, &empty, true);
    ops::tap_key(world, "Escape");
    planes_are_shown(world, &empty, false);
}

fn picture(world: &mut BddWorld, probes: usize) -> Vec<[u8; 3]> {
    let area = view_colors::middle(world);
    let mut pictures = pictures_at(world, &[area], probes);
    pictures.remove(0)
}

fn planes_are_shown(world: &mut BddWorld, empty: &[[u8; 3]], shown: bool) {
    let mut share = 0.0;
    let settled = wait_for(SETTLE_TIME, || {
        let now = picture(world, PROBES);
        let changed = now.iter().zip(empty).filter(|(a, b)| a != b).count();
        share = changed as f64 / empty.len() as f64;
        ((share >= PLANES_SHARE) == shown).then_some(())
    });
    assert!(
        settled.is_some(),
        "planes in the view: expected {shown}, got the changed part {share}"
    );
}

/// Change an option in the Part section of Application Options, and accept.
///
/// # Example
/// `new_sketch_tool::set_part_options(world, |world| ops::click_ui(world, "Look at sketch plane"))`
pub(super) fn set_part_options(world: &mut BddWorld, change: impl FnOnce(&mut BddWorld)) {
    ops::open_ribbon_tool(world, "Tools", "Application Options");
    expect::text_shown(world, &[STARTUP]);
    change(world);
    ops::click_ui(world, "OK");
    expect::panel_open(world, &["Application Options"], false);
}

/// Switch the view at right angles to a new sketch on or off.
///
/// # Example
/// `new_sketch_tool::look_at_plane(world, false)`
pub(super) fn look_at_plane(world: &mut BddWorld, on: bool) {
    const OPTION: &str = "Look at sketch plane";
    set_part_options(world, |world| {
        expect::widget_checked(world, &[OPTION], !on);
        ops::click_ui(world, OPTION);
        expect::widget_checked(world, &[OPTION], on);
    });
}

/// Select the plane of the sketch that a new part gets.
///
/// # Example
/// `new_sketch_tool::set_startup(world, "x-y")`
pub(super) fn set_startup(world: &mut BddWorld, plane: &str) {
    set_part_options(world, |world| {
        panel_fields::choose_option(world, STARTUP, plane);
        expect::field_value(world, STARTUP, plane);
    });
}

/// Open a copy of a fixture; no sketch is in edit.
///
/// # Example
/// `new_sketch_tool::open_part(world, "fixtures/cad/new-sketch/solid-10.opd")`
pub(super) fn open_part(world: &mut BddWorld, fixture: &str) {
    open_pinned_in_live_window(world, fixture);
    world.sketch.active_sketch_index = None;
    is_in_edit(world, false);
}

/// The middle of the front side of the first body, in centimeters.
///
/// # Example
/// `new_sketch_tool::front_of_body(world)`
pub(super) fn front_of_body(world: &BddWorld) -> [f64; 3] {
    let client = world.client().expect("wire client");
    let args = BodyRangeBoxArgs::default();
    let range = client.body().range_box(&args).expect("body.rangeBox");
    let [low, high] = [range.min, range.max].map(Option::unwrap_or_default);
    let middle = |axis: usize| (low[axis] + high[axis]) / 2.0;
    [middle(0), middle(1), high[2]]
}

/// Remember the picture of the view, for `picture_is_same`.
///
/// # Example
/// `new_sketch_tool::note_picture(world)`
pub(super) fn note_picture(world: &mut BddWorld) {
    let colors = serde_json::to_string(&picture(world, FINE_PROBES)).expect("colors as text");
    world.sketch.kv.insert(PICTURE.into(), colors);
}

/// The view is equal to the remembered picture, or it is different.
///
/// # Example
/// `new_sketch_tool::picture_is_same(world, false)`
pub(super) fn picture_is_same(world: &mut BddWorld, same: bool) {
    let stored = world.sketch.kv.get(PICTURE);
    let stored = stored.expect("view: expected an earlier picture").clone();
    let before: Vec<[u8; 3]> = serde_json::from_str(&stored).expect("colors");
    let settled = wait_for(SETTLE_TIME, || {
        ((picture(world, FINE_PROBES) == before) == same).then_some(())
    });
    assert!(
        settled.is_some(),
        "view: expected the earlier picture = {same}"
    );
}

/// Application Options shows this choice for the sketch of a new part.
///
/// # Example
/// `new_sketch_tool::startup_is(world, "No new sketch")`
pub(super) fn startup_is(world: &mut BddWorld, plane: &str) {
    set_part_options(world, |world| expect::field_value(world, STARTUP, plane));
}

/// The document, the sketches, and the view that a new part shows.
#[derive(serde::Serialize, serde::Deserialize)]
struct NewPart {
    name: Option<String>,
    sketches: Vec<String>,
    toward: [f64; 3],
}

/// Remember what the new part shows without an action of the user.
///
/// # Example
/// `new_sketch_tool::note_new_part(world, "x-y")`
pub(super) fn note_new_part(world: &mut BddWorld, plane: &str) {
    is_in_edit(world, true);
    wait_until_view_is_still(world);
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.getCamera");
    let (eye, target) = (&camera.eye, &camera.target);
    let part = NewPart {
        name: active_name(world),
        sketches: names(world),
        toward: [eye.x - target.x, eye.y - target.y, eye.z - target.z],
    };
    let part = serde_json::to_string(&part).expect("a part as text");
    world.sketch.kv.insert(format!("startup {plane}"), part);
}

/// The part that `plane` made has this name, one sketch, and a view along `axis` only.
///
/// # Example
/// `new_sketch_tool::made_part(world, "y-z", "Part5", 0)`
pub(super) fn made_part(world: &BddWorld, plane: &str, name: &str, axis: usize) {
    let part = world.sketch.kv.get(&format!("startup {plane}"));
    let part: NewPart = serde_json::from_str(part.expect("a noted part")).expect("a part");
    assert_eq!(part.name.as_deref(), Some(name), "the part of {plane}");
    assert_eq!(part.sketches, ["Sketch1"], "the sketches of {name}");
    let length = part.toward.iter().map(|it| it * it).sum::<f64>().sqrt();
    let along = part.toward[axis] / length;
    assert!(
        along > 0.999,
        "{name}: expected a view along axis {axis}, got {:?}",
        part.toward
    );
}

/// The height of a work plane on the Z axis, in centimeters.
///
/// # Example
/// `new_sketch_tool::work_plane_height(world, "Work Plane1")`
pub(super) fn work_plane_height(world: &BddWorld, name: &str) -> f64 {
    let client = world.client().expect("wire client");
    let listed = client.work_planes().list().expect("workPlanes.list");
    let planes = listed.planes.unwrap_or_default();
    let plane = planes.iter().find(|plane| plane.name == name);
    let plane = plane.unwrap_or_else(|| panic!("{name}: expected it in {planes:?}"));
    plane.origin.as_deref().unwrap_or_default()[2]
}

/// Copy the separate line three times on 120 degrees around the sketch origin.
///
/// # Example
/// `new_sketch_tool::create_circular_pattern(world)`
pub(super) fn create_circular_pattern(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    ops::invoke_tool(world, "Sketch.CircularPattern");
    expect::panel_open(world, &[CIRCULAR], true);
    pick::click(world, Target::At(SEPARATE_LINE));
    pick::click(world, Target::At([0.0; 2]));
    for (field, value) in [("Count", "3"), ("Angle", "120 deg")] {
        ops::click_ui(world, field);
        panel_fields::replace_text(world, field, value);
    }
    ops::click_ui(world, "OK");
    expect::panel_open(world, &[CIRCULAR], false);
}

/// Open the file of the scenario again with the Open window.
///
/// # Example
/// `new_sketch_tool::open_saved_copy(world)`
pub(super) fn open_saved_copy(world: &mut BddWorld) {
    let path = world.shell.active_document_path.clone();
    let path = path.expect("the file of the closed document");
    ops::press_ctrl(world, 'o');
    expect::panel_open(world, &["Open"], true);
    panel_fields::replace_text(world, "File name", &path.to_string_lossy());
    ops::tap_key(world, "Return");
    expect::panel_open(world, &["Open"], false);
    world.sketch.active_sketch_index = None;
}

/// Close the document `name` with the button on its tab.
///
/// # Example
/// `new_sketch_tool::close_tab(world, "Part1")`
pub(super) fn close_tab(world: &mut BddWorld, name: &str) {
    let is_close =
        |node: &&A11yNode| node.role == "button" && node.name.starts_with(&format!("Close {name}"));
    let button = eventually("the Close button of the document tab", || {
        let nodes = nodes(world);
        let found = nodes.iter().find(is_close).cloned();
        found.ok_or_else(|| format!("expected Close {name}"))
    });
    click_node(world, &button);
    let closed = wait_for(SETTLE_TIME, || {
        nodes(world).iter().find(is_close).is_none().then_some(())
    });
    assert!(closed.is_some(), "{name}: expected no tab after Close");
}

/// The name of the active document, without the ending of its file.
///
/// # Example
/// `new_sketch_tool::active_name(world)`
pub(super) fn active_name(world: &BddWorld) -> Option<String> {
    let client = world.client().expect("wire client");
    let listed = client.documents().list().expect("documents.list");
    let mut open = listed.documents.unwrap_or_default().into_iter();
    let active = open.find(|document| document.active)?;
    Some(active.name.trim_end_matches(".opd").to_owned())
}

/// Make a new metric part with the window that shows the templates.
///
/// # Example
/// `new_sketch_tool::create_metric_part(world)`
pub(super) fn create_metric_part(world: &mut BddWorld) {
    let before = active_name(world);
    click(world, "button", "New");
    click(world, "list item", "Metric");
    let tile = eventually("the template of a metric part", || {
        let nodes = nodes(world);
        let is_part = |node: &&A11yNode| node.name == "Standard metric part";
        let tile = nodes.iter().find(is_part);
        tile.cloned().ok_or_else(|| "expected its tile".to_owned())
    });
    click_node(world, &tile);
    click(world, "button", "Create");
    let created = wait_for(SETTLE_TIME, || (active_name(world) != before).then_some(()));
    created.expect("documents: expected a new active part");
}
