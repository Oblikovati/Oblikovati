// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the drawing commands: open one for a dimension, and do the work of OK (#4399).

use crate::{
    OpenDocument, drawing_sheet_scene::sheet_scene_of_copy, panel_values::text_value,
    types::WorkspaceError, workspace::Workspace, workspace_tool_commit::domain_err,
};
use oblikovati_api::wire::CommandLineResult;
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolPick,
};
use oblikovati_drawing::{DrawingCommandSlice, DrawingDocument};
use oblikovati_foundation::{DocumentId, DocumentKind, DomainError, GuidSource, SheetScene};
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
        let tool = self.dimension_tool(name)?;
        Ok(self.install_drawing_tool(tool))
    }

    /// Open the window for the first or for the second arrowhead of a dimension.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let refused = workspace.edit_dimension_arrowhead_in_repl("DIM1", true);
    /// assert!(refused.is_err(), "no drawing is open");
    /// ```
    pub fn edit_dimension_arrowhead_in_repl(
        &mut self,
        name: &str,
        is_first: bool,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| {
            DrawingCommandSlice::dimension_arrowhead_tool(drawing, name, is_first)
        })
    }

    /// Open the window for the arrowhead of a leader text of the active sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let refused = workspace.edit_leader_arrowhead_in_repl("LEADER:1");
    /// assert!(refused.is_err(), "no drawing is open");
    /// ```
    pub fn edit_leader_arrowhead_in_repl(
        &mut self,
        name: &str,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::leader_arrowhead_tool(drawing, name))
    }

    /// The panel with the values that the dimension has now in the model.
    fn dimension_tool(&mut self, name: &str) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        let drawing = self.drawing_in_front()?.clone();
        let missing = || WorkspaceError::NotFound("edit: expected an open drawing".into());
        let id = self.state.active_document_id().ok_or_else(missing)?;
        let open = self.state.drawing_models(id, &drawing)?;
        Ok(DrawingCommandSlice::dimension_tool(
            &drawing,
            &open.models(),
            name,
        )?)
    }

    /// The panel of a dimension of the active sheet, for a menu that shows some of its values.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.drawing_dimension_panel("DIM1").is_none());
    /// ```
    pub fn drawing_dimension_panel(&mut self, name: &str) -> Option<PropertyPanelSpec> {
        Some(self.dimension_tool(name).ok()?.panel_spec())
    }

    /// Open the panel of a view of the active drawing, with the values of the view. `ordinal` is
    /// the `ordinal` of [`Self::active_drawing_views`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.edit_drawing_view_in_repl(1).is_err(), "no drawing is open");
    /// ```
    pub fn edit_drawing_view_in_repl(
        &mut self,
        ordinal: u64,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::view_tool(drawing, ordinal))
    }

    /// Open the panel of a sheet of the active drawing, with the values of the sheet. `ordinal` is
    /// the one-based position of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.edit_drawing_sheet_in_repl(1).is_err(), "no drawing is open");
    /// ```
    pub fn edit_drawing_sheet_in_repl(
        &mut self,
        ordinal: u64,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::sheet_tool(drawing, ordinal))
    }

    /// Open the panel that keeps the paper of a sheet as a named format. `ordinal` is the one-based
    /// position of the sheet.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.create_sheet_format_in_repl(1).is_err(), "no drawing is open");
    /// ```
    pub fn create_sheet_format_in_repl(
        &mut self,
        ordinal: u64,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        self.open_drawing_tool(|drawing| DrawingCommandSlice::sheet_format_tool(drawing, ordinal))
    }

    pub(crate) fn open_drawing_tool(
        &mut self,
        tool: impl FnOnce(&DrawingDocument) -> Result<Box<dyn InteractiveTool>, DomainError>,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        let tool = tool(self.drawing_in_front()?)?;
        Ok(self.install_drawing_tool(tool))
    }

    pub(crate) fn drawing_in_front(&self) -> Result<&DrawingDocument, WorkspaceError> {
        let no_drawing = || WorkspaceError::NotFound("edit: expected an open drawing".into());
        let id = self.state.active_document_id().ok_or_else(no_drawing)?;
        Ok(self.state.require_drawing(id)?.document())
    }

    fn install_drawing_tool(&mut self, tool: Box<dyn InteractiveTool>) -> PropertyPanelSpec {
        let spec = tool.panel_spec();
        let _ = self.state.repl.install_tool(tool);
        spec
    }
}

impl<F: DocumentFiles> Workspace<F> {
    /// The active sheet as it will be after OK in the open panel of a drawing command, or `None`
    /// when the panel needs more input. The drawing does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.drawing_tool_preview().unwrap().is_none(), "no panel is open");
    /// ```
    pub fn drawing_tool_preview(&mut self) -> Result<Option<SheetScene>, WorkspaceError> {
        let Some(id) = self.state.active_document_id() else {
            return Ok(None);
        };
        let Some(drawing) = self.drawing_after_tool(id)? else {
            return Ok(None);
        };
        sheet_scene_of_copy(&mut self.state, (id, &drawing)).map(Some)
    }

    /// Give a click on the sheet to the open panel of a drawing command.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let click = oblikovati_command_core::ToolPick::Point2D([10.0, 20.0]);
    /// assert!(!workspace.pick_on_drawing(click).error.is_empty(), "no panel is open");
    /// ```
    pub fn pick_on_drawing(&mut self, pick: ToolPick) -> CommandLineResult {
        let reply = self.state.repl.apply_viewport_pick(pick);
        self.follow_parent_view(reply)
    }

    /// The model that a new base view needs, when the user has not saved it. A drawing finds its
    /// model by the path, thus the user must save the model first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.unsaved_model_of_base_view().is_none(), "no drawing is open");
    /// ```
    pub fn unsaved_model_of_base_view(&self) -> Option<DocumentId> {
        let drawing = self.drawing_in_front().ok()?;
        let model = last_used_model(self).filter(|_| drawing.model_reference().is_empty())?;
        model.path().is_none().then(|| model.id())
    }

    /// Open the file of a model and give it to the open panel of a base view. The drawing stays in
    /// front, and a model that is open already is not opened again.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::SystemGuidSource;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// let file = std::path::Path::new("block.opd");
    /// let shown = workspace.give_model_to_base_view(file, "1.0", &mut SystemGuidSource);
    /// assert!(shown.is_err(), "no drawing is in front");
    /// ```
    pub fn give_model_to_base_view(
        &mut self,
        file: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<CommandLineResult, WorkspaceError> {
        self.drawing_in_front()?;
        let model = self.open_model_behind_front(file, version, guids)?;
        let model = self.state.require_document(model)?;
        if !matches!(model.kind(), DocumentKind::Part | DocumentKind::Assembly) {
            return Err(WorkspaceError::Invalid(format!(
                "base view model {file:?}: expected a part or an assembly, got {:?}",
                model.kind()
            )));
        }
        let path = model.path().unwrap_or(file).to_string_lossy().into_owned();
        Ok(self.edit_active_tool_field("model", PanelValue::Text(path)))
    }

    fn open_model_behind_front(
        &mut self,
        file: &Path,
        version: &str,
        guids: &mut dyn GuidSource,
    ) -> Result<DocumentId, WorkspaceError> {
        let front = self.state.active_document_id();
        let model = match self.state.find_open_by_path(file) {
            Some(open) => open,
            None => self.open_document(file, version, guids)?,
        };
        if let Some(front) = front {
            self.state.set_active_document(front)?;
        }
        Ok(model)
    }

    /// The new panel of a view starts with values from the drawing. A model that has no file is
    /// not a fault here, because the user can type the name of a different file.
    pub(crate) fn start_drawing_panel(
        &self,
        tool: &mut dyn InteractiveTool,
    ) -> Result<(), WorkspaceError> {
        let Ok(drawing) = self.drawing_in_front() else {
            return Ok(());
        };
        let current = drawing.model_reference();
        let model = match current.is_empty() {
            true => last_model(self).ok(),
            false => Some(current.to_owned()),
        };
        DrawingCommandSlice::start_panel(drawing, tool, model.as_deref())?;
        Ok(())
    }

    /// The linked fields of a view panel show the values of the parent view.
    pub(crate) fn follow_parent_view(&mut self, mut reply: CommandLineResult) -> CommandLineResult {
        let Some(id) = self.state.active_document_id() else {
            return reply;
        };
        let Some(OpenDocument::Drawing(drawing)) = self.state.documents.get(&id) else {
            return reply;
        };
        let Some(tool) = self.state.repl.active_tool_mut() else {
            return reply;
        };
        if let Err(cause) = DrawingCommandSlice::follow_parent(drawing.document(), tool) {
            reply.error = cause.to_string();
        }
        reply
    }

    /// A copy of the drawing with the changes of the open panel.
    fn drawing_after_tool(
        &mut self,
        id: DocumentId,
    ) -> Result<Option<DrawingDocument>, WorkspaceError> {
        let tool = self.state.repl.active_tool();
        let tool = tool.filter(|tool| tool.command_id().starts_with("Drawing."));
        let ready = tool.filter(|tool| tool.panel_spec().is_valid() && has_place(*tool));
        let Some(values) = ready.map(|tool| tool.commit_values()) else {
            return Ok(None);
        };
        let source = source_text(self, &values)?;
        let mut drawing = self.state.require_drawing(id)?.document().clone();
        let Some(tool) = self.state.repl.active_tool() else {
            return Ok(None);
        };
        let model = model_of_new_view(self, id, tool, &values)?;
        change_drawing(&mut drawing, model.as_deref(), tool, source.as_deref())?;
        Ok(Some(drawing))
    }
}

/// A panel can be complete before the click for its place: OK of a new table asks for the click.
fn has_place(tool: &dyn InteractiveTool) -> bool {
    let panel = tool.panel_spec();
    let mut controls = panel.sections.iter().flat_map(|section| &section.controls);
    !controls.any(|control| {
        matches!(control, PanelControlSpec::Selector { id, selected_count: 0, .. } if id == "location")
    })
}

fn change_drawing(
    drawing: &mut DrawingDocument,
    model: Option<&str>,
    tool: &dyn InteractiveTool,
    source: Option<&str>,
) -> Result<String, DomainError> {
    if let Some(model) = model {
        let set = drawing.set_model_reference(model);
        set.map_err(|cause| domain_err("drawing.model", cause.to_string()))?;
    }
    DrawingCommandSlice::commit_panel(drawing, tool, source)
}

pub(crate) fn commit_drawing_tool<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    doc_id: DocumentId,
    tool: &dyn InteractiveTool,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let source = source_text(ws, values)?;
    let model = model_of_new_view(ws, doc_id, tool, values)?;
    let mut changed = ws.state.require_drawing(doc_id)?.document().clone();
    let message = change_drawing(&mut changed, model.as_deref(), tool, source.as_deref())?;
    hold_fixed_if_requested(&mut ws.state, doc_id, values, &mut changed)?;
    ws.state
        .edit_drawing(doc_id, tool.panel_spec().title, |doc| {
            *doc = changed;
            Ok(())
        })?;
    ws.state.relink_document_references(doc_id);
    Ok(message)
}

fn hold_fixed_if_requested(
    state: &mut crate::workspace_state::WorkspaceState,
    doc_id: DocumentId,
    values: &BTreeMap<String, PanelValue>,
    changed: &mut DrawingDocument,
) -> Result<(), WorkspaceError> {
    if values.get("justification") == Some(&PanelValue::Choice("Fixed".into())) {
        let open = state.drawing_models(doc_id, changed)?;
        DrawingCommandSlice::hold_fixed_views(changed, &open.models())?;
    }
    Ok(())
}

/// The model that a new base view gives to its drawing. A drawing without a model takes the model
/// of the panel, or the part or the assembly that the user had in front last. In a drawing with a
/// model, a view with a different one keeps the name of its model itself.
fn model_of_new_view<F: DocumentFiles>(
    ws: &Workspace<F>,
    doc_id: DocumentId,
    tool: &dyn InteractiveTool,
    values: &BTreeMap<String, PanelValue>,
) -> Result<Option<String>, WorkspaceError> {
    if tool.command_id() != "Drawing.BaseView" || tool.launch_mode() != ToolLaunchMode::Create {
        return Ok(None);
    }
    let wanted = text_value(values, "model").unwrap_or_default();
    let wanted = wanted.trim();
    let drawing = ws.state.require_drawing(doc_id)?.document();
    if !drawing.model_reference().is_empty() {
        return Ok(None);
    }
    if wanted.is_empty() {
        return last_model(ws).map(Some);
    }
    Ok(Some(wanted.to_owned()))
}

/// The part or the assembly that the user had in front last.
fn last_used_model<F: DocumentFiles>(ws: &Workspace<F>) -> Option<&OpenDocument> {
    let used = ws.state.session_scalars.activation_order.iter().rev();
    let mut open = used.filter_map(|id| ws.state.document(*id));
    open.find(|doc| matches!(doc.kind(), DocumentKind::Part | DocumentKind::Assembly))
}

fn last_model<F: DocumentFiles>(ws: &Workspace<F>) -> Result<String, WorkspaceError> {
    let model = last_used_model(ws);
    let refusal = |cause: &str| WorkspaceError::Invalid(format!("base view model: {cause}"));
    let model = model.ok_or_else(|| refusal("expected an open part or assembly, got none"))?;
    let unsaved = || {
        let name = model.display_name();
        refusal(&format!(
            "expected a saved file, got {name:?}; save it first"
        ))
    };
    let path = model.path().ok_or_else(unsaved)?;
    Ok(path.to_string_lossy().into_owned())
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
    table_source(ws, path).map(Some)
}

/// The text of a file that has the rows of a table.
pub(crate) fn table_source<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    path: &str,
) -> Result<String, WorkspaceError> {
    let bytes = ws.files_mut().read(Path::new(path));
    let bytes =
        bytes.map_err(|cause| WorkspaceError::Io(format!("table source {path:?}: {cause}")))?;
    let text = String::from_utf8(bytes);
    let refusal =
        |cause| WorkspaceError::Codec(format!("table source {path:?}: expected UTF-8: {cause}"));
    text.map_err(refusal)
}
