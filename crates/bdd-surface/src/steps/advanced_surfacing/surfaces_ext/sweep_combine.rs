// SPDX-License-Identifier: GPL-2.0-only
//! Profile Sweep and Combine Surfaces. The application has none of the two commands (#4304,
//! review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                collections::add_flat_patch,
                notes::{recall, remember},
            },
            geometry_probe::{Point3, distance, nearest_on_surface, surface_at},
            shared::{click_ui_widget, create_cv_curve},
            surfaces_ext::faces::{edges_of, face_count},
            tool_picks::{
                accept, assert_nothing_made, begin, edge_near, made, pick_edge_near, pick_face_near,
            },
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const SWEEP: &str = "Profile Sweep";
const COMBINE: &str = "Combine Surfaces";
/// The path goes along X, thus a profile is a curve in a plane with one X.
const PATH_CM: f64 = 12.0;
const ON_PATH: Point3 = [6.0, 0.0, 0.0];

/// An arch over the path at `x`, `half` cm wide to each side. It is open or closed.
fn add_profile(world: &mut BddWorld, name: &str, x: f64, half: f64) {
    let arch = [
        [x, -half, 0.0],
        [x, -half, half],
        [x, half, half],
        [x, half, 0.0],
    ];
    create_cv_curve(world, name, &arch);
}

fn add_path(world: &mut BddWorld) {
    let path = [0.0, 4.0, 8.0, PATH_CM].map(|x| [x, 0.0, 0.0]);
    create_cv_curve(world, "SweepPath", &path);
}

/// The top of the arch at `x`: three quarters of the height of its control vertices.
fn top_of_profile(x: f64, half: f64) -> Point3 {
    [x, 0.0, half * 0.75]
}

#[given(
    "a disposable scene contains two different profile curves placed along one tangent-continuous path"
)]
fn given_two_profiles_one_path(world: &mut BddWorld) {
    add_path(world);
    add_profile(world, "Prof1", 0.0, 1.0);
    add_profile(world, "Prof2", PATH_CM, 2.0);
}

fn pick_sweep(world: &mut BddWorld, profiles: &[Point3]) {
    begin(world, SWEEP);
    for at in profiles {
        pick_edge_near(world, "Profiles", *at);
    }
    pick_edge_near(world, "Path", ON_PATH);
}

#[when("I profile-sweep both profiles along the path")]
fn when_profile_sweep_both(world: &mut BddWorld) {
    let tops = [top_of_profile(0.0, 1.0), top_of_profile(PATH_CM, 2.0)];
    pick_sweep(world, &tops);
    accept(world);
}

#[then("one surface follows the path and transitions from the first profile shape to the second")]
fn then_profile_sweep_transitions(world: &mut BddWorld) {
    let sweep = made(world);
    assert_eq!(face_count(world, &sweep), 1, "surfaces of the sweep");
    for (x, half) in [(0.0, 1.0), (PATH_CM, 2.0)] {
        let profile = edge_near(world, top_of_profile(x, half));
        let (gap, _) = nearest_on_surface(world, &sweep, &profile);
        assert!(
            gap < 1e-3,
            "the profile at x = {x} is {gap} cm from the sweep"
        );
    }
}

#[given("a profile sweep preview with a single profile")]
fn given_single_profile_sweep(world: &mut BddWorld) {
    add_path(world);
    add_profile(world, "SingleProf", 0.0, 1.0);
    pick_sweep(world, &[top_of_profile(0.0, 1.0)]);
}

#[when("I turn profile scaling off")]
fn when_turn_scaling_off(world: &mut BddWorld) {
    click_ui_widget(world, "Scale Profile");
    expect::widget_checked(world, &["Scale Profile"], false);
    accept(world);
}

#[then("the swept section keeps the profile's original size along the whole path")]
fn then_profile_keeps_size(world: &mut BddWorld) {
    let edges = edges_of(world, &made(world));
    let is_section = |edge: &&Vec<Point3>| (edge[0][0] - edge[8][0]).abs() < 1e-3;
    let widths: Vec<f64> = edges
        .iter()
        .filter(is_section)
        .map(|e| distance(e[0], e[8]))
        .collect();
    let is_kept = widths.len() == 2 && widths.iter().all(|width| (width - 2.0).abs() < 1e-3);
    assert!(is_kept, "expected 2 cm at the two ends, got {widths:?}");
}

#[given("an open profile and a closed profile on one path")]
fn given_mixed_open_closed_profiles(world: &mut BddWorld) {
    add_path(world);
    add_profile(world, "OpenProf", 0.0, 1.0);
    let x = PATH_CM;
    let closed = [[x, 0.0, 0.0], [x, -3.0, 3.0], [x, 3.0, 3.0], [x, 0.0, 0.0]];
    create_cv_curve(world, "ClosedProf", &closed);
}

#[when("I build the sweep")]
fn when_build_sweep(world: &mut BddWorld) {
    pick_sweep(world, &[top_of_profile(0.0, 1.0), [PATH_CM, 0.0, 2.25]]);
    click_ui_widget(world, "OK");
}

#[then(
    r#"the build fails per the common failure rule with "profiles must all be open or all closed""#
)]
fn then_mixed_profiles_fail(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["profiles must all be open or all closed"]);
}

/// Middle of each of the four patches, which have sides of 5 cm.
const QUARTERS: [[f64; 2]; 4] = [[2.5, 2.5], [7.5, 2.5], [2.5, 7.5], [7.5, 7.5]];

fn add_patch_around(world: &mut BddWorld, name: &str, [x, y]: [f64; 2]) {
    add_flat_patch(world, name, [x - 2.5, x + 2.5], [y - 2.5, y + 2.5]);
}

#[given("a disposable scene contains a 2 x 2 arrangement of tangent-continuous patches")]
#[given("four adjacent surfaces forming a 2 x 2 patch")]
fn given_2x2_patches(world: &mut BddWorld) {
    for (index, middle) in QUARTERS.into_iter().enumerate() {
        add_patch_around(world, &format!("Patch2x2_{index}"), middle);
    }
}

fn pick_patches(world: &mut BddWorld, middles: &[[f64; 2]]) {
    begin(world, COMBINE);
    for [x, y] in middles {
        pick_face_near(world, "Surfaces", [*x, *y, 0.0]);
    }
}

#[when("I combine the four patches with tolerance 0.01 mm and angle tolerance 0.1 degrees")]
fn when_combine_four(world: &mut BddWorld) {
    // The inputs can be gone after the command, thus their middles are read before it.
    let middles: Vec<f64> = (0..4)
        .flat_map(|index| surface_at(world, &format!("Patch2x2_{index}"), [0.5, 0.5]).0)
        .collect();
    remember(world, "combined-places", &middles);
    pick_patches(world, &QUARTERS);
    fill_field(world, "Tolerance", "0.01 mm");
    fill_field(world, "Angle Tolerance", "0.1 deg");
    accept(world);
}

#[then("one surface replaces the four, deviating from them by no more than 0.01 mm")]
fn then_combined_within_tol(world: &mut BddWorld) {
    let one = made(world);
    assert_eq!(face_count(world, &one), 1, "surfaces of {one:?}");
    let places = recall(world, "combined-places");
    let (gap, _) = nearest_on_surface(world, &one, places.as_chunks::<3>().0);
    assert!(gap <= 1e-3, "{one:?} is {gap} cm from the four patches");
    then_one_new_four_hidden(world);
}

/// Three patches in the shape of an L: the outline has more than four corners.
#[given("three patches whose combined outline has five sides")]
#[given("three adjacent surfaces whose outer boundary has five corners")]
fn given_five_sided_outline(world: &mut BddWorld) {
    for (index, middle) in QUARTERS.into_iter().take(3).enumerate() {
        add_patch_around(world, &format!("FiveSide_{index}"), middle);
    }
}

#[when("I attempt Combine Surfaces")]
fn when_attempt_combine(world: &mut BddWorld) {
    pick_patches(world, &QUARTERS[..3]);
    click_ui_widget(world, "OK");
}

#[then("no surface is created and the prompt explains that the outline must have four sides")]
fn then_combine_rejected(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["four"]);
}

#[when("I combine them and click Accept")]
fn when_combine_and_accept(world: &mut BddWorld) {
    pick_patches(world, &QUARTERS);
    accept(world);
}

#[then("one new surface exists and the four inputs are hidden")]
fn then_one_new_four_hidden(world: &mut BddWorld) {
    let one = made(world);
    let bodies = live_bodies(world).into_iter();
    let shown: Vec<String> = bodies
        .filter(|b| b.visible)
        .map(|b| b.feature_name)
        .collect();
    assert_eq!(shown, [one], "visible surfaces");
}
