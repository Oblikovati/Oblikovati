// SPDX-License-Identifier: GPL-2.0-only
//! The rule for the number of spans along a fillet (#4405).
use super::FilletSpans;
use crate::surfacing::{
    fillets_blends::{FilletRadiusLaw, SurfaceFilletSpec},
    primary_surfaces::{NurbsSurfacePatch, basis::compress_knots, primitive_plane},
};

/// A fillet with a radius that changes from 0.5 cm to 1.5 cm and back.
fn fillet(spans: FilletSpans) -> Result<NurbsSurfacePatch, String> {
    let (x, y, z) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
    let floor = primitive_plane([0.0; 3], x, y, 10.0, 6.0).expect("a floor");
    let wall = primitive_plane([0.0; 3], z, x, 6.0, 10.0).expect("a wall");
    let mut spec = SurfaceFilletSpec::between([floor, wall], 0.5);
    let radii = vec![(0.0, 0.5), (0.3, 1.5), (1.0, 0.5)];
    spec.radius_law = Some(FilletRadiusLaw::MultiStation(radii));
    spec.spans = spans;
    spec.build()
}

fn count(fillet: &NurbsSurfacePatch) -> usize {
    compress_knots(&fillet.u_knots).0.len() - 1
}

#[test]
fn an_exact_number_of_spans_is_the_number_of_the_fillet() {
    let made = fillet(FilletSpans::Exact(37)).expect("a fillet");
    assert_eq!(count(&made), 37);
}

#[test]
fn a_maximum_uses_no_more_spans_than_the_accuracy_needs() {
    let made = fillet(FilletSpans::Maximum(37)).expect("a fillet");
    assert!((2..=37).contains(&count(&made)), "{}", count(&made));
    let least = count(&made);
    let same = fillet(FilletSpans::Maximum(least)).expect("a fillet");
    assert_eq!(count(&same), least);
}

#[test]
fn too_few_spans_for_the_accuracy_are_refused() {
    for spans in [FilletSpans::Maximum(1), FilletSpans::Exact(1)] {
        let refused = fillet(spans).unwrap_err();
        assert!(refused.contains("at most 1 spans"), "{refused}");
    }
}
