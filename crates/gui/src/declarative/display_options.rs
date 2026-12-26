// SPDX-License-Identifier: GPL-2.0-only
//! The orientation control follows the display options of the application, and the options follow
//! what the person chooses in the window (#4394).

use crate::GuiFrameEngine;
use oblikovati_api::wire::DisplayOptionsView;

impl GuiFrameEngine {
    /// Show the view cube and the compass as the display options say.
    ///
    /// # Example
    /// ```no_run
    /// fn hide_cube(engine: &mut oblikovati_gui::GuiFrameEngine) {
    ///     let now = engine.display_options(Default::default());
    ///     let hidden = oblikovati_api::wire::DisplayOptionsView { view_cube_hidden: true, ..now };
    ///     engine.show_display_options(&hidden);
    /// }
    /// ```
    pub fn show_display_options(&mut self, options: &DisplayOptionsView) {
        self.workspace.view_cube_visible = !options.view_cube_hidden;
        self.orientation.show_options(options);
    }

    /// Return `options` with the values that the orientation control shows now.
    ///
    /// # Example
    /// ```no_run
    /// fn cube_side(engine: &oblikovati_gui::GuiFrameEngine) -> i64 {
    ///     engine.display_options(Default::default()).cube_size_px
    /// }
    /// ```
    pub fn display_options(&self, mut options: DisplayOptionsView) -> DisplayOptionsView {
        options.view_cube_hidden = !self.workspace.view_cube_visible;
        self.orientation.write_options(&mut options);
        options
    }
}
