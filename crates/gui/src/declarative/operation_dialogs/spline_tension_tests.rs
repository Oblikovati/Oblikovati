// SPDX-License-Identifier: GPL-2.0-only
use super::{DialogFixture, WHOLE};
use crate::{GuiCommandState, GuiShellAction, GuiTensionChange};

#[test]
fn the_tension_track_shows_a_preview_and_the_window_has_two_answers() {
    let mut fixture = DialogFixture::new(GuiCommandState {
        spline_tension: Some(0),
        ..Default::default()
    });
    let found = fixture.click_all(WHOLE);
    let changes = found.iter().filter_map(|action| match action {
        GuiShellAction::SplineTension(change) => Some(*change),
        _ => None,
    });
    let changes: Vec<_> = changes.collect();
    let is_preview = |it: &GuiTensionChange| matches!(it, GuiTensionChange::Preview(1..));
    assert!(changes.iter().any(is_preview), "{changes:?}");
    assert!(changes.contains(&GuiTensionChange::Cancel), "{changes:?}");
}
