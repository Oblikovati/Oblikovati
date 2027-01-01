// SPDX-License-Identifier: GPL-2.0-only
use super::{
    super::{border_loops, test_sheets::sheet},
    *,
};

#[test]
fn a_flat_sheet_keeps_only_its_four_corners() {
    let (reduced, _) = reduced_within(&sheet(8, |_, _| 0.0), 0.005).unwrap();
    assert_eq!(reduced.triangles.len(), 2);
    assert_eq!(border_loops(&reduced).unwrap()[0].len(), 4);
}

#[test]
fn a_curved_sheet_stays_in_the_limit_and_a_larger_limit_gives_fewer_triangles() {
    let waves = sheet(40, |x, y| 0.3 * (x * 0.6).sin() * (y * 0.6).cos());
    let count = |limit: f64| {
        let (reduced, _) = reduced_within(&waves, limit).unwrap();
        assert!(mesh_deviation(&waves, &reduced) <= limit, "{limit} cm");
        reduced.triangles.len()
    };
    let (fine, coarse) = (count(0.005), count(0.05));
    assert!(
        coarse * 2 < fine && fine * 2 < waves.triangles.len(),
        "{fine} and {coarse}"
    );
}

#[test]
fn a_limit_of_zero_is_refused() {
    let cause = reduced_within(&sheet(2, |_, _| 0.0), 0.0)
        .unwrap_err()
        .to_string();
    assert!(cause.contains("more than 0"), "{cause}");
}
