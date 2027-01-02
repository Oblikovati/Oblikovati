// SPDX-License-Identifier: GPL-2.0-only
use super::super::test_pattern_support::sketch;
use super::*;
use crate::sketch::SketchEntityId;

/// The length of the fill multiplied by the distance of its lines.
fn filled_area(region: &Region) -> f64 {
    let [bottom, top] = height_range(region);
    let lines = fill_lines(region).into_iter();
    let length: f64 = lines.map(|[a, b]| b[0] - a[0]).sum();
    length * (top - bottom) / f64::from(FILL_LINES)
}

#[test]
fn a_closed_chain_of_lines_is_a_region() {
    let region = region_at(&sketch(), ([1.0, 1.0], 0.1)).expect("the rectangle");
    assert!(matches!(&region, Region::Polygon(corners) if corners.len() == 4));
    assert_eq!(area(&region), 48.0);
    assert_eq!(region_at(&sketch(), ([5.0, 5.0], 0.1)), None);
}

#[test]
fn construction_geometry_bounds_no_region() {
    let inside_circle = region_at(&sketch(), ([4.2, 0.0], 0.1));
    assert_eq!(inside_circle, None);
}

#[test]
fn a_circle_in_a_circle_is_a_hole() {
    let mut rings = Sketch2D::default();
    let center = SketchEntityId(1);
    rings.add_defining_point(center, [0.0; 2]).unwrap();
    rings.add_circle(SketchEntityId(2), center, 1.0).unwrap();
    rings.add_circle(SketchEntityId(3), center, 3.0).unwrap();
    let ring = Region::Annulus {
        center: [0.0; 2],
        outer_radius: 3.0,
        inner_radius: 1.0,
    };
    assert_eq!(region_at(&rings, ([2.0, 0.0], 0.1)), Some(ring.clone()));
    let disk = region_at(&rings, ([0.5, 0.0], 0.1));
    assert!(matches!(disk, Some(Region::Circle { radius: 1.0, .. })));
    // The lines cover the area of the region with an error below one part in 100.
    assert!((filled_area(&ring) / area(&ring) - 1.0).abs() < 0.01);
}

#[test]
fn an_open_chain_bounds_nothing() {
    let mut open = sketch();
    open.delete_entities(&[SketchEntityId(12)]).unwrap();
    assert_eq!(region_at(&open, ([0.0, 0.0], 0.1)), None);
}

/// A click beside the outline selects the region of the outline (pattern-rectangular-18).
#[test]
fn a_click_on_an_outline_selects_its_region() {
    let outside = region_at(&sketch(), ([4.05, 1.0], 0.1));
    assert!(matches!(outside, Some(Region::Polygon(_))));
    assert_eq!(region_at(&sketch(), ([4.2, 1.0], 0.1)), None);
}
