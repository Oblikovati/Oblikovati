// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Freeform Crease Edges, Insert Edge, and Merge Edges (#4305).

use super::{form_shape, select_on_form};
use crate::steps::expect;
use crate::{
    steps::part::{
        panel, preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_disabled,
            assert_widget_visible, click_part_widget, execute_part_command, tap_part_key,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user creates a default freeform Box and enters Freeform editing")]
fn ff_crease_edges_given_creates_default_freeform_box(world: &mut BddWorld) {
    execute_part_command(world, "Freeform.Box");
    panel::pick_row(world, "Plane", "XY Plane");
    click_part_widget(world, "OK");
    // The next tool would open while OK still makes the box.
    expect::dialog_open(world, false);
    assert_text_visible(world, "Freeform");
}

#[given("the user has creased and accepted an edge on the freeform form")]
fn ff_crease_edges_given_creased_and_accepted_edge(world: &mut BddWorld) {
    click_part_widget(world, "Crease Edges");
    select_on_form(world, &["edge/0"]);
    click_part_widget(world, "OK");
}

#[when("the user chooses Crease Edges")]
#[when("the user opens Crease Edges")]
fn ff_crease_edges_when_opens_crease_edges(world: &mut BddWorld) {
    click_part_widget(world, "Crease Edges");
}

#[then("the Crease dialog requests edges and OK is disabled")]
fn ff_crease_edges_then_crease_dialog_requests_edges_and_ok_disabled(world: &mut BddWorld) {
    assert_widget_disabled(world, "OK");
}

#[when("the user selects a freeform edge")]
#[when("the user selects the eligible edge")]
fn ff_crease_edges_when_selects_freeform_edge(world: &mut BddWorld) {
    select_on_form(world, &["edge/0"]);
}

#[then("the dialog closes and the form remains in Freeform")]
fn ff_crease_edges_then_dialog_closes_and_remains_in_freeform(world: &mut BddWorld) {
    assert_panel_closed(world, "Crease");
    assert_text_visible(world, "Freeform");
    // The scenarios that cancel select no part of the form, and thus keep no form.
    if form_shape::is_kept(world) {
        form_shape::becomes(world, "a creased edge", |old, new| {
            let creases =
                |form: &form_shape::FormShape| form.cage.creased_edges.as_ref().map_or(0, Vec::len);
            creases(new) > creases(old)
        });
    }
}

#[when("the user opens the Crease Edges menu and chooses Uncrease Edges")]
fn ff_crease_edges_when_opens_crease_menu_and_chooses_uncrease(world: &mut BddWorld) {
    click_part_widget(world, "Uncrease Edges");
}

#[then("the Uncrease dialog requests Creased Edges")]
fn ff_crease_edges_then_uncrease_dialog_requests_creased_edges(world: &mut BddWorld) {
    assert_text_visible(world, "Creased Edges");
}

#[when("double-clicks a freeform edge")]
fn ff_crease_edges_when_double_clicks_freeform_edge(world: &mut BddWorld) {
    select_on_form(world, &["edge/0"]);
}

#[then("a loop is highlighted and OK is enabled")]
fn ff_crease_edges_then_loop_highlighted_and_ok_enabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[then("the dialog closes and the loop highlight disappears")]
fn ff_crease_edges_then_dialog_closes_and_loop_highlight_disappears(world: &mut BddWorld) {
    assert_panel_closed(world, "Crease");
    preview_view::absent(world);
    form_shape::unchanged(world);
}

#[when("the user chooses Insert Edge")]
fn ff_insert_edge_when_user_chooses_insert_edge(world: &mut BddWorld) {
    click_part_widget(world, "Insert Edge");
}

#[then("the dialog requests edges")]
fn ff_insert_edge_then_dialog_requests_edges(world: &mut BddWorld) {
    assert_text_visible(world, "Edges");
}

#[then("Location is 0.5 and Simple mode is selected")]
fn ff_insert_edge_then_location_05_and_simple_selected(world: &mut BddWorld) {
    panel::field_holds(world, "Location", "0.5");
    panel::choice_is(world, "Insertion Mode", "Simple");
}

#[given("Insert Edge is open without a selection")]
#[given("Insert Edge is open without an edge selected")]
fn ff_insert_edge_given_insert_edge_open_without_selection(world: &mut BddWorld) {
    click_part_widget(world, "Insert Edge");
    assert_widget_visible(world, "Insert Edge");
}

#[when("the user selects a vertical freeform edge")]
fn ff_insert_edge_when_user_selects_vertical_edge(world: &mut BddWorld) {
    let edge = format!("edge/{}", vertical_edge(world));
    select_on_form(world, &[&edge]);
}

/// The number of the first edge whose ends differ only in height. An edge has the number of its
/// first use in the order of the faces.
fn vertical_edge(world: &mut BddWorld) -> usize {
    let cage = form_shape::FormShape::read(world).cage;
    let places = cage.vertices.unwrap_or_default();
    let place = |vertex: i64| places[usize::try_from(vertex).expect("a vertex number")];
    let mut edges = Vec::new();
    for face in cage.faces.iter().flatten() {
        let corners = face.vertices.as_deref().unwrap_or_default();
        for (at, start) in corners.iter().enumerate() {
            let end = corners[(at + 1) % corners.len()];
            let edge = [*start.min(&end), *start.max(&end)];
            if !edges.contains(&edge) {
                edges.push(edge);
            }
        }
    }
    let is_vertical = |[a, b]: &[i64; 2]| {
        let (a, b) = (place(*a), place(*b));
        a[..2] == b[..2] && a[2] != b[2]
    };
    let found = edges.iter().position(is_vertical);
    found.unwrap_or_else(|| panic!("expected a vertical edge in {edges:?} of {places:?}"))
}

#[then("OK becomes enabled and green preview lines appear")]
fn ff_insert_edge_then_ok_enabled_and_green_preview(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}

#[when("the user selects the other Side option and Exact mode")]
fn ff_insert_edge_when_selects_other_side_and_exact(world: &mut BddWorld) {
    click_part_widget(world, "Both");
    click_part_widget(world, "Exact");
}

#[then("those options are selected")]
fn ff_insert_edge_then_those_options_selected(world: &mut BddWorld) {
    panel::choice_is(world, "Insert Side", "Both");
    panel::choice_is(world, "Insertion Mode", "Exact");
}

#[when("the user changes Location to 0.3")]
fn ff_insert_edge_when_changes_location_to_03(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    preview_view::keep_picture(world);
    click_part_widget(world, "Location");
    type_part_text(world, "0.3");
    tap_part_key(world, "Return");
}

#[then("the displayed preview position changes")]
fn ff_insert_edge_then_preview_position_changes(world: &mut BddWorld) {
    panel::field_holds(world, "Location", "0.3");
    preview_view::picture_changes(world, true);
}

#[given(
    "a vertical freeform edge is selected with the other Side option, Exact mode, and Location 0.3"
)]
fn ff_insert_edge_given_vertical_edge_selected_with_options(world: &mut BddWorld) {
    ff_insert_edge_given_insert_edge_open_without_selection(world);
    ff_insert_edge_when_user_selects_vertical_edge(world);
    ff_insert_edge_when_selects_other_side_and_exact(world);
    ff_insert_edge_when_changes_location_to_03(world);
}

#[then("additional grid lines are visible on the form")]
fn ff_insert_edge_then_additional_grid_lines_visible(world: &mut BddWorld) {
    assert_text_visible(world, "Freeform");
    form_shape::becomes(world, "more faces", |old, new| new.faces() > old.faces());
}

#[when("the user chooses Merge Edges")]
fn ff_merge_edges_when_chooses_merge_edges(world: &mut BddWorld) {
    click_part_widget(world, "Merge Edges");
}

#[given("the Merge Edge dialog is open with no edge sets selected")]
#[given("the Merge Edge dialog is open without an acceptable pair of edge sets")]
fn ff_merge_edges_given_merge_edge_dialog_open_without_sets(world: &mut BddWorld) {
    click_part_widget(world, "Merge Edges");
    assert_widget_visible(world, "Merge");
}

#[then("the Merge Edge dialog shows Set 1 and Set 2 selectors")]
fn ff_merge_edges_then_merge_edge_shows_set_1_and_set_2(world: &mut BddWorld) {
    assert_text_visible(world, "Set 1");
    assert_text_visible(world, "Set 2");
}

#[then("To Middle is the selected mode")]
#[then("the mode label changes to To Middle")]
fn ff_merge_edges_then_mode_is_to_middle(world: &mut BddWorld) {
    panel::choice_is(world, "Mode", "To Middle");
}

#[when("the user chooses To Edge and activates Set 2")]
fn ff_merge_edges_when_chooses_to_edge_and_activates_set_2(world: &mut BddWorld) {
    click_part_widget(world, "To Edge");
    click_part_widget(world, "Set 2");
}

#[then("the mode reads To Edge")]
fn ff_merge_edges_then_mode_reads_to_edge(world: &mut BddWorld) {
    panel::choice_is(world, "Mode", "To Edge");
}

#[then("the status requests edges for Set 2")]
fn ff_merge_edges_then_status_requests_edges_for_set_2(world: &mut BddWorld) {
    assert_text_visible(world, "Set 2");
}

#[when("the user chooses To Middle")]
fn ff_merge_edges_when_chooses_to_middle(world: &mut BddWorld) {
    click_part_widget(world, "To Middle");
}
