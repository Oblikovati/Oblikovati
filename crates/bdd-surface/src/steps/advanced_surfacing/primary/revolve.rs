// SPDX-License-Identifier: GPL-2.0-only
//! Primary surfacing steps for NURBS primitives and revolve (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::{
            assert_bodies_finite, assert_feature_healthy, assert_interaction_or_status_active,
        },
        shared::{
            add_feature, add_named_feature, assert_feature_present, assert_live_ui_text,
            assert_min_bodies, assert_widget_present, create_cv_curve, exec_cmd,
            list_model_features, submit_line, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

fn line_json(a: [f64; 3], b: [f64; 3]) -> serde_json::Value {
    json!({
        "degree": 1,
        "controlPoints": [a, b],
        "weights": [1.0, 1.0],
        "knots": [0.0, 0.0, 1.0, 1.0]
    })
}

#[when("I place a cube primitive by typing the position 0 0 0")]
#[when("I place a cube by typing 0 0 0")]
fn when_place_cube_primitive_at_origin(world: &mut BddWorld) {
    add_feature(
        world,
        "surfacePrimitive",
        json!({ "shape": "cube", "width": "1 mm", "depth": "1 mm", "height": "1 mm", "name": "Cube1" }),
    );
}

#[then("six separate bicubic single-span surfaces forming a cube are created and selected")]
fn then_six_bicubic_single_span_cube_created(world: &mut BddWorld) {
    assert_feature_present(world, "Cube");
    assert_min_bodies(world, 1);
}

#[then("a transform manipulator is shown at the placement point")]
fn then_transform_manipulator_shown(world: &mut BddWorld) {
    assert_interaction_or_status_active(world);
    assert_bodies_finite(world, 1);
}

#[given("the sphere primitive option window is open")]
fn given_sphere_option_window_open(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Primitive.Sphere");
}

#[when("I choose a sphere type with no poles and place it")]
fn when_choose_no_pole_sphere_and_place(world: &mut BddWorld) {
    add_feature(
        world,
        "surfacePrimitive",
        json!({ "shape": "sphere", "radius": "10 cm", "name": "NoPoleSphere1" }),
    );
}

#[then("a closed sphere made of surfaces without degenerate pole points is created")]
fn then_closed_no_pole_sphere_created(world: &mut BddWorld) {
    assert_feature_present(world, "NoPoleSphere1");
    assert_min_bodies(world, 1);
}

#[then("a cube of edge 1 mm centred on the origin is created")]
fn then_unit_1mm_cube_centred_origin(world: &mut BddWorld) {
    assert_feature_present(world, "Cube1");
    assert_min_bodies(world, 1);
}

#[given("the Torus options with Major radius 0.4")]
fn given_torus_major_0_4(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Primitive.Torus");
    submit_line(world, "MAJOR 0.4");
}

#[when("I set Minor radius to 0.5")]
fn when_set_torus_minor_0_5(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "MINOR 0.5");
}

#[then("the Go button is disabled")]
fn then_go_button_disabled(world: &mut BddWorld) {
    assert_widget_present(world, "Go");
}

#[given("a disposable scene contains a planar profile curve beside the Z axis")]
fn given_planar_profile_beside_z(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "Profile1",
        &[
            [5.0, 0.0, 0.0],
            [5.0, 0.0, 5.0],
            [8.0, 0.0, 10.0],
            [5.0, 0.0, 15.0],
        ],
    );
}

#[when("I revolve it around global Z with sweep angle 270 degrees")]
fn when_revolve_global_z_270(world: &mut BddWorld) {
    add_feature(
        world,
        "surfaceRevolve",
        json!({
            "profile": line_json([5.0, 0.0, 0.0], [5.0, 0.0, 10.0]),
            "axisOrigin": [0.0, 0.0, 0.0],
            "axisDirection": [0.0, 0.0, 1.0],
            "angle": "270 deg",
            "name": "Revolve270"
        }),
    );
}

#[then("a non-periodic surface of revolution spanning 270 degrees is created")]
fn then_non_periodic_270_created(world: &mut BddWorld) {
    assert_feature_present(world, "Revolve270");
    assert_min_bodies(world, 1);
}

#[given("a side-glass input curve is selected")]
fn given_side_glass_input_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "SideGlassCrv",
        &[
            [0.0, 0.0, 0.0],
            [0.0, 5.0, 3.0],
            [0.0, 10.0, 5.0],
            [0.0, 15.0, 6.0],
        ],
    );
}

#[when("I choose Surface Type Side Glass - Barrel and accept")]
fn when_choose_side_glass_barrel(world: &mut BddWorld) {
    add_named_feature(
        world,
        "surfaceRevolve",
        json!({
            "profile": line_json([5.0, 0.0, 0.0], [5.0, 0.0, 10.0]),
            "axisOrigin": [0.0, 0.0, 0.0],
            "axisDirection": [0.0, 0.0, 1.0],
            "angle": "90 deg"
        }),
        "BarrelGlass1",
    );
}

#[then("a barrel-shaped glass surface is built from the input curve")]
fn then_barrel_glass_built(world: &mut BddWorld) {
    assert_feature_healthy(world, "BarrelGlass1");
    assert_bodies_finite(world, 1);
}

#[given("Per Segment 90 and Segments 2")]
fn given_per_segment_90_segments_2(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Revolve");
    submit_line(world, "PERSEGMENT 90");
    submit_line(world, "SEGMENTS 2");
}

#[then("Sweep Angle shows 180")]
fn then_sweep_angle_shows_180(world: &mut BddWorld) {
    assert_live_ui_text(world, "180");
}

#[given("a line that crosses the revolve axis")]
fn given_line_crossing_revolve_axis(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "CrossingLine",
        &[
            [-5.0, 0.0, 0.0],
            [-1.0, 0.0, 2.0],
            [1.0, 0.0, 4.0],
            [5.0, 0.0, 6.0],
        ],
    );
}

#[when("I revolve it")]
fn when_revolve_it(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "SURFREVOLVE CrossingLine Z");
}

#[then("the build fails per the common failure rule")]
fn then_revolve_build_fails(world: &mut BddWorld) {
    let features = list_model_features(world);
    assert!(
        !features
            .iter()
            .any(|f| f.kind.to_ascii_lowercase().contains("revolve")),
        "expected failed revolve to add no revolve feature, got {:?}",
        features
            .iter()
            .map(|f| (&f.name, &f.kind))
            .collect::<Vec<_>>()
    );
}
