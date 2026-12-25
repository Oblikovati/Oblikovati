// SPDX-License-Identifier: GPL-2.0-only
//! Ordinate dimensions beside a view at 1:2 with its origin at [80, 90] (#4434).

use super::*;
use crate::slices::baseline::tests::drawing_with_a_view;

const ORIGIN: [f64; 2] = [80.0, 90.0];
/// One point above the origin, and one below it.
const POINTS: [[f64; 2]; 3] = [[95.0, 100.0], [80.0, 75.0], [99.0, 100.0]];

fn drawing_with_a_set() -> (DrawingDocument, Vec<String>) {
    let mut doc = drawing_with_a_view();
    let layout = BaselineLayout {
        view: "VIEW1".into(),
        vertical: true,
        line_mm: [150.0, 95.0],
        is_set: true,
        joins: Vec::new(),
    };
    let names = DrawingCommandSlice::place_ordinates(&mut doc, &layout, ORIGIN, &POINTS).unwrap();
    (doc, names)
}

fn values(doc: &DrawingDocument) -> Vec<f64> {
    let ordinates = doc.ordinate_dimensions_on_sheet(0);
    ordinates.iter().map(|own| own.display_value_mm()).collect()
}

#[test]
fn the_origin_and_each_new_coordinate_get_a_label_in_one_line() {
    let (mut doc, names) = drawing_with_a_set();
    assert_eq!(values(&doc), [0.0, 20.0, 30.0]);
    let ordinates = doc.ordinate_dimensions_on_sheet(0);
    let places: Vec<_> = ordinates.iter().map(|own| own.text_position_mm).collect();
    assert_eq!(places, [[150.0, 90.0], [150.0, 100.0], [150.0, 75.0]]);
    let (layout, origin) = DrawingCommandSlice::ordinate_layout(&doc, &names[0]).unwrap();
    assert_eq!((layout.joins.len(), origin), (3, ORIGIN));
    let again = DrawingCommandSlice::place_ordinates(&mut doc, &layout, origin, &POINTS);
    assert!(again.is_err(), "each coordinate has a label");
    DrawingCommandSlice::place_ordinates(&mut doc, &layout, origin, &[[90.0, 110.0]]).unwrap();
    assert_eq!(values(&doc), [0.0, 20.0, 30.0, 40.0]);
    assert_eq!(doc.ordinate_origins_on_sheet(0).len(), 1);
}

#[test]
fn signs_and_precision_go_to_all_members() {
    let (mut doc, names) = drawing_with_a_set();
    for (row, expected) in [
        ("Reverse Direction", [0.0, 20.0, 30.0]),
        ("Positive Both Directions", [0.0, -20.0, 30.0]),
        ("Reverse Direction", [0.0, 20.0, -30.0]),
        ("0", [0.0, 20.0, -30.0]),
    ] {
        DrawingCommandSlice::choose_for_ordinates(&mut doc, &names[1], row).unwrap();
        assert_eq!(values(&doc), expected, "after {row:?}");
    }
    let ordinates = doc.ordinate_dimensions_on_sheet(0);
    assert!(ordinates.iter().all(|own| own.precision == Some(0)));
    assert!(DrawingCommandSlice::choose_for_ordinates(&mut doc, &names[1], "Wide").is_err());
}

#[test]
fn a_hidden_origin_is_not_found_and_the_menu_shows_it() {
    let (mut doc, names) = drawing_with_a_set();
    let near =
        |doc: &DrawingDocument| DrawingCommandSlice::ordinate_origin_near(doc, [81.0, 90.0], 2.0);
    assert_eq!(near(&doc), Some(("VIEW1".into(), ORIGIN)));
    DrawingCommandSlice::choose_for_ordinates(&mut doc, &names[0], HIDE_ORIGIN).unwrap();
    assert_eq!(near(&doc), None);
    let (options, precisions) = DrawingCommandSlice::ordinate_menu(&doc, &names[0]).unwrap();
    assert!(options.contains(&(HIDE_ORIGIN, true)));
    assert!(precisions.contains(&("0.12", true)), "{precisions:?}");
}
