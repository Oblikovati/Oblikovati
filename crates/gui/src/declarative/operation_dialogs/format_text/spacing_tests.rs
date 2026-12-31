// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn double_spacing_moves_the_rows_of_the_window_apart() {
    let mut host = FakeTextHost::new("ab\ncd");
    let mut tops = || ["ab", "cd"].map(|row| host.widget(Role::StaticText, row).bounds[1]);
    let single = tops();
    host.controls().row_pitch = 2.0;
    let mut tops = || ["ab", "cd"].map(|row| host.widget(Role::StaticText, row).bounds[1]);
    let double = tops();
    assert!(double[0] > single[0], "{single:?} {double:?}");
    let gap = |[first, second]: [f32; 2]| second - first;
    assert!(
        (gap(double) - 2.0 * gap(single)).abs() < 1.5,
        "{single:?} {double:?}"
    );
}

#[test]
fn a_new_revision_replaces_the_text_in_the_window() {
    let mut host = FakeTextHost::new("ab");
    host.state.text_editor.as_mut().unwrap().text = GuiRichText::plain("1/2");
    assert_eq!(host.value(Role::TextInput, "Text"), "ab");
    host.controls().revision = 1;
    assert_eq!(host.value(Role::TextInput, "Text"), "1/2");
}
