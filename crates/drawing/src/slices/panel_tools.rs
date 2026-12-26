// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the items that are on a drawing now, with the values of the items.

use super::{DrawingCommandSlice, panel_commit, view_panel};
use crate::{model::DrawingDocument, models::DrawingModels};
use oblikovati_command_core::InteractiveTool;
use oblikovati_foundation::DomainError;

impl DrawingCommandSlice {
    /// The panel of a dimension of the active sheet, with the values that the dimension has now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument, DrawingModels};
    /// let (empty, models) = (DrawingDocument::new(), DrawingModels::default());
    /// assert!(DrawingCommandSlice::dimension_tool(&empty, &models, "DIM1").is_err());
    /// ```
    pub fn dimension_tool(
        doc: &DrawingDocument,
        models: &DrawingModels<'_>,
        name: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::dimension_tool(doc, models, name)
    }

    /// The window for the first or for the second arrowhead of a dimension of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let empty = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::dimension_arrowhead_tool(&empty, "DIM1", true).is_err());
    /// ```
    pub fn dimension_arrowhead_tool(
        doc: &DrawingDocument,
        name: &str,
        is_first: bool,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::dimension_arrowhead_tool(doc, name, is_first)
    }

    /// The window for the arrowhead of a leader text of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let empty = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::leader_arrowhead_tool(&empty, "LEADER:1").is_err());
    /// ```
    pub fn leader_arrowhead_tool(
        doc: &DrawingDocument,
        name: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::leader_arrowhead_tool(doc, name)
    }

    /// The window for the notation of the values in a note or a leader text of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let empty = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::unit_attributes_tool(&empty, "TEXT:1").is_err());
    /// ```
    pub fn unit_attributes_tool(
        doc: &DrawingDocument,
        name: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::unit_attributes_tool(doc, name)
    }

    /// The panel of a view of the drawing, with the values that the view has now. `ordinal` is the
    /// one-based position of the view, counted through all sheets.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::view_tool(&DrawingDocument::new(), 1).is_err());
    /// ```
    pub fn view_tool(
        doc: &DrawingDocument,
        ordinal: u64,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::view_tool(doc, ordinal)
    }

    /// The window for the depth of a section of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::section_tool(&DrawingDocument::new(), "A").is_err());
    /// ```
    pub fn section_tool(
        doc: &DrawingDocument,
        name: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::section_tool(doc, name)
    }

    /// The window for the shapes and the lines of a detail of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::detail_tool(&DrawingDocument::new(), "A").is_err());
    /// ```
    pub fn detail_tool(
        doc: &DrawingDocument,
        name: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::detail_tool(doc, name)
    }

    /// Let a section of the active sheet look to the other side of its cutting line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::reverse_section(&mut DrawingDocument::new(), "A").is_err());
    /// ```
    pub fn reverse_section(doc: &mut DrawingDocument, name: &str) -> Result<(), DomainError> {
        panel_commit::reverse_section(doc, name)
    }

    /// Show the entire cutting line of a section of the active sheet, or only its ends.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let mut drawing = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::show_section_line(&mut drawing, "A", true).is_err());
    /// ```
    pub fn show_section_line(
        doc: &mut DrawingDocument,
        name: &str,
        entire: bool,
    ) -> Result<(), DomainError> {
        panel_commit::show_section_line(doc, name, entire)
    }

    /// The window for the first or for the last arrowhead of a cutting line.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::arrowhead_tool(&DrawingDocument::new(), "A", true).is_err());
    /// ```
    pub fn arrowhead_tool(
        doc: &DrawingDocument,
        name: &str,
        is_first: bool,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::arrowhead_tool(doc, name, is_first)
    }

    /// The panel of a note or of a leader text of the active sheet, with the values that it has now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// assert!(DrawingCommandSlice::note_tool(&DrawingDocument::new(), "TEXT:1").is_err());
    /// ```
    pub fn note_tool(
        doc: &DrawingDocument,
        name: &str,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::note_tool(doc, name)
    }

    /// Turn a note of the active sheet a quarter of a turn around its position.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let mut empty = DrawingDocument::new();
    /// assert!(DrawingCommandSlice::turn_note(&mut empty, "TEXT:1", true).is_err());
    /// ```
    pub fn turn_note(
        doc: &mut DrawingDocument,
        name: &str,
        clockwise: bool,
    ) -> Result<(), DomainError> {
        panel_commit::turn_note(doc, name, clockwise)
    }

    /// The panel of a sheet, with the values that the sheet has now. `ordinal` is the one-based
    /// position of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let tool = DrawingCommandSlice::sheet_tool(&DrawingDocument::new(), 1).unwrap();
    /// assert_eq!(tool.command_id(), "Drawing.AddSheet");
    /// ```
    pub fn sheet_tool(
        doc: &DrawingDocument,
        ordinal: u64,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::sheet_tool(doc, ordinal)
    }

    /// The panel that keeps the paper of a sheet as a named format. `ordinal` is the one-based
    /// position of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
    /// let tool = DrawingCommandSlice::sheet_format_tool(&DrawingDocument::new(), 1).unwrap();
    /// assert!(!tool.panel_spec().is_valid(), "the format has no name yet");
    /// ```
    pub fn sheet_format_tool(
        doc: &DrawingDocument,
        ordinal: u64,
    ) -> Result<Box<dyn InteractiveTool>, DomainError> {
        panel_commit::format_tool(doc, ordinal)
    }

    /// Give the panel of a new view a free identifier, and that of a new base view also `model`
    /// and the middle of the sheet. A different panel stays as it is.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandSlice, Surface, ToolLaunchMode};
    /// use oblikovati_drawing::{DrawingCommandKind, DrawingCommandSlice, DrawingDocument};
    /// let slice = DrawingCommandSlice::new(DrawingCommandKind::BaseView);
    /// let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Create) else { return };
    /// DrawingCommandSlice::start_panel(&DrawingDocument::new(), tool.as_mut(), Some("a.opd")).unwrap();
    /// assert!(tool.panel_spec().is_valid(), "the view has a place");
    /// ```
    pub fn start_panel(
        doc: &DrawingDocument,
        tool: &mut dyn InteractiveTool,
        model: Option<&str>,
    ) -> Result<(), DomainError> {
        view_panel::start(doc, tool, model)
    }

    /// Give the linked fields of a view panel the values that the parent view has now.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::{CommandSlice, Surface, ToolLaunchMode};
    /// use oblikovati_drawing::{DrawingCommandKind, DrawingCommandSlice, DrawingDocument};
    /// let slice = DrawingCommandSlice::new(DrawingCommandKind::ProjectedView);
    /// let Surface::Provided(mut tool) = slice.start_tool(ToolLaunchMode::Create) else { return };
    /// // No parent is selected, thus nothing follows.
    /// DrawingCommandSlice::follow_parent(&DrawingDocument::new(), tool.as_mut()).unwrap();
    /// ```
    pub fn follow_parent(
        doc: &DrawingDocument,
        tool: &mut dyn InteractiveTool,
    ) -> Result<(), DomainError> {
        view_panel::follow_parent(doc, tool)
    }
}
