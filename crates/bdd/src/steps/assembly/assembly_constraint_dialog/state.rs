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
    !list_constraints_wire(world).is_empty()
}

pub(super) fn accessible_text(world: &BddWorld) -> String {
    let nodes = world.query_widgets().expect("query live AccessKit widgets");
    collect_accessible_text(&nodes)
}

pub(super) fn assert_accessible_contains(world: &BddWorld, needle: &str) {
    let text = accessible_text(world);
    assert!(
        text.to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "expected accessible UI to contain {needle:?}, got:\n{text}"
    );
}

pub(super) fn assert_widget_enabled(world: &BddWorld, query: &str, expected: bool) {
    let node = wait_for_widget(world, query);
    assert_eq!(
        node.enabled, expected,
        "expected widget {query:?} enabled={expected}, got {}",
        node.enabled
    );
}

pub(super) fn assert_dialog_open(world: &BddWorld, title: &str) {
    wait_for_widget(world, title);
}

pub(super) fn assert_dialog_closed(world: &BddWorld, title: &str) {
    assert_widget_absent(world, title);
}

pub(super) fn assert_constraint_value(world: &BddWorld, kind: &str, expected: f64) {
    let info = require_constraint_by_kind(world, kind);
    assert!(
        (info.value - expected).abs() < 1e-6,
        "expected {kind} value {expected}, got {}",
        info.value
    );
}

pub(super) fn assert_last_constraint_value(world: &BddWorld, expected: f64) {
    let info = require_last_constraint(world);
    assert!(
        (info.value - expected).abs() < 1e-6,
        "expected last constraint {} value {expected}, got {}",
        info.name,
        info.value
    );
}

pub(super) fn assert_constraint_suppressed(world: &BddWorld, expected: bool) {
    let info = require_last_constraint(world);
    assert_eq!(
        info.suppressed, expected,
        "expected constraint {} suppressed={expected}, got {}",
        info.name, info.suppressed
    );
}

pub(super) fn assert_constraint_has_limits(world: &BddWorld, kind: &str) {
    let info = require_constraint_by_kind(world, kind);
    let has_any = info
        .limits
        .as_deref()
        .is_some_and(|l| l.has_min || l.has_max);
    assert!(has_any, "expected limits enabled on {kind} ({info:?})");
}
