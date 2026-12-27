// SPDX-License-Identifier: GPL-2.0-only
//! The colors of the selected components, and the drawings of the components to come.

use super::{CopyRow, CopyWindow, Segments};
use crate::runtime::DesktopRuntime;
use oblikovati_api::types::Matrix;
use oblikovati_foundation::Vec3;
use oblikovati_gui::{GuiCommandState, GuiCopyKind, GuiCopyStatus, GuiCopyWindow};
use oblikovati_workspace::DocumentFiles;

/// The component of the selected row.
const CHOSEN: [f32; 4] = [0.2, 0.85, 0.85, 1.0];
const WAITING: [f32; 4] = [0.35, 0.8, 0.95, 1.0];

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn draw_copy_status(&self, window: &CopyWindow, commands: &mut GuiCommandState) {
        for row in &window.rows {
            let own = GuiCopyWindow::color(window.kind, row.status);
            let is_chosen = window.draft.row == Some(row.id);
            self.draw_lines(commands, if is_chosen { CHOSEN } else { own }, &row.outline);
        }
        let (GuiCopyKind::Mirror, Some((_, plane))) = (window.kind, &window.plane) else {
            return;
        };
        for row in window.included().filter(|row| is_previewed(window, row)) {
            let color = GuiCopyWindow::color(window.kind, row.status);
            self.draw_lines(commands, color, &image_of(row, *plane));
        }
    }

    pub(super) fn draw_waiting_copies(&self, window: &CopyWindow, commands: &mut GuiCommandState) {
        let cursor = self.sketch_cursor();
        let Some(Ok(shift)) = cursor.map(|cursor| self.copy_shift(window, cursor)) else {
            return;
        };
        for row in window.included() {
            let moved = |at: [f64; 3]| Vec3::add(at, shift);
            let lines: Segments = row.outline.iter().map(|line| line.map(moved)).collect();
            self.draw_lines(commands, WAITING, &lines);
        }
    }
}

fn is_previewed(window: &CopyWindow, row: &CopyRow) -> bool {
    let [mirrored, reused, standard] = window.draft.previews;
    match row.status {
        _ if row.is_standard => standard,
        GuiCopyStatus::Reuse => reused,
        _ => mirrored,
    }
}

/// A new file has the opposite hand. A component that is used again is only turned: it is also
/// mirrored in its own YZ plane.
pub(super) fn image_of(row: &CopyRow, plane: [[f64; 3]; 2]) -> Segments {
    let own = own_plane(&row.placement.transform);
    let image = |at: [f64; 3]| match row.status {
        GuiCopyStatus::Reuse => reflected(reflected(at, own), plane),
        _ => reflected(at, plane),
    };
    row.outline.iter().map(|line| line.map(image)).collect()
}

fn own_plane(at: &Matrix) -> [[f64; 3]; 2] {
    [[3, 7, 11], [0, 4, 8]].map(|cells| cells.map(|cell| at.cells[cell]))
}

fn reflected(at: [f64; 3], [origin, normal]: [[f64; 3]; 2]) -> [f64; 3] {
    let height = Vec3::dot(Vec3::sub(at, origin), normal) / Vec3::dot(normal, normal);
    std::array::from_fn(|i| at[i] - 2.0 * height * normal[i])
}
