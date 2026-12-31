// SPDX-License-Identifier: GPL-2.0-only
//! The places of the dimension labels.
use super::*;

#[test]
fn hidden_anchors_do_not_create_false_edge_labels() {
    let mut label = GuiDimensionLabel {
        pixel: [90, 150],
        placed: false,
        line: None,
        bend: Vec::new(),
        witnesses: None,
        unit: None,
        text: "10".into(),
        basic_box: false,
        role: crate::GuiDimensionLabelRole::Driving,
        edit: None,
    };
    let layout = ViewportLayout {
        scale: [1., 1.],
        origin: [100., 100.],
        area: [100., 100.],
        extent: [200, 200],
    };
    let visible =
        |label: &GuiDimensionLabel| label_reaches_viewport(label, [90., 150.], [10., 10.], layout);
    assert!(!visible(&label));
    label.line = Some([[80, 150], [99, 150]]);
    assert!(!visible(&label));
    label.line = Some([[80, 150], [110, 150]]);
    assert!(visible(&label));
}

/// The user can put two texts on each other (dimension-expression-15).
#[test]
fn a_placed_label_stays_on_a_different_label() {
    let mut label = GuiDimensionLabel {
        pixel: [90, 50],
        placed: true,
        line: None,
        bend: Vec::new(),
        witnesses: None,
        unit: None,
        text: "10".into(),
        basic_box: false,
        role: crate::GuiDimensionLabelRole::Driving,
        edit: None,
    };
    let layout = ViewportLayout {
        scale: [1., 1.],
        origin: [0., 0.],
        area: [200., 100.],
        extent: [200, 100],
    };
    let mut occupancy = Occupancy::default();
    let mut place = |label: &GuiDimensionLabel| {
        place_visible_label(label, [90., 50.], [20., 10.], layout, &mut occupancy).center
    };
    assert_eq!(place(&label), [90., 50.]);
    assert_eq!(place(&label), [90., 50.]);
    label.placed = false;
    assert_ne!(
        place(&label),
        [90., 50.],
        "this one has no place of its own"
    );
}

#[test]
fn clipped_dimension_lines_are_visible_but_hidden_lines_are_not() {
    let area = [100., 100.];
    assert!(segment_intersects_viewport([-10., 50.], [10., 50.], area));
    assert!(!segment_intersects_viewport([-10., 50.], [-1., 50.], area));
    assert!(!segment_intersects_viewport(
        [-10., -10.],
        [110., -10.],
        area
    ));
    assert!(segment_intersects_viewport([50., -10.], [50., 110.], area));
}

#[test]
fn separated_labels_keep_their_user_positions() {
    let mut occupied = Occupancy::default();
    let size = [36., 14.];
    let first = [150., 100.];
    occupied.insert(Box2::around(first, size));
    let second = [320., 180.];
    assert_eq!(
        choose_center(second, size, [640., 480.], &mut occupied),
        second
    );
}

#[test]
fn overlapping_labels_find_distinct_visible_positions() {
    let mut occupied = Occupancy::default();
    let size = [50., 14.];
    let first = [320., 240.];
    occupied.insert(Box2::around(first, size));
    let next = choose_center(first, size, [640., 480.], &mut occupied);
    assert_ne!(first, next);
    assert!(!occupied.collides(Box2::around(next, size)));
}

#[test]
fn edge_collision_uses_a_visible_candidate() {
    let mut occupied = Occupancy::default();
    let size = [80., 18.];
    let area = [320., 200.];
    let first = clamp_center([0., 0.], size, area);
    occupied.insert(Box2::around(first, size));
    let next = choose_center([0., 0.], size, area, &mut occupied);
    let bounds = Box2::around(next, size);
    assert!(next[0] >= size[0] / 2. && next[1] >= size[1] / 2.);
    assert!(next[0] <= area[0] - size[0] / 2. && next[1] <= area[1] - size[1] / 2.);
    assert!(!occupied.collides(bounds));
}

#[test]
fn search_is_deterministic_when_the_viewport_is_full() {
    let mut occupied = Occupancy::default();
    let area = [24., 16.];
    let size = area;
    let anchor = [12., 8.];
    occupied.insert(Box2::around(anchor, size));
    assert_eq!(choose_center(anchor, size, area, &mut occupied), anchor);
}

#[test]
fn spiral_visits_distinct_candidates() {
    let offsets: std::collections::BTreeSet<_> = (0..MAX_CANDIDATES).map(spiral_offset).collect();
    assert_eq!(offsets.len(), MAX_CANDIDATES);
    assert!(!offsets.contains(&(0, 0)));
}

#[test]
fn repeated_overlaps_reuse_the_search_without_reusing_occupied_space() {
    let mut occupied = Occupancy::default();
    let size = [30., 12.];
    for _ in 0..80 {
        let center = choose_center([320., 240.], size, [640., 480.], &mut occupied);
        let bounds = Box2::around(center, size);
        assert!(!occupied.collides(bounds));
        occupied.insert(bounds);
    }
}

#[test]
fn oversized_labels_are_checked_without_indexing_a_huge_grid() {
    let mut occupied = Occupancy::default();
    let huge = Box2::around([500_000., 500_000.], [1_000_000., 1_000_000.]);
    occupied.insert(huge);
    assert!(occupied.cells.is_empty());
    assert!(occupied.collides(Box2::around([10., 10.], [20., 20.])));
    assert!(!occupied.collides(Box2::around([2_000_000., 2_000_000.], [20., 20.])));
}
