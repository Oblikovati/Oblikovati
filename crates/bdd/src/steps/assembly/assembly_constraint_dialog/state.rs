// SPDX-License-Identifier: GPL-2.0-only
//! Real wire and AccessKit state queries for `assembly-constraint-dialog`.

use super::wire_ops::{list_constraints_wire, wire_type_for};
use crate::{
    a11y::collect_accessible_text,
    steps::assembly::helpers::{assert_widget_absent, wait_for_widget},
    world::BddWorld,
};
use oblikovati_api::wire::AssemblyConstraintInfo;

pub(super) fn find_constraint_by_kind(
    world: &BddWorld,
    kind: &str,
) -> Option<AssemblyConstraintInfo> {
    let expected = wire_type_for(kind);
    list_constraints_wire(world)
        .into_iter()
        .rev()
        .find(|c| c.type_.eq_ignore_ascii_case(expected))
}

pub(super) fn require_constraint_by_kind(world: &BddWorld, kind: &str) -> AssemblyConstraintInfo {
    find_constraint_by_kind(world, kind)
        .unwrap_or_else(|| panic!("expected assembly constraint of kind {kind:?}"))
}

pub(super) fn last_constraint(world: &BddWorld) -> Option<AssemblyConstraintInfo> {
    list_constraints_wire(world).into_iter().last()
}

pub(super) fn require_last_constraint(world: &BddWorld) -> AssemblyConstraintInfo {
    last_constraint(world).expect("expected at least one assembly constraint")
}

pub(super) fn any_relationship_exists(world: &BddWorld) -> bool {
    if !list_constraints_wire(world).is_empty() {
        return true;
    }
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    nodes
        .iter()
        .skip_while(|n| !n.name.eq_ignore_ascii_case("Relationships"))
        .skip(1)
        .take_while(|n| !n.name.eq_ignore_ascii_case("Origin"))
        .any(|n| !n.name.is_empty() && n.name != "(none)")
}

pub(super) fn accessible_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    collect_accessible_text(&nodes)
}

pub(super) fn assert_accessible_contains(world: &BddWorld, needle: &str) {
    let lower = needle.to_ascii_lowercase();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        let text = accessible_text(world);
        let status = world
            .client()
            .ok()
            .and_then(|c| c.status().text().ok())
            .map(|s| s.text)
            .unwrap_or_default();
        if text.to_ascii_lowercase().contains(&lower)
            || status.to_ascii_lowercase().contains(&lower)
        {
            return;
        }
        if std::time::Instant::now() >= deadline {
            panic!(
                "expected accessible UI or status bar to contain {needle:?}, got status={status:?} ui:\n{text}"
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub(super) fn assert_widgets_enabled(world: &BddWorld, labels: &[&str], expected: bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let nodes = world.query_widgets().expect("query live AccessKit widgets");
        let all_match = labels.iter().all(|q| {
            crate::a11y::find_widget_by_name(&nodes, q).is_some_and(|n| n.enabled == expected)
        });
        if all_match {
            return;
        }
        if std::time::Instant::now() >= deadline {
            for q in labels {
                assert_widget_enabled(world, q, expected);
            }
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub(super) fn assert_widget_enabled(world: &BddWorld, query: &str, expected: bool) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let nodes = world.query_widgets().expect("query live AccessKit widgets");
        if crate::a11y::find_widget_by_name(&nodes, query).is_some_and(|n| n.enabled == expected) {
            return;
        }
        if std::time::Instant::now() >= deadline {
            let node = wait_for_widget(world, query);
            let tail: Vec<&str> = nodes
                .iter()
                .rev()
                .take(25)
                .map(|n| n.name.as_str())
                .collect();
            assert_eq!(
                node.enabled, expected,
                "expected widget {query:?} enabled={expected}, got {} (dialog tail: {tail:?})",
                node.enabled
            );
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub(super) fn assert_dialog_open(world: &BddWorld, title: &str) {
    wait_for_widget(world, title);
}

pub(super) fn assert_dialog_closed(world: &BddWorld, title: &str) {
    assert_widget_absent(world, title);
}

fn browser_prefix(kind: &str) -> &str {
    match kind {
        "RotationTranslation" => "RotateTranslate:",
        "Flush" => "Flush:",
        "Mate" => "Mate:",
        "Angle" => "Angle:",
        "Rotation" => "RotateRotate:",
        "Insert" => "Insert:",
        "Tangent" => "Tangent:",
        "Symmetry" => "Symmetry:",
        "Transitional" => "Transitional:",
        other => other,
    }
}

fn formatted_value_needle(kind: &str, expected: f64) -> String {
    match kind {
        "Angle" => format!("{expected:.3} deg"),
        "Rotation" => format!("{expected:.3}"),
        _ => format!("{expected:.3} mm"),
    }
}

pub(super) fn assert_named_value(world: &BddWorld, name: &str, value_str: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let nodes = world.query_widgets().expect("query live AccessKit widgets");
        if nodes.iter().any(|n| {
            n.name.contains(name) && (n.name.contains(value_str) || n.value.contains(value_str))
        }) {
            return;
        }
        if std::time::Instant::now() >= deadline {
            panic!("expected browser row for {name:?} containing {value_str:?}");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub(super) fn assert_constraint_value(world: &BddWorld, kind: &str, expected: f64) {
    let prefix = browser_prefix(kind);
    let value_str = formatted_value_needle(kind, expected);
    assert_named_value(world, prefix, &value_str);
}

pub(super) fn assert_last_constraint_value(world: &BddWorld, expected: f64) {
    let mm = format!("{expected:.3} mm");
    let deg = format!("{expected:.3} deg");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let nodes = world.query_widgets().expect("query live AccessKit widgets");
        if nodes.iter().any(|n| {
            n.name.contains(&mm)
                || n.name.contains(&deg)
                || n.value.contains(&mm)
                || n.value.contains(&deg)
        }) {
            return;
        }
        if std::time::Instant::now() >= deadline {
            panic!("expected browser row with value {mm:?} or {deg:?}");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

fn is_context_menu_item(node: &crate::a11y::A11yNode) -> bool {
    node.role.contains("menu")
        || node.role.contains("button")
        || matches!(
            node.name.as_str(),
            "Edit"
                | "Modify"
                | "Suppress"
                | "Drive"
                | "Visibility"
                | "Other Half"
                | "Lock Rotation"
                | "Repeat Constraint"
                | "Diagnose"
                | "Recover"
                | "Delete"
                | "Model"
                | "Model Browser menu"
                | "Find in Model Browser"
                | "Open dockable windows"
                | "Navigation Wheel"
                | "Pan"
                | "Zoom"
                | "Orbit"
        )
}

/// Whether a browser node under Relationships is a constraint row (not a menu item,
/// placeholder, work feature, or joint).
fn is_constraint_browser_row(n: &crate::a11y::A11yNode) -> bool {
    !n.name.is_empty()
        && n.name != "(none)"
        && !is_context_menu_item(n)
        && !n.name.starts_with("Work Plane")
        && !n.name.starts_with("UCS")
        && !n.name.starts_with("Rigid:")
        && !n.name.starts_with("Rotational:")
}

fn is_relationships_section_end(name: &str) -> bool {
    name.eq_ignore_ascii_case("Origin")
        || name.eq_ignore_ascii_case("Parameters")
        || name.eq_ignore_ascii_case("Sketches")
        || name.eq_ignore_ascii_case("Features")
        || name.eq_ignore_ascii_case("End of Assembly")
}

/// Name of the last constraint row between the Relationships and Origin browser nodes.
fn last_relationship_row_name(nodes: &[crate::a11y::A11yNode]) -> Option<String> {
    nodes
        .iter()
        .skip_while(|n| !n.name.eq_ignore_ascii_case("Relationships"))
        .skip(1)
        .take_while(|n| !is_relationships_section_end(&n.name))
        .filter(|n| is_constraint_browser_row(n))
        .last()
        .map(|row| row.name.clone())
}

pub(super) fn last_browser_relationship(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    if let Some(c) = last_constraint(world)
        && crate::a11y::find_widget_by_name(&nodes, &c.name).is_some()
    {
        return c.name;
    }
    if let Some(name) = last_relationship_row_name(&nodes) {
        return name;
    }
    if let Some(c) = last_constraint(world) {
        return c.name;
    }
    panic!("expected at least one relationship row in browser")
}

pub(super) fn assert_widgets_present(world: &BddWorld, labels: &[&str]) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let nodes = world.query_widgets().expect("query live AccessKit widgets");
        if labels
            .iter()
            .all(|q| crate::a11y::find_widget_by_name(&nodes, q).is_some())
        {
            return;
        }
        if std::time::Instant::now() >= deadline {
            for q in labels {
                wait_for_widget(world, q);
            }
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub(super) fn assert_widgets_absent(world: &BddWorld, labels: &[&str]) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let nodes = world.query_widgets().expect("query live AccessKit widgets");
        if labels
            .iter()
            .all(|q| crate::a11y::find_widget_by_name(&nodes, q).is_none())
        {
            return;
        }
        if std::time::Instant::now() >= deadline {
            for q in labels {
                assert_widget_absent(world, q);
            }
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub(super) fn assert_constraint_suppressed(world: &BddWorld, expected: bool) {
    let name = last_browser_relationship(world);
    let expected_enabled = !expected;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    loop {
        let node = wait_for_widget(world, &name);
        if node.enabled == expected_enabled || std::time::Instant::now() >= deadline {
            assert_eq!(
                node.enabled, expected_enabled,
                "expected constraint {name} suppressed={expected} (browser enabled={expected_enabled}), got enabled={}",
                node.enabled
            );
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
}

pub(super) fn assert_constraint_has_limits(world: &BddWorld, kind: &str) {
    let info = require_constraint_by_kind(world, kind);
    let wire_has = info
        .limits
        .as_deref()
        .is_some_and(|l| l.has_min || l.has_max);
    if wire_has {
        return;
    }
    assert_named_value(world, &info.name, "(+/-)");
}
