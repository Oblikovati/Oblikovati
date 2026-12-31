// SPDX-License-Identifier: GPL-2.0-only
use crate::features::test_args_fixture::fixture;

#[test]
fn a_stored_plane_has_a_square_around_its_origin() {
    let part = fixture().doc;
    let square = part
        .stored_plane_outline("storedPlane:1,2,3,0,0,1")
        .unwrap();
    assert_eq!(square.len(), 4);
    assert!(square.iter().flatten().all(|at| at[2] == 3.0));
    assert_eq!(part.stored_plane_outline("plane/4"), None);
}
