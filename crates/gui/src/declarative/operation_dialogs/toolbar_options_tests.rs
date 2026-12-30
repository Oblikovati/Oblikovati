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

/// The rows went away below the pointer that chose Auto Fade in the menu (copy-22, #4429).
#[test]
fn a_toolbar_stays_full_after_its_menu_until_the_pointer_moves() {
    let mut options = ToolbarOptions::default();
    let row = [600., 420.];
    assert!(!options.keeps_full(false, row));
    assert!(options.keeps_full(true, row));
    assert!(options.keeps_full(false, row));
    assert!(!options.keeps_full(false, [600., 500.]));
    assert!(!options.keeps_full(false, row), "the menu is closed");
}
