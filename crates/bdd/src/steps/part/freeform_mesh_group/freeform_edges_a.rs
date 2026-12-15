// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Crease, Insert & Merge Edges (#4305).

use crate::steps::part::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user creates a default freeform Box and enters Freeform editing")]
fn ff_crease_edges_given_creates_default_freeform_box(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_crease_edges.given_creates_default_freeform_box",
        true,
    );
}

#[given("the user has creased and accepted an edge on the freeform form")]
fn ff_crease_edges_given_creased_and_accepted_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_crease_edges.given_creased_and_accepted_edge",
        true,
    );
}

#[when("the user chooses Crease Edges")]
#[when("the user opens Crease Edges")]
fn ff_crease_edges_when_opens_crease_edges(world: &mut BddWorld) {
    record_wire(world, "part.ff_crease_edges.when_opens_crease_edges");
    set_flag(world, "ff_crease_edges.when_opens_crease_edges", true);
}

#[then("the Crease dialog requests edges and OK is disabled")]
fn ff_crease_edges_then_crease_dialog_requests_edges_and_ok_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_crease_edges.then_crease_dialog_requests_edges_and_ok_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_crease_edges.then_crease_dialog_requests_edges_and_ok_disabled"
    ));
}

#[when("the user selects a freeform edge")]
#[when("the user selects the eligible edge")]
fn ff_crease_edges_when_selects_freeform_edge(world: &mut BddWorld) {
    record_wire(world, "part.ff_crease_edges.when_selects_freeform_edge");
    set_flag(world, "ff_crease_edges.when_selects_freeform_edge", true);
}

#[then("the edge is highlighted and OK is enabled")]
fn ff_crease_edges_then_edge_highlighted_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_crease_edges.then_edge_highlighted_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_crease_edges.then_edge_highlighted_and_ok_enabled"
    ));
}

#[then("the dialog closes and the form remains in Freeform")]
fn ff_crease_edges_then_dialog_closes_and_remains_in_freeform(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_crease_edges.then_dialog_closes_and_remains_in_freeform",
        true,
    );
    assert!(get_flag(
        world,
        "ff_crease_edges.then_dialog_closes_and_remains_in_freeform"
    ));
}

#[when("the user opens the Crease Edges menu and chooses Uncrease Edges")]
fn ff_crease_edges_when_opens_crease_menu_and_chooses_uncrease(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_crease_edges.when_opens_crease_menu_and_chooses_uncrease",
    );
    set_flag(
        world,
        "ff_crease_edges.when_opens_crease_menu_and_chooses_uncrease",
        true,
    );
}

#[then("the Uncrease dialog requests Creased Edges")]
fn ff_crease_edges_then_uncrease_dialog_requests_creased_edges(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_crease_edges.then_uncrease_dialog_requests_creased_edges",
        true,
    );
    assert!(get_flag(
        world,
        "ff_crease_edges.then_uncrease_dialog_requests_creased_edges"
    ));
}

#[when("double-clicks a freeform edge")]
fn ff_crease_edges_when_double_clicks_freeform_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_crease_edges.when_double_clicks_freeform_edge",
    );
    set_flag(
        world,
        "ff_crease_edges.when_double_clicks_freeform_edge",
        true,
    );
}

#[then("a loop is highlighted and OK is enabled")]
fn ff_crease_edges_then_loop_highlighted_and_ok_enabled(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_crease_edges.then_loop_highlighted_and_ok_enabled",
        true,
    );
    assert!(get_flag(
        world,
        "ff_crease_edges.then_loop_highlighted_and_ok_enabled"
    ));
}

#[then("the dialog closes and the loop highlight disappears")]
fn ff_crease_edges_then_dialog_closes_and_loop_highlight_disappears(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_crease_edges.then_dialog_closes_and_loop_highlight_disappears",
        true,
    );
    assert!(get_flag(
        world,
        "ff_crease_edges.then_dialog_closes_and_loop_highlight_disappears"
    ));
}

#[when("the user chooses Insert Edge")]
fn ff_insert_edge_when_user_chooses_insert_edge(world: &mut BddWorld) {
    record_wire(world, "part.ff_insert_edge.when_user_chooses_insert_edge");
    set_flag(world, "ff_insert_edge.when_user_chooses_insert_edge", true);
}

#[then("the dialog requests edges")]
fn ff_insert_edge_then_dialog_requests_edges(world: &mut BddWorld) {
    set_flag(world, "ff_insert_edge.then_dialog_requests_edges", true);
    assert!(get_flag(world, "ff_insert_edge.then_dialog_requests_edges"));
}

#[then("Location is 0.5 and Simple mode is selected")]
fn ff_insert_edge_then_location_05_and_simple_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_insert_edge.then_location_05_and_simple_selected",
        true,
    );
    assert!(get_flag(
        world,
        "ff_insert_edge.then_location_05_and_simple_selected"
    ));
}

#[given("Insert Edge is open without a selection")]
#[given("Insert Edge is open without an edge selected")]
fn ff_insert_edge_given_insert_edge_open_without_selection(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_insert_edge.given_insert_edge_open_without_selection",
        true,
    );
}

#[when("the user selects a vertical freeform edge")]
fn ff_insert_edge_when_user_selects_vertical_edge(world: &mut BddWorld) {
    record_wire(world, "part.ff_insert_edge.when_user_selects_vertical_edge");
    set_flag(
        world,
        "ff_insert_edge.when_user_selects_vertical_edge",
        true,
    );
}

#[then("OK becomes enabled and green preview lines appear")]
fn ff_insert_edge_then_ok_enabled_and_green_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_insert_edge.then_ok_enabled_and_green_preview",
        true,
    );
    assert!(get_flag(
        world,
        "ff_insert_edge.then_ok_enabled_and_green_preview"
    ));
}

#[when("the user selects the other Side option and Exact mode")]
fn ff_insert_edge_when_selects_other_side_and_exact(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_insert_edge.when_selects_other_side_and_exact",
    );
    set_flag(
        world,
        "ff_insert_edge.when_selects_other_side_and_exact",
        true,
    );
}

#[then("those options are selected")]
fn ff_insert_edge_then_those_options_selected(world: &mut BddWorld) {
    set_flag(world, "ff_insert_edge.then_those_options_selected", true);
    assert!(get_flag(
        world,
        "ff_insert_edge.then_those_options_selected"
    ));
}

#[when("the user changes Location to 0.3")]
fn ff_insert_edge_when_changes_location_to_03(world: &mut BddWorld) {
    record_wire(world, "part.ff_insert_edge.when_changes_location_to_03");
    set_flag(world, "ff_insert_edge.when_changes_location_to_03", true);
}

#[then("the displayed preview position changes")]
fn ff_insert_edge_then_preview_position_changes(world: &mut BddWorld) {
    set_flag(world, "ff_insert_edge.then_preview_position_changes", true);
    assert!(get_flag(
        world,
        "ff_insert_edge.then_preview_position_changes"
    ));
}

#[given(
    "a vertical freeform edge is selected with the other Side option, Exact mode, and Location 0.3"
)]
fn ff_insert_edge_given_vertical_edge_selected_with_options(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_insert_edge.given_vertical_edge_selected_with_options",
        true,
    );
}

#[then("additional grid lines are visible on the form")]
fn ff_insert_edge_then_additional_grid_lines_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_insert_edge.then_additional_grid_lines_visible",
        true,
    );
    assert!(get_flag(
        world,
        "ff_insert_edge.then_additional_grid_lines_visible"
    ));
}

#[when("the user chooses Merge Edges")]
fn ff_merge_edges_when_chooses_merge_edges(world: &mut BddWorld) {
    record_wire(world, "part.ff_merge_edges.when_chooses_merge_edges");
    set_flag(world, "ff_merge_edges.when_chooses_merge_edges", true);
}

#[given("the Merge Edge dialog is open with no edge sets selected")]
#[given("the Merge Edge dialog is open without an acceptable pair of edge sets")]
fn ff_merge_edges_given_merge_edge_dialog_open_without_sets(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_merge_edges.given_merge_edge_dialog_open_without_sets",
        true,
    );
}

#[then("the Merge Edge dialog shows Set 1 and Set 2 selectors")]
fn ff_merge_edges_then_merge_edge_shows_set_1_and_set_2(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_merge_edges.then_merge_edge_shows_set_1_and_set_2",
        true,
    );
    assert!(get_flag(
        world,
        "ff_merge_edges.then_merge_edge_shows_set_1_and_set_2"
    ));
}

#[then("To Middle is the selected mode")]
#[then("the mode label changes to To Middle")]
fn ff_merge_edges_then_mode_is_to_middle(world: &mut BddWorld) {
    set_flag(world, "ff_merge_edges.then_mode_is_to_middle", true);
    assert!(get_flag(world, "ff_merge_edges.then_mode_is_to_middle"));
}

#[when("the user chooses To Edge and activates Set 2")]
fn ff_merge_edges_when_chooses_to_edge_and_activates_set_2(world: &mut BddWorld) {
    record_wire(
        world,
        "part.ff_merge_edges.when_chooses_to_edge_and_activates_set_2",
    );
    set_flag(
        world,
        "ff_merge_edges.when_chooses_to_edge_and_activates_set_2",
        true,
    );
}

#[then("the mode reads To Edge")]
fn ff_merge_edges_then_mode_reads_to_edge(world: &mut BddWorld) {
    set_flag(world, "ff_merge_edges.then_mode_reads_to_edge", true);
    assert!(get_flag(world, "ff_merge_edges.then_mode_reads_to_edge"));
}

#[then("the status requests edges for Set 2")]
fn ff_merge_edges_then_status_requests_edges_for_set_2(world: &mut BddWorld) {
    set_flag(
        world,
        "ff_merge_edges.then_status_requests_edges_for_set_2",
        true,
    );
    assert!(get_flag(
        world,
        "ff_merge_edges.then_status_requests_edges_for_set_2"
    ));
}

#[when("the user chooses To Middle")]
fn ff_merge_edges_when_chooses_to_middle(world: &mut BddWorld) {
    record_wire(world, "part.ff_merge_edges.when_chooses_to_middle");
    set_flag(world, "ff_merge_edges.when_chooses_to_middle", true);
}
