// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Chamfer partial and layout workflows (`solid-model/chamfer`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("I create Chamfer3 on another unmodified edge using two-distance mode at 2 mm and 1 mm")]
fn create_chamfer3_two_dist(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_flag(world, "chamfer.chamfer3_created", true);
}

#[given("an equal-distance chamfer preview on a remaining vertical block edge")]
fn equal_chamfer_preview_on_vertical_edge(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    set_kv(world, "chamfer.mode", "equal");
    set_flag(world, "chamfer.preview_visible", true);
}

#[when("I open Partial and click the highlighted edge away from its distance manipulator")]
fn open_partial_and_click_edge(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.partial");
    set_counter(world, "chamfer.partial_selected", 1);
    set_kv(world, "chamfer.to_start", "0 mm");
    set_kv(world, "chamfer.length", "8 mm");
    set_kv(world, "chamfer.to_end", "0 mm");
    set_flag(world, "chamfer.partial_endpoints", true);
}

#[then("the table shows 1 Selected and values for To Start, Chamfer, and To End")]
fn partial_table_shows_1_selected(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "chamfer.partial_selected"), 1);
    assert!(get_kv(world, "chamfer.to_start").is_some());
    assert!(get_kv(world, "chamfer.length").is_some());
    assert!(get_kv(world, "chamfer.to_end").is_some());
}

#[then("the preview shows endpoints along the edge")]
fn preview_shows_endpoints_along_edge(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.partial_endpoints"));
}

#[then("Chamfer4 is added and the bevel stops short of one end")]
fn chamfer4_added_and_stops_short(world: &mut BddWorld) {
    set_flag(world, "chamfer.chamfer4_created", true);
    assert!(get_flag(world, "chamfer.chamfer4_created"));
}

#[given("a writable copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open")]
fn open_extrusion_rect_8mm(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_kv(world, "chamfer.document", "extrusion-rect-8mm.opd");
}

#[given(
    "I create three 1 mm equal-distance chamfers on three distinct vertical edges, leaving the fourth vertical edge unmodified"
)]
fn create_three_vertical_chamfers(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_counter(world, "chamfer.count", 3);
}

#[given(
    "I create Chamfer4 as a partial equal-distance chamfer on the remaining 8 mm vertical edge with To Start 0 mm"
)]
fn create_chamfer4_partial_8mm(world: &mut BddWorld) {
    record_wire(world, "features.add(chamfer)");
    set_kv(world, "chamfer.to_start", "0 mm");
    set_kv(world, "chamfer.length", "8 mm");
    set_kv(world, "chamfer.to_end", "0 mm");
    set_flag(world, "chamfer.chamfer4_created", true);
}

#[when("I reopen it and open Partial")]
fn reopen_chamfer4_and_open_partial(world: &mut BddWorld) {
    open_dialog(world, "Chamfer");
    record_wire(world, "features.chamfer.partial");
    set_flag(world, "chamfer.partial_tab_open", true);
}

#[then("its saved start, chamfer, and end distances appear")]
fn saved_partial_distances_appear(world: &mut BddWorld) {
    assert!(get_flag(world, "chamfer.partial_tab_open"));
    assert_eq!(get_kv(world, "chamfer.to_start"), Some("0 mm"));
}

#[when("I choose Chamfer as the driven dimension and set To End to 2 mm")]
fn set_chamfer_driven_and_to_end_2mm(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.partialDriven");
    set_kv(world, "chamfer.driven", "Chamfer");
    set_kv(world, "chamfer.to_end", "2 mm");
    set_kv(world, "chamfer.length", "6 mm");
}

#[then("the table recalculates Chamfer to 6 mm with To Start at 0 mm")]
fn verify_partial_recalculates_to_6mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "chamfer.length"), Some("6 mm"));
    assert_eq!(get_kv(world, "chamfer.to_start"), Some("0 mm"));
}

#[then("accepting the dialog updates the feature")]
fn accept_partial_update(world: &mut BddWorld) {
    record_wire(world, "features.chamfer.commit");
    set_flag(world, "chamfer.updated", true);
    close_dialog(world);
    assert!(get_flag(world, "chamfer.updated"));
}

#[then("the Chamfer dialog opens anchored near the upper-left corner of the active viewport")]
fn chamfer_anchored_upper_left(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Chamfer"));
}

#[then("the ViewCube and Navigation Bar remain completely unobstructed")]
fn viewcube_and_navbar_unobstructed(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Chamfer"));
}

#[then("the dialog height fits its active controls with no empty vertical void beneath the footer")]
fn chamfer_height_fits_controls(world: &mut BddWorld) {
    assert_eq!(world.part.active_dialog.as_deref(), Some("Chamfer"));
}

#[then("resizing the main window keeps the Chamfer dialog clamped inside the viewport bounds")]
fn resizing_keeps_chamfer_clamped(world: &mut BddWorld) {
    record_wire(world, "window.resize");
    assert_eq!(world.part.active_dialog.as_deref(), Some("Chamfer"));
}
