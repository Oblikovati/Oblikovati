// SPDX-License-Identifier: GPL-2.0-only
//! The host side of the Model State Table: it reads the table of the active part when the window
//! opens, and it keeps the answers for the window (#4429).

use super::{DesktopRuntime, WireRequest};
use oblikovati_api::wire::{
    METHOD_MODEL_STATES_VERIFY_TABLE, ModelStateTableVerification, SetModelStateTableArgs,
};
use oblikovati_gui::{GuiModelStateTable, GuiModelStateTableRequest as Ask};
use oblikovati_workspace::DocumentFiles;
use std::sync::Arc;

/// The table while its window is open. A read of the table copies the part, thus only the opening
/// of the window reads it.
#[derive(Clone, Debug)]
pub(in crate::runtime) struct OpenStateTable {
    document: u64,
    shown: Arc<GuiModelStateTable>,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Do one request of the window; a refusal shows in the window and in the status bar.
    pub(super) fn model_state_table_action(
        &mut self,
        document: u64,
        request: &Ask,
    ) -> Result<(), String> {
        if *request == Ask::Close {
            self.frame.state_table = None;
            return Ok(());
        }
        self.require_active(document)?;
        self.run_state_table_request(document, request)
            .inspect_err(|cause| self.refuse_state_table(document, cause))
    }

    fn run_state_table_request(&mut self, document: u64, request: &Ask) -> Result<(), String> {
        match request {
            Ask::Open => self.open_state_table(document),
            Ask::Verify(table) => self.verify_state_table(document, table),
            Ask::Apply(table) => self.apply_state_table(table),
            Ask::Close => Ok(()),
        }
    }

    fn open_state_table(&mut self, document: u64) -> Result<(), String> {
        let view = self.workspace.model_state_table();
        let table = GuiModelStateTable {
            view: view.map_err(|cause| cause.to_string())?,
            ..Default::default()
        };
        self.show_state_table(document, table);
        Ok(())
    }

    fn verify_state_table(
        &mut self,
        document: u64,
        table: &SetModelStateTableArgs,
    ) -> Result<(), String> {
        let request = WireRequest::new(METHOD_MODEL_STATES_VERIFY_TABLE, table)?;
        let reply = self.request_reply(&request)?;
        let check: ModelStateTableVerification = serde_json::from_slice(&reply)
            .map_err(|cause| format!("model state table: expected its verification: {cause}"))?;
        let answered = GuiModelStateTable {
            check: Some(check),
            refusal: String::new(),
            ..self.known_state_table(document)
        };
        self.show_state_table(document, answered);
        Ok(())
    }

    /// The window closes when its table is gone.
    fn apply_state_table(&mut self, table: &SetModelStateTableArgs) -> Result<(), String> {
        let applied = self.workspace.set_model_state_table(table);
        applied.map_err(|cause| cause.to_string())?;
        self.frame.state_table = None;
        self.sync_display_from_workspace().map(|_| ())
    }

    fn refuse_state_table(&mut self, document: u64, cause: &str) {
        let refused = GuiModelStateTable {
            refusal: cause.to_owned(),
            ..self.known_state_table(document)
        };
        self.show_state_table(document, refused);
    }

    /// The table that the window shows now; empty when the host could not read it.
    fn known_state_table(&self, document: u64) -> GuiModelStateTable {
        let open = self.frame.state_table.as_ref();
        let open = open.filter(|open| open.document == document);
        open.map_or_else(GuiModelStateTable::default, |open| (*open.shown).clone())
    }

    fn show_state_table(&mut self, document: u64, table: GuiModelStateTable) {
        self.frame.state_table = Some(OpenStateTable {
            document,
            shown: Arc::new(table),
        });
    }

    /// The table for the window of the active document.
    pub(in crate::runtime) fn shown_state_table(&self) -> Option<Arc<GuiModelStateTable>> {
        let open = self.frame.state_table.as_ref()?;
        let is_active = self.require_active(open.document).is_ok();
        is_active.then(|| open.shown.clone())
    }
}

#[cfg(test)]
#[path = "model_state_table_tests.rs"]
mod tests;
