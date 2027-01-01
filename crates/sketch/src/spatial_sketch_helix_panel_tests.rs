// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_command_core::PanelSection;

fn panel() -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new("Sketch3D.HelicalCurve", "Helical Curve");
    let section = PanelSection {
        id: "helical_shape".into(),
        title: "Helical Shape".into(),
        collapsed: false,
        controls: Vec::new(),
    };
    spec.sections.push(section);
    spec
}

/// The turns or the height give the place of a row, and the user cannot change the other one.
#[test]
fn only_the_place_that_the_definition_uses_can_change() {
    let (sketches, mut spec) = (DocumentSketches::default(), panel());
    sketches.apply_helix_panel_field_change(&mut spec, "helixType", "Variable");
    sketches.apply_helix_panel_field_change(&mut spec, "helixAddRow", "");
    for row in 1..=3 {
        assert!(
            spec.disabled_fields
                .contains(&format!("helixRow{row}_Height"))
        );
    }
    sketches.apply_helix_panel_field_change(&mut spec, "mode", BY_HEIGHT);
    assert!(!spec.disabled_fields.contains("helixRow3_Height"));
    assert!(spec.disabled_fields.contains("helixRow3_Revolutions"));
}
