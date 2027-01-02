// SPDX-License-Identifier: GPL-2.0-only
//! The kind and the size that the panel of a 3D dimension sends.

use super::*;
use crate::spatial_sketch::dimension_preview::tests::sample_sketch;
use oblikovati_command_core::PanelSection;

fn panel(expression: &str, dimension: Dimension, driven: bool) -> PropertyPanelSpec {
    let mut panel = PropertyPanelSpec::new("Sketch3D.Dimension", "General Dimension");
    panel.sections = vec![PanelSection {
        id: "dimension".into(),
        title: "Dimension".into(),
        collapsed: false,
        controls: vec![
            PanelControlSpec::QuantityInput {
                id: "expression".into(),
                label: "Value".into(),
                dimension,
                expression: expression.into(),
                parameter_menu: false,
            },
            PanelControlSpec::Toggle {
                id: "driven".into(),
                label: "Driven".into(),
                checked: driven,
            },
        ],
    }];
    panel
}

/// The lines 10 and 11 of the open sketch make a right angle.
fn open_sketch() -> DocumentSketches {
    let mut sketches = DocumentSketches::default();
    let sketch = sample_sketch().with_editing(true);
    sketches.add_spatial(sketch).expect("a new sketch");
    sketches
}

#[test]
fn the_geometry_decides_between_an_angle_and_a_length() {
    let sketches = open_sketch();
    // The unit of the panel is from an earlier selection.
    for (entities, kind) in [
        (vec![10], DIM3_D_LINE_LENGTH),
        (vec![10, 11], DIM3_D_TWO_LINE_ANGLE),
        (vec![1, 3], DIM3_D_LINE_LENGTH),
    ] {
        for unit in [Dimension::Length, Dimension::Angle] {
            let request =
                sketches.spatial_dimension_request(&panel("4", unit, false), entities.clone());
            assert_eq!(request.kind, kind.0, "{entities:?}");
            assert_eq!(request.entities.as_ref(), Some(&entities));
        }
    }
}

#[test]
fn without_known_geometry_the_unit_of_the_panel_decides() {
    let sketches = DocumentSketches::default();
    for (unit, kind) in [
        (Dimension::Length, DIM3_D_LINE_LENGTH),
        (Dimension::Angle, DIM3_D_TWO_LINE_ANGLE),
    ] {
        let request = sketches.spatial_dimension_request(&panel("4", unit, false), vec![99]);
        assert_eq!(request.kind, kind.0);
    }
}

#[test]
fn a_driven_size_has_parentheses_one_time() {
    let sketches = open_sketch();
    for (typed, driven, sent) in [
        ("30 mm", false, "30 mm"),
        (" 30 mm ", true, "(30 mm)"),
        ("(30 mm)", true, "(30 mm)"),
        ("  ", false, "25 mm"),
        ("", true, "(25 mm)"),
    ] {
        let panel = panel(typed, Dimension::Length, driven);
        let request = sketches.spatial_dimension_request(&panel, vec![10]);
        assert_eq!(request.expression, sent, "{typed:?}");
    }
}
