// SPDX-License-Identifier: GPL-2.0-only
//! A box that the user draws on a sheet with the left button (#4434).

use super::drawing_sheet::{GuiSheetMark, GuiSheetMarkShape, GuiSheetPick};
use imgui::{MouseButton, Ui};

/// A shorter movement of the mouse, in logical pixels, is a click.
const CLICK_REACH: f64 = 4.;

/// Where the left button went down, in sheet millimetres.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct SheetBox {
    from_mm: Option<[f64; 2]>,
}

impl SheetBox {
    /// The pick when the button goes up: a point, or the two corners of a box.
    pub(super) fn take(&mut self, ui: &Ui, pick: GuiSheetPick) -> Option<GuiSheetPick> {
        if ui.is_mouse_clicked(MouseButton::Left) {
            self.from_mm = Some(pick.sheet_mm);
        }
        if !ui.is_mouse_released(MouseButton::Left) {
            return None;
        }
        let from = self.from_mm.take()?;
        let is_box = is_far(from, &pick);
        Some(GuiSheetPick {
            sheet_mm: if is_box { pick.sheet_mm } else { from },
            from_mm: is_box.then_some(from),
            ..pick
        })
    }

    /// The box while the button is down.
    pub(super) fn mark(&self, to: [f64; 2]) -> Option<GuiSheetMark> {
        let from = self.from_mm?;
        Some(GuiSheetMark {
            name: "Text Box".into(),
            bounds_mm: [
                [0, 1].map(|axis| from[axis].min(to[axis])),
                [0, 1].map(|axis| from[axis].max(to[axis])),
            ],
            shape: GuiSheetMarkShape::Boundary,
        })
    }

    pub(super) fn forget(&mut self) {
        self.from_mm = None;
    }
}

/// A box has a width and a height.
fn is_far(from: [f64; 2], pick: &GuiSheetPick) -> bool {
    let reach = CLICK_REACH * pick.mm_per_pixel;
    (0..2).all(|axis| (pick.sheet_mm[axis] - from[axis]).abs() > reach)
}
