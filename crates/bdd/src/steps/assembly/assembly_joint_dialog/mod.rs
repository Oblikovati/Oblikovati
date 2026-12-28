// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-joint-dialog` (#4302).

mod a11y_cache;
mod browser_entry;
mod corner_clicks;
mod joint_wire;
mod limit_claims;
mod limit_text;
mod steps_browser;
mod steps_given;
mod steps_given_state;
mod steps_then;
mod steps_then_drive_modify;
mod steps_then_viewport;
mod steps_when;
mod steps_when_drive_modify;
mod steps_when_extra;
mod steps_when_origin_pick;
mod view_memory;

use a11y_cache::{
    assert_all_absent_cached as assert_all_widgets_absent, invalidate as invalidate_a11y_cache,
    wait_for_all_cached as wait_for_all_widgets, wait_for_one_cached as wait_for_widget_cached,
};
pub(super) use joint_wire::{add_joint_wire, update_joint_limits_wire, update_joint_state_wire};

pub(super) fn remember_edit_joint_view(world: &mut BddWorld) {
    view_memory::remember_view(world, "Edit Joint");
}

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, list_occurrences, shown_center, wait_for_widget,
    },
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
    let center = shown_center(world, query);
    invalidate_a11y_cache();
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click {query:?}: {e}"));
}

pub(super) fn fast_right_click(world: &mut BddWorld, query: &str) {
    let center = shown_center(world, query);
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
    // A button can have the name of the field, thus the button does not show that the field is
    // ready (#4433).
    focus_field(world, field);
    let center = enabled_field_center(world, field);
    type_into_center(world, center, field, text);
}

/// A window that opens now can miss the first click, and then the keys open the command window.
fn focus_field(world: &mut BddWorld, field: &str) {
    for _ in 0..3 {
        let center = enabled_field_center(world, field);
        world.click_at(center).expect("click the field");
        let has_focus = || {
            let nodes = world.query_widgets().ok()?;
            let mut fields = nodes.iter().filter(|node| node.focused);
            fields
                .any(|node| node.name.eq_ignore_ascii_case(field))
                .then_some(())
        };
        if crate::wait::wait_for(std::time::Duration::from_secs(1), has_focus).is_some() {
            return;
        }
    }
}

/// The keys for a disabled field would go to the command window.
fn enabled_field_center(world: &BddWorld, field: &str) -> [i16; 2] {
    let enabled = || {
        invalidate_a11y_cache();
        let nodes = world.query_widgets().ok()?;
        let mut fields = nodes
            .iter()
            .filter(|node| ["text", "entry"].contains(&node.role.as_str()));
        let own = fields.find(|node| node.name.eq_ignore_ascii_case(field) && node.enabled);
        own?.center()
    };
    crate::wait::wait_for(super::component_copy_window::PATIENCE, enabled)
        .unwrap_or_else(|| panic!("input field {field:?}: expected an enabled one, found none"))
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
    let root = super::assembly_root_context_menu::root_row_name(world);
    invalidate_a11y_cache();
    super::helpers::right_click_browser_row(world, &root);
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
    wait_for_widget(world, expected);
}

pub(super) fn right_click_latest_joint(world: &mut BddWorld) {
    let nodes = a11y_cache::query_cached(world);
    let row = joint_browser_row(&nodes).map(|(_, row)| row);
    world.assembly.menu_joint = row.map(|row| row.name.trim().to_owned());
    if let Some(pt) = row.and_then(|row| row.center()) {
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
    create_joint_at(world, pick_joint_yz_planes, (kind, gap, custom_name))
}

/// Create a joint in its window; `pick` selects the two origins.
fn create_joint_at(
    world: &mut BddWorld,
    pick: fn(&mut BddWorld),
    (kind, gap, custom_name): (&str, Option<f64>, Option<&str>),
) -> String {
    ensure_assembly_document(world);
    expand_assembly_browser(world);
    open_place_joint(world);
    if !kind.eq_ignore_ascii_case("Automatic") {
        steps_when::select_joint_type_gui(world, kind);
    }
    pick(world);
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

fn pick_joint_yz_planes(world: &mut BddWorld) {
    pick_joint_planes(world, "YZ Plane");
}

/// Picks a plane of the movable occurrence, then the YZ plane of the grounded one, in the browser.
fn pick_joint_planes(world: &mut BddWorld, movable: &str) {
    let occs = list_occurrences(world);
    let first = occs.get(1).or_else(|| occs.first()).expect("movable occ");
    let second = occs.first().expect("grounded occ");
    let p1 = format!("{movable} ({})", first.name);
    let p2 = format!("YZ Plane ({})", second.name);
    let planes = wait_for_all_widgets(world, &["Place Joint", &p1, &p2]);
    world
        .click_at(planes[1].center().expect("first plane center"))
        .expect("click first plane");
    std::thread::sleep(std::time::Duration::from_millis(60));
    world
        .click_at(planes[2].center().expect("second plane center"))
        .expect("click second plane");
    accept_second_joint(world);
}

/// A second joint between the same components needs an answer first.
fn accept_second_joint(world: &mut BddWorld) {
    if !list_joints(world).is_empty() {
        let _ = wait_for_widget(world, "Joint Confirmation");
        fast_click(world, "Yes");
        assert_all_widgets_absent(world, &["Joint Confirmation"]);
    }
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
    view_memory::remember_view(world, "Place Joint");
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

pub(super) fn ensure_edit_joint_origins(world: &mut BddWorld) {
    if wait_for_widget_cached(world, "OK").enabled {
        return;
    }
    let occs = list_occurrences(world);
    if occs.len() < 2 {
        return;
    }
    let (p2, p1) = (
        format!("YZ Plane ({})", occs[1].name),
        format!("YZ Plane ({})", occs[0].name),
    );
    let all = a11y_cache::query_cached(world);
    invalidate_a11y_cache();
    show_joint_tab_if_hidden(world, &all);
    if crate::a11y::find_widget_by_name(&all, &p2).is_none() {
        expand_assembly_browser(world);
    }
    click_joint_origins(world, &p1, &p2);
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
    view_memory::remember_view(world, "Edit Joint");
}

pub(super) fn open_drive_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    right_click_latest_joint(world);
    fast_click(world, "Drive");
    world.assembly.active_dialog = Some("Drive Joint".into());
    view_memory::remember_view(world, "Drive Joint");
}

pub(super) fn open_modify_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    right_click_latest_joint(world);
    fast_click(world, "Modify");
    world.assembly.active_dialog = Some("Modify Joint".into());
    view_memory::remember_view(world, "Modify Joint");
}

#[cfg(test)]
mod joint_helper_tests;
