// SPDX-License-Identifier: GPL-2.0-only
//! The cameras of a document in the Model Browser (#4405).

use super::browser_rows_tests::{Probe, asks};
use crate::*;

#[test]
fn a_camera_has_a_row_that_shows_and_deletes_it() {
    let _lease = crate::test_context::acquire();
    let mut probe = Probe::new(GuiCommandState {
        document: Some(12),
        browser: Some(GuiModelBrowser {
            name: "Hull".into(),
            cameras: vec!["Camera#1".into(), "Camera#3".into()],
            ..Default::default()
        }),
        ..Default::default()
    });
    probe.find("Cameras");
    probe.find("Camera#1");
    let show = GuiBrowserChoice::ShowCamera("Camera#3".into());
    let delete = GuiBrowserChoice::DeleteCamera("Camera#3".into());
    assert!(asks(&probe.choose("Camera#3", "Show"), &show));
    assert!(asks(&probe.choose("Camera#3", "Delete"), &delete));
    let mut press = || probe.press("Camera#3", GuiPointerButton::Left);
    assert!(!asks(&press(), &show), "one click");
    assert!(asks(&press(), &show), "a double-click");
}
