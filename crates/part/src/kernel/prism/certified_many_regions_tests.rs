// SPDX-License-Identifier: GPL-2.0-only
//! The threads for many regions change the time, and not the bodies (#4432).
use super::*;

/// Regions beside each other, each with its own size, and all of them in one profile.
fn row_of_squares(count: u64) -> (SketchProfile, Vec<SketchPrismSelection>) {
    let mut parts =
        (0..count).map(|i| square_at(1. + i as f64 / 10., [3. * i as f64, 0.], 100 * i));
    let (mut profile, first) = parts.next().expect("a square");
    let mut selections = vec![first];
    for (more, selection) in parts {
        profile.vertices.extend(more.vertices);
        profile.curves.extend(more.curves);
        selections.push(selection);
    }
    (profile, selections)
}

#[test]
fn many_regions_give_the_same_bodies_in_the_same_order_as_one_after_the_other() {
    let (profile, selections) = row_of_squares(21);
    let settings = resolution(ToleranceCap::Refuse(1e-5));
    let vector = [0., 0., 0.5];
    let together = retain_certified_profile_prisms(&profile, &selections, vector, settings);
    let together = together.unwrap();
    assert_eq!(together.len(), selections.len());
    for (selection, body) in selections.iter().zip(&together) {
        let alone = retain_certified_tapered_prism(&profile, selection, vector, settings, None);
        let (alone, body) = (alone.unwrap().body, &body.body);
        assert_eq!(
            format!("{:?}", alone.report()),
            format!("{:?}", body.report())
        );
    }
}

#[test]
fn a_refused_height_is_reported_for_many_regions_as_for_one() {
    let (profile, selections) = row_of_squares(5);
    let settings = resolution(ToleranceCap::Refuse(1e-5));
    let flat = [0.; 3];
    let together = retain_certified_profile_prisms(&profile, &selections, flat, settings);
    let alone = retain_certified_profile_prism(&profile, &selections[0], flat, settings);
    let cause = |failure: EvaluationFailure| format!("{failure:?}");
    assert_eq!(together.err().map(cause), alone.err().map(cause));
}
