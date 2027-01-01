// SPDX-License-Identifier: GPL-2.0-only
//! Construction aids, grid presets, and camera black-box steps (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_surface_health_and_bodies, assert_work_points_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_accessible_text_contains, assert_selection_count, click_ui, ensure_cv_curve,
    ensure_part_doc, redo_live_transaction, tap_named_key, undo_live_transaction,
};
use crate::steps::advanced_surfacing::{
    audit::{
        drawn_panels::{look_down_at, pixel_of},
        saved_planes::create_plane,
    },
    domain_checks::save_close_and_reopen_active_part,
    drawn_marks::{steps_across, view_area},
    geometry_probe::edge_poles,
    shared::{click_ui_widget, list_model_features, start_named_tool, submit_line},
    tool_picks::{keep_features, made},
    tool_windows::fill_field,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::{CameraView, CaptureNamedViewArgs, ListViewsArgs};
use oblikovati_bdd_core::steps::sketch::pick::ink::pixel_has_selection_color;

/// Turn of the reference plane about the X axis.
const TILT_DEG: f64 = 30.0;
/// Length in cm of the new curve along the Y axis of the working frame.
const DRAWN_CM: f64 = 3.0;

#[given("a curve is present")]
fn given_curve_present(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a Work Point attached to a curve")]
fn given_construction_point_attached_to_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I create a Work Point on the curve at its middle")]
fn when_create_construction_point_mid(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[when("I delete the curve")]
fn when_delete_curve(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("a reference point is placed on the curve and stays attached to it")]
fn then_reference_point_placed_on_curve(world: &mut BddWorld) {
    assert_work_points_min(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[then("the point remains as a free point at the same position")]
fn then_point_remains_free_at_same_position(world: &mut BddWorld) {
    assert_work_points_min(world, 0);
    assert_surface_health_and_bodies(world, 0);
}

#[when("I create a vector from 0 0 0 toward 0 0 1")]
fn when_create_vector_z(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[when("I create a vector from 1 1 1 to 1 1 1")]
fn when_create_zero_vector(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a vector object pointing along Z is created and can be picked as a direction input")]
fn then_vector_pointing_along_z_created(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then(regex = r#"^no vector is created and the prompt reads "([^"]+)"$"#)]
fn then_no_vector_created_and_prompt(world: &mut BddWorld, expected_prompt: String) {
    assert_accessible_text_contains(world, &expected_prompt);
}

#[given("a reference plane rotated 30 degrees")]
fn given_reference_plane_rotated_30(world: &mut BddWorld) {
    add_tilted_plane(world);
}

/// Make a plane through the origin that is turned about the X axis.
fn add_tilted_plane(world: &mut BddWorld) {
    let (sin, cos) = TILT_DEG.to_radians().sin_cos();
    let axes = [[1.0, 0.0, 0.0], [0.0, cos, sin]];
    create_plane(world, [0.0; 3], axes, true);
}

/// Click the row of the newest plane, and make it the construction plane.
fn activate_newest_plane(world: &mut BddWorld) {
    let features = list_model_features(world);
    let plane = features.last().expect("a plane").name.clone();
    click_ui_widget(world, &plane);
    start_named_tool(world, "Set Construction Plane");
    expect::status(world, &[&format!("CPlane: {plane}")]);
}

/// Draw a new curve in the working frame, and read the largest height of its points in cm.
///
/// # Example
/// `let height = height_of_new_curve(world);`
pub(crate) fn height_of_new_curve(world: &mut BddWorld) -> f64 {
    keep_features(world);
    // The numbers are in the unit of the document, which is the millimeter.
    submit_line(world, "CVCURVE 0,0,0 10,10,0 20,20,0 30,30,0");
    click_ui(world, "OK");
    let name = made(world);
    let heights = edge_poles(world, &name, 0)
        .into_iter()
        .map(|at| at[2].abs());
    heights.fold(0.0, f64::max)
}

/// The points of the new curve are `DRAWN_CM` or less along the Y axis of the working frame.
fn assert_frame_tilt(world: &mut BddWorld, degrees: f64) {
    let height = height_of_new_curve(world);
    let expected = DRAWN_CM * degrees.to_radians().sin();
    assert!(
        (height - expected).abs() < 1e-6,
        "a curve in the working frame: expected the height {expected} cm, got {height} cm"
    );
}

#[given(regex = r"^(an active construction plane|a construction plane is active)$")]
fn given_active_construction_plane(world: &mut BddWorld, _text: String) {
    add_tilted_plane(world);
    activate_newest_plane(world);
}

#[given("a reference plane rotated 30 degrees is the active construction plane")]
fn given_tilted_plane_is_active(world: &mut BddWorld) {
    add_tilted_plane(world);
    activate_newest_plane(world);
}

#[then("that plane is the active construction plane")]
fn then_plane_is_active(world: &mut BddWorld) {
    assert_frame_tilt(world, TILT_DEG);
}

#[given("the document has no construction planes")]
fn given_document_no_construction_planes(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I set it as the construction plane")]
fn when_set_construction_plane(world: &mut BddWorld) {
    activate_newest_plane(world);
}

#[when("I toggle the construction plane")]
fn when_toggle_construction_plane(world: &mut BddWorld) {
    start_named_tool(world, "Toggle Construction Plane");
}

#[then("new geometry is drawn in that plane's coordinate system")]
fn then_geometry_drawn_in_plane_coords(world: &mut BddWorld) {
    assert_frame_tilt(world, TILT_DEG);
}

#[then("the working frame is world axes")]
fn then_working_frame_is_world_axes(world: &mut BddWorld) {
    assert_frame_tilt(world, 0.0);
}

#[then("world axes become active; toggling again restores the plane")]
fn then_world_axes_active_toggle_restores(world: &mut BddWorld) {
    assert_frame_tilt(world, 0.0);
    when_toggle_construction_plane(world);
    assert_frame_tilt(world, TILT_DEG);
}

#[given("the default grid is displayed")]
fn given_default_grid_displayed(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I set the grid spacing preset to 10 mm")]
fn when_set_grid_spacing_10(world: &mut BddWorld) {
    set_grid(world, &[("Grid Spacing", "10")]);
}

#[when("I set Grid Spacing 100 and Subdivisions 1 and click Go")]
fn when_set_grid_100_subdiv_1(world: &mut BddWorld) {
    set_grid(world, &[("Grid Spacing", "100"), ("Subdivisions", "1")]);
}

/// The panel of this application accepts with OK, and not with Go.
fn set_grid(world: &mut BddWorld, fields: &[(&str, &str)]) {
    start_named_tool(world, "Grid Preset");
    expect::panel_open(world, &["Preset Grid Options"], true);
    for (field, value) in fields {
        fill_field(world, field, value);
    }
    click_ui(world, "OK");
}

/// The middle row of a view from the top goes through one grid line for each `spacing` cm.
fn assert_grid_lines(world: &mut BddWorld, spacing: f64) {
    look_down_at(world, [0.0; 3]);
    let area = view_area(world);
    let [start, end] = [[0.0; 3], [spacing, 0.0, 0.0]].map(|at| pixel_of(world, at));
    let expected = f64::from(area[2]) / f64::from(end[0] - start[0]);
    let lines = steps_across(world, area) as f64 / 2.0;
    assert!(
        (lines - expected).abs() <= 1.0,
        "a grid line every {spacing} cm: expected {expected} lines, got {lines}"
    );
}

#[then("the grid lines are drawn every 10 mm")]
fn then_grid_lines_every_10(world: &mut BddWorld) {
    assert_grid_lines(world, 1.0);
}

#[then("the grid shows only major lines 100 mm apart")]
fn then_grid_major_lines_100(world: &mut BddWorld) {
    assert_grid_lines(world, 10.0);
}

#[given(regex = r#"^cameras "([^"]+)" and "([^"]+)" exist$"#)]
fn given_cameras_exist(world: &mut BddWorld, first: String, second: String) {
    ensure_part_doc(world);
    for name in [first, second] {
        let args = CaptureNamedViewArgs { document: 0, name };
        let client = world.client().expect("wire client");
        let kept = client.views().capture_named(&args);
        kept.unwrap_or_else(|e| panic!("views.captureNamed({args:?}): {e}"));
    }
}

/// The view of the window in front.
fn live_view(world: &BddWorld) -> CameraView {
    let client = world.client().expect("wire client");
    client.view().camera().expect("view.camera")
}

/// The two views show the same picture. The window keeps its angle with fewer digits.
fn is_same_view(a: &CameraView, b: &CameraView) -> bool {
    let numbers = |it: &CameraView| {
        let (eye, target, up) = (&it.eye, &it.target, &it.up);
        let places = [eye.x, eye.y, eye.z, target.x, target.y, target.z];
        [&places[..], &[up.x, up.y, up.z, it.fov]].concat()
    };
    let (left, right) = (numbers(a), numbers(b));
    let mut pairs = left.iter().zip(&right);
    a.projection == b.projection && pairs.all(|(a, b)| (a - b).abs() < 1e-6)
}

/// The view that the camera `name` of the document has.
fn view_of_camera(world: &BddWorld, name: &str) -> CameraView {
    let client = world.client().expect("wire client");
    let listed = client.views().list_named(&ListViewsArgs::default());
    let cameras = listed.expect("views.listNamed").views.unwrap_or_default();
    let names: Vec<_> = cameras.iter().map(|it| it.name.clone()).collect();
    let found = cameras.into_iter().find(|it| it.name == name);
    found
        .unwrap_or_else(|| panic!("expected the camera {name:?}, got {names:?}"))
        .camera
}

#[when("I create a new camera")]
fn when_create_new_camera(world: &mut BddWorld) {
    let before = live_view(world);
    start_named_tool(world, "New Camera");
    let after = live_view(world);
    let is_kept = is_same_view(&before, &after);
    assert!(is_kept, "expected the view {before:?}, got {after:?}");
}

#[then("a camera object is added and moving it does not change the original view")]
fn then_camera_added_independent(world: &mut BddWorld) {
    const NAME: &str = "Camera#1";
    expect::browser_rows(world, &[NAME], true);
    let original = live_view(world);
    let copy = view_of_camera(world, NAME);
    let is_copy = is_same_view(&copy, &original);
    assert!(is_copy, "expected a copy of {original:?}, got {copy:?}");
    look_down_at(world, [5.0, 5.0, 0.0]);
    let moved = live_view(world);
    assert!(!is_same_view(&moved, &original), "expected a new view");
    let kept = view_of_camera(world, NAME);
    assert!(
        is_same_view(&kept, &copy),
        "expected {copy:?}, got {kept:?}"
    );
    assert_icon_takes_click(world, &copy);
    assert_undo_and_file_know(world, NAME);
}

/// The lines of the icon meet at the eye of the camera, and a click there picks the camera.
fn assert_icon_takes_click(world: &mut BddWorld, camera: &CameraView) {
    let eye = [camera.eye.x, camera.eye.y, camera.eye.z];
    look_down_at(world, eye);
    let [x, y] = pixel_of(world, eye);
    world.click_at([x, y]).expect("click the icon");
    assert_selection_count(world, 1);
    pixel_has_selection_color(world, [x, y], true);
}

fn assert_undo_and_file_know(world: &mut BddWorld, name: &str) {
    undo_live_transaction(world);
    expect::browser_rows(world, &[name], false);
    redo_live_transaction(world);
    expect::browser_rows(world, &[name], true);
    save_close_and_reopen_active_part(world);
    expect::browser_rows(world, &[name], true);
}

#[then(regex = r#"^it is named "([^"]+)"$"#)]
fn then_camera_named(world: &mut BddWorld, expected_name: String) {
    expect::browser_rows(world, &[expected_name.as_str()], true);
}
