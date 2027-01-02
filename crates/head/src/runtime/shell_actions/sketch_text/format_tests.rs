// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::TEXT_LINE_SPACING_SINGLE;

#[test]
fn a_size_of_the_list_keeps_its_name_and_a_different_one_gets_two_digits() {
    let units = UnitsOfMeasure::default();
    let rows = ["6.10 mm".to_owned()];
    assert_eq!(shown_size(0.61, &rows, &units), "6.10 mm");
    assert_eq!(shown_size(0.7, &rows, &units), "7.00 mm");
    assert_eq!(length("6.1 mm", &units), length("0.61 cm", &units));
    for refused in ["0", "-1 mm", "30 deg", "wide"] {
        assert!(length(refused, &units).unwrap_err().contains(refused));
    }
}

#[test]
fn only_two_spacings_have_a_value() {
    let units = UnitsOfMeasure::default();
    let multiple = first_spacing(TEXT_LINE_SPACING_MULTIPLE, 0.5);
    assert_eq!(shown_spacing(&multiple, &units), "1");
    assert_eq!(spacing_value(&multiple, "2.5", &units), Ok(2.5));
    assert!(spacing_value(&multiple, "0", &units).is_err());
    let exact = first_spacing(TEXT_LINE_SPACING_EXACTLY, 0.5);
    assert_eq!(shown_spacing(&exact, &units), "5.00 mm");
    assert_eq!(spacing_value(&exact, "8 mm", &units), Ok(0.8));
    let single = first_spacing(TEXT_LINE_SPACING_SINGLE, 0.5);
    assert_eq!(shown_spacing(&single, &units), "");
}

#[test]
fn each_spacing_gives_the_distance_between_the_rows() {
    let pitch = |mode, value| row_pitch(&SketchTextLineSpacing { mode, value }, 0.5);
    assert_eq!(pitch(TEXT_LINE_SPACING_SINGLE, 0.0), 1.0);
    assert_eq!(pitch(TEXT_LINE_SPACING_ONE_AND_HALF, 0.0), 1.5);
    assert_eq!(pitch(TEXT_LINE_SPACING_DOUBLE, 0.0), 2.0);
    assert_eq!(pitch(TEXT_LINE_SPACING_MULTIPLE, 3.0), 3.0);
    assert_eq!(pitch(TEXT_LINE_SPACING_EXACTLY, 1.0), 2.0);
}

#[test]
fn an_edit_has_only_the_changed_parts() {
    let before = TextContent::default();
    let turned = TextContent {
        turn: degrees("90").unwrap(),
        ..before.clone()
    };
    assert_eq!(quarter_turn(turned.turn), 90);
    let args = changes((0, 4), &turned, &before);
    assert!(args.text.is_none() && args.height.is_empty() && args.line_spacing.is_none());
    assert!(args.rotation.ends_with(" rad"));
}

#[test]
fn a_fill_color_is_refused() {
    let units = UnitsOfMeasure::default();
    let mut content = TextContent::default();
    let mut fill = |option| set_format(&mut content, (Choice::FILL, option), &units);
    assert_eq!(fill(SHEET_COLOR), Ok(true));
    assert!(fill("#ff0000").unwrap_err().contains("#ff0000"));
}
