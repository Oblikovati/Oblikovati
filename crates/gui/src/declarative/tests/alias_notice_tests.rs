// SPDX-License-Identifier: GPL-2.0-only
//! A refusal stays readable while the refused alias is still in the command line (#4429).

use crate::declarative::alias_notice::AliasNotice;

#[test]
fn a_new_result_replaces_the_typed_alias_until_the_next_letter() {
    let mut notice = AliasNotice::default();
    assert_eq!(notice.follow(Some("e"), Some("Ready")), Some("e"));
    assert_eq!(notice.follow(Some("e"), Some("Ready")), Some("e"));
    let refusal = Some("Extrude: expected a closed profile");
    assert_eq!(notice.follow(Some("e"), refusal), None);
    assert_eq!(notice.follow(Some("e"), refusal), None);
    assert_eq!(notice.follow(Some("ex"), refusal), Some("ex"));
    assert_eq!(notice.follow(None, refusal), None);
    assert_eq!(notice.follow(Some("ex"), refusal), Some("ex"));
}
