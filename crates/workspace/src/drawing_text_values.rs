// SPDX-License-Identifier: GPL-2.0-only
//! What the text editor of a drawing needs from the open documents: the panel of a text, and the
//! values that the user can put into a text (#4434).

use crate::{Workspace, WorkspaceError};
use oblikovati_api::types::USER_PARAM;
use oblikovati_command_core::PropertyPanelSpec;
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_foundation::Dimension;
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
        let wants_user = match kind {
            "Sheet Properties" => {
                let values = SHEET_PROPERTIES.map(|name| {
                    let token = format!("<{name}>");
                    let shown = drawing.text_as_shown(&token);
                    [name.to_owned(), shown, token]
                });
                let front = self.active_document();
                let name = front.map(|front| front.display_name().to_owned());
                return Ok(name.map(|name| (name, values.into())));
            }
            "Parameters - Model" => false,
            "Parameters - User" => true,
            _ => return Ok(None),
        };
        let front = self.state.active_document_id();
        let source = front.and_then(|id| self.state.dependencies().primary_source_of(id));
        let Some(source) = source.and_then(|id| self.state.document(id)) else {
            return Ok(None);
        };
        let Some(sheet) = source.parameters() else {
            return Ok(None);
        };
        let values = parameter_values(sheet, wants_user, digits)?;
        Ok(Some((source.display_name().to_owned(), values)))
    }
}

fn parameter_values(
    sheet: &ParameterSheet,
    wants_user: bool,
    digits: u8,
) -> Result<Vec<TextValue>, WorkspaceError> {
    let states = sheet.ids().iter().filter_map(|id| sheet.get(*id));
    let wanted = states.filter(|state| (state.kind == USER_PARAM) == wants_user);
    let values = wanted.filter_map(|state| parameter_value(sheet, state, digits).transpose());
    values.collect()
}

/// `None` for a parameter without a number.
fn parameter_value(
    sheet: &ParameterSheet,
    state: &ParameterState<u64>,
    digits: u8,
) -> Result<Option<TextValue>, WorkspaceError> {
    let Some(quantity) = state.current_value() else {
        return Ok(None);
    };
    let units = sheet.units();
    let value = units.format_fixed_value(quantity, digits);
    let value = value
        .map_err(|cause| WorkspaceError::Invalid(format!("parameter {:?}: {cause}", state.name)))?;
    let shown = match quantity.dimension {
        Dimension::Unitless => value.clone(),
        dimension => format!("{value} {}", units.preferred_name(dimension)),
    };
    Ok(Some([state.name.clone(), shown, value]))
}

#[cfg(test)]
#[path = "drawing_text_values_tests.rs"]
mod tests;
