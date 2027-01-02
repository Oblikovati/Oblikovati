// SPDX-License-Identifier: GPL-2.0-only
//! Steps for a Combine with two tools and for cleared selections (`solid-model/combine`, #4305,
//! #4432).

use super::combine_core::{accept_healthy, open_combine_with, select_block_and_tools};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{body_volume_cm3, planar_faces},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::BodyRangeBoxArgs;

/// Radius of the two cylinders (cm).
const TOOL_RADIUS_CM: f64 = 0.5;
const PLACE_TOL_CM: f64 = 1.0e-6; // tol:display

fn assert_selections(world: &BddWorld, base: &str, tools: &str) {
    expect::field_value(world, "Base", base);
    expect::field_value(world, "Toolbody", tools);
}

#[given(
    "the two cylindrical tool profiles have 5 mm radii and XY centers at (10, 15) mm and (30, 15) mm"
)]
fn verify_two_cylindrical_tool_profiles(world: &mut BddWorld) {
    let (_, cylinders) = panel::block_and_cylinders(world);
    let mut middles: Vec<[f64; 2]> = Vec::new();
    for body in cylinders {
        let ends = planar_faces(world, body);
        let height =
            (ends[0].offset * ends[0].normal[2] - ends[1].offset * ends[1].normal[2]).abs();
        let area = std::f64::consts::PI * TOOL_RADIUS_CM * TOOL_RADIUS_CM;
        panel::same_volume(body_volume_cm3(world, wire_index(body)), area * height);
        middles.push(middle_of(world, body));
    }
    middles.sort_by(|a, b| a[0].total_cmp(&b[0]));
    let wanted = [[1.0, 1.5], [3.0, 1.5]];
    let near = |(a, b): (&[f64; 2], &[f64; 2])| (a[0] - b[0]).hypot(a[1] - b[1]) < PLACE_TOL_CM;
    let agree = middles.len() == 2 && middles.iter().zip(&wanted).all(near);
    assert!(
        agree,
        "middles of the cylinders: expected {wanted:?} cm, got {middles:?}"
    );
}

fn wire_index(body: usize) -> i64 {
    i64::try_from(body).expect("body index")
}

/// The middle of the box around a cylinder that is parallel to Z.
fn middle_of(world: &BddWorld, body: usize) -> [f64; 2] {
    let client = world.client().expect("wire client");
    let args = BodyRangeBoxArgs {
        body_index: wire_index(body),
        precise: true,
        ..Default::default()
    };
    let bounds = client.body().range_box(&args).expect("body.rangeBox");
    let (min, max) = (bounds.min.expect("min"), bounds.max.expect("max"));
    [(min[0] + max[0]) / 2.0, (min[1] + max[1]) / 2.0]
}

#[when("I choose the block as the base and both cylinders as tools")]
fn choose_block_and_both_cylinders(world: &mut BddWorld) {
    select_block_and_tools(world, 2);
}

#[then("Combine shows one base solid and two tool solids")]
fn combine_shows_one_base_and_two_tools(world: &mut BddWorld) {
    assert_selections(world, "1/1", "2 (min 1)");
}

#[then("OK is available")]
fn ok_is_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given("Combine is open with the block as base and both cylinders as tools")]
fn combine_open_with_block_and_both_cylinders(world: &mut BddWorld) {
    open_combine_with(world, 2);
}

#[given("Keep Toolbodies is unchecked")]
fn keep_toolbodies_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Keep Toolbody"], false);
}

#[when("I select the second Boolean option and click OK")]
fn select_cut_and_click_ok(world: &mut BddWorld) {
    panel::press(world, "Cut", "radio button");
    accept_healthy(world);
}

#[then("Combine1 appears and the Solid Bodies folder shows one solid")]
fn combine1_appears_and_one_solid_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Combine1"], true);
    expect::solid_count(world, 1);
}

#[when("I reopen Combine1")]
fn reopen_combine1_step(world: &mut BddWorld) {
    panel::reopen(world, "Combine1", "Combine");
}

#[then("the dialog shows one base, two tools, the second option, and Keep Toolbodies unchecked")]
fn verify_two_tool_cut_reopened(world: &mut BddWorld) {
    assert_selections(world, "1/1", "2 (min 1)");
    expect::widget_checked(world, &["Cut"], true);
    expect::widget_checked(world, &["Keep Toolbody"], false);
}

#[given(
    "the user creates Combine1 using the second Boolean option with the block as base, both cylinders as tools, and Keep Toolbodies unchecked"
)]
fn create_combine1_cut_two_tools_step(world: &mut BddWorld) {
    open_combine_with(world, 2);
    select_cut_and_click_ok(world);
}

#[when("I select the third Boolean option and click OK")]
fn select_intersect_and_click_ok(world: &mut BddWorld) {
    panel::press(world, "Intersect", "radio button");
    panel::press(world, "OK", "button");
}

#[when("I clear the base selection")]
fn clear_base_selection(world: &mut BddWorld) {
    panel::clear(world, "Base");
}

#[then("Basebody requests a solid and OK is disabled")]
fn basebody_requests_solid_ok_disabled(world: &mut BddWorld) {
    assert_selections(world, "0/1", "1 (min 1)");
    expect::text_shown(world, &["base_body: expected at least 1 selection(s)"]);
    expect::widget_enabled(world, &["OK"], false);
}

#[when("I clear the tool selection")]
fn clear_tool_selection(world: &mut BddWorld) {
    panel::clear(world, "Toolbody");
}

#[then("Toolbodies requests solids")]
fn toolbodies_requests_solids(world: &mut BddWorld) {
    assert_selections(world, "0/1", "0 (min 1)");
    expect::text_shown(world, &["tool_bodies: expected at least 1 selection(s)"]);
}

#[when("I cancel and reopen Combine1")]
fn cancel_and_reopen_combine1(world: &mut BddWorld) {
    panel::cancel(world, "Combine");
    panel::reopen(world, "Combine1", "Combine");
}

#[then("the base and tool each show one solid")]
fn base_and_tool_each_show_one_solid(world: &mut BddWorld) {
    assert_selections(world, "1/1", "1 (min 1)");
}

#[then("the Combine panel closes")]
fn combine_panel_closes(world: &mut BddWorld) {
    expect::panel_open(world, &["Combine", "Edit Combine"], false);
}
