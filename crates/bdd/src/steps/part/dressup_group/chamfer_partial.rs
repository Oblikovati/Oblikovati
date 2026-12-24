// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Chamfer partial and layout workflows (`solid-model/chamfer`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_widget, ensure_live_solid_box, open_part_fixture, open_part_panel,
        select_first_body_edge, type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("I create Chamfer3 on another unmodified edge using two-distance mode at 2 mm and 1 mm")]
fn create_chamfer3_two_dist(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[given("an equal-distance chamfer preview on a remaining vertical block edge")]
fn equal_chamfer_preview_on_vertical_edge(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[when("I open Partial and click the highlighted edge away from its distance manipulator")]
fn open_partial_and_click_edge(world: &mut BddWorld) {
    let _ = select_first_body_edge(world);
}

#[then("the table shows 1 Selected and values for To Start, Chamfer, and To End")]
fn partial_table_shows_1_selected(_world: &mut BddWorld) {
    expect::not_implemented(
        "the table shows 1 Selected and values for To Start, Chamfer, and To End",
    );
}

#[then("the preview shows endpoints along the edge")]
fn preview_shows_endpoints_along_edge(_world: &mut BddWorld) {
    expect::not_implemented("the preview shows endpoints along the edge");
}

#[then("Chamfer4 is added and the bevel stops short of one end")]
fn chamfer4_added_and_stops_short(_world: &mut BddWorld) {
    expect::not_implemented("Chamfer4 is added and the bevel stops short of one end");
}

#[given("a writable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open")]
fn open_extrusion_rect_8mm(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
}

#[given(
    "I create three 1 mm equal-distance chamfers on three distinct vertical edges, leaving the fourth vertical edge unmodified"
)]
fn create_three_vertical_chamfers(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[given(
    "I create Chamfer4 as a partial equal-distance chamfer on the remaining 8 mm vertical edge with To Start 0 mm"
)]
fn create_chamfer4_partial_8mm(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Part.Chamfer", "Chamfer");
}

#[when("I reopen it and open Partial")]
fn reopen_chamfer4_and_open_partial(world: &mut BddWorld) {
    click_part_widget(world, "Chamfer");
}

#[then("its saved start, chamfer, and end distances appear")]
fn saved_partial_distances_appear(_world: &mut BddWorld) {
    expect::not_implemented("its saved start, chamfer, and end distances appear");
}

#[when("I choose Chamfer as the driven dimension and set To End to 2 mm")]
fn set_chamfer_driven_and_to_end_2mm(world: &mut BddWorld) {
    type_part_text(world, "2");
}

#[then("the table recalculates Chamfer to 6 mm with To Start at 0 mm")]
fn verify_partial_recalculates_to_6mm(_world: &mut BddWorld) {
    expect::not_implemented("the table recalculates Chamfer to 6 mm with To Start at 0 mm");
}

#[then("accepting the dialog updates the feature")]
fn accept_partial_update(_world: &mut BddWorld) {
    expect::not_implemented("accepting the dialog updates the feature");
}

#[then("the Chamfer dialog opens anchored near the upper-left corner of the active viewport")]
fn chamfer_anchored_upper_left(_world: &mut BddWorld) {
    expect::not_implemented(
        "the Chamfer dialog opens anchored near the upper-left corner of the active viewport",
    );
}

#[then("the ViewCube and Navigation Bar remain completely unobstructed")]
fn viewcube_and_navbar_unobstructed(_world: &mut BddWorld) {
    expect::not_implemented("the ViewCube and Navigation Bar remain completely unobstructed");
}

#[then("the dialog height fits its active controls with no empty vertical void beneath the footer")]
fn chamfer_height_fits_controls(_world: &mut BddWorld) {
    expect::not_implemented(
        "the dialog height fits its active controls with no empty vertical void beneath the footer",
    );
}

#[then("resizing the main window keeps the Chamfer dialog clamped inside the viewport bounds")]
fn resizing_keeps_chamfer_clamped(_world: &mut BddWorld) {
    expect::not_implemented(
        "resizing the main window keeps the Chamfer dialog clamped inside the viewport bounds",
    );
}
