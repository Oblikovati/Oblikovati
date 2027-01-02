// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn a_place_and_a_section_have_their_own_words() {
    assert_eq!(kind_name(SelectorKind::Place), "point or work plane");
    assert_eq!(kind_name(SelectorKind::Section), "section");
    assert_eq!(kind_name(SelectorKind::Curve), "edge or sketch curve");
}
