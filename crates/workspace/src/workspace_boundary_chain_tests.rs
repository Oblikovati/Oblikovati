// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn only_a_curve_of_a_sketch_has_a_sketch_and_a_number() {
    let curve = sketch_curve("sketch:2/entity/5").expect("a curve");
    assert_eq!(curve_item(curve.0, curve.1), "sketch:2/entity/5");
    for other in [
        "sketch:2",
        "sketch:2/profile/0",
        "face:0a",
        "sketch:x/entity/5",
    ] {
        assert!(sketch_curve(other).is_none(), "{other}");
    }
}
