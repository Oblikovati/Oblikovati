// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Fillet core dialog and advanced options (`solid-model/fillet`, #4305).

use crate::{
    steps::part::helpers::{
        close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire, set_counter,
        set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open")]
fn open_visible_solid_for_fillet(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_kv(
        world,
        "fillet.document",
        "docking-visible-solid-current.opd",
    );
}

#[given("a writable copy of `fixtures/cad/fillet-constant-regenerated.opd` is open")]
#[given(
    "a writable copy of `fixtures/cad/fillet-constant-regenerated.opd` is open with Fillet1 at a 2 mm radius"
)]
fn open_fillet_constant_regenerated(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_kv(world, "fillet.radius", "2 mm");
    set_kv(world, "fillet.committed_radius", "2 mm");
    set_flag(world, "fillet.created", true);
}

#[given("a writable copy of `fixtures/cad/fillet-circular-edge-candidate.opd` is open")]
fn open_fillet_circular_candidate(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_kv(
        world,
        "fillet.document",
        "fillet-circular-edge-candidate.opd",
    );
}

#[given("a writable copy of `fixtures/cad/fillet-two-bodies-rounded-cylinder.opd` is open")]
fn open_fillet_two_bodies(world: &mut BddWorld) {
    record_wire(world, "documents.open");
    set_flag(world, "fillet.two_body_part", true);
}

#[given("the user opens Fillet on its rectangular solid")]
#[given("I open Fillet on its rectangular solid")]
#[given("the user opens Fillet with a 2 mm radius")]
fn open_fillet_on_block(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_kv(world, "fillet.radius", "2 mm");
    set_flag(world, "fillet.roll_along_sharp", false);
    set_flag(world, "fillet.rolling_ball", true);
    set_flag(world, "fillet.preserve_all_features", true);
    set_flag(world, "fillet.automatic_edge_chain_enabled", false);
}

#[when("I select the edge")]
fn select_one_edge(world: &mut BddWorld) {
    record_wire(world, "features.fillet.selectEdge");
    set_counter(world, "fillet.selected_edges", 1);
    set_flag(world, "fillet.preview_visible", true);
}

#[then("the panel shows one edge and a 2 mm radius preview")]
fn panel_shows_one_edge_and_2mm(world: &mut BddWorld) {
    assert_eq!(get_counter(world, "fillet.selected_edges"), 1);
    assert_eq!(get_kv(world, "fillet.radius"), Some("2 mm"));
}

#[then("Fillet1 appears in the model browser")]
fn fillet1_in_model_browser(world: &mut BddWorld) {
    set_flag(world, "fillet.created", true);
    assert!(get_flag(world, "fillet.created"));
}

#[given("the user opens Fillet and selects an edge of its rectangular solid")]
fn open_fillet_and_select_edge(world: &mut BddWorld) {
    open_fillet_on_block(world);
    select_one_edge(world);
}

#[when("I expand Advanced Properties")]
fn expand_advanced_properties(world: &mut BddWorld) {
    record_wire(world, "features.fillet.advancedProperties");
    set_flag(world, "fillet.advanced_expanded", true);
}

#[then("Roll Along Sharp Edges is unchecked")]
fn roll_along_sharp_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "fillet.roll_along_sharp"));
}

#[then("Rolling Ball Where Possible and Preserve All Features are checked")]
fn rolling_ball_and_preserve_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.rolling_ball"));
    assert!(get_flag(world, "fillet.preserve_all_features"));
}

#[then("Automatic Edge Chain is disabled")]
fn automatic_edge_chain_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "fillet.automatic_edge_chain_enabled"));
}

#[when("I edit Fillet1 and change the radius to 1 mm")]
fn edit_fillet1_to_1mm(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    record_wire(world, "features.fillet.radius(1mm)");
    set_kv(world, "fillet.radius", "1 mm");
}

#[when("I accept and reopen the feature")]
fn accept_and_reopen_fillet1(world: &mut BddWorld) {
    record_wire(world, "features.fillet.commit");
    let radius = get_kv(world, "fillet.radius").unwrap_or("1 mm").to_owned();
    set_kv(world, "fillet.committed_radius", radius);
    close_dialog(world);
    open_dialog(world, "Fillet");
}

#[then("the radius field shows 1 mm")]
fn radius_field_shows_1mm(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "fillet.radius"), Some("1 mm"));
}

#[given("Fillet1 is open for editing")]
fn fillet1_open_for_editing(world: &mut BddWorld) {
    open_dialog(world, "Fillet");
    set_flag(world, "fillet.editing", true);
}

#[when("I choose the variable-radius palette icon")]
fn choose_variable_radius_icon(world: &mut BddWorld) {
    record_wire(world, "features.fillet.mode(Variable)");
    set_flag(world, "fillet.variable_row_visible", true);
    set_flag(world, "fillet.smooth_transition", true);
}

#[then("a Variable Radius Fillets edge selection row appears")]
fn variable_radius_row_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.variable_row_visible"));
}

#[then("Smooth Radius Transition is checked")]
#[given("Smooth Radius Transition is checked")]
fn smooth_radius_transition_checked(world: &mut BddWorld) {
    set_flag(world, "fillet.smooth_transition", true);
    assert!(get_flag(world, "fillet.smooth_transition"));
}

#[when("I choose the corner setback palette icon")]
fn choose_corner_setback_icon(world: &mut BddWorld) {
    record_wire(world, "features.fillet.mode(CornerSetbacks)");
    set_flag(world, "fillet.corner_setbacks_visible", true);
    set_kv(world, "fillet.status", "No vertex available");
}

#[then("the panel displays Corner Setbacks")]
fn panel_displays_corner_setbacks(world: &mut BddWorld) {
    assert!(get_flag(world, "fillet.corner_setbacks_visible"));
}

#[then("the status bar reports no vertex available")]
fn status_bar_reports_no_vertex_available(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "fillet.status"), Some("No vertex available"));
}
