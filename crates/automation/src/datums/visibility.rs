// SPDX-License-Identifier: GPL-2.0-only
//! Route typed work-feature visibility edits through the shared session command.
use super::*;

pub(super) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    args: SetWorkFeatureVisibleArgs,
) -> Result<Vec<u8>, Error> {
    let (document, guid, snapshot) = datum_snapshot(files)?;
    let origin = origin_item(&args.ref_);
    let id = if origin.is_none() {
        Some(reference::decode_reference(guid, snapshot, &args.ref_)?)
    } else {
        None
    };
    let reply = encode(&OKResult { ok: true })?;
    let mut commands = files.commands(document).map_err(api_error)?;
    if let Some(item) = origin {
        commands
            .set_origin_visibility(item, args.visible)
            .map_err(api_error)?;
    } else if let Some(id) = id {
        commands
            .set_datum_visibility(id, args.visible)
            .map_err(api_error)?;
    }
    Ok(reply)
}

pub(super) fn origin_item(
    reference: &str,
) -> Option<oblikovati_model::origin_visibility::OriginItem> {
    use oblikovati_model::origin_visibility::OriginItem::*;
    match reference {
        WORK_REF_YZ_PLANE => Some(YzPlane),
        WORK_REF_XZ_PLANE => Some(XzPlane),
        WORK_REF_XY_PLANE => Some(XyPlane),
        WORK_REF_X_AXIS => Some(XAxis),
        WORK_REF_Y_AXIS => Some(YAxis),
        WORK_REF_Z_AXIS => Some(ZAxis),
        WORK_REF_CENTER => Some(CenterPoint),
        _ => None,
    }
}
