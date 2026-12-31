// SPDX-License-Identifier: GPL-2.0-only
//! Pick Locator: a click on the text, a line, or a mark of a locator (#4405).

use super::{
    TOOLS, Takes,
    groups::PICK_RADIUS_PIXELS,
    pixel_window::{Pixel, PixelWindow, gap_to_line},
};
use crate::runtime::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The panel with the types is closed, and now the clicks take locators.
    pub(in crate::runtime) fn start_locator_picks(&mut self) {
        if let Some(tool) = TOOLS.iter().find(|tool| tool.takes == Takes::Locators) {
            self.start_pick_tool(tool);
        }
    }

    /// A text is in front of the lines of the other locators.
    pub(super) fn locator_at(&self, at: Pixel) -> Vec<String> {
        if let Some(item) = self.locator_label_at(at) {
            return vec![item];
        }
        let gaps = self
            .pickable_locator_lines()
            .into_iter()
            .map(|(item, lines)| {
                let gaps = lines.iter().map(|line| gap_to_line(at, *line));
                (gaps.fold(f64::INFINITY, f64::min), item)
            });
        let nearest = gaps.min_by(|a, b| a.0.total_cmp(&b.0));
        let nearest = nearest.filter(|(gap, _)| *gap <= PICK_RADIUS_PIXELS);
        nearest.map(|(_, item)| item).into_iter().collect()
    }

    pub(super) fn locators_in(&self, window: PixelWindow) -> Vec<String> {
        let taken = self.pickable_locator_lines().into_iter();
        let taken = taken.filter(|(_, lines)| window.takes(lines));
        taken.map(|(item, _)| item).collect()
    }
}
