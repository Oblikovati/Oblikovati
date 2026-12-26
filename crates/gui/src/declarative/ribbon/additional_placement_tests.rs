// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for ribbon additional-command area placement.

use super::beside_command_panel;

#[test]
fn an_area_goes_to_the_side_of_the_panel_that_has_room() {
    let place = |panel, right| beside_command_panel([300., 150.], [230., 400.], right, panel);
    let below = Some([[370., 160.], [680., 580.]]);
    assert_eq!(place(None, 1440.), 300.);
    assert_eq!(place(below, 1440.), 680.);
    assert_eq!(place(below, 800.), 140.);
    assert_eq!(place(Some([[100., 160.], [680., 580.]]), 800.), 300.);
    assert_eq!(place(Some([[900., 160.], [1200., 580.]]), 1440.), 300.);
}
