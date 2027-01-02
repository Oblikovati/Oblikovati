// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::features::test_args_fixture::{chosen, typed};
use oblikovati_foundation::UnitsOfMeasure;

fn refused(command: &str, values: &[(&str, PanelValue)], field: &str) -> Option<String> {
    let values = values
        .iter()
        .map(|(id, value)| ((*id).to_owned(), value.clone()))
        .collect();
    refusal(
        command,
        field,
        &values,
        &ParameterSheet::new(UnitsOfMeasure::default()),
    )
}

#[test]
fn a_value_is_refused_without_a_selection() {
    let wide = [(WALL_ANGLE, typed("95 deg"))];
    let text = refused(fillet_flange::COMMAND, &wide, WALL_ANGLE).unwrap();
    assert_eq!(text, "wall angle 95 degrees: expected -89 to 89 degrees");
    let good = [(WALL_ANGLE, typed("-89"))];
    let none = refused(fillet_flange::COMMAND, &good, WALL_ANGLE);
    assert_eq!(none, None);
    assert_eq!(refused("Surface.Extend", &wide, WALL_ANGLE), None);
}

/// The radius is in the panel only when the user specifies it.
#[test]
fn a_hidden_size_is_not_refused() {
    let large = ("primaryRadius", typed("150 mm"));
    let hidden = refused(
        panel_gap::COMMAND,
        std::slice::from_ref(&large),
        "primaryRadius",
    );
    assert_eq!(hidden, None);
    let shown = [large, ("primarySpecify", chosen("Radius"))];
    let text = refused(panel_gap::COMMAND, &shown, "primaryRadius").unwrap();
    assert_eq!(text, "radius 150 mm: expected 0.1 to 100 mm");
}

#[test]
fn each_size_of_a_side_has_a_range() {
    let wrong = [
        ("radius", "0 mm"),
        ("length", "2000 mm"),
        ("angle", "200 deg"),
    ];
    for (field, text) in wrong {
        let values = [(field, typed(text))];
        let found = refused(tube_flange::COMMAND, &values, field);
        assert!(found.is_some_and(|it| it.contains("expected")), "{field}");
    }
    let values = [
        ("sectionMode", chosen("G1 Tangent")),
        ("formFactor", typed("3")),
    ];
    let found = refused(tube_flange::COMMAND, &values, "formFactor");
    assert_eq!(found.unwrap(), "form factor 3: expected 0.1 to 2");
}

#[test]
fn a_text_without_a_value_has_another_refusal() {
    let values = [(WALL_ANGLE, typed("5 mm"))];
    let found = refused(fillet_flange::COMMAND, &values, WALL_ANGLE);
    assert_eq!(found, None);
    assert_eq!(size_of("variable"), None);
}
