// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the drawing commands: open one for a dimension, and do the work of OK (#4399).

use crate::{panel_values::text_value, types::WorkspaceError, workspace::Workspace};
use oblikovati_command_core::{InteractiveTool, PanelValue, PropertyPanelSpec};
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_foundation::DocumentId;
use oblikovati_storage::DocumentFiles;
use std::{collections::BTreeMap, path::Path};

impl<F: DocumentFiles> Workspace<F> {
    /// Open the panel of a dimension of the active sheet, with the values of the dimension.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.edit_dimension_in_repl("DIM1").is_err(), "no drawing is open");
    /// ```
    pub fn edit_dimension_in_repl(
        &mut self,
        name: &str,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        let no_drawing =
            || WorkspaceError::NotFound(format!("dimension {name:?}: no open drawing"));
        let id = self.state.active_document_id().ok_or_else(no_drawing)?;
        let drawing = self.state.require_drawing(id)?.document();
        let tool = DrawingCommandSlice::dimension_tool(drawing, name)?;
        let spec = tool.panel_spec();
        let _ = self.state.repl.install_tool(tool);
        Ok(spec)
    }
}

pub(crate) fn commit_drawing_tool<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    doc_id: DocumentId,
    tool: &dyn InteractiveTool,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let source = source_text(ws, values)?;
    let label = tool.panel_spec().title;
    let (message, _) = ws.state.edit_drawing(doc_id, label, |doc| {
        DrawingCommandSlice::commit_panel(doc, tool, source.as_deref())
    })?;
    Ok(message)
}

/// The text of the file that the panel names; a panel without a file has none.
fn source_text<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    values: &BTreeMap<String, PanelValue>,
) -> Result<Option<String>, WorkspaceError> {
    let path = text_value(values, "source").unwrap_or_default();
    let path = path.trim();
    if path.is_empty() {
        return Ok(None);
    }
    let bytes = ws.files_mut().read(Path::new(path));
    let bytes =
        bytes.map_err(|cause| WorkspaceError::Io(format!("table source {path:?}: {cause}")))?;
    let text = String::from_utf8(bytes);
    let refusal =
        |cause| WorkspaceError::Codec(format!("table source {path:?}: expected UTF-8: {cause}"));
    text.map(Some).map_err(refusal)
}
