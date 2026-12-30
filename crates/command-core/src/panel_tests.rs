// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `panel` helpers in `oblikovati-command-core`.

use crate::{
    PanelControlSpec, PanelSection, PanelValue, PropertyPanelSpec, SelectorKind,
    collect_selected_tags,
};
use oblikovati_foundation::{Diagnostic, Dimension, Severity};
use std::collections::BTreeMap;

/// A panel with an empty angle and a selector without an item.
fn rotate_panel() -> PropertyPanelSpec {
    let angle = PanelControlSpec::QuantityInput {
        id: "angle".into(),
        label: "Angle".into(),
        dimension: Dimension::Angle,
        expression: String::new(),
        parameter_menu: true,
    };
    let center = PanelControlSpec::Selector {
        id: "center".into(),
        label: "Center".into(),
        kind: SelectorKind::Vertex,
        min_count: 1,
        max_count: Some(1),
        selected_count: 0,
    };
    let mut spec = PropertyPanelSpec::new("Sketch.Rotate", "Rotate");
    spec.sections.push(PanelSection {
        id: "main".into(),
        title: "Rotate".into(),
        collapsed: false,
        controls: vec![angle, center],
    });
    spec
}

fn codes(spec: &PropertyPanelSpec) -> Vec<String> {
    let found = spec.validate().into_iter();
    found.map(|diag| diag.code.to_string()).collect()
}

#[test]
fn an_empty_disabled_quantity_is_not_a_fault() {
    let mut spec = rotate_panel();
    assert_eq!(codes(&spec), ["P003", "P001"]);
    spec.set_enabled("angle", false);
    assert_eq!(codes(&spec), ["P001"]);
    spec.set_enabled("center", false);
    assert!(spec.is_valid());
    spec.set_enabled("angle", true);
    assert_eq!(codes(&spec), ["P003"]);
}

#[test]
fn the_reason_of_the_command_stays_for_a_disabled_field() {
    let mut spec = rotate_panel();
    spec.set_enabled("angle", false);
    spec.set_enabled("center", false);
    spec.refuse_field("angle", Diagnostic::new(Severity::Error, "P006", "Refused"));
    assert_eq!(codes(&spec), ["P006"]);
    assert!(!spec.is_valid());
}

#[test]
fn collect_selected_tags_flattens_selections_in_key_order_and_skips_other_variants() {
    let mut values = BTreeMap::new();
    values.insert(
        "b_faces".into(),
        PanelValue::Selection(vec!["face:2".into()]),
    );
    values.insert(
        "a_edges".into(),
        PanelValue::Selection(vec!["edge:0".into(), "edge:1".into()]),
    );
    values.insert("grounded".into(), PanelValue::Toggle(true));
    values.insert("path".into(), PanelValue::Text("part.opd".into()));
    assert_eq!(
        collect_selected_tags(&values),
        vec!["edge:0", "edge:1", "face:2"]
    );
}
