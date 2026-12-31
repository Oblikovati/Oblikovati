// SPDX-License-Identifier: GPL-2.0-only
//! The places of the section planes.
use super::SectionPlanes;

fn planes(count: usize, range: Option<[f64; 2]>) -> SectionPlanes {
    SectionPlanes {
        origin: [0.0; 3],
        normal: [0.0, 0.0, 2.0],
        step: 0.1,
        count,
        range,
    }
}

#[test]
fn both_ends_of_a_range_have_a_plane() {
    let places = planes(1, Some([-0.1, 0.2])).offsets().unwrap();
    assert_eq!(places.len(), 4, "{places:?}");
    assert!((places[3] - 0.2).abs() < 1e-12, "{places:?}");
    assert_eq!(planes(3, None).offsets().unwrap(), [0.0, 0.1, 0.2]);
}

#[test]
fn a_wrong_step_count_or_range_is_refused() {
    let mut flat = planes(1, None);
    flat.step = 0.0;
    assert!(flat.offsets().unwrap_err().contains("stepSize"));
    assert!(
        planes(0, None)
            .offsets()
            .unwrap_err()
            .contains("planeCount 0")
    );
    let reversed = planes(1, Some([1.0, 0.0])).offsets();
    assert!(reversed.unwrap_err().contains("after the start"));
    let endless = planes(1, Some([0.0, 1.0e9])).offsets();
    assert!(endless.unwrap_err().contains("expected 1 to"));
}

#[test]
fn a_size_changes_only_the_planes_that_have_it() {
    let mut counted = planes(1, None);
    assert!(counted.set_size("stepSize", 2.0) && !counted.set_size("rangeEnd", 2.0));
    let mut ranged = planes(1, Some([0.0, 1.0]));
    assert!(ranged.set_size("rangeEnd", 2.0) && !ranged.set_size("depth", 2.0));
    assert_eq!((counted.step, ranged.range), (2.0, Some([0.0, 2.0])));
}
