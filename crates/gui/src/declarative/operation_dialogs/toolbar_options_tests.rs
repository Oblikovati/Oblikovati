// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for mini-toolbar fade options.

use super::*;

#[test]
fn a_toolbar_fades_only_when_the_pointer_is_away() {
    let mut options = ToolbarOptions::default();
    assert_eq!(options.alpha(), 1.);
    options.fades = true;
    assert_eq!(options.alpha(), FADED);
    options.is_pointed = true;
    assert_eq!(options.alpha(), 1.);
}
