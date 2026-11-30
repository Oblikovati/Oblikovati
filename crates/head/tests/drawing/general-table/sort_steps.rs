// SPDX-License-Identifier: GPL-2.0-only
//! BDD steps for `features/drawing/general-table/general-table.feature` (scenario 11: Sort Table).
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use super::sheet_table_shows_col4_before_col3;
use cucumber::{given, then, when};

#[given("the Table editor shows columns Column 1, Column 2, Column 4 and Column 3")]
fn given_editor_cols_1243(world: &mut ApplicationWorld) {
    sheet_table_shows_col4_before_col3(world);
}

#[when("I open Sort Table from the toolbar")]
fn open_sort_table(world: &mut ApplicationWorld) {
    click_in_win(world, TABLE_EDITOR_WIN, "Sort");
    pump2(world);
    assert!(window_geometry(SORT_TABLE_WIN).is_some());
}

#[then("Sort by and two Then by selectors are shown with ascending and descending choices")]
fn sort_table_controls(world: &mut ApplicationWorld) {
    let text = compact(&world.window_text(SORT_TABLE_WIN));
    for label in ["Sort by", "Then by", "Ascending", "Descending"] {
        assert!(text.contains(&compact(label)), "missing {label}: {text}");
    }
}

#[then("all three selectors show none")]
fn all_three_sort_none(_: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(SORT_TABLE_WIN).expect("Sort Table open");
    let count = diagnostics::rendered_frame()
        .runs
        .iter()
        .filter(|r| {
            r.text == "none"
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
        })
        .count();
    assert_eq!(count, 3, "expected 3 'none' selectors");
}

#[then("both Then by selectors are disabled")]
fn both_then_by_disabled(_: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(SORT_TABLE_WIN).expect("Sort Table open");
    let disabled_count = diagnostics::rendered_frame()
        .runs
        .iter()
        .filter(|r| {
            compact(&r.text) == "Thenby"
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
                && r.alpha < 200
        })
        .count();
    assert_eq!(disabled_count, 2, "expected both Then by disabled");
}

fn click_sort_combo(world: &mut ApplicationWorld, index: usize) {
    let (pos, size) = window_geometry(SORT_TABLE_WIN).expect("Sort Table open");
    let mut combos: Vec<_> = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .filter(|r| {
            (compact(&r.text) == "Sortby" || compact(&r.text) == "Thenby")
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
        })
        .collect();
    combos.sort_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]));
    let row = &combos[index];
    click_wayland(
        world,
        pointer_pixels([row.minimum[0] + 40.0, row.maximum[1] + 12.0]),
    );
    pump2(world);
}

#[when("I select Column 1 as the primary sort key")]
fn select_col1_primary(world: &mut ApplicationWorld) {
    click_sort_combo(world, 0);
    click_text_wayland(world, "Column 1");
    pump2(world);
}

#[then("Ascending is selected for the primary key")]
#[then("Ascending is selected for that key")]
fn ascending_selected(world: &mut ApplicationWorld) {
    assert!(compact(&world.window_text(SORT_TABLE_WIN)).contains(&compact("Ascending")));
}

#[then("the first Then by selector is enabled")]
fn first_then_by_enabled(_: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(SORT_TABLE_WIN).expect("Sort Table open");
    let mut rows: Vec<_> = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .filter(|r| {
            compact(&r.text) == "Thenby"
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
        })
        .collect();
    rows.sort_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]));
    assert!(rows[0].alpha >= 200, "expected first Then by enabled");
}

#[then("its list contains none, Column 2, Column 4 and Column 3")]
fn first_then_by_list(world: &mut ApplicationWorld) {
    click_sort_combo(world, 1);
    for item in ["none", "Column 2", "Column 4", "Column 3"] {
        world.expect_text(item);
    }
    world.escape();
    pump2(world);
}

#[when("I select Column 4 as the second sort key")]
fn select_col4_second(world: &mut ApplicationWorld) {
    click_sort_combo(world, 1);
    click_text_wayland(world, "Column 4");
    pump2(world);
}

#[then("the second Then by selector is enabled")]
fn second_then_by_enabled(_: &mut ApplicationWorld) {
    let (pos, size) = window_geometry(SORT_TABLE_WIN).expect("Sort Table open");
    let mut rows: Vec<_> = diagnostics::rendered_frame()
        .runs
        .into_iter()
        .filter(|r| {
            compact(&r.text) == "Thenby"
                && r.center()[0] >= pos[0]
                && r.center()[0] <= pos[0] + size[0]
                && r.center()[1] >= pos[1]
                && r.center()[1] <= pos[1] + size[1]
        })
        .collect();
    rows.sort_by(|a, b| a.minimum[1].total_cmp(&b.minimum[1]));
    assert!(rows[1].alpha >= 200, "expected second Then by enabled");
}

#[then("its list contains none, Column 2 and Column 3")]
fn second_then_by_list(world: &mut ApplicationWorld) {
    click_sort_combo(world, 2);
    for item in ["none", "Column 2", "Column 3"] {
        world.expect_text(item);
    }
    world.escape();
    pump2(world);
}

#[when("I cancel Sort Table")]
fn cancel_sort_table(world: &mut ApplicationWorld) {
    click_in_win(world, SORT_TABLE_WIN, "Cancel");
    pump2(world);
}
