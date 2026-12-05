// SPDX-License-Identifier: GPL-2.0-only
//! Session adapter delegating asset assignments to `oblikovati_assets::AssetWireService`.
use crate::{PartTopologyAccess, TopologyEntityKind, encode};
use oblikovati_api::{Error, wire::OKResult};
use oblikovati_assets::AssetWireService;
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Assignment routes require a part owner; entity targets additionally require exact topology.
pub const ASSET_ASSIGNMENT_METHODS: [&str; 2] = AssetWireService::ASSIGNMENT_METHODS;

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    access: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    method: &str,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let document = crate::part_owner::active_part(files)?;
    let assets = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot()
        .assets
        .clone();
    let catalog = files
        .builtin_catalog()
        .map_err(|cause| Error(cause.to_string()))?
        .clone();
    let project = files
        .active_project()
        .map(|project| project.assets.clone())
        .unwrap_or_default();
    let candidate = AssetWireService::prepare_assignment(
        &assets,
        &project,
        &catalog,
        method,
        encoded,
        |key, is_face| {
            let kind = if is_face {
                TopologyEntityKind::Face
            } else {
                TopologyEntityKind::Body
            };
            access
                .as_deref_mut()
                .ok_or_else(|| {
                    Error(format!(
                        "assignment target {kind:?}: expected an injected exact topology verifier"
                    ))
                })?
                .verify(files, document, key, kind)
                .map_err(Error)
        },
    )?;
    files
        .commands(document)
        .map_err(|cause| Error(cause.to_string()))?
        .run("Assign asset", |snapshot, _| {
            snapshot.assets = candidate;
            Ok::<(), String>(())
        })
        .map_err(|cause| Error(cause.to_string()))?;
    encode(&OKResult { ok: true })
}
