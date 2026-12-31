// SPDX-License-Identifier: GPL-2.0-only
//! Clipping planes, mirrored views, non-proportional views and true scale (#4304).

use crate::steps::advanced_surfacing::{
    audit::{
        collections::add_flat_patch,
        drawn_panels::{assert_drawn, look_down_at, pixel_of},
        notes::{recall, remember},
    },
    domain_checks::create_keypoint_line,
    drawn_marks::{assert_marks, height_of_line, remember_places, view_area},
    geometry_probe::Point3,
    shared::{click_ui_widget, create_cv_curve, send_key, start_named_tool, submit_line},
    tool_windows::fill_field,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{ORTHOGRAPHIC_PROJECTION, Point},
    wire::SetCameraArgs,
};

const CLIPPING: &str = "Adjust Clipping Plane";
/// Pixels of one drag of the near plane, and the number of drags from its usual place to the eye.
const PLANE_DRAG: i16 = 300;
const PLANE_DRAGS: usize = 5;
const DISTANT: &str = "DistantSrf";
/// A place in cm on the half model, its mirror image across XZ, and the camera target between them.
const HALF: Point3 = [5.0, 5.0, 0.0];
const MIRRORED: Point3 = [5.0, -5.0, 0.0];
const BETWEEN: Point3 = [5.0, 0.0, 0.0];
const SET_SCALE: &str = "Set Non Proportional View";
const TOGGLE_SCALE: &str = "Toggle Non Proportional View";
const SECTION_HEIGHT: &str = "section-height";
const CALIBRATE: &str = "Calibrate 1:1";
const TRUE_SCALE: &str = "Toggle 1:1";
/// Length in mm that the user measures for the line of 100 mm in the calibration window.
const MEASURED_MM: f64 = 80.0;

/// The distances of the near and the far plane in mm.
fn type_planes(world: &mut BddWorld, distances: &str) {
    start_named_tool(world, CLIPPING);
    submit_line(world, distances);
}

/// The camera is 40 cm above the surface, and the view ends 30 cm below the camera.
#[given("a large scene where distant objects are clipped")]
fn given_large_scene_clipped(world: &mut BddWorld) {
    add_flat_patch(world, DISTANT, [0.0, 10.0], [0.0, 10.0]);
    type_planes(world, "1 300");
    assert_drawn(world, DISTANT, false);
}

#[when("I increase the far clipping distance")]
fn when_increase_far_clip(world: &mut BddWorld) {
    type_planes(world, "1 100000");
}

#[when("I drag the near plane to zero")]
fn when_drag_near_plane_to_zero(world: &mut BddWorld) {
    start_named_tool(world, CLIPPING);
    let [left, top, width, height] = view_area(world);
    let from = [left + width / 2, top + height / 2 - PLANE_DRAG / 2];
    for _ in 0..PLANE_DRAGS {
        let dragged = world.drag_between(from, [from[0], from[1] + PLANE_DRAG], 8);
        dragged.unwrap_or_else(|e| panic!("drag the near plane from {from:?}: {e}"));
    }
}

#[then("the distant objects are drawn")]
fn then_distant_objects_drawn(world: &mut BddWorld) {
    assert_drawn(world, DISTANT, true);
}

#[then("it stays at 0.001 mm")]
fn then_near_clip_0001_mm(world: &mut BddWorld) {
    expect::text_shown(world, &["near 0.001 mm"]);
}

/// Add a surface on one side of the XZ plane, and keep the picture of both sides.
#[given("a half model on one side of the symmetry plane")]
#[given("a side view of an asymmetric model")]
fn given_half_model(world: &mut BddWorld) {
    add_flat_patch(world, "HalfModel", [0.0, 10.0], [2.0, 8.0]);
    remember_places(world, "both-sides", &[BETWEEN, HALF, MIRRORED]);
    remember_places(world, "half", &[HALF]);
    remember_places(world, "mirrored", &[MIRRORED]);
}

#[given("View Both is on")]
fn given_view_both_on(world: &mut BddWorld) {
    given_half_model(world);
    when_choose_view_both(world);
}

#[given("View Flip is on")]
fn given_view_flip_on(world: &mut BddWorld) {
    given_half_model(world);
    flip(world);
}

#[when("I choose View Both")]
fn when_choose_view_both(world: &mut BddWorld) {
    start_named_tool(world, "View Both");
}

fn flip(world: &mut BddWorld) {
    start_named_tool(world, "View Flip");
}

#[when(regex = r"^(?:I flip the view|I invoke View Flip again)$")]
fn when_flip_view(world: &mut BddWorld) {
    flip(world);
}

/// The camera looks at the place itself, in this picture and in the kept one.
fn assert_side(world: &mut BddWorld, key: &str, at: Point3, is_new: bool) {
    assert_marks(world, key, &[at], is_new);
}

#[then("the model and its mirrored image are displayed together")]
fn then_model_and_mirrored_displayed(world: &mut BddWorld) {
    assert_drawn(world, "HalfModel", true);
    assert_side(world, "mirrored", MIRRORED, true);
}

#[then("the model is displayed mirrored")]
fn then_model_displayed_mirrored(world: &mut BddWorld) {
    assert_side(world, "half", HALF, true);
    assert_side(world, "mirrored", MIRRORED, true);
}

#[then("the view is not mirrored")]
fn then_view_not_mirrored(world: &mut BddWorld) {
    assert_marks(world, "both-sides", &[BETWEEN, HALF, MIRRORED], false);
}

/// The section is 20 cm long, and its highest place is a few mm above its ends.
#[given("an orthographic side view of a gently curved section")]
#[given("no non-proportional scale was ever set")]
fn given_ortho_side_view_section(world: &mut BddWorld) {
    let cvs = [
        [-10.0, 0.0, 0.0],
        [-3.0, 0.8, 0.0],
        [3.0, 0.8, 0.0],
        [10.0, 0.0, 0.0],
    ];
    create_cv_curve(world, "GentleSection", &cvs);
    look_down_at(world, [0.0; 3]);
    set_orthographic(world);
    let height = height_of_line(world, [0.0; 3]);
    remember(world, SECTION_HEIGHT, &[height as f64]);
}

/// Change only the projection of the camera.
fn set_orthographic(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.camera");
    set_orthographic_from(world, camera.eye.z - camera.target.z);
}

/// An orthographic view with the eye `above` cm above the target.
fn set_orthographic_from(world: &BddWorld, above: f64) {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.camera");
    let args = SetCameraArgs {
        document: 0,
        eye: Point {
            z: camera.target.z + above,
            ..camera.eye
        },
        target: camera.target,
        up: camera.up,
        fov: camera.fov,
        projection: ORTHOGRAPHIC_PROJECTION,
    };
    let set = client.view().set_camera(&args);
    set.unwrap_or_else(|e| panic!("view.setCamera({args:?}): {e}"));
}

#[given("a non-proportional view has been set")]
fn given_non_proportional_set(world: &mut BddWorld) {
    given_ortho_side_view_section(world);
    when_set_vertical_scale_5x(world);
    assert_exaggerated(world, 5.0);
}

/// The tool asks for the horizontal and the vertical scale.
#[when("I set a vertical scale of 5 times the horizontal")]
#[when("I set non-proportional scale")]
fn when_set_vertical_scale_5x(world: &mut BddWorld) {
    start_named_tool(world, SET_SCALE);
    let typed = world.type_text("1 5");
    typed.unwrap_or_else(|e| panic!("type the scales: {e}"));
    send_key(world, "Return");
}

#[when(regex = r"^(?:I toggle non-proportional|I toggle non-proportional view)$")]
fn when_toggle_non_proportional(world: &mut BddWorld) {
    start_named_tool(world, TOGGLE_SCALE);
}

/// The section is `scale` times as high in the picture as at the start.
fn assert_exaggerated(world: &mut BddWorld, scale: f64) {
    let before = recall(world, SECTION_HEIGHT)[0];
    let after = height_of_line(world, [0.0; 3]) as f64;
    // The line is some pixels wide, thus its place is not exact.
    assert!(
        (after - before * scale).abs() <= 2.0 * scale,
        "expected {scale} times {before} pixels, got {after}"
    );
}

#[then("the section's curvature appears exaggerated vertically")]
fn then_curvature_exaggerated(world: &mut BddWorld) {
    assert_exaggerated(world, 5.0);
}

#[then("the window returns to proportional scaling, and toggling again restores the exaggeration")]
fn then_returns_proportional_and_restores(world: &mut BddWorld) {
    assert_exaggerated(world, 1.0);
    when_toggle_non_proportional(world);
    assert_exaggerated(world, 5.0);
}

#[given("an orthographic window")]
fn given_ortho_window(world: &mut BddWorld) {
    create_keypoint_line(world, "Line100", [0.0; 3], [10.0, 0.0, 0.0]);
    look_down_at(world, [5.0, 0.0, 0.0]);
    set_orthographic(world);
}

#[given("calibration done on display A")]
#[given("the window has been calibrated")]
fn given_window_calibrated(world: &mut BddWorld) {
    given_ortho_window(world);
    when_calibrate_on_screen(world);
}

/// Height in cm that the camera shows at its target.
fn visible_height(world: &BddWorld) -> f64 {
    let client = world.client().expect("wire client");
    let camera = client.view().camera().expect("view.camera");
    let [eye, target] = [camera.eye, camera.target];
    let across = (eye.x - target.x).hypot(eye.y - target.y);
    2.0 * across.hypot(eye.z - target.z) * (camera.fov / 2.0).tan()
}

/// The view from the top has a height of 50 cm for an angle of 45 degrees.
#[given("an ortho view at height 500 mm")]
fn given_ortho_height_500(world: &mut BddWorld) {
    given_window_calibrated(world);
    let distance = 25.0 / std::f64::consts::FRAC_PI_8.tan();
    set_orthographic_from(world, distance);
    let height = visible_height(world);
    assert!((height - 50.0).abs() < 0.01, "expected 50 cm, got {height}");
}

/// The window shows a line for 100 mm, and the user enters the length that a ruler shows.
#[when("I calibrate against a measured on-screen length")]
fn when_calibrate_on_screen(world: &mut BddWorld) {
    start_named_tool(world, CALIBRATE);
    expect::panel_open(world, &["1:1 Control"], true);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let line = nodes.iter().find(|node| node.name == "Reference Line");
    let bounds = line.and_then(|node| node.bounds);
    let [_, _, width, _] = bounds.expect("a line to measure in the calibration window");
    let per_mm = f64::from(width) / MEASURED_MM;
    remember(world, "pixels-per-mm", &[per_mm]);
    fill_field(world, "Displayed Length", &MEASURED_MM.to_string());
    click_ui_widget(world, "Calibrate");
}

/// The application asks the window system for its display some times in each second.
const DISPLAY_CHECK: std::time::Duration = std::time::Duration::from_millis(600);

/// The tool must be used while the second display is there.
#[when("I move the window to display B")]
fn when_move_window_display_b(world: &mut BddWorld) {
    when_toggle_1_1(world);
    assert_true_scale(world);
    let moved = world.with_window_on_second_display(|world| {
        std::thread::sleep(DISPLAY_CHECK);
        when_toggle_1_1(world);
        expect::text_shown(world, &["calibrate this display"]);
    });
    moved.unwrap_or_else(|e| panic!("move the window to display B: {e}"));
}

#[when("I toggle 1:1")]
fn when_toggle_1_1(world: &mut BddWorld) {
    start_named_tool(world, TRUE_SCALE);
}

#[when("I toggle true scale on and off")]
fn when_toggle_true_scale_on_and_off(world: &mut BddWorld) {
    when_toggle_1_1(world);
    when_toggle_1_1(world);
}

#[then("a 100 mm object measures 100 mm on the screen once 1:1 is shown")]
fn then_100mm_measures_100mm(world: &mut BddWorld) {
    when_toggle_1_1(world);
    assert_true_scale(world);
}

/// The line of 100 mm has the number of pixels that the calibration gives.
fn assert_true_scale(world: &BddWorld) {
    let [start, end] = [[0.0; 3], [10.0, 0.0, 0.0]].map(|at| pixel_of(world, at));
    let drawn = f64::from(end[0] - start[0]);
    let expected = 100.0 * recall(world, "pixels-per-mm")[0];
    assert!(
        (drawn - expected).abs() <= 2.0,
        "expected {expected} pixels, got {drawn}"
    );
}

#[then("I am prompted to calibrate display B")]
fn then_prompted_calibrate_display_b(world: &mut BddWorld) {
    // The panel of the calibration has the word "display" too.
    expect::text_shown(world, &["calibrate this display"]);
}

#[then("the model is displayed at true size on the monitor")]
fn then_displayed_true_size(world: &mut BddWorld) {
    assert_true_scale(world);
}

#[then("the visible height is 500 mm")]
fn then_visible_height_500(world: &mut BddWorld) {
    let height = visible_height(world);
    assert!(
        (height - 50.0).abs() < 1e-3,
        "expected 50 cm, got {height} cm"
    );
}
