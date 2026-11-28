// SPDX-License-Identifier: GPL-2.0-only
//! Helper builders for `DesktopOwner::gui_command_state` to keep `owner_command_state.rs` modular.
use super::*;

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn gui_inference_scope(
        &self,
    ) -> Result<
        (
            Option<oblikovati_api::wire::SketchInferenceScopeView>,
            Option<String>,
        ),
        String,
    > {
        let Some(edit) = self.active_sketch_edit() else {
            return Ok((None, None));
        };
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|error| error.to_string())?;
        let sketch_index =
            crate::sketch_geometric::wire_sketch_index(&session.snapshot().sketches, edit.sketch)?;
        let (scope, entities, error) = match session.sketch_inference_scope(edit.sketch) {
            Ok(scope) => (
                scope.mode().clone(),
                scope.selected().iter().map(|id| id.0).collect(),
                None,
            ),
            Err(error) => (
                oblikovati_api::types::INFERENCE_SCOPE_CURRENT_COMMAND,
                Vec::new(),
                Some(error.to_string()),
            ),
        };
        let view = oblikovati_api::wire::SketchInferenceScopeView {
            sketch_index,
            scope,
            entities: Some(entities),
        };
        Ok((Some(view), error))
    }

    pub(super) fn gui_drawing_documents(
        &self,
    ) -> Result<std::collections::BTreeMap<u64, oblikovati_model::drawing::DrawingDocument>, String>
    {
        let workspace = self.files.workspace();
        let mut drawings = std::collections::BTreeMap::new();
        for &id in workspace.documents() {
            let session = workspace.session(id).map_err(|cause| cause.to_string())?;
            if let Some(drawing) = &session.snapshot().drawing {
                drawings.insert(id, drawing.clone());
            }
        }
        Ok(drawings)
    }
}
