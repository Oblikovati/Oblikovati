// SPDX-License-Identifier: GPL-2.0-only

use super::text::{has_words, missing, named, named_control};
use crate::a11y::A11yNode;

fn node(name: &str, bounds: Option<[i16; 4]>) -> A11yNode {
    A11yNode {
        name: name.into(),
        role: "label".into(),
        bounds,
        enabled: true,
        checked: false,
        focused: false,
        value: String::new(),
        modal: false,
    }
}

#[test]
fn a_value_is_found_only_as_a_full_value() {
    assert!(has_words("Radius  5,000 mm", "5.000 mm"));
    assert!(has_words("Angle: 90.00 deg.", "90.00"));
    assert!(has_words("Lower -0.100 mm", "-0.100 mm"));
    for text in ["15.000 mm", "0.5.000 mm", "-5.000 mm", "5.000 mm2"] {
        assert!(!has_words(text, "5.000 mm"), "{text:?}");
    }
    assert!(!has_words("Radius 5.25", "5"));
}

#[test]
fn a_step_value_has_no_need_of_the_shown_zeros() {
    assert!(has_words("Distance A 8.000 mm", "8 mm"));
    assert!(has_words("Angle 7.50 deg", "7.5"));
    for text in ["8.001 mm", "80 mm", "18.000 mm", "0.8 mm"] {
        assert!(!has_words(text, "8 mm"), "{text:?}");
    }
    assert!(!has_words("8 mm", "8.000 mm"));
}

#[test]
fn a_name_is_found_only_as_full_words() {
    assert!(has_words("Fillet radius", "fillet"));
    assert!(!has_words("Fillet1", "Fillet"));
    assert!(!has_words("anything", ""));
}

#[test]
fn a_widget_that_is_not_on_the_screen_is_missing() {
    let nodes = [node("OK", Some([0, 0, 20, 10])), node("Cancel", None)];
    assert_eq!(
        missing(&nodes, &["OK", "Cancel", "Apply"]),
        ["Cancel", "Apply"]
    );
}

#[test]
fn a_named_widget_has_the_full_label() {
    let nodes = [
        node("Options Bar", Some([0, 0, 9, 9])),
        node("Options...", Some([0, 9, 9, 9])),
    ];
    assert_eq!(named(&nodes, "Options").unwrap().name, "Options...");
    assert!(named(&nodes, "Bar").is_none());
}

#[test]
fn a_control_is_found_behind_its_caption() {
    let mut nodes = [
        node("File name", Some([0, 0, 9, 9])),
        node("File name", Some([9, 0, 9, 9])),
    ];
    nodes[0].role = "label".into();
    nodes[1].role = "text".into();
    assert_eq!(named_control(&nodes, "File name").unwrap().role, "text");
    assert!(named_control(&nodes[..1], "File name").is_some());
    for role in ["button", "menu"] {
        nodes[0].role = role.into();
        assert_eq!(named_control(&nodes, "File name").unwrap().role, "text");
        let alone = named_control(&nodes[..1], "File name");
        assert_eq!(alone.unwrap().role, role);
    }
}
