// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Sort Table in `general_table`.

use super::{
    SORT_TABLE_DIALOG, TABLE_EDITOR_DIALOG, click_dialog_button,
    steps::sheet_table_shows_col4_before_col3,
};
use crate::{
    steps::{
        drawing::helpers::{click_menu_item_live, click_widget_live, wait_for_widget},
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn then_by_nodes(world: &BddWorld) -> Vec<crate::a11y::A11yNode> {
    world
        .query_widgets()
        .unwrap_or_default()
        .into_iter()
        .filter(|n| n.name == "Then by")
        .collect()
}

#[given("the Table editor shows columns Column 1, Column 2, Column 4 and Column 3")]
fn given_editor_cols_1243(world: &mut BddWorld) {
    sheet_table_shows_col4_before_col3(world);
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}

#[when("I open Sort Table from the toolbar")]
fn open_sort_table(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sort");
    let _ = wait_for_widget(world, SORT_TABLE_DIALOG);
}

#[then("Sort by and two Then by selectors are shown with ascending and descending choices")]
fn sort_table_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Sort by");
    assert!(
        then_by_nodes(world).len() >= 2,
        "expected two Then by selectors"
    );
    let _ = wait_for_widget(world, "Ascending");
    let _ = wait_for_widget(world, "Descending");
}

#[then("all three selectors show none")]
fn all_three_sort_none(world: &mut BddWorld) {
    expect::field_value(world, "Sort by", "none");
    let keys = then_by_nodes(world);
    assert!(keys.iter().all(|key| key.value == "none"), "{keys:?}");
}

#[then("both Then by selectors are disabled")]
fn both_then_by_disabled(world: &mut BddWorld) {
    let nodes = then_by_nodes(world);
    assert!(nodes.len() >= 2 && nodes.iter().all(|n| !n.enabled));
}

#[when("I select Column 1 as the primary sort key")]
fn select_col1_primary(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Sort by");
    click_menu_item_live(world, "Column 1");
}

#[then("Ascending is selected for the primary key")]
#[then("Ascending is selected for that key")]
fn ascending_selected(world: &mut BddWorld) {
    expect::radio_chosen(world, "Ascending");
}

#[then("the first Then by selector is enabled")]
fn first_then_by_enabled(world: &mut BddWorld) {
    let nodes = then_by_nodes(world);
    assert!(nodes.first().is_some_and(|n| n.enabled));
}

#[then("its list contains none, Column 2, Column 4 and Column 3")]
fn first_then_by_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Then by");
    for label in ["none", "Column 2", "Column 4", "Column 3"] {
        let _ = wait_for_widget(world, label);
    }
}

#[when("I select Column 4 as the second sort key")]
fn select_col4_second(world: &mut BddWorld) {
    click_menu_item_live(world, "Column 4");
}

#[then("the second Then by selector is enabled")]
fn second_then_by_enabled(world: &mut BddWorld) {
    let nodes = then_by_nodes(world);
    assert!(nodes.get(1).is_some_and(|n| n.enabled));
}

#[then("its list contains none, Column 2 and Column 3")]
fn second_then_by_list(world: &mut BddWorld) {
    let second = then_by_nodes(world)
        .into_iter()
        .nth(1)
        .expect("second Then by");
    let pos = second.center().expect("second Then by bounds");
    world.click_at(pos).expect("open second Then by combo");
    for label in ["none", "Column 2", "Column 3"] {
        let _ = wait_for_widget(world, label);
    }
    click_menu_item_live(world, "none");
}

#[when("I cancel Sort Table")]
fn cancel_sort_table(world: &mut BddWorld) {
    click_dialog_button(world, "Cancel");
    let _ = wait_for_widget(world, TABLE_EDITOR_DIALOG);
}
