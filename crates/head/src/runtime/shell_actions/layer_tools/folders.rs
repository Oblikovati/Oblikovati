// SPDX-License-Identifier: GPL-2.0-only
//! The folders of the layers in the window (#4405). A command sends the same request as an add-in.

use crate::runtime::{DesktopRuntime, shell_actions::WireRequest};
use oblikovati_api::{
    types::Color,
    wire::{
        CollectionFolder, CollectionFolderResult, CollectionFoldersCreateArgs,
        CollectionFoldersDeleteArgs, CollectionFoldersMoveArgs, METHOD_COLLECTION_FOLDERS_CREATE,
        METHOD_COLLECTION_FOLDERS_DELETE, METHOD_COLLECTION_FOLDERS_MOVE,
    },
};
use oblikovati_workspace::DocumentFiles;

pub(super) fn creation(name: &str, members: Vec<String>) -> Result<WireRequest, String> {
    let args = CollectionFoldersCreateArgs {
        name: name.into(),
        members: Some(members),
    };
    WireRequest::new(METHOD_COLLECTION_FOLDERS_CREATE, &args)
}

fn folder_move(ids: Vec<String>, folder: &str) -> Result<WireRequest, String> {
    let args = CollectionFoldersMoveArgs {
        i_ds: Some(ids),
        folder: folder.into(),
    };
    WireRequest::new(METHOD_COLLECTION_FOLDERS_MOVE, &args)
}

pub(in crate::runtime) fn folder_rgb(color: Option<&Color>) -> Option<[u8; 3]> {
    color.map(|it| [it.r, it.g, it.b])
}

/// The identity of the folder that has the layer or the folder `id`.
pub(super) fn folder_around(folders: &[CollectionFolder], id: &str) -> Option<String> {
    let has = |folder: &&CollectionFolder| folder.members.iter().flatten().any(|it| it == id);
    folders.iter().find(has).map(|folder| folder.id.clone())
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The folders of the active document. A document that is no part has none.
    pub(in crate::runtime) fn layer_folders(&self) -> Vec<CollectionFolder> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        part.map_or_else(Vec::new, |part| part.document().layer_folders())
    }

    /// The identities of the folders and the layers in the sequence of the browser, each with the
    /// number of folders around it.
    pub(in crate::runtime) fn layer_browser_rows(&self) -> Vec<(usize, String)> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        part.map_or_else(Vec::new, |part| part.document().layer_rows())
    }

    /// The row `id` and all that is below it.
    pub(super) fn row_content(&self, id: &str) -> Vec<String> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        part.map_or_else(Vec::new, |part| part.document().layer_row_content(id))
    }

    /// The folders that have no layer after the deletion of the layers `gone`.
    pub(in crate::runtime) fn unused_layer_folders(&self, gone: &[String]) -> Vec<String> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        part.map_or_else(Vec::new, |part| part.document().unused_layer_folders(gone))
    }

    /// The identity of the folder in the reply.
    pub(super) fn changed_folder(&mut self, request: &WireRequest) -> Result<String, String> {
        let reply = self.request_reply(request)?;
        let reply: CollectionFolderResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("layer folder reply: expected its API result: {cause}"))?;
        Ok(reply.folder.id)
    }

    pub(super) fn folder_in_one_step(
        &mut self,
        step: &str,
        request: &WireRequest,
    ) -> Result<String, String> {
        let mut id = String::new();
        self.in_one_step(step, |rt| {
            id = rt.changed_folder(request)?;
            Ok(())
        })?;
        Ok(id)
    }

    /// Move rows to the end of a folder, or to the top level without one. The selection can have
    /// the folder itself or a folder around it, and these stay at their place.
    pub(super) fn move_layer_rows(
        &mut self,
        mut ids: Vec<String>,
        folder: &str,
    ) -> Result<(), String> {
        ids.retain(|id| !self.row_content(id).iter().any(|it| it == folder));
        if ids.is_empty() {
            return Ok(());
        }
        self.in_one_step("Move Layers", |rt| rt.send_rows_to(ids, folder))
    }

    /// The caller opens the undo step.
    pub(super) fn send_rows_to(&mut self, ids: Vec<String>, folder: &str) -> Result<(), String> {
        self.request_reply(&folder_move(ids, folder)?).map(drop)
    }

    /// Delete the folders; their content stays. The caller opens the undo step.
    pub(super) fn dissolve_layer_folders(&mut self, ids: &[String]) -> Result<(), String> {
        for id in ids {
            let args = CollectionFoldersDeleteArgs { id: id.clone() };
            self.request_reply(&WireRequest::new(METHOD_COLLECTION_FOLDERS_DELETE, &args)?)?;
        }
        Ok(())
    }
}
