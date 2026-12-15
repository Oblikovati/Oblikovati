// SPDX-License-Identifier: GPL-2.0-only
//! Live AccessKit and native-input dialog actions for `assembly-constraint-dialog`.

use crate::{
    steps::assembly::helpers::{click_widget_live, ensure_assembly_document, wait_for_widget},
    world::BddWorld,
};

pub(super) use super::actions_commit::{
    accept_dialog, apply_dialog, close_dialog, conflict_choice, open_edit_last,
};

const ASSEMBLY_TYPES: &[&str] = &["Mate", "Angle", "Tangent", "Insert", "Symmetry"];
const MOTION_TYPES: &[&str] = &["Rotation", "Rotation-Translation"];

pub(super) fn type_into_widget(world: &mut BddWorld, widget: &str, text: &str) {
    click_widget_live(world, widget);
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type {text:?} into {widget:?}: {e}"));
    world
        .tap_key("Return")
        .unwrap_or_else(|e| panic!("confirm {widget:?} with Return: {e}"));
}

pub(super) fn click_viewport_point(world: &mut BddWorld, dx: i16, dy: i16) {
    let [cx, cy] = world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds required for viewport pick")
        .center();
    let pos = [cx.saturating_add(dx), cy.saturating_add(dy)];
    world
        .click_at(pos)
        .unwrap_or_else(|e| panic!("click viewport point {pos:?}: {e}"));
}

pub(super) fn open_place_on(world: &mut BddWorld, tab: &str, type_index: u8, solution: u8) {
    ensure_assembly_document(world);
    click_widget_live(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    world.assembly.active_dialog = Some("Place Constraint".into());
    if tab != "Assembly" {
        select_tab(world, tab);
    }
    if type_index > 0 {
        select_type_for_tab(world, tab, type_index);
    }
    if solution > 0 {
        select_solution_for(world, tab, type_index, solution);
    }
}

pub(super) fn select_tab(world: &mut BddWorld, tab: &str) {
    let label = if tab == "ConstraintSet" {
        "Constraint Set"
    } else {
        tab
    };
    click_widget_live(world, label);
}

pub(super) fn select_type_for_tab(world: &mut BddWorld, tab: &str, type_index: u8) {
    let table = if tab == "Motion" {
        MOTION_TYPES
    } else {
        ASSEMBLY_TYPES
    };
    let label = table
        .get(usize::from(type_index))
        .unwrap_or_else(|| panic!("invalid type index {type_index} for tab {tab:?}"));
    click_widget_live(world, label);
}

pub(super) fn select_type(world: &mut BddWorld, type_index: u8) {
    let tab = if world.find_widget("Rotation-Translation").is_ok() {
        "Motion"
    } else {
        "Assembly"
    };
    select_type_for_tab(world, tab, type_index);
}

pub(super) fn select_solution_for(world: &mut BddWorld, tab: &str, type_index: u8, solution: u8) {
    let labels: &[&str] = match (tab, type_index) {
        ("Assembly", 0) => &["Mate", "Flush"],
        ("Assembly", 1) => &[
            "Directed Angle",
            "Undirected Angle",
            "Explicit Reference Vector",
        ],
        ("Assembly", 2) => &["Inside", "Outside"],
        ("Assembly", 3) => &["Opposed", "Aligned"],
        ("Assembly", 4) => &["Solution 1", "Solution 2"],
        ("Motion", _) => &["Forward", "Reverse"],
        _ => return,
    };
    let label = labels
        .get(usize::from(solution))
        .unwrap_or_else(|| panic!("invalid solution {solution} for ({tab:?}, {type_index})"));
    click_widget_live(world, label);
}

const SOLUTION_GROUPS: &[(&str, &[&str])] = &[
    (
        "Explicit Reference Vector",
        &[
            "Directed Angle",
            "Undirected Angle",
            "Explicit Reference Vector",
        ],
    ),
    ("Inside", &["Inside", "Outside"]),
    ("Opposed", &["Opposed", "Aligned"]),
    ("Solution 1", &["Solution 1", "Solution 2"]),
    ("Forward", &["Forward", "Reverse"]),
    ("Flush", &["Mate", "Flush"]),
];

pub(super) fn select_solution(world: &mut BddWorld, solution: u8) {
    let (_, labels) = SOLUTION_GROUPS
        .iter()
        .find(|(probe, _)| world.find_widget(probe).is_ok())
        .expect("no solution button group visible in active constraint dialog");
    let label = labels
        .get(usize::from(solution))
        .unwrap_or_else(|| panic!("invalid solution index {solution} for {labels:?}"));
    click_widget_live(world, label);
}

pub(super) fn set_expanded(world: &mut BddWorld, expanded: bool) {
    let is_expanded = world.find_widget("Limits").is_ok();
    if is_expanded == expanded {
        return;
    }
    let toggle = if expanded { ">>" } else { "<<" };
    click_widget_live(world, toggle);
}

pub(super) fn set_multiselect(world: &mut BddWorld, multi: bool) {
    click_widget_live(world, "v");
    let item = if multi {
        "Multiselect"
    } else {
        "Single Selection"
    };
    click_widget_live(world, item);
}

pub(super) fn set_active_selector(world: &mut BddWorld, sel: usize) {
    let label = (sel + 1).to_string();
    click_widget_live(world, &label);
}

pub(super) fn pick_browser_reference(world: &mut BddWorld, label: &str) {
    click_widget_live(world, label);
}

pub(super) fn pick_viewport_reference(world: &mut BddWorld, dx: i16, dy: i16) {
    click_viewport_point(world, dx, dy);
}

pub(super) fn active_value_label(world: &BddWorld) -> &'static str {
    for label in ["Offset", "Angle", "Ratio", "Distance"] {
        if world.find_widget(label).is_ok() {
            return label;
        }
    }
    panic!("expected Offset, Angle, Ratio, or Distance input in constraint dialog")
}

pub(super) fn set_value_text(world: &mut BddWorld, text: &str) {
    let label = active_value_label(world);
    type_into_widget(world, label, text);
}

pub(super) fn set_max_enabled(world: &mut BddWorld, _enabled: bool) {
    click_widget_live(world, "Maximum");
}

pub(super) fn set_min_enabled(world: &mut BddWorld, _enabled: bool) {
    click_widget_live(world, "Minimum");
}

pub(super) fn set_max_text(world: &mut BddWorld, text: &str) {
    type_into_widget(world, "Maximum", text);
}

pub(super) fn set_min_text(world: &mut BddWorld, text: &str) {
    type_into_widget(world, "Minimum", text);
}

pub(super) fn set_use_resting(world: &mut BddWorld, _enabled: bool) {
    let label = if world.find_widget("Use Angle As Resting Position").is_ok() {
        "Use Angle As Resting Position"
    } else {
        "Use Offset As Resting Position"
    };
    click_widget_live(world, label);
}

pub(super) fn set_suppress(world: &mut BddWorld, _suppress: bool) {
    click_widget_live(world, "Suppress");
}

pub(super) fn set_name(world: &mut BddWorld, name: &str) {
    type_into_widget(world, "Name", name);
}

pub(super) fn acknowledge_warning(world: &mut BddWorld) {
    click_widget_live(world, "OK");
}
