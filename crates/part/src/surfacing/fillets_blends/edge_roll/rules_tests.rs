// SPDX-License-Identifier: GPL-2.0-only
use super::super::{RollGap, tests::walled};
use super::*;

/// The refusal of a fillet flange with one change.
fn refused(change: impl FnOnce(&mut RolledEdgeSpec)) -> String {
    let mut spec = walled(0.0);
    assert_eq!(spec.validate(), Ok(()));
    change(&mut spec);
    spec.validate().unwrap_err()
}

#[test]
fn a_size_outside_its_range_is_refused_with_the_range() {
    let text = refused(|spec| spec.sides[0].section.size = RollLaw::constant(100.1));
    assert_eq!(text, "radius 1001 mm: expected 0.01 to 1000 mm");
    let text = refused(|spec| spec.sides[0].flange.length = RollLaw::constant(0.0));
    assert_eq!(text, "flange length 0 mm: expected 0.01 to 1000 mm");
    let text = refused(|spec| spec.sides[0].flange.angle = RollLaw::constant(181.0));
    assert!(text.contains("-180 to 180"), "{text}");
    let text = refused(|spec| spec.sides[0].range = [0.8, 0.2]);
    assert!(text.contains("0.8 to 0.2"), "{text}");
    let text = refused(|spec| spec.sides[0].section.form_factor = 3.0);
    assert!(text.contains("form factor 3"), "{text}");
}

#[test]
fn the_wall_angle_has_a_limit_of_89_degrees() {
    let text = refused(|spec| {
        if let RollStart::Wall(wall) = &mut spec.sides[0].start {
            wall.angle = RollLaw::constant(95.0);
        }
    });
    assert_eq!(text, "wall angle 95 degrees: expected -89 to 89 degrees");
    let mut spec = walled(0.0);
    if let RollStart::Wall(wall) = &mut spec.sides[0].start {
        wall.angle = RollLaw::constant(89.000_000_000_000_01);
    }
    assert_eq!(spec.validate(), Ok(()));
}

/// The panel refuses a value before the user selects a curve, in the words of the engine.
#[test]
fn one_size_is_refused_without_a_rolled_edge() {
    let text = RollSize::WallAngle.refusal(95.0).unwrap();
    assert_eq!(text, "wall angle 95 degrees: expected -89 to 89 degrees");
    assert_eq!(RollSize::WallAngle.refusal(-89.0), None);
    assert_eq!(RollSize::Section.refusal(15.0), None);
    let text = RollSize::GapSection.refusal(15.0).unwrap();
    assert_eq!(text, "radius 150 mm: expected 0.1 to 100 mm");
    let text = RollSize::FormFactor.refusal(2.5).unwrap();
    assert_eq!(text, "form factor 2.5: expected 0.1 to 2");
    for size in [RollSize::FlangeLength, RollSize::GapDistance] {
        assert!(size.refusal(0.0).unwrap().contains("expected"), "{size:?}");
    }
    assert!(RollSize::FlangeAngle.refusal(181.0).is_some());
}

#[test]
fn an_option_without_a_function_is_refused() {
    let text = refused(|spec| spec.sides[0].section.mode = SurfaceFilletMode::Chordal);
    assert!(text.contains("Chordal"), "{text}");
    let text = refused(|spec| spec.sides[0].flange.end = RollEnd::Draft([0.0, 0.0, 1.0]));
    assert!(text.contains("draft angle"), "{text}");
    let text = refused(|spec| {
        spec.sides[0].start = RollStart::Contact;
        spec.sides[0].flange.end = RollEnd::Tangent;
    });
    assert!(text.contains("tube"), "{text}");
    let text = refused(|spec| spec.piece = RollPiece::Closeout);
    assert!(text.contains("Closeout"), "{text}");
}

/// The section of a gap has a smaller range than that of a fillet flange.
#[test]
fn a_gap_has_two_sides_and_its_own_ranges() {
    let gap = |distance: f64, closeout| RollGap {
        distance: RollLaw::constant(distance),
        is_centered: false,
        flip: false,
        closeout,
    };
    let text = refused(|spec| spec.gap = Some(gap(0.5, false)));
    assert!(text.contains("1 sides"), "{text}");
    let pair = |spec: &mut RolledEdgeSpec| spec.sides.push(spec.sides[0].clone());
    let text = refused(|spec| {
        pair(spec);
        spec.gap = Some(gap(0.5, false));
        spec.sides[1].section.size = RollLaw::constant(15.0);
    });
    assert_eq!(text, "radius 150 mm: expected 0.1 to 100 mm");
    let text = refused(|spec| {
        pair(spec);
        spec.gap = Some(gap(0.5, true));
        spec.sides[1].flange.create = false;
    });
    assert!(text.contains("closeout"), "{text}");
}
