// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn comb(count: usize) -> Vec<Deviation> {
    let needle = |index: usize| Deviation {
        distance: index as f64,
        at: [0.0; 3],
        foot: [0.0; 3],
    };
    (0..count).map(needle).collect()
}

fn with(density: f64) -> LocatorOptions {
    let mut options = LocatorOptions::default();
    options.numbers.insert(DENSITY.id.into(), density);
    options
}

#[test]
fn a_low_density_keeps_the_two_ends() {
    let found = with_density(&with(0.05), comb(32), |_| panic!("no new places")).unwrap();
    let sizes: Vec<_> = found.iter().map(|it| it.distance).collect();
    assert_eq!(sizes.len(), 8);
    assert_eq!([sizes[0], sizes[7]], [0.0, 31.0]);
}

#[test]
fn a_high_density_measures_more_places_and_the_usual_one_does_not() {
    let found = with_density(&with(0.4), comb(32), |count| Ok(comb(count))).unwrap();
    assert_eq!(found.len(), 64);
    let usual = with_density(&LocatorOptions::default(), comb(32), |_| {
        panic!("no places")
    });
    assert_eq!(usual.unwrap().len(), 32);
}

#[test]
fn the_precision_changes_the_digits() {
    let units = UnitsOfMeasure::default();
    let mut options = LocatorOptions::default();
    assert_eq!(*options.units(&units), units);
    options.numbers.insert(PRECISION.id.into(), 1.0);
    assert_eq!(options.units(&units).display_options().length_precision, 1);
}
