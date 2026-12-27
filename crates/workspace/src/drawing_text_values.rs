// SPDX-License-Identifier: GPL-2.0-only
//! What the text editor of a drawing needs from the open documents: the panel of a text, and the
//! values that the user can put into a text (#4434).

use crate::{Workspace, WorkspaceError};
use oblikovati_api::types::USER_PARAM;
use oblikovati_command_core::{PropertyPanelSpec, ToolLaunchMode};
use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
use oblikovati_foundation::{Dimension, Quantity, UnitError};
use oblikovati_parameters::{ParameterSheet, ParameterState};
use oblikovati_storage::DocumentFiles;

/// The properties of a sheet that a text can show. The text keeps the name, thus it follows the
/// sheet.
const SHEET_PROPERTIES: [&str; 5] = [
    "Initial View Scale",
    "Sheet Name",
    "Sheet Number",
    "Sheet Revision",
    "Sheet Size",
];

/// A name, its value as the list shows it, and what goes into the text.
type TextValue = [String; 3];

impl<F: DocumentFiles> Workspace<F> {
    /// Open the panel of a note or of a leader text of the active sheet, with its values.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.edit_note_in_repl("TEXT:1").is_err(), "no drawing is open");
    /// ```
    pub fn edit_note_in_repl(&mut self, name: &str) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::note_tool(drawing, name))
    }

    /// Turn a note of the active sheet a quarter of a turn around its position.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.turn_drawing_note("TEXT:1", true).is_err(), "no drawing is open");
    /// ```
    pub fn turn_drawing_note(&mut self, name: &str, clockwise: bool) -> Result<(), WorkspaceError> {
        self.drawing_in_front()?;
        let id = self.state.active_document_id();
        let id = id.ok_or_else(|| WorkspaceError::NotFound("turn text: no document".into()))?;
        self.state.edit_drawing(id, "Rotate Text", |drawing| {
            DrawingCommandSlice::turn_note(drawing, name, clockwise)
        })?;
        Ok(())
    }

    /// The name of the leader text of the active sheet whose line is near a point.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.leader_text_near([10.0, 10.0], 2.0).is_none());
    /// ```
    pub fn leader_text_near(&self, at_mm: [f64; 2], reach_mm: f64) -> Option<&str> {
        let drawing = self.drawing_in_front().ok()?;
        drawing.leader_text_at(at_mm, reach_mm)
    }

    /// If a text of the active sheet has a leader.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!workspace.is_leader_text("TEXT:1"));
    /// ```
    pub fn is_leader_text(&self, name: &str) -> bool {
        self.drawing_in_front().is_ok_and(|drawing| {
            let leaders = drawing.leader_texts_on_sheet(drawing.active_sheet());
            leaders.iter().any(|leader| leader.name == name)
        })
    }

    /// The document that a kind of text values comes from, and its values. `None` means that no
    /// open document has values of this kind. `digits` are the decimal places of the list.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.drawing_text_values("Sheet Properties", 3).unwrap().is_none());
    /// ```
    pub fn drawing_text_values(
        &self,
        kind: &str,
        digits: u8,
    ) -> Result<Option<(String, Vec<TextValue>)>, WorkspaceError> {
        let Ok(drawing) = self.drawing_in_front() else {
            return Ok(None);
        };
        match kind {
            "Sheet Properties" => Ok(self.sheet_property_values(drawing)),
            "Parameters - Model" => self.parameter_values(drawing, false, digits),
            "Parameters - User" => self.parameter_values(drawing, true, digits),
            _ => Ok(None),
        }
    }

    fn sheet_property_values(&self, drawing: &DrawingDocument) -> Option<(String, Vec<TextValue>)> {
        let values = SHEET_PROPERTIES.map(|name| {
            let token = format!("<{name}>");
            let shown = drawing.text_as_shown(&token);
            [name.to_owned(), shown, token]
        });
        let front = self.active_document()?;
        Some((front.display_name().to_owned(), values.into()))
    }

    /// The parameters of the model that the drawing shows.
    fn parameter_values(
        &self,
        drawing: &DrawingDocument,
        wants_user: bool,
        digits: u8,
    ) -> Result<Option<(String, Vec<TextValue>)>, WorkspaceError> {
        let Some((name, sheet)) = self.drawing_source_sheet(drawing) else {
            return Ok(None);
        };
        let text = self.edited_text().map(|index| (drawing, index));
        let values = ParameterList {
            sheet,
            digits,
            text,
        }
        .values(wants_user)?;
        Ok(Some((name, values)))
    }

    fn drawing_source_sheet<'a>(
        &'a self,
        drawing: &DrawingDocument,
    ) -> Option<(String, &'a ParameterSheet)> {
        let source = self
            .state
            .active_document_id()
            .and_then(|id| self.state.own_model_of(id, drawing))
            .and_then(|id| self.state.document(id))?;
        Some((source.display_name().to_owned(), source.parameters()?))
    }

    /// The text that the user edits, as its position on the sheet; a new text has none.
    fn edited_text(&self) -> Option<usize> {
        let ToolLaunchMode::Edit { target_id } = self.repl().active_tool()?.launch_mode() else {
            return None;
        };
        usize::try_from(target_id.raw()).ok()?.checked_sub(1)
    }

    /// Open the window for the notation of the values in a text of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let refused = workspace.edit_unit_attributes_in_repl("TEXT:1");
    /// assert!(refused.is_err(), "no drawing is open");
    /// ```
    pub fn edit_unit_attributes_in_repl(
        &mut self,
        name: &str,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::unit_attributes_tool(drawing, name))
    }
}

/// The parameters of a model as the list of the text editor shows them.
struct ParameterList<'a> {
    sheet: &'a ParameterSheet,
    digits: u8,
    /// The text that receives a value can have its own notation.
    text: Option<(&'a DrawingDocument, usize)>,
}

impl ParameterList<'_> {
    fn values(&self, wants_user: bool) -> Result<Vec<TextValue>, WorkspaceError> {
        let states = self.sheet.ids().iter();
        let states = states.filter_map(|id| self.sheet.get(*id));
        let wanted = states.filter(|state| (state.kind == USER_PARAM) == wants_user);
        let values = wanted.filter_map(|state| {
            let value = self.value(state).transpose()?;
            let named =
                |cause| WorkspaceError::Invalid(format!("parameter {:?}: {cause}", state.name));
            Some(value.map_err(named))
        });
        values.collect()
    }

    /// `None` for a parameter without a number.
    fn value(&self, state: &ParameterState<u64>) -> Result<Option<TextValue>, UnitError> {
        let Some(quantity) = state.current_value() else {
            return Ok(None);
        };
        let units = self.sheet.units();
        let value = units.format_fixed_value(quantity, self.digits)?;
        let shown = match quantity.dimension {
            Dimension::Unitless => value.clone(),
            dimension => format!("{value} {}", units.preferred_name(dimension)),
        };
        let own = self.own_notation(quantity)?;
        Ok(Some([state.name.clone(), shown, own.unwrap_or(value)]))
    }

    fn own_notation(&self, quantity: Quantity) -> Result<Option<String>, UnitError> {
        let text = self
            .text
            .filter(|_| quantity.dimension == Dimension::Length);
        let attributes = text.and_then(|(drawing, index)| drawing.unit_attributes_of(index));
        let Some(attributes) = attributes else {
            return Ok(None);
        };
        let units = self.sheet.units();
        attributes.length_text(|unit| units.named_value(quantity, unit), self.digits)
    }
}

#[cfg(test)]
#[path = "drawing_text_values_tests.rs"]
mod tests;
