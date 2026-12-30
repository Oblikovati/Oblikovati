// SPDX-License-Identifier: GPL-2.0-only
//! The keys of the selected parts of splines.

use super::*;

#[test]
fn a_key_names_one_part_of_one_sketch() {
    let part = (SketchEntityId(7), 2);
    for word in [POLYGON, HANDLE] {
        let key = part_key(DocumentSketchId(3), word, part);
        assert_eq!(part_of_key(DocumentSketchId(3), &key), Some((word, part)));
        assert_eq!(part_of_key(DocumentSketchId(4), &key), None);
    }
    assert_eq!(part_of_key(DocumentSketchId(3), "sketch:3/entity/7"), None);
}
