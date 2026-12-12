// SPDX-License-Identifier: GPL-2.0-only
//! Runtime unit tests for declarative property-panel section/control blueprints.

use super::*;

#[test]
fn runtime_blueprint_constructors_materialize_all_control_variants() {
    let empty_section = sec("main", "Main", &[]);
    assert_eq!(materialize_sections(&[empty_section]).len(), 1);
    let controls = [
        sel("s", "Selector", SelectorKind::Face, 1, Some(2)),
        qty("q", "Distance", Dimension::Length, "10 mm"),
        chc("c", "Mode", &["A", "B"], "A"),
        tog("t", "Flip", true),
        txt("x", "Name", "Note", false),
    ];
    let materialized: Vec<PanelControlSpec> = controls.iter().map(materialize_control).collect();
    assert_eq!(materialized.len(), 5);
}
