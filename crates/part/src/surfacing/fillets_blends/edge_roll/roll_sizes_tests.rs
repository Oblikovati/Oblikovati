// SPDX-License-Identifier: GPL-2.0-only
use super::super::{
    FilletTrimType, RollGap, RollMeasure,
    tests::{plate, tube, walled},
};
use super::*;

const SIZE: NewSize = NewSize {
    cm: 0.3,
    degrees: 30.0,
    number: 0.7,
};

#[test]
fn a_law_has_rising_positions() {
    let law = RollLaw::through(vec![(0.0, 1.0), (1.0, 3.0)]).unwrap();
    assert_eq!(law.eval(0.5), 2.0);
    assert_eq!(law.stations().map(<[_]>::len), Some(2));
    assert!(RollLaw::constant(4.0).stations().is_none());
    assert_eq!(RollLaw::constant(4.0).eval(0.7), 4.0);
    for wrong in [
        vec![(0.0, 1.0)],
        vec![(0.5, 1.0), (0.5, 2.0)],
        vec![(0.0, 1.0), (1.2, 2.0)],
        vec![(0.0, f64::NAN), (1.0, 2.0)],
    ] {
        assert!(RollLaw::through(wrong.clone()).is_err(), "{wrong:?}");
    }
}

#[test]
fn a_parameter_changes_the_size_at_its_place() {
    let mut spec = walled(0.0);
    for key in [
        "section/radius",
        "flange/length",
        "flange/angle",
        "wallAngle",
        "section/formFactor",
    ] {
        assert!(spec.set_size(key, SIZE), "{key}");
    }
    let side = &spec.sides[0];
    assert_eq!(side.section.size.eval(0.0), 0.3);
    assert_eq!(side.flange.length.eval(0.0), 0.3);
    assert_eq!(side.flange.angle.eval(0.0), 30.0);
    assert_eq!(side.section.form_factor, 0.7);
    for key in [
        "section/centerRadius",
        "section/radiusStations/0/radius",
        "gapDistance",
        "other",
    ] {
        assert!(!spec.set_size(key, SIZE), "{key}");
    }
}

#[test]
fn a_station_and_a_side_have_their_own_places() {
    let mut spec = tube(
        plate(),
        crate::surfacing::NurbsCurve3D::from_cvs(1, vec![[8.0, 0.0, 0.0], [8.0, 10.0, 0.0]], None)
            .unwrap(),
    );
    spec.sides[0].section.size = RollLaw::through(vec![(0.0, 0.2), (1.0, 0.2)]).unwrap();
    assert!(spec.set_size("section/radiusStations/1/radius", SIZE));
    assert!(!spec.set_size("section/radiusStations/2/radius", SIZE));
    assert!(!spec.set_size("section/radius", SIZE));
    assert_eq!(spec.sides[0].section.size.eval(1.0), 0.3);
    spec.sides.push(spec.sides[0].clone());
    spec.sides[1].section.measure = RollMeasure::CenterRadius;
    spec.sides[1].section.size = RollLaw::constant(0.5);
    spec.gap = Some(RollGap {
        distance: RollLaw::constant(0.5),
        is_centered: false,
        flip: false,
        closeout: false,
    });
    spec.trim = FilletTrimType::Automatic;
    assert!(spec.set_size("secondarySection/centerRadius", SIZE));
    assert!(spec.set_size("gapDistance", SIZE));
    assert_eq!(spec.sides[1].section.size.eval(0.0), 0.3);
    assert_eq!(spec.gap.unwrap().distance.eval(0.0), 0.3);
}
