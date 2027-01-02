// SPDX-License-Identifier: GPL-2.0-only
//! The steps of Revolve. Each step uses the panel of Revolved Surface, and measures the surface that
//! the panel made (#4304, #4405).

use crate::{
    steps::{
        advanced_surfacing::{
            edit_panel::{set_open_choice, show_field},
            geometry_probe::{Point3, distance, edge_samples, nearest_on_edge, surface_at},
            shared::{click_ui_widget, create_cv_curve},
            tool_picks::{accept, assert_nothing_made, begin, made, pick_from_corner},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TOOL: &str = "Surface.Revolve";
pub(super) const PROFILE: &str = "Profile1";
const GLASS: &str = "SideGlassCrv";
const CROSSING: &str = "CrossingLine";
/// The surface has the exact places of its profile, and the probe adds its own error.
const CLOSE_CM: f64 = 1e-5;
const TURN_STEPS: u32 = 12;

/// Open the panel, and pick the curve `name`.
pub(super) fn open_with_profile(world: &mut BddWorld, name: &str) {
    begin(world, TOOL);
    let place = edge_samples(world, name, 0, 9)[6];
    pick_from_corner(world, "Profile", place);
}

/// Open the panel, and pick the curve `name` and the Z axis of the part.
fn open_revolve(world: &mut BddWorld, name: &str) {
    open_with_profile(world, name);
    let pressed = world.click_widget_with_role("Axis", "button");
    pressed.unwrap_or_else(|e| panic!("press the axis selection: {e}"));
    click_ui_widget(world, "Z Axis");
}

/// The surface of the last revolve is `profile` turned about Z from 0 to `degrees`.
fn assert_revolved(world: &BddWorld, profile: &str, degrees: f64) {
    let name = made(world);
    for across in [0.25, 0.5, 1.0] {
        let steps = (0..=TURN_STEPS).map(|step| f64::from(step) / f64::from(TURN_STEPS));
        let places: Vec<Point3> = steps
            .map(|u| surface_at(world, &name, [u, across]).0)
            .collect();
        assert_on_profile(world, profile, &places);
        let first = places[0];
        let turned = total_turn(&places);
        assert!(
            (turned - degrees).abs() < 1e-3,
            "{first:?} turns {turned} degrees"
        );
    }
}

/// Each place has the distance from Z and the height of a place on the profile.
fn assert_on_profile(world: &BddWorld, profile: &str, places: &[Point3]) {
    let start = edge_samples(world, profile, 0, 2)[1];
    let radius = start[0].hypot(start[1]);
    let plane = [start[0] / radius, start[1] / radius];
    let flat = places.iter().map(|[x, y, z]| {
        let radius = x.hypot(*y);
        [radius * plane[0], radius * plane[1], *z]
    });
    let gaps = nearest_on_edge(world, profile, 0, &flat.collect::<Vec<_>>()).distances;
    assert!(
        gaps.iter().all(|gap| *gap < CLOSE_CM),
        "gaps to the profile: {gaps:?} cm"
    );
}

/// The sum of the small turns about Z, in degrees, with the right-hand rule.
fn total_turn(places: &[Point3]) -> f64 {
    let turn = |pair: &[Point3]| {
        let [[ax, ay, _], [bx, by, _]] = [pair[0], pair[1]];
        (ax * by - ay * bx).atan2(ax * bx + ay * by).to_degrees()
    };
    places.windows(2).map(turn).sum()
}

#[given("a disposable scene contains a planar profile curve beside the Z axis")]
pub(super) fn given_planar_profile_beside_z(world: &mut BddWorld) {
    let points = [
        [5.0, 0.0, 0.0],
        [5.0, 0.0, 5.0],
        [8.0, 0.0, 10.0],
        [5.0, 0.0, 15.0],
    ];
    create_cv_curve(world, PROFILE, &points);
}

#[when("I revolve it around global Z with sweep angle 270 degrees")]
fn when_revolve_global_z_270(world: &mut BddWorld) {
    open_revolve(world, PROFILE);
    fill_field(world, "Sweep Angle", "270 deg");
    accept(world);
}

#[then("a non-periodic surface of revolution spanning 270 degrees is created")]
fn then_non_periodic_270_created(world: &mut BddWorld) {
    assert_revolved(world, PROFILE, 270.0);
    let name = made(world);
    let [start, end] = [0.0, 1.0].map(|u| surface_at(world, &name, [u, 0.5]).0);
    assert!(
        distance(start, end) > 1.0,
        "the surface closes at {start:?}"
    );
}

#[given("a side-glass input curve is selected")]
fn given_side_glass_input_curve(world: &mut BddWorld) {
    let points = [
        [0.0, 0.0, 0.0],
        [0.0, 5.0, 3.0],
        [0.0, 10.0, 5.0],
        [0.0, 15.0, 6.0],
    ];
    create_cv_curve(world, GLASS, &points);
    open_revolve(world, GLASS);
}

#[when("I choose Surface Type Side Glass - Barrel and accept")]
fn when_choose_side_glass_barrel(world: &mut BddWorld) {
    set_open_choice(world, "Surface Type", "Side Glass - Barrel");
    fill_field(world, "End Angle", "90 deg");
    accept(world);
}

#[then("a barrel-shaped glass surface is built from the input curve")]
fn then_barrel_glass_built(world: &mut BddWorld) {
    assert_revolved(world, GLASS, 90.0);
}

#[given("Per Segment 90 and Segments 2")]
fn given_per_segment_90_segments_2(world: &mut BddWorld) {
    begin(world, TOOL);
    fill_field(world, "Segments", "2");
    fill_field(world, "Per Segment", "90 deg");
}

#[then("Sweep Angle shows 180")]
fn then_sweep_angle_shows_180(world: &mut BddWorld) {
    expect::field_value(world, "Sweep Angle", "180 deg");
}

/// Make a revolve of the profile about Z with these values in its panel.
pub(super) fn commit_revolve(world: &mut BddWorld, values: &[(&str, &str)]) {
    given_planar_profile_beside_z(world);
    open_revolve(world, PROFILE);
    for (field, value) in values {
        show_field(world, field);
        fill_field(world, field, value);
    }
    accept(world);
}

#[given("a committed revolve with Sweep Angle 180, Segments 2, Degree 3 and Pitch 5 mm")]
fn given_revolve_with_sweep_settings(world: &mut BddWorld) {
    let values = [
        ("Segments", "2"),
        ("Sweep Angle", "180 deg"),
        ("Degree", "3"),
        ("Pitch", "5 mm"),
    ];
    commit_revolve(world, &values);
    let name = made(world);
    let [start, end] = [0.0, 1.0].map(|u| surface_at(world, &name, [u, 0.5]).0);
    let rise = end[2] - start[2];
    assert!(
        (rise - 0.25).abs() < CLOSE_CM,
        "a half turn rises {rise} cm"
    );
}

#[then(
    "Sweep Angle shows 180, Per Segment shows 90, Segments shows 2, Degree shows 3 and Pitch shows 5 mm"
)]
fn then_sweep_settings_shown(world: &mut BddWorld) {
    for (field, value) in [
        ("Sweep Angle", "180 deg"),
        ("Per Segment", "90 deg"),
        ("Segments", "2"),
        ("Degree", "3"),
        ("Pitch", "5 mm"),
    ] {
        show_field(world, field);
        expect::field_value(world, field, value);
    }
}

#[given("a committed revolve whose start angle is 30 degrees and whose end angle is 120 degrees")]
fn given_revolve_between_two_angles(world: &mut BddWorld) {
    let values = [("Start Angle", "30 deg"), ("End Angle", "120 deg")];
    commit_revolve(world, &values);
    let name = made(world);
    let angles = [0.0, 1.0].map(|u| {
        let [x, y, _] = surface_at(world, &name, [u, 0.5]).0;
        y.atan2(x).to_degrees()
    });
    let is_near = (angles[0] - 30.0).abs() < 1e-3 && (angles[1] - 120.0).abs() < 1e-3;
    assert!(is_near, "the sides are at {angles:?} degrees");
}

#[then("the start angle shows 30 degrees and the end angle shows 120 degrees")]
fn then_two_angles_shown(world: &mut BddWorld) {
    expect::field_value(world, "Start Angle", "30 deg");
    expect::field_value(world, "End Angle", "120 deg");
}

#[then("Sweep Angle shows 90")]
fn then_sweep_angle_shows_90(world: &mut BddWorld) {
    expect::field_value(world, "Sweep Angle", "90 deg");
}

#[given("a line that crosses the revolve axis")]
fn given_line_crossing_revolve_axis(world: &mut BddWorld) {
    let points = [
        [-5.0, 0.0, 0.0],
        [-1.0, 0.0, 2.0],
        [1.0, 0.0, 4.0],
        [5.0, 0.0, 6.0],
    ];
    create_cv_curve(world, CROSSING, &points);
}

#[when("I revolve it")]
fn when_revolve_it(world: &mut BddWorld) {
    open_revolve(world, CROSSING);
}

#[then("the build fails per the common failure rule")]
fn then_revolve_build_fails(world: &mut BddWorld) {
    expect::text_shown(world, &["profile curve crosses the revolve axis"]);
    click_ui_widget(world, "OK");
    assert_nothing_made(world);
    expect::text_shown(world, &["profile curve crosses the revolve axis"]);
}
