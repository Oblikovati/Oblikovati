// SPDX-License-Identifier: GPL-2.0-only
//! The controls of the window of Show Image in a real frame (#4405).

use super::browser_rows_tests::Probe;
use crate::*;
use std::sync::Arc;

fn viewer() -> Probe {
    let picture = GuiAtlas {
        extent: [64, 64],
        rgba: Arc::new(vec![[9, 9, 9, 255]; 64 * 64]),
    };
    Probe::new(GuiCommandState {
        image_view: Some(GuiImageView {
            caption: "p.png: 64 x 64".into(),
            picture,
            channel: GuiImageChannel::Red,
        }),
        ..Default::default()
    })
}

fn width(probe: &mut Probe) -> f32 {
    let [left, _, right, _] = probe.find("Shown Image").bounds;
    right - left
}

#[test]
fn a_channel_button_asks_for_its_channel_and_the_shown_one_is_on() {
    let _lease = crate::test_context::acquire();
    let mut probe = viewer();
    assert_eq!(probe.find("Red").checked, Some(true));
    assert_eq!(probe.find("Blue").checked, Some(false));
    let asked = probe.press("Blue", GuiPointerButton::Left);
    let wanted = GuiShellAction::Command("File.ShowImage.Blue");
    assert!(asked.contains(&wanted), "{asked:?}");
}

#[test]
fn the_wheel_and_the_buttons_change_the_size_of_the_picture() {
    let _lease = crate::test_context::acquire();
    let mut probe = viewer();
    let fit = width(&mut probe);
    probe.press("Zoom Out", GuiPointerButton::Left);
    let small = width(&mut probe);
    assert!(small < fit, "{small} {fit}");
    probe.press("Fit", GuiPointerButton::Left);
    assert_eq!(width(&mut probe), fit);
    let [left, top, right, bottom] = probe.find("Shown Image").bounds;
    let middle = [(left + right) / 2., (top + bottom) / 2.];
    probe.frame(vec![GuiInputEvent::PointerMoved(middle)]);
    probe.frame(vec![GuiInputEvent::Wheel([0., -1.])]);
    assert!((width(&mut probe) - small).abs() < 1.);
}
