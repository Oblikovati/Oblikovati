// SPDX-License-Identifier: GPL-2.0-only
//! Session adapter delegating asset command preparation to `oblikovati_assets::AssetWireService`.
use crate::assets::with_asset_scopes;
use oblikovati_api::{Error, types::*};
use oblikovati_assets::{AssetChange, AssetWireService};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Asset edits with explicit project persistence or document history ownership.
pub const ASSET_COMMAND_METHODS: [&str; 4] = AssetWireService::COMMAND_METHODS;

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let change = with_asset_scopes(files, |document, project, catalog| {
        AssetWireService::prepare_command(document, project, catalog, method, request)
    })?;
    let response = change.response()?;
    match change.source() {
        source if source == ASSET_BUILTIN => (),
        source if source == ASSET_PROJECT => persist_project(files, change)?,
        source if source == ASSET_DOCUMENT => edit_document(files, change)?,
        source => {
            return Err(Error(format!(
                "asset source {source:?}: expected builtin, project or document"
            )));
        }
    }
    Ok(response)
}

fn persist_project<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    change: AssetChange,
) -> Result<(), Error> {
    match change {
        AssetChange::Material(asset) => files.store_project_material(asset),
        AssetChange::Appearance(asset) => files.store_project_appearance(asset),
    }
    .map_err(|cause| Error(cause.to_string()))
}

fn edit_document<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    change: AssetChange,
) -> Result<(), Error> {
    let id = files
        .workspace()
        .active_document()
        .ok_or_else(|| Error("asset edit: expected an active document".into()))?;
    files
        .commands(id)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Edit document asset", |snapshot, _| {
            match &change {
                AssetChange::Material(asset) => snapshot.assets.embed_material(asset)?,
                AssetChange::Appearance(asset) => snapshot.assets.embed_appearance(asset)?,
            };
            Ok::<(), String>(())
        })
        .map_err(|cause| Error(cause.to_string()))
}
