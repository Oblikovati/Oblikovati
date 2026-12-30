// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_box_has_twelve_edges_and_a_flat_box_has_no_edge_without_a_length() {
    let solid = box_edges([[0.0; 3], [1.0, 2.0, 3.0]]);
    assert_eq!(solid.len(), 12);
    assert!(solid.contains(&[[1.0, 0.0, 3.0], [1.0, 2.0, 3.0]]));
    let flat = box_edges([[0.0; 3], [1.0, 2.0, 0.0]]);
    assert_eq!(flat.len(), 8, "each edge of the outline is there two times");
}

#[test]
fn the_distance_to_a_line_ends_at_its_ends() {
    let line = [[0, 0], [10, 0]];
    assert_eq!(distance_to_line([5, 3], line), 3.0);
    assert_eq!(distance_to_line([13, 4], line), 5.0);
    assert_eq!(distance_to_line([3, 4], [[0, 0]; 2]), 5.0);
}

#[test]
fn a_number_outside_its_range_is_refused_with_its_value() {
    let panel = |value: &str| looks_panel(TRANSPARENCY, "", &[(SURFACES, value.into())]);
    assert_eq!(number_of(&panel("50"), SURFACES, [0.0, 100.0]), Ok(50.0));
    let refused = number_of(&panel("101"), SURFACES, [0.0, 100.0]).unwrap_err();
    assert!(refused.contains("Surfaces \"101\""), "{refused}");
}

#[test]
fn a_color_is_three_numbers_from_0_to_255() {
    let panel = |value: &str| looks_panel(DRAW_STYLE, "", &[(COLOR, value.into())]);
    let color = color_of(&panel("0 51 255"), COLOR).unwrap();
    assert_eq!([color.r, color.g, color.b], [0.0, 0.2, 1.0]);
    assert_eq!(color_text(&color), "0 51 255");
    for wrong in ["0 0", "0 0 256", "blue"] {
        let refused = color_of(&panel(wrong), COLOR).unwrap_err();
        assert!(refused.contains(wrong), "{refused}");
    }
}
