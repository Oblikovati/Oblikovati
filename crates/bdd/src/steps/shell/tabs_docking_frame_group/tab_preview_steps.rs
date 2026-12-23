// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the picture and the label above a document tab (#4308).

use super::{tab_driver as tabs, tab_window_steps::assert_preview_above};
use crate::{
    input_platform::{PointerAction, dispatch_pointer_action},
    world::BddWorld,
};
use cucumber::{given, then, when};
use tabs::OpenTab;

const SECOND_PART: &str = "fixtures/cad/quick-access-toolbar/PartTwo.opd";
const PROFILE_PART: &str = "fixtures/cad/revolve/revolve-profile.opd";

fn hover(world: &mut BddWorld, place: [i16; 2]) {
    dispatch_pointer_action(&mut world.provenance, PointerAction::Hover, place)
        .expect("move the pointer");
}

fn hover_tab(world: &mut BddWorld, tab: &OpenTab) {
    let node = tabs::tab_node(world, tab);
    hover(world, tabs::center(&node));
}

fn assert_preview(world: &BddWorld, tab: &OpenTab) {
    assert_preview_above(world, &format!("Preview of {}", tab.name), &tab.name);
}

/// The full path of the scenario's own copy of a fixture.
fn saved_path(world: &mut BddWorld, relative: &str) -> String {
    let copy = world.copy_pinned_fixture(relative).expect("fixture copy");
    copy.to_string_lossy().into_owned()
}

#[given("the second part's empty Sketch1 is visible and the first part is active")]
fn second_sketch_visible_first_active(world: &mut BddWorld) {
    let (first, second) = (tabs::opened(world, 0), tabs::opened(world, 1));
    tabs::make_active(world, &second);
    let _ = tabs::await_control(world, "tree item", "Sketch1");
    tabs::make_active(world, &first);
}

#[given("the second part has been saved to a file")]
fn second_is_saved(world: &mut BddWorld) {
    let path = saved_path(world, SECOND_PART);
    let second = tabs::opened(world, 1);
    assert!(
        path.contains(&second.name),
        "expected {second:?} in {path:?}"
    );
}

#[when("the user hovers over the second part's document tab")]
#[when("I hover over the second part's document tab")]
fn hover_second_tab(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    hover_tab(world, &second);
}

#[when("the user hovers over the active part's document tab")]
#[when("I hover over the active part's document tab")]
fn hover_active_tab(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    hover_tab(world, &part);
}

#[then("a thumbnail of the second part appears above the tab")]
#[then("a thumbnail of the second part's sketch appears above the tab")]
fn second_preview_is_shown(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    assert_preview(world, &second);
}

#[then("a thumbnail of its sketch viewport appears above the tab")]
fn active_preview_is_shown(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    assert_preview(world, &part);
}

/// The label stands above the picture.
fn assert_label_above_picture(world: &BddWorld, label: &str, tab: &OpenTab) -> i16 {
    let picture = tabs::await_control(world, "label", &format!("Preview of {}", tab.name));
    let label = tabs::await_control(world, "label", label);
    let (above, below) = (tabs::center(&label)[1], tabs::center(&picture)[1]);
    assert!(above < below, "expected {label:?} above {picture:?}");
    above
}

#[then("the second part's name appears above the thumbnail")]
fn second_name_is_shown(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    assert_label_above_picture(world, &second.name, &second);
}

fn assert_path_and_name(world: &mut BddWorld, tab: &OpenTab, relative: &str) {
    let path = saved_path(world, relative);
    let path_line = assert_label_above_picture(world, &path, tab);
    let name_line = assert_label_above_picture(world, &tab.name, tab);
    assert!(path_line < name_line, "expected the path above the name");
}

#[then("the preview label displays the saved file's full path and part name on separate lines")]
fn second_label_has_path_and_name(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    assert_path_and_name(world, &second, SECOND_PART);
}

#[then("the preview label displays the saved file's full path and part name")]
fn active_label_has_path_and_name(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    assert_path_and_name(world, &part, PROFILE_PART);
}

#[when("the user moves the pointer away from the tab")]
#[when("I move the pointer away from the tab")]
fn leave_the_tab(world: &mut BddWorld) {
    let tab = tabs::await_control(world, "tab", "Home");
    let [left, top] = tabs::center(&tab);
    hover(world, [left + 300, top - 400]);
}

#[then("the thumbnail and its name disappear")]
fn preview_is_gone(world: &mut BddWorld) {
    let second = tabs::opened(world, 1);
    tabs::await_absent(world, "label", &format!("Preview of {}", second.name));
    tabs::await_absent(world, "label", &second.name);
}
