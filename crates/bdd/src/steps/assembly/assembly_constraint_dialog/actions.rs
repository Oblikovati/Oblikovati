// SPDX-License-Identifier: GPL-2.0-only
//! Live AccessKit and native-input dialog actions for `assembly-constraint-dialog`.

use crate::{
    steps::assembly::helpers::{ensure_assembly_document, wait_for_widget},
    world::BddWorld,
};

/// Center of a widget's `[x, y, w, h]` bounds, where the native-input actions click.
fn bounds_center(b: [i16; 4]) -> [i16; 2] {
    [b[0].saturating_add(b[2] / 2), b[1].saturating_add(b[3] / 2)]
}

/// Waits for the live widget `query` and returns its center; panics when it has no bounds.
fn live_widget_center(world: &BddWorld, query: &str) -> [i16; 2] {
    let node = wait_for_widget(world, query);
    let b = node
        .bounds
        .unwrap_or_else(|| panic!("accessible widget {query:?} has no bounds"));
    bounds_center(b)
}

pub(super) fn click_widget_live(world: &mut BddWorld, query: &str) {
    let pt = live_widget_center(world, query);
    world
        .click_at(pt)
        .unwrap_or_else(|e| panic!("click accessible widget {query:?} at {pt:?}: {e}"));
}

pub(super) fn right_click_widget_fast(world: &mut BddWorld, query: &str) {
    let pt = live_widget_center(world, query);
    world
        .right_click_at(pt)
        .unwrap_or_else(|e| panic!("right-click accessible widget {query:?} at {pt:?}: {e}"));
}

pub(super) fn double_click_widget_fast(world: &mut BddWorld, query: &str) {
    let pt = live_widget_center(world, query);
    world
        .double_click_at(pt)
        .unwrap_or_else(|e| panic!("double-click accessible widget {query:?} at {pt:?}: {e}"));
}

pub(super) use super::actions_commit::{
    accept_dialog, apply_dialog, close_dialog, conflict_choice, open_edit_last,
};

const ASSEMBLY_TYPES: &[&str] = &["Mate", "Angle", "Tangent", "Insert", "Symmetry"];
const MOTION_TYPES: &[&str] = &["Rotation", "Rotation-Translation"];

/// Center of the first live non-button widget named `widget`, when it has bounds.
pub(in crate::steps::assembly) fn input_widget_center(
    world: &BddWorld,
    widget: &str,
) -> Option<[i16; 2]> {
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    let mut named = nodes.iter().filter(|n| {
        n.name.eq_ignore_ascii_case(widget) && n.role != "push button" && n.role != "button"
    });
    // A field can have its name also in a label beside it; a click on the label gives no focus.
    let first = named.clone().next();
    let input = named
        .find(|n| n.role == "text" || n.role == "entry")
        .or(first)?;
    input.bounds.map(bounds_center)
}

fn click_input_widget_live(world: &mut BddWorld, widget: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        if let Some(pt) = input_widget_center(world, widget) {
            world
                .click_at(pt)
                .unwrap_or_else(|e| panic!("click input {widget:?}: {e}"));
            return;
        }
        if std::time::Instant::now() >= deadline {
            click_widget_live(world, widget);
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

pub(in crate::steps::assembly) fn type_into_widget(world: &mut BddWorld, widget: &str, text: &str) {
    click_input_widget_live(world, widget);
    let ctrl = crate::named_key_keysym("ctrl").expect("ctrl keysym");
    let key_a = crate::named_key_keysym("a").expect("a keysym");
    world
        .key_combo(&[ctrl], key_a)
        .unwrap_or_else(|e| panic!("select all in {widget:?}: {e}"));
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type {text:?} into {widget:?}: {e}"));
}

fn live_window_bounds(world: &BddWorld) -> [i16; 4] {
    if let Ok(nodes) = world.query_widgets()
        && let Some(b) = nodes
            .iter()
            .find(|n| n.role == "frame")
            .and_then(|n| n.bounds)
    {
        return b;
    }
    world
        .shell
        .os_window
        .as_ref()
        .expect("live OS window bounds required for viewport pick")
        .bounds
}

pub(super) fn click_viewport_point(world: &mut BddWorld, dx: i16, dy: i16) {
    let win = live_window_bounds(world);
    let min_x = win[0].saturating_add(740);
    let base_x = win[0].saturating_add((win[2] * 7) / 10);
    let base_y = win[1].saturating_add((win[3] * 6) / 10);
    let pos = [
        base_x.saturating_add(dx).max(min_x),
        base_y.saturating_add(dy),
    ];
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

fn expected_type_solution(tab: &str, type_index: u8) -> Option<&'static str> {
    match (tab, type_index) {
        ("Assembly", 1) => Some("Directed Angle"),
        ("Assembly", 2) => Some("Inside"),
        ("Assembly", 3) => Some("Opposed"),
        ("Assembly", 4) => Some("Solution 1"),
        _ => None,
    }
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
    if let Some(sol) = expected_type_solution(tab, type_index) {
        std::thread::sleep(std::time::Duration::from_millis(80));
        if world.find_widget(sol).is_err() {
            click_widget_live(world, label);
        }
    }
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
    let is_expanded = world.find_widget("<<").is_ok();
    if is_expanded == expanded {
        return;
    }
    let toggle = if expanded { ">>" } else { "<<" };
    click_widget_live(world, toggle);
}

pub(super) fn set_multiselect(world: &mut BddWorld, multi: bool) {
    let item = if multi {
        "Multiselect"
    } else {
        "Single Selection"
    };
    if world.find_widget(item).is_err() {
        click_widget_live(world, "v");
    }
    click_widget_live(world, item);
}

pub(super) fn set_active_selector(world: &mut BddWorld, sel: usize) {
    let label = (sel + 1).to_string();
    click_widget_live(world, &label);
}

pub(super) fn pick_browser_reference(world: &mut BddWorld, label: &str) {
    click_widget_live(world, label);
}

pub(super) fn pick_occurrence_origin_ref(world: &mut BddWorld, geom: &str) {
    let occs = crate::steps::assembly::helpers::list_occurrences(world);
    let occ_name = occs
        .iter()
        .find(|o| !o.grounded)
        .or_else(|| occs.first())
        .expect("expected assembly occurrence")
        .name
        .clone();
    let target = format!("{geom} ({occ_name})");
    if world.find_widget(&target).is_err() {
        expand_occurrence_origin(world, &occ_name);
    }
    click_widget_live(world, &target);
}

fn click_tree_arrow(world: &mut BddWorld, b: [i16; 4], label: &str) {
    let arrow = [b[0].saturating_add(8), b[1].saturating_add(b[3] / 2)];
    world
        .click_at(arrow)
        .unwrap_or_else(|e| panic!("click tree arrow for {label:?}: {e}"));
}

fn find_occ_origin_bounds(world: &BddWorld, occ_name: &str) -> Option<[i16; 4]> {
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    nodes
        .iter()
        .skip_while(|n| !n.name.eq_ignore_ascii_case(occ_name))
        .skip(1)
        .find(|n| n.name.eq_ignore_ascii_case("Origin"))
        .and_then(|n| n.bounds)
}

fn expand_occurrence_origin(world: &mut BddWorld, occ_name: &str) {
    if find_occ_origin_bounds(world, occ_name).is_none() {
        let occ = wait_for_widget(world, occ_name);
        click_tree_arrow(world, occ.bounds.expect("occurrence bounds"), occ_name);
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    let bounds = find_occ_origin_bounds(world, occ_name)
        .unwrap_or_else(|| panic!("expected Origin branch under occurrence {occ_name:?}"));
    click_tree_arrow(world, bounds, "Origin");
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
    set_expanded(world, true);
    click_widget_live(world, "Maximum");
}

pub(super) fn set_min_enabled(world: &mut BddWorld, _enabled: bool) {
    set_expanded(world, true);
    click_widget_live(world, "Minimum");
}

pub(super) fn set_max_text(world: &mut BddWorld, text: &str) {
    set_expanded(world, true);
    type_into_widget(world, "Maximum Value", text);
}

pub(super) fn set_min_text(world: &mut BddWorld, text: &str) {
    set_expanded(world, true);
    type_into_widget(world, "Minimum Value", text);
}

pub(super) fn set_use_resting(world: &mut BddWorld, _enabled: bool) {
    set_expanded(world, true);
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
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    if let Some(node) = nodes
        .iter()
        .rev()
        .find(|n| n.name.eq_ignore_ascii_case("OK"))
        && let Some(b) = node.bounds
    {
        let pt = bounds_center(b);
        world.click_at(pt).expect("click warning OK button");
        return;
    }
    click_widget_live(world, "OK");
}
