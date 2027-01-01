// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the options of the rail surface (#4405). The panel makes the surface, and the surface
//! has the places that the option gives.

use crate::{
    steps::{
        advanced_surfacing::{
            audit::reopened_surfaces::reopen_and_edit,
            domain_checks::create_keypoint_line,
            edit_panel::{self, options_of, set_open_choice, show_field},
            geometry_probe::{Point3, cubic_point, distance, edge_samples, surface_at},
            shared::{add_named_feature, assert_live_ui_text, create_cv_curve},
            tool_picks::{accept, begin, made, pick_edge_near},
            tool_windows::{fill_field, set_checked},
        },
        expect,
        part::panel_scroll::scroll_to,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const RAIL: &str = "Surface.Rail";
const TRANSFORM: &str = "Transform Control";
const PROFILE: [Point3; 4] = [[0.0; 3], [2.0, 0.0, 2.0], [4.0, 0.0, 2.0], [6.0, 0.0, 0.0]];
/// The rails start 6 cm from each other, and end 4 cm from each other.
const FIRST: [Point3; 2] = [[0.0; 3], [0.0, 9.0, 0.0]];
const SECOND: [Point3; 2] = [[6.0, 0.0, 0.0], [4.0, 9.0, 0.0]];
const END_WIDTH_CM: f64 = 4.0;
/// The surface is fitted to 0.001 cm, and the probe adds its own error.
const NEAR_CM: f64 = 3e-3;
const OFFERED: &str = "audit-offered-options";
/// The used part of each curve, as the panel shows it.
const PARTS: [(&str, &str); 4] = [
    ("Generation Curve Start", "0"),
    ("Generation Curve End", "1"),
    ("First Rail Start", "0"),
    ("First Rail End", "0.5"),
];
const CIRCLE_START: Point3 = [0.0, -3.0, 0.0];

/// Add the curves, start the tool, and pick the generation curve and `rails`.
fn pick_curves(world: &mut BddWorld, rails: &[(&str, [Point3; 2])]) {
    create_cv_curve(world, "GenerationCurve", &PROFILE);
    for (name, [from, to]) in rails {
        create_keypoint_line(world, &format!("{name} curve"), *from, *to);
    }
    begin(world, RAIL);
    pick_edge_near(world, "Generation Curves", [3.0, 0.0, 1.5]);
    for (name, [from, to]) in rails {
        let middle = [0, 1, 2].map(|axis| 0.5 * (from[axis] + to[axis]));
        pick_edge_near(world, name, middle);
    }
}

fn pick_one_rail(world: &mut BddWorld) {
    pick_curves(world, &[("First Rail", FIRST)]);
}

#[given("Rail is active with 1 generation curve and 2 rails")]
fn given_two_rails(world: &mut BddWorld) {
    pick_curves(world, &[("First Rail", FIRST), ("Second Rail", SECOND)]);
}

#[given("a committed rail surface with 1 generation curve and 1 rail")]
fn given_committed_one_rail(world: &mut BddWorld) {
    pick_one_rail(world);
    accept(world);
    assert_end(world, 1.0, [6.0, 9.0, 0.0]);
}

/// The place of the surface at `across` of the generation curve and at the end of the rails.
fn end_place(world: &BddWorld, across: f64) -> Point3 {
    surface_at(world, &made(world), [across, 1.0]).0
}

fn assert_end(world: &BddWorld, across: f64, wanted: Point3) {
    let place = end_place(world, across);
    let gap = distance(place, wanted);
    assert!(
        gap <= NEAR_CM,
        "{across}: {place:?} is {gap} cm from {wanted:?}"
    );
}

/// The place of the generation curve that is `width` from its start. The distance grows along it.
fn share_at_width(width: f64) -> f64 {
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..50 {
        let middle = 0.5 * (low + high);
        match distance(cubic_point(&PROFILE, middle), PROFILE[0]) < width {
            true => low = middle,
            false => high = middle,
        }
    }
    low
}

#[given(
    regex = r#"^a committed rail surface with 1 generation curve and 2 rails whose Transform Control is "([^"]+)"$"#
)]
fn given_transform_control(world: &mut BddWorld, control: String) {
    given_two_rails(world);
    set_open_choice(world, TRANSFORM, &control);
    accept(world);
    let start = FIRST[1];
    let width = |across: f64| distance(end_place(world, across), start);
    let own_width = |across: f64| distance(cubic_point(&PROFILE, across), PROFILE[0]);
    let height = cubic_point(&PROFILE, 0.5)[2];
    let wanted = match control.as_str() {
        "Scale" => [
            END_WIDTH_CM,
            (0.5 * END_WIDTH_CM).hypot(height * END_WIDTH_CM / 6.0),
        ],
        "Non-proportional scale" => [END_WIDTH_CM, (0.5 * END_WIDTH_CM).hypot(height)],
        "Rotate no trim" => [own_width(1.0), own_width(0.5)],
        "Rotate and trim" => [END_WIDTH_CM, own_width(0.5 * share_at_width(END_WIDTH_CM))],
        other => panic!("{other:?}: expected one of the four transform controls"),
    };
    let found = [width(1.0), width(0.5)];
    let is_near = found
        .iter()
        .zip(wanted)
        .all(|(a, b)| (a - b).abs() <= NEAR_CM);
    assert!(
        is_near,
        "{control}: {found:?} cm from the first rail, expected {wanted:?}"
    );
}

#[when(regex = r"^I open the (Transform Control|Sweep Mode|Sweep Pivot|Fixed Curve) list$")]
fn when_open_rail_list(world: &mut BddWorld, field: String) {
    let options = options_of(world, &field);
    world.sketch.kv.insert(OFFERED.into(), options.join("|"));
}

fn assert_offered(world: &BddWorld, wanted: &[&str]) {
    let offered = world.sketch.kv.get(OFFERED).expect("an opened list");
    assert_eq!(offered.split('|').collect::<Vec<_>>(), wanted);
}

#[then("the list offers exactly Scale, Non-proportional scale, Rotate no trim and Rotate and trim")]
fn then_transform_options(world: &mut BddWorld) {
    let wanted = [
        "Scale",
        "Non-proportional scale",
        "Rotate no trim",
        "Rotate and trim",
    ];
    assert_offered(world, &wanted);
}

#[then("Scale is selected")]
fn then_scale_is_selected(world: &mut BddWorld) {
    expect::field_value(world, TRANSFORM, "Scale");
}

#[then("the list offers Natural, View and Parallel")]
fn then_mode_options(world: &mut BddWorld) {
    assert_offered(world, &["Natural", "View", "Parallel"]);
}

#[then("the list offers Closest, Off curve and On curve")]
fn then_pivot_options(world: &mut BddWorld) {
    assert_offered(world, &["Closest", "Off curve", "On curve"]);
}

#[then("the list offers Rail and Gen.")]
fn then_fixed_options(world: &mut BddWorld) {
    assert_offered(world, &["Rail", "Gen."]);
}

#[when("I save the document, reopen it and choose Edit Feature on the rail surface")]
fn when_reopen_rail(world: &mut BddWorld) {
    let name = made(world);
    reopen_and_edit(world, &name);
}

#[then(regex = r#"^Transform Control shows "([^"]+)"$"#)]
fn then_transform_control_shown(world: &mut BddWorld, control: String) {
    assert_shown(world, &[(TRANSFORM, &control)]);
}

fn assert_shown(world: &mut BddWorld, values: &[(&str, &str)]) {
    for (field, value) in values {
        show_field(world, field);
        expect::field_value(world, field, value);
    }
}

fn fill(world: &mut BddWorld, values: &[(&str, &str)]) {
    for (field, value) in values {
        show_field(world, field);
        fill_field(world, field, value);
    }
}

/// Without a given place, the pivot is at the start of each curve, and no curve moves.
#[given("its Sweep Mode is Parallel, its Sweep Pivot is On curve and its Fixed Curve is Gen.")]
fn given_sweep_choices(world: &mut BddWorld) {
    let name = made(world);
    edit_panel::open(world, &name);
    for (field, option) in [
        ("Sweep Mode", "Parallel"),
        ("Sweep Pivot", "On curve"),
        ("Fixed Curve", "Gen."),
    ] {
        set_open_choice(world, field, option);
    }
    edit_panel::close_with(world, "OK");
    assert_end(world, 1.0, [6.0, 9.0, 0.0]);
}

/// The curve has two times its size at the end of the rail, and turns by 30 degrees about Y.
#[given("its Rotate Xform is 30 degrees and its Scale Xform is 2")]
fn given_turn_and_scale(world: &mut BddWorld) {
    let name = made(world);
    edit_panel::open(world, &name);
    fill(world, &[("Rotate Xform", "30 deg"), ("Scale Xform", "2")]);
    edit_panel::close_with(world, "OK");
    let (sine, cosine) = 30_f64.to_radians().sin_cos();
    assert_end(world, 1.0, [12.0 * cosine, 9.0, -12.0 * sine]);
}

#[then("Sweep Mode shows Parallel, Sweep Pivot shows On curve and Fixed Curve shows Gen.")]
fn then_sweep_choices_shown(world: &mut BddWorld) {
    let values = [
        ("Sweep Mode", "Parallel"),
        ("Sweep Pivot", "On curve"),
        ("Fixed Curve", "Gen."),
    ];
    assert_shown(world, &values);
}

#[then("Rotate Xform shows 30 degrees and Scale Xform shows 2")]
fn then_turn_and_scale_shown(world: &mut BddWorld) {
    assert_shown(world, &[("Rotate Xform", "30 deg"), ("Scale Xform", "2")]);
}

const PIVOTS: [(&str, &str); 2] = [
    ("Generation Curve Pivot Parameter", "0.7"),
    ("Rail Pivot Parameter", "0.5"),
];

/// The place 0.7 of the generation curve goes to the rail.
#[given("its generation curve pivot parameter is 0.7 and its rail pivot parameter is 0.5")]
fn given_pivot_parameters(world: &mut BddWorld) {
    let name = made(world);
    edit_panel::open(world, &name);
    set_open_choice(world, "Sweep Pivot", "On curve");
    fill(world, &PIVOTS);
    edit_panel::close_with(world, "OK");
    assert_end(world, 0.7, FIRST[1]);
}

#[then("the generation curve pivot parameter shows 0.7 and the rail pivot parameter shows 0.5")]
fn then_pivot_parameters_shown(world: &mut BddWorld) {
    assert_shown(world, &PIVOTS);
}

#[given("a committed rail surface built with Curve Segments on")]
fn given_used_parts(world: &mut BddWorld) {
    pick_one_rail(world);
    show_field(world, "Curve Segments");
    set_checked(world, "Curve Segments", true);
    fill(world, &PARTS);
    accept(world);
    assert_end(world, 1.0, [6.0, 4.5, 0.0]);
}

#[then("Curve Segments is on")]
fn then_segments_on(world: &mut BddWorld) {
    show_field(world, "Curve Segments");
    expect::widget_checked(world, &["Curve Segments"], true);
}

#[then("each input curve shows the same start and end of its used range as before the save")]
fn then_used_parts_shown(world: &mut BddWorld) {
    assert_shown(world, &PARTS);
}

/// A circle is a rational curve. The tool starts again, because the curves are new.
#[given("Rebuild is off for the rail")]
fn given_rebuild_off(world: &mut BddWorld) {
    let circle = json!({ "shape": "circle", "points": [[0.0, 0.0, 0.0]], "radius": "3 cm" });
    add_named_feature(world, "keypointCurve", circle, "RationalRail");
    let start = edge_samples(world, "RationalRail", 0, 2)[0];
    assert!(
        distance(start, CIRCLE_START) < NEAR_CM,
        "start of the circle {start:?}"
    );
    create_keypoint_line(world, "TouchingLine", CIRCLE_START, [0.0, -7.0, 0.0]);
    begin(world, RAIL);
    show_field(world, "Rebuild Rails");
    set_checked(world, "Rebuild Rails", false);
}

#[when("I select a rational curve as the rail")]
fn when_select_rational_rail(world: &mut BddWorld) {
    // The switch is below the selections, and the panel shows it now.
    let is_found = scroll_to(world, "Generation Curves", 2);
    assert!(is_found, "the panel does not show the generation curves");
    pick_edge_near(world, "Generation Curves", [0.0, -5.0, 0.0]);
    pick_edge_near(world, "First Rail", [3.0, 0.0, 0.0]);
    world.click_widget("OK").expect("press OK");
}

#[then("the prompt states that a rational rail curve needs Rebuild")]
fn then_rebuild_needed(world: &mut BddWorld) {
    assert_live_ui_text(world, "rational rail curve needs Rebuild");
}
