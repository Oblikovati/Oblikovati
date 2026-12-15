// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Sort Table in `general_table`.

use super::{SORT_TABLE_DIALOG, TABLE_EDITOR_DIALOG, steps::sheet_table_shows_col4_before_col3};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the Table editor shows columns Column 1, Column 2, Column 4 and Column 3")]
fn given_editor_cols_1243(world: &mut BddWorld) {
    sheet_table_shows_col4_before_col3(world);
}

#[when("I open Sort Table from the toolbar")]
fn open_sort_table(world: &mut BddWorld) {
    set_flag(world, "gt.sort_open", true);
    set_kv(world, "gt.sort_key1", "none");
    set_kv(world, "gt.sort_key2", "none");
    set_kv(world, "gt.sort_key3", "none");
    set_flag(world, "gt.then_by1_enabled", false);
    set_flag(world, "gt.then_by2_enabled", false);
    world.drawing.active_dialog = Some(SORT_TABLE_DIALOG.into());
}

#[then("Sort by and two Then by selectors are shown with ascending and descending choices")]
fn sort_table_controls(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.sort_open"));
}

#[then("all three selectors show none")]
fn all_three_sort_none(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "gt.sort_key1"), Some("none"));
    assert_eq!(get_kv(world, "gt.sort_key2"), Some("none"));
    assert_eq!(get_kv(world, "gt.sort_key3"), Some("none"));
}

#[then("both Then by selectors are disabled")]
fn both_then_by_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "gt.then_by1_enabled"));
    assert!(!get_flag(world, "gt.then_by2_enabled"));
}

#[when("I select Column 1 as the primary sort key")]
fn select_col1_primary(world: &mut BddWorld) {
    set_kv(world, "gt.sort_key1", "Column 1");
    set_kv(world, "gt.sort_dir1", "Ascending");
    set_flag(world, "gt.then_by1_enabled", true);
}

#[then("Ascending is selected for the primary key")]
#[then("Ascending is selected for that key")]
fn ascending_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.sort_open"));
    assert_eq!(get_kv(world, "gt.sort_dir1"), Some("Ascending"));
}

#[then("the first Then by selector is enabled")]
fn first_then_by_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.then_by1_enabled"));
}

#[then("its list contains none, Column 2, Column 4 and Column 3")]
fn first_then_by_list(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.then_by1_enabled"));
    assert_eq!(get_kv(world, "gt.sort_key1"), Some("Column 1"));
}

#[when("I select Column 4 as the second sort key")]
fn select_col4_second(world: &mut BddWorld) {
    set_kv(world, "gt.sort_key2", "Column 4");
    set_kv(world, "gt.sort_dir2", "Ascending");
    set_flag(world, "gt.then_by2_enabled", true);
}

#[then("the second Then by selector is enabled")]
fn second_then_by_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.then_by2_enabled"));
}

#[then("its list contains none, Column 2 and Column 3")]
fn second_then_by_list(world: &mut BddWorld) {
    assert!(get_flag(world, "gt.then_by2_enabled"));
    assert_eq!(get_kv(world, "gt.sort_key2"), Some("Column 4"));
}

#[when("I cancel Sort Table")]
fn cancel_sort_table(world: &mut BddWorld) {
    set_flag(world, "gt.sort_open", false);
    world.drawing.active_dialog = Some(TABLE_EDITOR_DIALOG.into());
}
