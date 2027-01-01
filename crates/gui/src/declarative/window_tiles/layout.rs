// SPDX-License-Identifier: GPL-2.0-only
//! The frames of the document windows in the document area (#4422).
use super::GuiWindowArrangement;
use crate::application::document_creation::workspaces::WorkspaceArea;

/// The height of the title bar of a window, in logical pixels.
pub(super) const CAPTION_HEIGHT: f32 = 24.;

/// One frame for each window, from the back to the front.
/// Example: two frames of a vertical tile are the left and the right half of `area`.
pub(super) fn frames(
    arrangement: GuiWindowArrangement,
    area: WorkspaceArea,
    count: usize,
) -> Vec<WorkspaceArea> {
    let frame = |index: usize| match arrangement {
        GuiWindowArrangement::Restored => area,
        GuiWindowArrangement::Cascade => cascaded(area, index, count),
        GuiWindowArrangement::HorizontalTile => row(area, index, count),
        GuiWindowArrangement::VerticalTile => column(area, index, count),
        GuiWindowArrangement::FourView => cell(area, index, count),
    };
    (0..count).map(frame).collect()
}

fn row(area: WorkspaceArea, index: usize, count: usize) -> WorkspaceArea {
    WorkspaceArea {
        top: share(area.top, area.bottom, index, count),
        bottom: share(area.top, area.bottom, index + 1, count),
        ..area
    }
}

fn column(area: WorkspaceArea, index: usize, count: usize) -> WorkspaceArea {
    WorkspaceArea {
        left: share(area.left, area.right, index, count),
        right: share(area.left, area.right, index + 1, count),
        ..area
    }
}

/// Two columns. The views come in the order Perspective, Top, Front, and Right, and the view from
/// the top is above the one from the front, as on a drawing.
fn cell(area: WorkspaceArea, index: usize, count: usize) -> WorkspaceArea {
    let at_right = [true, false, false, true][index % 4];
    let line = row(area, index / 2, count.div_ceil(2));
    column(line, usize::from(at_right), 2)
}

/// Whole pixels: two windows side by side must not leave a line between them.
fn share(low: f32, high: f32, index: usize, count: usize) -> f32 {
    (low + (high - low) * index as f32 / count as f32).round()
}

/// All frames have the same size, and each one leaves the caption of the one behind it free.
fn cascaded(area: WorkspaceArea, index: usize, count: usize) -> WorkspaceArea {
    let covered = (count - 1) as f32;
    // Many windows take smaller steps: the window in front keeps at least half of the area.
    let room = (area.right - area.left).min(area.bottom - area.top) * 0.5;
    let step = CAPTION_HEIGHT.min(room / covered.max(1.));
    let (before, after) = (index as f32 * step, (covered - index as f32) * step);
    WorkspaceArea {
        left: area.left + before,
        top: area.top + before,
        right: area.right - after,
        bottom: area.bottom - after,
    }
}

/// The part of a frame below its title bar.
pub(super) fn content(frame: WorkspaceArea) -> WorkspaceArea {
    WorkspaceArea {
        top: (frame.top + CAPTION_HEIGHT).min(frame.bottom),
        ..frame
    }
}
