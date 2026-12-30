// SPDX-License-Identifier: GPL-2.0-only
//! Read and change the table of the model states of the active part (#4429). A dialog keeps no copy
//! of the table: it reads this one, and it sends its changes back as one undo step.

use crate::{
    host::change_part,
    workspace::{Workspace, WorkspaceError},
};
use oblikovati_api::wire::{
    METHOD_MODEL_STATES_GET_TABLE, METHOD_MODEL_STATES_SET_TABLE, ModelStateTableResult,
    ModelStateTableView, SetModelStateTableArgs,
};
use oblikovati_storage::DocumentFiles;
use serde::{Serialize, de::DeserializeOwned};

impl<F: DocumentFiles> Workspace<F> {
    /// The rows, the visible columns and the cells of the active part, and the columns that the
    /// user can add.
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.model_state_table().is_err(), "no part is open");
    /// ```
    pub fn model_state_table(&mut self) -> Result<ModelStateTableView, WorkspaceError> {
        self.model_state_request(METHOD_MODEL_STATES_GET_TABLE, &serde_json::json!({}))
    }

    /// Replace the rows, the visible columns and the given cells as one undo step; the answer is the
    /// table after the change. A refusal changes nothing.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::SetModelStateTableArgs;
    /// let mut ws = oblikovati_workspace::Workspace::new(oblikovati_workspace::MemoryDocumentFiles::default());
    /// assert!(ws.set_model_state_table(&SetModelStateTableArgs::default()).is_err(), "no part is open");
    /// ```
    pub fn set_model_state_table(
        &mut self,
        table: &SetModelStateTableArgs,
    ) -> Result<ModelStateTableView, WorkspaceError> {
        let reply = self.model_state_request(METHOD_MODEL_STATES_SET_TABLE, table);
        reply.map(|reply: ModelStateTableResult| reply.table)
    }

    fn model_state_request<R: DeserializeOwned>(
        &mut self,
        method: &str,
        request: &impl Serialize,
    ) -> Result<R, WorkspaceError> {
        let refused =
            |cause: String| WorkspaceError::Invalid(format!("model state table: {cause}"));
        let request = serde_json::to_vec(request).map_err(|cause| refused(cause.to_string()))?;
        let reply = change_part(&mut self.state, "Model State Table", (method, &request));
        let reply = reply.map_err(|cause| refused(cause.0))?;
        serde_json::from_slice(&reply).map_err(|cause| refused(cause.to_string()))
    }
}
