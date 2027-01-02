// SPDX-License-Identifier: GPL-2.0-only
//! The icons of the options of a choice field.

use super::*;

/// One option without an icon takes the icons, and the menu for their style, from the full
/// row (#4429).
#[test]
fn each_orientation_of_a_sweep_has_its_own_icon() {
    let options = ["Follow Path", "Fixed", "Guide"];
    let icons = options.map(|option| icon(option).expect(option));
    assert_ne!(icons[0], icons[1]);
    assert_ne!(icons[1], icons[2]);
    assert_ne!(icons[0], icons[2]);
}

#[test]
fn an_icon_stays_in_its_square() {
    for ([left, top, right, bottom], _) in [GUIDE, INSCRIBED, CIRCUMSCRIBED].concat() {
        assert!(0. <= left && left < right && right <= 1.);
        assert!(0. <= top && top < bottom && bottom <= 1.);
    }
}
