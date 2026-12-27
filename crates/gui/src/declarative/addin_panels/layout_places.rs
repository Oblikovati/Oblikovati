// SPDX-License-Identifier: GPL-2.0-only
//! The places that the layout of an add-in gives to the windows and the panes (#4423).

use super::{browser_pane, windows};
use crate::widget_abi::{DockSide, move_window_to};
use oblikovati_command_core::AddInPanelSpecs;

const MODEL: &str = "Model";
/// ImGui can select the tab of a window only after it drew the window in its new dock.
const FRAMES_TO_FOCUS: u8 = 2;

/// One layout until all its windows are at their places. Later the person can move them.
#[derive(Debug, Default, PartialEq)]
pub(super) struct LayoutPlaces {
    pub moves: Vec<(String, DockSide, f32)>,
    active: Vec<String>,
    waits: u8,
}

impl LayoutPlaces {
    /// The moves of the layout. `view_width` is the width of the 3D view in points.
    pub(super) fn of(specs: &AddInPanelSpecs, view_width: f32) -> Self {
        let layout = &specs.layout;
        let mut moves: Vec<_> = left_move(specs).into_iter().collect();
        let right = layout.right_window_i_ds.iter().flatten();
        let size = layout.right_width_px as f32;
        moves.extend(right.filter_map(|id| move_of(specs, id, DockSide::Right, size)));
        let bottom = layout.bottom_window_i_ds.iter().flatten();
        let size = layout.bottom_height_px as f32;
        moves.extend(bottom.filter_map(|id| move_of(specs, id, DockSide::Bottom, size)));
        let width = layout.viewport_split_ratio as f32 * view_width;
        let split = &layout.viewport_split_window_id;
        moves.extend(move_of(specs, split, DockSide::Right, width));
        let active = [&layout.right_active_id, &layout.bottom_active_id].into_iter();
        Self {
            moves,
            active: active.filter_map(|id| title_of(specs, id)).collect(),
            waits: FRAMES_TO_FOCUS,
        }
    }

    /// Move the Model browser alone. The other windows stay where the person put them.
    pub(super) fn move_browser(&mut self, side: DockSide, size: f32) {
        self.moves.retain(|(title, ..)| title != MODEL);
        self.moves.push((MODEL.to_owned(), side, size));
    }

    /// Move the windows. A window stays in the list until the dock areas exist.
    pub(super) fn follow(&mut self) {
        self.moves
            .retain(|(title, side, size)| !move_window_to(title, *side, *size));
        if self.moves.is_empty() {
            self.waits = self.waits.saturating_sub(1);
        }
        if self.waits == 0 && self.moves.is_empty() {
            self.active.clear();
        }
    }

    /// True in the frame that brings the window to the front of its dock.
    pub(super) fn focuses(&self, title: &str) -> bool {
        self.waits == 1 && self.active.iter().any(|name| name == title)
    }
}

fn title_of(specs: &AddInPanelSpecs, window: &str) -> Option<String> {
    let found = specs.windows.iter().find(|spec| spec.id == window);
    found.map(windows::window_title)
}

fn move_of(
    specs: &AddInPanelSpecs,
    window: &str,
    side: DockSide,
    size: f32,
) -> Option<(String, DockSide, f32)> {
    title_of(specs, window).map(|title| (title, side, size))
}

/// The pane of the add-in, or the Model browser when the layout has only a width for the left.
fn left_move(specs: &AddInPanelSpecs) -> Option<(String, DockSide, f32)> {
    let layout = &specs.layout;
    let mut panes = specs.browser_panes.iter();
    let pane = panes.find(|pane| pane.id == layout.left_browser_pane_id);
    let title = match pane {
        Some(pane) => browser_pane::window_title(pane),
        None if layout.left_width_px > 0 => MODEL.to_owned(),
        None => return None,
    };
    Some((title, DockSide::Left, layout.left_width_px as f32))
}
