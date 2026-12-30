// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `object_visibility` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::gherkin::Step;
use cucumber::{given, then, when};

/// The first seven and the last four entries are the work features of the master switch.
const ALL_ENTRIES: [&str; 16] = [
    "All Workfeatures",
    "Origin Planes",
    "Origin Axes",
    "Origin Points",
    "User Work Planes",
    "User Work Axes",
    "User Work Points",
    "Construction Surfaces",
    "2D Sketches",
    "3D Sketches",
    "Sketch Dimensions",
    "3D Annotations",
    "UCS Triad",
    "UCS Planes",
    "UCS Axes",
    "UCS Points",
];

fn entries(step: &Step) -> Vec<&str> {
    let table = step.table.as_ref().expect("a table of the entries");
    table.rows.iter().flatten().map(String::as_str).collect()
}

fn row_bounds(world: &BddWorld, name: &str) -> [i16; 4] {
    let row = live_controls::await_menu_row(world, name);
    row.bounds
        .unwrap_or_else(|| panic!("{name}: expected an area"))
}

fn expect_marks(world: &BddWorld, names: &[&str], on: bool) {
    for name in names {
        live_controls::expect_mark(world, name, on);
    }
}

fn open_checklist(world: &mut BddWorld) {
    if live_controls::menu_row(world, "All Workfeatures").is_err() {
        click_control(world, "Object Visibility");
    }
    let _ = live_controls::await_menu_row(world, "All Workfeatures");
}

fn toggle_entry(world: &mut BddWorld, name: &str, on: bool) {
    open_checklist(world);
    live_controls::expect_mark(world, name, !on);
    live_controls::click_menu_row(world, name);
    live_controls::expect_mark(world, name, on);
}

#[given("the MCAD Software has a part document open")]
#[given("the MCAD Software has a solid part document open")]
fn given_object_visibility_open_part(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return crate::steps::sketch3d::constraint_ops::given_mcad_has_part_document_open(world);
    }
    crate::steps::shell::shared::open_fixture_doc(
        world,
        "fixtures/cad/docking-visible-solid-current.opd",
    );
    assert_live_window_frame(world);
}

#[given("the View ribbon is selected")]
fn given_object_visibility_view_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    click_control(world, "View");
    assert_live_window_frame(world);
}

#[when("I open Object Visibility")]
fn when_object_visibility_open_checklist(world: &mut BddWorld) {
    click_control(world, "Object Visibility");
}

#[then("a checklist opens beneath the ribbon control")]
fn then_object_visibility_opens_beneath_trigger(world: &mut BddWorld) {
    let trigger = live_controls::await_control(world, "button", "Object Visibility");
    let [left, top, _, height] = trigger.bounds.expect("bounds of Object Visibility");
    let [row_left, row_top, ..] = row_bounds(world, "All Workfeatures");
    assert!(
        row_top >= top + height && (row_left - left).abs() < 60,
        "checklist: expected below [{left}, {top}], got [{row_left}, {row_top}]"
    );
}

#[then("the viewport and model browser remain visible behind the checklist")]
fn then_object_visibility_workspace_remains(world: &mut BddWorld) {
    expect::browser_rows(world, &["Origin"], true);
    expect::solid_visible(world);
}

#[then("the checklist contains the following entries in order:")]
fn then_object_visibility_lists_in_order(world: &mut BddWorld, step: &Step) {
    let names = entries(step);
    let tops: Vec<_> = names
        .iter()
        .map(|name| row_bounds(world, name)[1])
        .collect();
    assert!(
        tops.is_sorted(),
        "expected the order {names:?}, got the tops {tops:?}"
    );
}

#[then("a separator appears before the UCS entries")]
fn then_object_visibility_separates_ucs(world: &mut BddWorld) {
    let top = |name| row_bounds(world, name)[1];
    let [plain, apart] = [
        top("3D Annotations") - top("Sketch Dimensions"),
        top("UCS Triad") - top("3D Annotations"),
    ];
    assert!(
        apart > plain,
        "UCS Triad: expected more space than {plain} px, got {apart} px"
    );
}

#[given("all object visibility entries are checked")]
fn given_object_visibility_starts_checked(world: &mut BddWorld) {
    ensure_live_part(world);
    open_checklist(world);
    expect_marks(world, &ALL_ENTRIES, true);
}

#[given("All Workfeatures and its related categories are unchecked")]
fn given_object_visibility_master_starts_unchecked(world: &mut BddWorld) {
    given_object_visibility_starts_checked(world);
    live_controls::click_menu_row(world, "All Workfeatures");
    expect_marks(world, &ALL_ENTRIES[..7], false);
    expect_marks(world, &ALL_ENTRIES[12..], false);
}

#[when("I uncheck All Workfeatures")]
fn when_object_visibility_uncheck_master(world: &mut BddWorld) {
    toggle_entry(world, "All Workfeatures", false);
}

#[when("I check All Workfeatures")]
fn when_object_visibility_check_master(world: &mut BddWorld) {
    toggle_entry(world, "All Workfeatures", true);
}

#[then("the menu remains open")]
fn then_object_visibility_menu_open(world: &mut BddWorld) {
    let _ = live_controls::await_menu_row(world, "All Workfeatures");
}

#[then("the following entries are unchecked:")]
fn then_object_visibility_listed_unchecked(world: &mut BddWorld, step: &Step) {
    expect_marks(world, &entries(step), false);
}

#[then("the following entries remain checked:")]
fn then_object_visibility_listed_checked(world: &mut BddWorld, step: &Step) {
    expect_marks(world, &entries(step), true);
}

#[then("the related origin, user work-feature, and UCS entries are checked")]
fn then_object_visibility_restored(world: &mut BddWorld) {
    expect_marks(world, &ALL_ENTRIES[..7], true);
    expect_marks(world, &ALL_ENTRIES[12..], true);
}

#[then("the other category checks remain unchanged")]
fn then_object_visibility_others_unchanged(world: &mut BddWorld) {
    expect_marks(world, &ALL_ENTRIES[7..12], true);
}

#[when("I uncheck Origin Planes")]
fn when_object_visibility_toggle_planes(world: &mut BddWorld) {
    toggle_entry(world, "Origin Planes", false);
}

#[then("Origin Planes is unchecked")]
fn then_object_visibility_planes_unchecked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "Origin Planes", false);
}

#[then("All Workfeatures remains checked")]
fn then_object_visibility_master_stays_checked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "All Workfeatures", true);
}

#[then("every other entry remains checked")]
fn then_object_visibility_only_planes_unchecked(world: &mut BddWorld) {
    for name in ALL_ENTRIES.iter().filter(|name| **name != "Origin Planes") {
        live_controls::expect_mark(world, name, true);
    }
}
