// SPDX-License-Identifier: GPL-2.0-only
//! What a user does with the changes of a view: open, delete, and look at the next one (#4434).

use super::{DrawingCommandSlice, panel_commit, wire::wire_err};
use crate::model::DrawingDocument;
use oblikovati_command_core::InteractiveTool;
use oblikovati_foundation::DomainError;

impl DrawingCommandSlice {
    /// The panel of a change of a view of the active sheet, with the values that it has now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::item_tool(&DrawingDocument::new(), "Front", "Break1").is_err());
    /// ```
    pub fn item_tool(
        doc: &DrawingDocument,
        view: &str,
        item: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::item_tool(doc, view, item)
    }

    /// Delete a change of a view of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let mut drawing = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::delete_item(&mut drawing, "Front", "Break1").is_err());
    /// ```
    pub fn delete_item(
        doc: &mut DrawingDocument,
        view: &str,
        item: &str,
    ) -> Result<(), DomainError> {
        let removed = doc.remove_view_item(doc.active_sheet(), view, item);
        removed.map_err(|cause| wire_err("deleteItem", cause))
    }

    /// Show or hide the lines of the crop of a view of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let mut drawing = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::show_crop_lines(&mut drawing, "Front", true).is_err());
    /// ```
    pub fn show_crop_lines(
        doc: &mut DrawingDocument,
        view: &str,
        show: bool,
    ) -> Result<(), DomainError> {
        let changed = doc.set_view_crop_cut_lines(doc.active_sheet(), view, show);
        changed.map_err(|cause| wire_err("cropLines", cause))
    }

    /// The lines across a view that show where the open Break panel cuts it. `corners` are those of
    /// the view, and `at` is the point under the pointer. A different panel has no such lines.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandSlice, Surface, ToolLaunchMode};
    /// use oblikovati_drawing::{DrawingCommandKind, DrawingCommandSlice};
    /// let slice = DrawingCommandSlice::new(DrawingCommandKind::BreakView);
    /// let Surface::Provided(tool) = slice.start_tool(ToolLaunchMode::Create) else { return };
    /// let corners = [[0.0, 0.0], [80.0, 40.0]];
    /// let lines = DrawingCommandSlice::break_guide(tool.as_ref(), corners, [20.0, 10.0]);
    /// assert_eq!(lines.unwrap().len(), 1);
    /// ```
    pub fn break_guide(
        tool: &dyn InteractiveTool,
        corners: [[f64; 2]; 2],
        at: [f64; 2],
    ) -> Result<Vec<Vec<[f64; 2]>>, DomainError> {
        panel_commit::break_guide(tool, corners, at)
    }
}
