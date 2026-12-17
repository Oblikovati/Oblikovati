// SPDX-License-Identifier: GPL-2.0-only
//! 2D sketch property-panel host helpers on [`GuiFrameEngine`].

use super::{SketchPanelInteraction, SketchPanelKind};
use crate::GuiFrameEngine;
use oblikovati_command_core::ToolLaunchMode;

impl GuiFrameEngine {
    /// Open a declarative 2D sketch panel and activate its viewport interaction state.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_command_core::ToolLaunchMode;
    /// # use oblikovati_gui::{GuiFrameEngine, SketchPanelKind};
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.open_sketch_panel(SketchPanelKind::Line, ToolLaunchMode::Create);
    /// assert_eq!(engine.sketch_panels().active_panel(), Some(SketchPanelKind::Line));
    /// ```
    pub fn open_sketch_panel(&mut self, kind: SketchPanelKind, mode: ToolLaunchMode) {
        self.clear_active_domain_panels();
        self.declarative
            .property_panel
            .open(kind.default_panel_spec(mode));
        self.declarative.sketch_panels.activate(kind);
    }

    /// Cancel the active 2D sketch interaction and close the declarative property panel.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// engine.close_sketch_panel();
    /// assert_eq!(engine.sketch_panels().active_panel(), None);
    /// ```
    pub fn close_sketch_panel(&mut self) {
        let _ = self.declarative.sketch_panels.cancel();
        self.close_property_panel();
    }

    /// Return a shared reference to the 2D sketch panel interaction state.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let engine = GuiFrameEngine::new().unwrap();
    /// assert_eq!(engine.sketch_panels().active_panel(), None);
    /// ```
    pub fn sketch_panels(&self) -> &SketchPanelInteraction {
        &self.declarative.sketch_panels
    }

    /// Return a mutable reference to the 2D sketch panel interaction state.
    ///
    /// # Example
    /// ```no_run
    /// # use oblikovati_gui::GuiFrameEngine;
    /// let mut engine = GuiFrameEngine::new().unwrap();
    /// let _ = engine.sketch_panels_mut().cancel();
    /// ```
    pub fn sketch_panels_mut(&mut self) -> &mut SketchPanelInteraction {
        &mut self.declarative.sketch_panels
    }
}
