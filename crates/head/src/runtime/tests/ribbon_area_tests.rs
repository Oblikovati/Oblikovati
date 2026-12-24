// SPDX-License-Identifier: GPL-2.0-only
//! The additional commands of the ribbon close with a press that the runtime takes, and the key
//! tips of the ribbon get their keys before a shortcut (#4429).

use super::{
    part_panel_picks_tests::{pixel_at, runtime_over_box},
    sketch_marks_tests::push_button,
    sketch_tool_input_tests::{Runtime, frame, open_sketch, pixel, press},
    viewport_menu_tests::{right_click, rows},
};
use oblikovati_viewport::{ViewportButton, ViewportPhysicalKey};

const MODIFY: &str = "Modify additional commands";

fn bounds(rt: &Runtime, name: &str) -> Option<[f32; 4]> {
    let mut widgets = rt.frame.accessible_widgets.iter();
    widgets.find(|it| it.label == name).map(|it| it.bounds)
}

fn click(rt: &mut Runtime, position: [i32; 2]) {
    push_button(rt, ViewportButton::Left, position, true);
    push_button(rt, ViewportButton::Left, position, false);
    frame(rt);
    frame(rt);
}

fn click_on(rt: &mut Runtime, name: &str) {
    let [left, top, right, bottom] = bounds(rt, name).unwrap_or_else(|| panic!("no {name:?}"));
    click(
        rt,
        [(left + right) / 2., (top + bottom) / 2.].map(|it| it as i32),
    );
}

fn part_with_open_area() -> Runtime {
    let mut rt = runtime_over_box();
    click_on(&mut rt, "More Modify commands");
    assert!(bounds(&rt, MODIFY).is_some());
    rt
}

#[test]
fn a_press_in_an_open_sketch_closes_the_additional_commands() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let area = "Constrain additional commands";
    click_on(&mut rt, "More Constrain commands");
    assert!(bounds(&rt, area).is_some());
    let free = pixel(&rt, [2.0, -2.0]);
    click(&mut rt, free);
    assert!(bounds(&rt, area).is_none());
}

#[test]
fn the_face_that_a_command_takes_closes_the_additional_commands() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_open_area();
    rt.start_command("Part.Shell").expect("shell");
    frame(&mut rt);
    let face = pixel_at(&rt, [1.8, 0.2]);
    click(&mut rt, face);
    assert!(bounds(&rt, MODIFY).is_none());
}

/// The panel of the command lies over the area.
#[test]
fn a_button_of_a_panel_over_the_additional_commands_closes_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_open_area();
    rt.start_command("Part.Shell").expect("shell");
    frame(&mut rt);
    frame(&mut rt);
    let [left, top, right, bottom] = bounds(&rt, MODIFY).expect("area");
    let ok = bounds(&rt, "OK").expect("OK");
    let is_over = ok[0] > left && ok[2] < right && ok[1] > top && ok[3] < bottom;
    assert!(
        is_over,
        "expected OK {ok:?} in [{left}, {top}, {right}, {bottom}]"
    );
    click_on(&mut rt, "OK");
    assert!(bounds(&rt, MODIFY).is_none());
}

#[test]
fn escape_closes_the_menu_of_a_face_and_the_additional_commands() {
    let _lease = crate::test_context::acquire();
    let mut rt = part_with_open_area();
    let face = pixel_at(&rt, [1.8, 0.2]);
    right_click(&mut rt, face);
    frame(&mut rt);
    assert!(!rows(&rt).is_empty() && bounds(&rt, MODIFY).is_some());
    press(&mut rt, &[ViewportPhysicalKey::Escape]);
    frame(&mut rt);
    frame(&mut rt);
    assert!(bounds(&rt, MODIFY).is_none());
}

#[test]
fn the_key_tips_take_a_letter_that_is_also_a_shortcut() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    for (key, tip) in [
        (ViewportPhysicalKey::LeftAlt, "Key tip M"),
        (ViewportPhysicalKey::M, "Key tip Y"),
    ] {
        press(&mut rt, &[key]);
        frame(&mut rt);
        assert!(bounds(&rt, tip).is_some(), "{tip}");
    }
}
