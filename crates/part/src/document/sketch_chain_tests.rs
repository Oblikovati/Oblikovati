// SPDX-License-Identifier: GPL-2.0-only
//! The text of a sketch curve in a panel (#4432).

use super::*;

#[test]
fn only_a_curve_of_a_sketch_has_a_sketch_and_a_number() {
    let curve = (DocumentSketchId(2), SketchEntityId(5));
    assert_eq!(sketch_curve("sketch:2/entity/5"), Some(curve));
    for other in [
        "sketch:2",
        "sketch:2/profile/0",
        "face:0a",
        "sketch:x/entity/5",
    ] {
        assert!(sketch_curve(other).is_none(), "{other}");
    }
}
