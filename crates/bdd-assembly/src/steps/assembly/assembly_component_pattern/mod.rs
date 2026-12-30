// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-pattern` (#4302).

mod create_steps;
mod edit_steps;

use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, click_widget_live, ensure_assembly_document, list_occurrences,
        refresh_assembly_state, wait_for_widget,
    },
    world::BddWorld,
};

pub(super) const CREATE_TITLE: &str = "Pattern Component";
pub(super) const EDIT_TITLE: &str = "Edit Component Pattern";
pub(super) const PATTERN_NAME: &str = "Component Pattern 1:1";

pub(super) fn open_pattern_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if world.find_widget("Feature Pattern Select").is_ok() {
        return;
    }
    let _ = click_widget_live(world, "Pattern");
    let _ = wait_for_widget(world, "Components");
    world.assembly.active_dialog = Some(CREATE_TITLE.into());
}

pub(super) fn expand_origin_if_needed(world: &mut BddWorld) {
    if world.find_widget("X Axis").is_err() && world.find_widget("Origin").is_ok() {
        let _ = click_widget_live(world, "Origin");
        let _ = wait_for_widget(world, "X Axis");
    }
}

pub(super) fn click_tree_arrow(world: &mut BddWorld, label: &str) {
    let node = wait_for_widget(world, label);
    let bounds = node
        .bounds
        .unwrap_or_else(|| panic!("no bounds for {label:?}"));
    let arrow_pt = [
        bounds[0].saturating_add(8),
        bounds[1].saturating_add(bounds[3] / 2),
    ];
    world
        .click_at(arrow_pt)
        .unwrap_or_else(|e| panic!("click tree arrow for {label:?}: {e}"));
}

pub(super) fn ensure_pattern_expanded(world: &mut BddWorld) {
    let _ = wait_for_widget(world, PATTERN_NAME);
    if world.find_widget("Element:1").is_err() {
        click_tree_arrow(world, PATTERN_NAME);
        let _ = wait_for_widget(world, "Element:1");
    }
}

pub(super) fn replace_input_text(world: &mut BddWorld, label: &str, value: &str) {
    let _ = click_widget_live(world, label);
    world.tap_key("End").expect("move cursor to end of input");
    for _ in 0..8 {
        world
            .tap_key("BackSpace")
            .expect("clear input via BackSpace");
    }
    world
        .type_text(value)
        .unwrap_or_else(|e| panic!("type {value:?} into {label:?}: {e}"));
}

/// The number of a field; the program shows "2 mm" also as "2.000 mm".
pub(super) fn assert_input(world: &mut BddWorld, label: &str, expected: f64) {
    let shown = wait_for_widget(world, label).value;
    let number = shown.split_whitespace().next().map(str::parse::<f64>);
    assert_eq!(
        number,
        Some(Ok(expected)),
        "{label}: expected {expected}, got {shown:?}"
    );
}

fn select_seed_layout2(world: &mut BddWorld) {
    let _ = click_widget_live(world, "LayoutComponent:2");
    if world.find_widget("LayoutComponent:2").is_ok() {
        world.assembly.selected_occurrence = Some("LayoutComponent:2".into());
    }
}

/// Sets the column direction (X Axis) and count, plus the row direction (Y Axis) and count
/// when `rows` is given; a column count of 2 is the dialog default and is left untouched.
fn set_rect_pattern_directions(world: &mut BddWorld, cols: usize, rows: Option<usize>) {
    let _ = click_widget_live(world, "Column Direction");
    let _ = click_widget_live(world, "X Axis");
    if cols != 2 {
        replace_input_text(world, "Column Count", &cols.to_string());
    }
    if let Some(row_count) = rows {
        let _ = click_widget_live(world, "Row Direction");
        let _ = click_widget_live(world, "Y Axis");
        replace_input_text(world, "Row Count", &row_count.to_string());
    }
}

/// Confirms the pattern dialog, waits for `form_widget` to close and the pattern to appear,
/// then resyncs the assembly state.
fn commit_pattern_dialog(world: &mut BddWorld, form_widget: &str) {
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, form_widget);
    let _ = wait_for_widget(world, PATTERN_NAME);
    refresh_assembly_state(world);
    world.assembly.active_dialog = None;
}

pub(super) fn create_rect_pattern(
    world: &mut BddWorld,
    cols: usize,
    rows: Option<usize>,
    expanded: bool,
) {
    ensure_assembly_document(world);
    expand_origin_if_needed(world);
    open_pattern_dialog(world);
    select_seed_layout2(world);
    let _ = click_widget_live(world, "Rectangular");
    let _ = wait_for_widget(world, "Column Direction");
    set_rect_pattern_directions(world, cols, rows);
    commit_pattern_dialog(world, "Column Direction");
    if expanded {
        ensure_pattern_expanded(world);
    }
}

pub(super) fn create_fitted_circular_pattern(world: &mut BddWorld) {
    ensure_assembly_document(world);
    expand_origin_if_needed(world);
    open_pattern_dialog(world);
    select_seed_layout2(world);
    let _ = click_widget_live(world, "Circular");
    let _ = wait_for_widget(world, "Placement");
    let _ = click_widget_live(world, "Axis");
    let _ = click_widget_live(world, "Z Axis");
    let _ = click_widget_live(world, "Fitted");
    commit_pattern_dialog(world, "Placement");
    assert!(
        list_occurrences(world).len() >= 5,
        "expected fitted circular pattern occurrences"
    );
}
