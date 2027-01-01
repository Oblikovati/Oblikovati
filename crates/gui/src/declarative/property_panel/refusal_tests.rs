// SPDX-License-Identifier: GPL-2.0-only
use super::super::GenericPropertyPanel;
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

fn row(panel: &GenericPropertyPanel) -> &str {
    let spec = panel.active_spec().expect("an open panel");
    match &spec.sections[0].controls[0] {
        PanelControlSpec::TextInput { value, .. } => value,
        other => panic!("expected a text row, got {other:?}"),
    }
}

#[test]
fn a_named_line_goes_into_its_disabled_row_and_goes_away_with_the_result() {
    let mut spec = PropertyPanelSpec::new("Surface.EditMesh", "Mesh Repair Control");
    spec.sections = vec![PanelSection {
        id: "mesh".into(),
        title: "Mesh".into(),
        collapsed: false,
        controls: vec![PanelControlSpec::TextInput {
            id: "manifold".into(),
            label: "Manifold".into(),
            value: String::new(),
            required: false,
        }],
    }];
    spec.set_enabled("manifold", false);
    let mut panel = GenericPropertyPanel::default();
    panel.open(spec);
    panel.set_result_lines(&["Manifold: Yes".to_owned(), "Folded edges: 1".to_owned()]);
    assert_eq!(row(&panel), "Yes");
    assert_eq!(panel.active_spec().unwrap().diagnostics.len(), 1);
    panel.set_result_lines(&[]);
    assert_eq!(row(&panel), "");
}
