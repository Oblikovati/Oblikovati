// SPDX-License-Identifier: GPL-2.0-only
//! The menu of the right mouse button in Copy, Rotate, Scale, and Stretch, and what Escape ends
//! while the Precise Input window of these tools waits for something (#4430).

use super::{
    DesktopRuntime, marking_menu::OpenMenu, sketch_menu::cancel_sectors, sketch_window::SELECT_ALL,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiShellAction, GuiViewportMenu, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

/// All curves are selected, and the next click in the view is the base point (stretch-56).
const ALL_SELECTED: &str = "Click to continue";
/// This row is only in the open settings of the Precise Input window.
const TOOLBAR_SETTING: &str = "Pin Mini-Toolbar Position";
/// The field with the selected geometry of these tools.
const GEOMETRY: &str = "entities";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the menu of the active tool; false when another command has the mouse.
    pub(super) fn open_transform_menu(&mut self, position: [i32; 2]) -> bool {
        if !self.transform_is_active() || self.pixel_is_over_ui(position) {
            return false;
        }
        self.frame.viewport_menu.show(OpenMenu::Transform, None);
        true
    }

    pub(super) fn transform_menu(&self) -> GuiViewportMenu {
        let all = GuiViewportMenuRow {
            enabled: self.transform_takes_geometry(),
            ..GuiViewportMenuRow::new("Select All", GuiShellAction::RunCommand(SELECT_ALL.into()))
        };
        self.menu_of(cancel_sectors("Cancel (ESC)"), vec![all])
    }

    /// Give all geometry of the sketch to the active tool. False when the tool takes none now.
    pub(super) fn select_all_for_transform(&mut self) -> bool {
        if !self.transform_takes_geometry() {
            return false;
        }
        self.workspace.select_all_sketch_entities();
        let all = self.workspace.selected_sketch_entities().into_iter();
        let movable = all.filter(|entity| !self.is_fixed_in_sketch(*entity));
        let all = PanelValue::Selection(movable.map(|entity| entity.to_string()).collect());
        self.workspace.edit_active_tool_field(GEOMETRY, all);
        self.show_sketch_tool_panel();
        self.status_message = ALL_SELECTED.into();
        true
    }

    /// The origin of the sketch, a reference, and geometry with Fix stay in their place, thus they
    /// are not sources of these tools (stretch-56).
    fn is_fixed_in_sketch(&self, entity: u64) -> bool {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let sketch = part.zip(self.active_sketch()).and_then(|(part, sketch)| {
            let sketches = part.document().sketches();
            sketches.get(sketch).ok()
        });
        sketch.is_some_and(|sketch| sketch.has_only_fixed_geometry(&[entity]))
    }

    /// Escape in the open settings of Precise Input is for the tool, not only for the settings
    /// (stretch-38).
    pub(super) fn cancel_transform_from_settings(&mut self) -> bool {
        let mut shown = self.frame.accessible_widgets.iter();
        let has_settings = self.frame.popup_open && shown.any(|it| it.label == TOOLBAR_SETTING);
        if !has_settings || !self.transform_is_active() {
            return false;
        }
        self.frame.popup_open = false;
        self.escape_active_interaction();
        true
    }

    /// Escape ends the movement of the triad. These tools also end with the same key (stretch-52),
    /// thus the answer is then false.
    pub(super) fn escape_triad(&mut self) -> bool {
        !self.transform_is_active() && self.stop_triad()
    }
}
