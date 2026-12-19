// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-joint-dialog` (#4302).

mod a11y_cache;
mod joint_wire;
mod steps_browser;
mod steps_given;
mod steps_then;
mod steps_then_drive_modify;
mod steps_then_viewport;
mod steps_when;
mod steps_when_drive_modify;
mod steps_when_extra;
mod steps_when_origin_pick;

use a11y_cache::{
    assert_all_absent_cached as assert_all_widgets_absent, invalidate as invalidate_a11y_cache,
    wait_for_all_cached as wait_for_all_widgets, wait_for_one_cached as wait_for_widget_cached,
};
pub(super) use joint_wire::{
    add_joint_wire, preview_joint_drive_wire, toggle_joint_flip_wire, update_joint_limits_wire,
    update_joint_state_wire,
};

use crate::{
    steps::assembly::helpers::{ensure_assembly_document, list_occurrences, wait_for_widget},
    world::BddWorld,
};
use oblikovati_api::{json::EmptyObject, wire::JointInfo};

pub(super) fn list_joints(world: &BddWorld) -> Vec<JointInfo> {
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default()
}

pub(super) fn latest_joint(world: &BddWorld) -> JointInfo {
    list_joints(world)
        .pop()
        .expect("expected at least one assembly joint via wire API")
}

/// Browser row names of the joints the scenarios create, most specific first.
const JOINT_ROW_PREFIXES: [&str; 7] = [
    "Capture Cylindrical",
    "Slider:1",
    "Cylindrical:1",
    "Planar:1",
    "Ball:1",
    "Rotational:1",
    "Rigid:1",
];

/// First joint browser row (in `JOINT_ROW_PREFIXES` order) present in `nodes`.
fn joint_browser_row(
    nodes: &[crate::a11y::A11yNode],
) -> Option<(&'static str, &crate::a11y::A11yNode)> {
    JOINT_ROW_PREFIXES.into_iter().find_map(|prefix| {
        let needle = prefix.to_ascii_lowercase();
        nodes
            .iter()
            .find(|n| n.name.to_ascii_lowercase().contains(&needle))
            .map(|n| (prefix, n))
    })
}

pub(super) fn latest_joint_name(world: &BddWorld) -> String {
    if let Ok(nodes) = world.query_widgets()
        && let Some((prefix, _)) = joint_browser_row(&nodes)
    {
        return prefix.to_owned();
    }
    if let Some(j) = list_joints(world).pop() {
        return j.name;
    }
    world
        .assembly
        .relationship_names
        .last()
        .cloned()
        .unwrap_or_else(|| ":1".to_owned())
}

pub(super) fn fast_click(world: &mut BddWorld, query: &str) {
    let node = wait_for_widget_cached(world, query);
    let center = node
        .center()
        .unwrap_or_else(|| panic!("accessible widget {query:?} has no bounds"));
    invalidate_a11y_cache();
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click {query:?}: {e}"));
}

pub(super) fn fast_right_click(world: &mut BddWorld, query: &str) {
    let node = wait_for_widget_cached(world, query);
    let center = node
        .center()
        .unwrap_or_else(|| panic!("accessible widget {query:?} has no bounds"));
    invalidate_a11y_cache();
    world
        .right_click_at(center)
        .unwrap_or_else(|e| panic!("right-click {query:?}: {e}"));
}

pub(crate) fn type_into_center(world: &mut BddWorld, center: [i16; 2], field: &str, text: &str) {
    invalidate_a11y_cache();
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click {field:?}: {e}"));
    let ctrl = crate::named_key_keysym("ctrl").expect("ctrl keysym");
    let key_a = crate::named_key_keysym("a").expect("a keysym");
    world
        .key_combo(&[ctrl], key_a)
        .expect("select all in field");
    world.tap_key("BackSpace").expect("clear field text");
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type {text:?} into {field:?}: {e}"));
}

pub(crate) fn replace_field_text(world: &mut BddWorld, field: &str, text: &str) {
    let center = wait_for_widget_cached(world, field)
        .center()
        .unwrap_or_else(|| panic!("accessible widget {field:?} has no bounds"));
    type_into_center(world, center, field, text);
}

pub(super) fn collapse_assembly_origin(world: &mut BddWorld) {
    if let Ok(nodes) = world.query_widgets()
        && crate::a11y::find_widget_by_name(&nodes, "XY Plane").is_some()
        && let Some(pt) = nodes
            .iter()
            .find(|n| n.name == "Origin" && n.role.contains("tree"))
            .and_then(|n| n.center())
    {
        world.click_at(pt).expect("collapse assembly Origin");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

pub(crate) fn expand_assembly_browser(world: &mut BddWorld) {
    let root = world
        .shell
        .active_document_name
        .clone()
        .unwrap_or_else(|| ".oad".into());
    fast_right_click(world, &root);
    fast_click(world, "Expand All Children");
}

pub(crate) fn ensure_relationships_visible_in_browser(world: &mut BddWorld, expected: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
    while std::time::Instant::now() < deadline {
        if world.find_widget(expected).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    fast_click(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    fast_click(world, "Cancel");
    wait_for_widget(world, expected);
}

pub(super) fn right_click_latest_joint(world: &mut BddWorld) {
    let nodes = a11y_cache::query_cached(world);
    if let Some(pt) = joint_browser_row(&nodes).and_then(|(_, n)| n.center()) {
        invalidate_a11y_cache();
        world.right_click_at(pt).expect("right-click joint");
        return;
    }
    let name = latest_joint_name(world);
    fast_right_click(world, &name);
}

pub(crate) fn create_joint_gui(
    world: &mut BddWorld,
    kind: &str,
    gap: Option<f64>,
    custom_name: Option<&str>,
) -> String {
    ensure_assembly_document(world);
    expand_assembly_browser(world);
    open_place_joint(world);
    if !kind.eq_ignore_ascii_case("Automatic") {
        steps_when::select_joint_type_gui(world, kind);
    }
    pick_joint_yz_planes(world);
    let ok_node = wait_for_ok_enabled(world);
    commit_joint_fields(world, ok_node, gap, custom_name);
    world.assembly.active_dialog = None;
    let label = custom_name
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("{kind}:1"));
    ensure_relationships_visible_in_browser(world, &label);
    world.assembly.relationship_names.push(label.clone());
    label
}

/// Picks the movable then the grounded occurrence YZ plane in the browser.
fn pick_joint_yz_planes(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    let first = occs.get(1).or_else(|| occs.first()).expect("movable occ");
    let second = occs.first().expect("grounded occ");
    let p1 = format!("YZ Plane ({})", first.name);
    let p2 = format!("YZ Plane ({})", second.name);
    let planes = wait_for_all_widgets(world, &["Place Joint", &p1, &p2]);
    world
        .click_at(planes[1].center().expect("first plane center"))
        .expect("click first plane");
    std::thread::sleep(std::time::Duration::from_millis(60));
    world
        .click_at(planes[2].center().expect("second plane center"))
        .expect("click second plane");
}

/// Types the optional Gap and Name, then presses OK.
fn commit_joint_fields(
    world: &mut BddWorld,
    ok_node: crate::a11y::A11yNode,
    gap: Option<f64>,
    custom_name: Option<&str>,
) {
    if let Some(g) = gap {
        replace_field_text(world, "Gap", &format!("{g} mm"));
    }
    if let Some(name) = custom_name {
        replace_field_text(world, "Name", name);
    }
    if gap.is_some() || custom_name.is_some() {
        // Typing moved focus and may have reflowed the dialog: re-read OK's bounds.
        return fast_click(world, "OK");
    }
    world
        .click_at(ok_node.center().expect("OK center"))
        .expect("click OK");
}

fn enabled_ok(nodes: &[crate::a11y::A11yNode]) -> Option<crate::a11y::A11yNode> {
    crate::a11y::find_widget_by_name(nodes, "OK")
        .filter(|node| node.enabled)
        .cloned()
}

pub(super) fn wait_for_ok_enabled(world: &BddWorld) -> crate::a11y::A11yNode {
    if let Some(node) = a11y_cache::fresh_snapshot(world).and_then(|nodes| enabled_ok(&nodes)) {
        return node;
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        if let Ok(nodes) = world.query_widgets()
            && let Some(out) = enabled_ok(&nodes)
        {
            a11y_cache::store(world, nodes);
            return out;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected OK enabled in Place/Edit Joint"
        );
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
}

pub(crate) fn create_constraint_gui(
    world: &mut BddWorld,
    tab: Option<&str>,
    kind_btn: &str,
    solution_btn: Option<&str>,
    refs: &[&str],
    value_field: Option<(&str, &str)>,
    expected_prefix: &str,
) -> String {
    open_constraint_kind(world, tab, kind_btn, solution_btn);
    for r in refs {
        fast_click(world, r);
    }
    if let Some((field, val)) = value_field {
        replace_field_text(world, field, val);
    }
    fast_click(world, "OK");
    world.assembly.active_dialog = None;
    wait_for_widget(world, expected_prefix);
    world
        .assembly
        .relationship_names
        .push(expected_prefix.to_owned());
    expected_prefix.to_owned()
}

/// Opens Place Constraint and selects the tab, type button and optional solution.
fn open_constraint_kind(
    world: &mut BddWorld,
    tab: Option<&str>,
    kind_btn: &str,
    solution_btn: Option<&str>,
) {
    ensure_assembly_document(world);
    expand_assembly_browser(world);
    fast_click(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    for button in tab.into_iter().chain([kind_btn]).chain(solution_btn) {
        fast_click(world, button);
    }
}

pub(super) fn open_place_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    fast_click(world, "Joint");
    world.assembly.active_dialog = Some("Place Joint".into());
}

fn click_widgets_spaced(world: &mut BddWorld, nodes: &[crate::a11y::A11yNode]) {
    invalidate_a11y_cache();
    for node in nodes {
        world
            .click_at(node.center().expect("origin widget center"))
            .expect("click origin widget");
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
}

pub(super) fn ensure_edit_joint_origins(world: &mut BddWorld) -> Option<crate::a11y::A11yNode> {
    let ok = wait_for_widget_cached(world, "OK");
    if ok.enabled {
        return Some(ok);
    }
    let occs = list_occurrences(world);
    if occs.len() < 2 {
        return None;
    }
    let (p2, p1) = (
        format!("YZ Plane ({})", occs[1].name),
        format!("YZ Plane ({})", occs[0].name),
    );
    let all = a11y_cache::query_cached(world);
    invalidate_a11y_cache();
    show_joint_tab_if_hidden(world, &all);
    if crate::a11y::find_widget_by_name(&all, &p2).is_none() {
        expand_browser_from_root(world, &all);
    }
    click_joint_origins(world, &p1, &p2);
    None
}

/// Edit Joint may open on its Limits tab; the origin selectors live on the Joint tab.
fn show_joint_tab_if_hidden(world: &mut BddWorld, all: &[crate::a11y::A11yNode]) {
    if crate::a11y::find_widget_by_name(all, "Origin 1").is_some() {
        return;
    }
    let joint_tab = all
        .iter()
        .rev()
        .find(|n| n.name.eq_ignore_ascii_case("Joint"))
        .and_then(|n| n.center());
    if let Some(pt) = joint_tab {
        world.click_at(pt).expect("click Joint tab in Edit Joint");
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
}

/// Expands every browser child from the document root row, or the browser itself.
fn expand_browser_from_root(world: &mut BddWorld, all: &[crate::a11y::A11yNode]) {
    let root = world
        .shell
        .active_document_name
        .clone()
        .unwrap_or_else(|| ".oad".into());
    let Some(pt) = crate::a11y::find_widget_by_name(all, &root).and_then(|n| n.center()) else {
        return expand_assembly_browser(world);
    };
    world.right_click_at(pt).expect("right-click root");
    fast_click(world, "Expand All Children");
}

/// Clicks Origin 1, the second YZ plane, Origin 2, then the first YZ plane.
fn click_joint_origins(world: &mut BddWorld, p1: &str, p2: &str) {
    let found = wait_for_all_widgets(world, &["Origin 1", p2, "Origin 2", p1]);
    if found[1].center().is_some_and(|[_, y]| y > 880) {
        collapse_assembly_origin(world);
        let refreshed = wait_for_all_widgets(world, &["Origin 1", p2, "Origin 2", p1]);
        click_widgets_spaced(world, &refreshed);
    } else {
        click_widgets_spaced(world, &found);
    }
}

pub(super) fn open_edit_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    right_click_latest_joint(world);
    fast_click(world, "Edit");
    world.assembly.active_dialog = Some("Edit Joint".into());
}

pub(super) fn open_drive_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    right_click_latest_joint(world);
    fast_click(world, "Drive");
    world.assembly.active_dialog = Some("Drive Joint".into());
}

pub(super) fn open_modify_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    right_click_latest_joint(world);
    fast_click(world, "Modify");
    world.assembly.active_dialog = Some("Modify Joint".into());
}

#[cfg(test)]
mod joint_helper_tests;
