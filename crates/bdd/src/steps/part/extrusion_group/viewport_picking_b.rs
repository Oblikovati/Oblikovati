// SPDX-License-Identifier: GPL-2.0-only
//! The menu and the look of a selected face or edge (#4305, #4432).

use super::viewport_selection::{
    choose_in_menu, has_cue, has_no_toolbar, is_neutral, is_selected, menu_offers,
};
use crate::{
    steps::{
        expect,
        part::{panel, preview_view},
        shell::verify,
        sketch::right_click_free_place,
    },
    world::BddWorld,
};
use cucumber::{then, when};

const FILLET: &str = "Fillet";

#[then("the edge appears bright green while the pointer remains over it")]
#[then("the edge remains highlighted blue while the pointer is away")]
fn then_edge_is_marked(world: &mut BddWorld) {
    is_selected(world, "edge");
}

/// The 2D sketch scenarios have this text also, and their edge is a sketch line.
#[then("the selected edge remains blue while the pointer is away")]
fn then_edge_stays_selected(world: &mut BddWorld) {
    if preview_view::has_picture(world) {
        is_selected(world, "edge");
    } else {
        verify::selection_count(world, 1);
    }
}

#[then("the face remains selected with a blue fill while the pointer is away")]
#[then("the selected face remains blue while the pointer is away")]
fn then_face_is_marked(world: &mut BddWorld) {
    is_selected(world, "face");
}

#[then("the viewport context menu appears")]
fn then_viewport_context_menu_appears(world: &mut BddWorld) {
    expect::menu_open(world, true);
}

#[then("the selection indicator reports 1 Edge")]
fn then_selection_indicator_reports_one_edge(world: &mut BddWorld) {
    has_cue(world, "1. Edge");
}

#[then("the marking menu offers Fillet")]
fn then_marking_menu_offers_fillet(world: &mut BddWorld) {
    menu_offers(world, "button", &[FILLET]);
}

#[then("the marking menu offers Extrude and Select Tangencies")]
fn then_marking_menu_offers_face_commands(world: &mut BddWorld) {
    menu_offers(world, "button", &["Extrude", "Select Tangencies"]);
}

#[then("the context menu offers Export Face As")]
fn then_context_menu_offers_export_face_as(world: &mut BddWorld) {
    menu_offers(world, "list item", &["Export Face As"]);
}

#[then("the context menu offers Look At and Home View")]
fn then_context_menu_offers_look_at_and_home_view(world: &mut BddWorld) {
    menu_offers(world, "list item", &["Look At", "Home View"]);
}

#[when("the user chooses Fillet from the marking menu")]
fn when_choose_fillet_from_marking_menu(world: &mut BddWorld) {
    right_click_free_place(world);
    choose_in_menu(world, FILLET);
}

#[then("the Fillet panel reports 1 Edge and a 2 mm constant radius")]
fn then_fillet_panel_reports_one_edge_and_2mm(world: &mut BddWorld) {
    expect::panel_open(world, &[FILLET], true);
    panel::field_holds(world, "Edges", "1 (min 1)");
    panel::field_holds(world, "Radius", "2 mm");
}

#[then("a fillet preview appears on the selected edge")]
fn then_fillet_preview_appears_on_edge(world: &mut BddWorld) {
    preview_view::shown(world);
}

#[when("the user cancels the Fillet panel")]
fn when_cancel_fillet_panel(world: &mut BddWorld) {
    panel::cancel(world, FILLET);
}

#[then("the panel closes without creating a Fillet feature")]
fn then_fillet_panel_closes_without_feature(world: &mut BddWorld) {
    expect::panel_open(world, &[FILLET], false);
    expect::browser_rows(world, &["Fillet1"], false);
}

#[then("the original solid remains visible")]
fn then_original_solid_remains_visible(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    expect::solid_visible(world);
}

#[then("the edge returns to its neutral appearance")]
fn then_edge_returns_neutral(world: &mut BddWorld) {
    is_neutral(world);
}

/// In a 3D sketch scenario, a point in front of the face becomes the selected item.
#[then("the face returns to its neutral appearance")]
fn then_face_returns_neutral(world: &mut BddWorld) {
    if preview_view::has_picture(world) {
        is_neutral(world);
    } else {
        expect::text_absent(world, &["1. Face"]);
    }
}

#[then("the face is no longer selected")]
#[then("the edge is no longer selected")]
fn then_item_is_no_longer_selected(world: &mut BddWorld) {
    is_neutral(world);
    has_no_toolbar(world);
}
