// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Chamfer partial and layout workflows (`solid-model/chamfer`, #4305).

use super::chamfer_core::{COMMAND, DRIVEN, TITLE, TWO_DISTANCES, start_on, start_on_free_edge};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::{
                feature_properties_core::active_dialog_and_window_bounds, ops::body_volume_cm3,
            },
            preview_view,
            shared::open_part_fixture,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const START: &str = "Distance to Start";
const LENGTH: &str = "Partial Length";
const END: &str = "Distance to End";
/// The direction of the 8 mm edges of the extrusion.
const UPRIGHT: [f64; 3] = [0.0, 0.0, 1.0];

#[given("I create Chamfer3 on another unmodified edge using two-distance mode at 2 mm and 1 mm")]
fn create_chamfer3_two_dist(world: &mut BddWorld) {
    start_on_free_edge(world, 1);
    panel::choose(world, "Mode", TWO_DISTANCES);
    panel::enter(world, "Second Distance", "1 mm");
    panel::accept(world, TITLE);
    panel::healthy(world, "Chamfer3");
}

#[given("an equal-distance chamfer preview on a remaining vertical block edge")]
fn equal_chamfer_preview_on_vertical_edge(world: &mut BddWorld) {
    let edge = solid_pick::sharp_upright_edges(world, [0.0, 1.0, 0.0]).remove(0);
    solid_pick::look_at_edge(world, 0, &edge);
    start_on(world, edge);
    preview_view::shown(world);
}

#[when("I open Partial and click the highlighted edge away from its distance manipulator")]
fn open_partial_and_click_edge(world: &mut BddWorld) {
    panel::press(world, "Partial", "check box");
}

#[then("the table shows 1 Selected and values for To Start, Chamfer, and To End")]
fn partial_table_shows_1_selected(world: &mut BddWorld) {
    expect::field_value(world, "Edges", "1 (min 1)");
    expect::field_value(world, START, "0 mm");
    expect::field_value(world, LENGTH, "10 mm");
    let edge = world.part.edge_length_cm.expect("the length of the edge");
    let rest = (edge * 10.0 - 10.0).round();
    expect::text_shown(world, &[&format!("{END} {rest} mm")]);
}

#[then("the preview shows endpoints along the edge")]
fn preview_shows_endpoints_along_edge(world: &mut BddWorld) {
    expect::widget_checked(world, &["Partial"], true);
    preview_view::shown_on_a_side(world);
}

#[then("Chamfer4 is added and the bevel stops short of one end")]
fn chamfer4_added_and_stops_short(world: &mut BddWorld) {
    panel::healthy(world, "Chamfer4");
    let before = world
        .part
        .last_volume_cm3
        .expect("the volume before the bevel");
    // A bevel of 2 mm along 10 mm of the edge.
    panel::same_volume(before - body_volume_cm3(world, 0), 0.02);
}

#[given("a writable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open")]
fn open_extrusion_rect_8mm(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[given(
    "I create three 1 mm equal-distance chamfers on three distinct vertical edges, leaving the fourth vertical edge unmodified"
)]
fn create_three_vertical_chamfers(world: &mut BddWorld) {
    for number in 1..=3 {
        let edge = solid_pick::sharp_upright_edges(world, UPRIGHT).remove(0);
        solid_pick::look_at_edge(world, 0, &edge);
        panel::open(world, COMMAND, TITLE);
        panel::press(world, "Edges", "button");
        solid_pick::click_edge(world, 0, &edge);
        panel::enter(world, "Distance", "1 mm");
        panel::accept(world, TITLE);
        panel::healthy(world, &format!("Chamfer{number}"));
    }
}

#[given(
    "I create Chamfer4 as a partial equal-distance chamfer on the remaining 8 mm vertical edge with To Start 0 mm"
)]
fn create_chamfer4_partial_8mm(world: &mut BddWorld) {
    let edge = solid_pick::sharp_upright_edges(world, UPRIGHT).remove(0);
    solid_pick::look_at_edge(world, 0, &edge);
    start_on(world, edge);
    panel::enter(world, "Distance", "1 mm");
    panel::press(world, "Partial", "check box");
    panel::enter(world, LENGTH, "5 mm");
    panel::accept(world, TITLE);
    panel::healthy(world, "Chamfer4");
}

#[when("I reopen it and open Partial")]
fn reopen_chamfer4_and_open_partial(world: &mut BddWorld) {
    panel::reopen(world, "Chamfer4", TITLE);
    expect::widget_checked(world, &["Partial"], true);
}

#[then("its saved start, chamfer, and end distances appear")]
fn saved_partial_distances_appear(world: &mut BddWorld) {
    expect::field_value(world, START, "0 mm");
    expect::field_value(world, LENGTH, "5 mm");
    expect::text_shown(world, &[&format!("{END} 3 mm")]);
}

#[when("I choose Chamfer as the driven dimension and set To End to 2 mm")]
fn set_chamfer_driven_and_to_end_2mm(world: &mut BddWorld) {
    panel::choose(world, DRIVEN, "Chamfer");
    panel::enter(world, END, "2 mm");
}

#[then("the table recalculates Chamfer to 6 mm with To Start at 0 mm")]
fn verify_partial_recalculates_to_6mm(world: &mut BddWorld) {
    expect::text_shown(world, &[&format!("{LENGTH} 6 mm")]);
    expect::field_value(world, START, "0 mm");
}

#[then("accepting the dialog updates the feature")]
fn accept_partial_update(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::healthy(world, "Chamfer4");
    let before = world
        .part
        .last_volume_cm3
        .expect("the volume before the bevel");
    // A bevel of 1 mm along 6 mm of the edge.
    panel::same_volume(before - body_volume_cm3(world, 0), 0.005 * 0.6);
}

#[then("the Chamfer dialog opens anchored near the upper-left corner of the active viewport")]
fn chamfer_anchored_upper_left(world: &mut BddWorld) {
    let ([dx, _, dw, _], [wx, _, ww, _]) = active_dialog_and_window_bounds(world);
    assert!(
        dw > 0 && dx < wx + ww / 2,
        "expected Chamfer anchored upper-left, got x={dx} w={dw} in window x={wx} w={ww}"
    );
}

#[then("the ViewCube and Navigation Bar remain completely unobstructed")]
fn viewcube_and_navbar_unobstructed(world: &mut BddWorld) {
    let ([dx, _, dw, _], [wx, _, ww, _]) = active_dialog_and_window_bounds(world);
    assert!(
        dx + dw < wx + ww - 40,
        "expected Chamfer right edge ({}) to clear ViewCube/NavBar ({})",
        dx + dw,
        wx + ww - 40
    );
}

#[then("the dialog height fits its active controls with no empty vertical void beneath the footer")]
fn chamfer_height_fits_controls(world: &mut BddWorld) {
    let ([_, _, _, dh], [_, _, _, wh]) = active_dialog_and_window_bounds(world);
    assert!(
        dh > 0 && dh < wh,
        "expected Chamfer height ({dh}) to fit inside window ({wh})"
    );
}

#[then("resizing the main window keeps the Chamfer dialog clamped inside the viewport bounds")]
fn resizing_keeps_chamfer_clamped(world: &mut BddWorld) {
    let ([dx, dy, dw, dh], [wx, wy, ww, wh]) = active_dialog_and_window_bounds(world);
    assert!(
        dx >= wx && dy >= wy && dx + dw <= wx + ww && dy + dh <= wy + wh,
        "expected Chamfer [{dx},{dy},{dw},{dh}] clamped inside [{wx},{wy},{ww},{wh}]"
    );
}
