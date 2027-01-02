// SPDX-License-Identifier: GPL-2.0-only
//! The accepted values of a field come back one time each (#4432).

use super::*;
use oblikovati_command_core::PanelSection;
use oblikovati_foundation::Dimension;

fn sweep(twist: &str) -> PropertyPanelSpec {
    let field = PanelControlSpec::QuantityInput {
        id: "twist".into(),
        label: "Twist".into(),
        dimension: Dimension::Angle,
        expression: twist.into(),
        parameter_menu: true,
    };
    let mut spec = PropertyPanelSpec::new("Part.Sweep", "Sweep");
    spec.sections = vec![PanelSection {
        id: "behavior".into(),
        title: "Behavior".into(),
        collapsed: false,
        controls: vec![field],
    }];
    spec
}

#[test]
fn a_field_keeps_its_last_values_without_a_double() {
    let mut recent = RecentValues::default();
    for twist in [
        "1 deg", "2 deg", "3 deg", "4 deg", "5 deg", "6 deg", "4 deg", "",
    ] {
        recent.keep(&sweep(twist));
    }
    let kept = &recent.of(&sweep("")).unwrap()["twist"];
    assert_eq!(kept, &["4 deg", "6 deg", "5 deg", "3 deg", "2 deg"]);
    let other = PropertyPanelSpec::new("Part.Extrude", "Extrude");
    assert!(recent.of(&other).is_none());
}

#[test]
fn a_refused_value_does_not_come_back() {
    let mut spec = sweep("q");
    spec.refused_fields.insert("twist".into());
    let mut recent = RecentValues::default();
    recent.keep(&spec);
    assert!(recent.of(&spec).unwrap().is_empty());
}
