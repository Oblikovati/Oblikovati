// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[test]
fn freedom_restore_maps_constants_and_checks_reduced_shape() {
    let layout = GroundedLayout::new(&[1.0, 2.0, 3.0], &BTreeSet::from([1]));
    assert_eq!(
        layout.restore_freedoms(&[true, false]).unwrap(),
        [true, false, false]
    );
    let cause = layout.restore_freedoms(&[]).unwrap_err().to_string();
    assert!(cause.contains("grounded coordinate freedom has 0"));
    assert!(cause.contains("expected 2 active values"));
    assert!(layout.restore(&[]).is_err());
    assert_eq!(
        layout.active_constants(&[(0, 4.), (1, 5.), (2, -0.)]),
        [(0, 4.), (1, -0.)]
    );
}
