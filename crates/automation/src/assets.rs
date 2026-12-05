// SPDX-License-Identifier: GPL-2.0-only
//! Session adapter delegating asset queries to `oblikovati_assets::AssetWireService`.
use oblikovati_api::Error;
use oblikovati_assets::{
    AssetWireService, BuiltinAssetCatalog, DocumentAssets, ProjectAssetLibrary,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Implemented session catalog reads; creation, update, and assignment are separate capabilities.
pub const ASSET_QUERY_METHODS: [&str; 4] = AssetWireService::QUERY_METHODS;

pub(crate) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    AssetWireService::validate_query(method, request)?;
    with_asset_scopes(files, |document, project, catalog| {
        AssetWireService::query(document, project, catalog, method, request)
    })
}

pub(crate) fn with_asset_scopes<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    T,
>(
    files: &FileWorkspace<O, W, F>,
    action: impl FnOnce(
        &DocumentAssets,
        &ProjectAssetLibrary,
        &BuiltinAssetCatalog,
    ) -> Result<T, Error>,
) -> Result<T, Error> {
    let catalog = files
        .builtin_catalog()
        .map_err(|cause| Error(cause.to_string()))?;
    let empty_document = DocumentAssets::default();
    let document = active_document_assets(files)?.unwrap_or(&empty_document);
    let empty_project = ProjectAssetLibrary::default();
    let project = files
        .active_project()
        .map_or(&empty_project, |project| &project.assets);
    action(document, project, catalog)
}

fn active_document_assets<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
) -> Result<Option<&DocumentAssets>, Error> {
    files
        .workspace()
        .active_document()
        .map(|id| {
            files
                .workspace()
                .session(id)
                .map(|session| &session.snapshot().assets)
                .map_err(|cause| Error(cause.to_string()))
        })
        .transpose()
}
