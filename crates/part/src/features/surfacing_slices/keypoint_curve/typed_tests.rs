// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::{chosen, selected};

#[test]
fn two_numbers_are_the_width_and_the_height() {
    let mut values = panel_map([
        ("shape", chosen("Rectangle")),
        ("points", selected(["0,0,0"])),
    ]);
    for field in ["width", "height", "width", "height"] {
        assert_eq!(number_field(&mut values), Some(field));
        values.insert(field.into(), PanelValue::Expression("3".into()));
    }
    values.insert("points".into(), selected(["0,0,0", "1,1,0"]));
    assert_eq!(number_field(&mut values), None, "two corners have a size");
}

#[test]
fn a_word_chooses_the_diameter_of_a_circle_only() {
    let mut circle = panel_map([("shape", chosen("Circle"))]);
    assert_eq!(number_field(&mut circle), Some("radius"));
    assert!(take_word("D", &mut circle));
    assert_eq!(number_field(&mut circle), Some("diameter"));
    assert!(take_word("r", &mut circle) && !take_word("x", &mut circle));
    assert_eq!(number_field(&mut circle), Some("radius"));
    let mut line = panel_map([("shape", chosen("Line"))]);
    assert!(!take_word("d", &mut line));
    assert_eq!(number_field(&mut line), None);
}

#[test]
fn only_an_arc_of_two_points_waits_for_its_side() {
    let mut values = panel_map([
        ("shape", chosen("Arc")),
        ("arc_mode", chosen(TWO_POINT_ARC)),
        ("points", selected(["1,2,0", "body/0/vertex/1"])),
    ]);
    let part = PartDocument::new(oblikovati_foundation::DocumentId::new(1).unwrap(), "arc");
    assert_eq!(
        part.arc_side(COMMAND, &values),
        Some((Some([1.0, 2.0, 0.0]), "side"))
    );
    assert_eq!(part.arc_side("Surface.Deform", &values), None);
    values.insert("points".into(), selected(["1,2,0"]));
    assert_eq!(part.arc_side(COMMAND, &values), None);
}
