// SPDX-License-Identifier: GPL-2.0-only
//! Canonical `partDesignViews.*` wire handlers over [`PartDocument`].

use crate::{
    design_view::PartDesignView,
    document::PartDocument,
    eval::PartEvaluationService,
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::{contract::PartDesignView as _, wire::*};
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

pub(crate) fn try_dispatch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_PART_DESIGN_VIEWS_LIST => handle_list(doc),
        METHOD_PART_DESIGN_VIEWS_COPY => handle_copy(doc, json),
        METHOD_PART_DESIGN_VIEWS_RENAME => handle_rename(doc, json),
        METHOD_PART_DESIGN_VIEWS_DELETE => handle_delete(doc, json),
        METHOD_PART_DESIGN_VIEWS_ACTIVATE => handle_activate(doc, json),
        _ => return try_dispatch_view_state(doc, eval, method, json),
    })
}

fn try_dispatch_view_state(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA => handle_capture_camera(doc, json),
        METHOD_PART_DESIGN_VIEWS_GET_CAMERA => handle_get_camera(doc, json),
        METHOD_PART_DESIGN_VIEWS_SET_OPTIONS => handle_set_options(doc, json),
        METHOD_PART_DESIGN_VIEWS_SET_BODY_VISIBILITY => handle_body_visibility(doc, eval, json),
        METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY => {
            handle_collection_visibility(doc, json)
        }
        _ => return None,
    })
}

fn handle_list(doc: &PartDocument) -> Result<String, DomainError> {
    encode_json(&PartDesignViewsResult {
        views: Some(doc.design_views().list().iter().map(view_info).collect()),
    })
}

fn handle_copy(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: CopyPartDesignViewArgs = decode_json(METHOD_PART_DESIGN_VIEWS_COPY, json)?;
    let _ = doc
        .design_views()
        .get(req.source_id)
        .map_err(|e| wire_err("partDesignViews.copy", e))?;
    let name = if req.name.trim().is_empty() {
        doc.design_views().generated_name()
    } else {
        req.name
    };
    let id = allocate_design_view_id(doc)?;
    doc.design_views_mut()
        .copy(req.source_id, id, &name)
        .map_err(|e| wire_err("partDesignViews.copy", e))?;
    doc.mark_mutated();
    view_reply(doc, id)
}

fn allocate_design_view_id(doc: &mut PartDocument) -> Result<u64, DomainError> {
    loop {
        let id = doc.allocate_id_wire()?;
        if id > 5 && !doc.design_views().list().iter().any(|v| v.id() == id) {
            return Ok(id);
        }
    }
}

fn handle_rename(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: RenamePartDesignViewArgs = decode_json(METHOD_PART_DESIGN_VIEWS_RENAME, json)?;
    doc.design_views_mut()
        .rename(req.id, &req.name)
        .map_err(|e| wire_err("partDesignViews.rename", e))?;
    doc.mark_mutated();
    view_reply(doc, req.id)
}

fn handle_delete(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: PartDesignViewRef = decode_json(METHOD_PART_DESIGN_VIEWS_DELETE, json)?;
    doc.design_views_mut()
        .delete(req.id)
        .map_err(|e| wire_err(METHOD_PART_DESIGN_VIEWS_DELETE, e))?;
    doc.mark_mutated();
    handle_list(doc)
}

fn handle_activate(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: PartDesignViewRef = decode_json(METHOD_PART_DESIGN_VIEWS_ACTIVATE, json)?;
    doc.design_views_mut()
        .activate(req.id)
        .map_err(|e| wire_err("partDesignViews.activate", e))?;
    doc.mark_mutated();
    view_reply(doc, req.id)
}

fn handle_capture_camera(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: CapturePartDesignViewCameraArgs =
        decode_json(METHOD_PART_DESIGN_VIEWS_CAPTURE_CAMERA, json)?;
    doc.design_views_mut()
        .capture_camera(req.id, req.camera)
        .map_err(|e| wire_err("partDesignViews.captureCamera", e))?;
    doc.mark_mutated();
    view_reply(doc, req.id)
}

fn handle_get_camera(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let req: PartDesignViewRef = decode_json(METHOD_PART_DESIGN_VIEWS_GET_CAMERA, json)?;
    let cam = doc
        .design_views()
        .get(req.id)
        .map_err(|e| wire_err("partDesignViews.getCamera", e))?
        .camera()
        .cloned()
        .ok_or_else(|| {
            wire_err(
                "partDesignViews.getCamera",
                format!("part view ID {} has no captured camera", req.id),
            )
        })?;
    encode_json(&cam)
}

fn handle_set_options(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: SetPartDesignViewOptionsArgs =
        decode_json(METHOD_PART_DESIGN_VIEWS_SET_OPTIONS, json)?;
    doc.design_views_mut()
        .set_options(&req)
        .map_err(|e| wire_err("partDesignViews.setOptions", e))?;
    doc.mark_mutated();
    view_reply(doc, req.id)
}

fn handle_body_visibility(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let req: SetPartDesignViewBodyVisibilityArgs =
        decode_json(METHOD_PART_DESIGN_VIEWS_SET_BODY_VISIBILITY, json)?;
    let body_keys = req.body_keys.as_deref().unwrap_or_default();
    let available = available_body_keys(doc, eval, body_keys)?;
    if !is_view_locked(doc, req.id, "partDesignViews.setBodyVisibility")? {
        doc.design_views_mut()
            .set_body_visibility(req.id, body_keys, &available, req.visible)
            .map_err(|e| wire_err("partDesignViews.setBodyVisibility", e))?;
        doc.mark_mutated();
    }
    view_reply(doc, req.id)
}

fn available_body_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fallback: &[String],
) -> Result<BTreeSet<String>, DomainError> {
    let keys = eval.evaluate(doc)?.live_body_keys()?;
    let mut available: BTreeSet<String> = keys.iter().map(|key| hex_key(key)).collect();
    if available.is_empty() {
        available.extend(fallback.iter().cloned());
    }
    Ok(available)
}

fn is_view_locked(doc: &PartDocument, id: u64, method: &str) -> Result<bool, DomainError> {
    Ok(doc
        .design_views()
        .get(id)
        .map_err(|e| wire_err(method, e))?
        .locked())
}

fn handle_collection_visibility(doc: &mut PartDocument, json: &str) -> Result<String, DomainError> {
    let req: SetPartDesignViewCollectionVisibilityArgs =
        decode_json(METHOD_PART_DESIGN_VIEWS_SET_COLLECTION_VISIBILITY, json)?;
    let available: BTreeSet<String> = doc.collections().iter().map(|c| c.id.clone()).collect();
    if !is_view_locked(doc, req.id, "partDesignViews.setCollectionVisibility")? {
        let ids = req.collection_i_ds.as_deref().unwrap_or_default();
        doc.design_views_mut()
            .set_collection_visibility(req.id, ids, &available, req.visible)
            .map_err(|e| wire_err("partDesignViews.setCollectionVisibility", e))?;
        doc.mark_mutated();
    }
    view_reply(doc, req.id)
}

fn view_reply(doc: &PartDocument, id: u64) -> Result<String, DomainError> {
    let view = doc
        .design_views()
        .get(id)
        .map_err(|e| wire_err("partDesignViews", e))?;
    encode_json(&PartDesignViewResult {
        view: view_info(view),
    })
}

fn view_info(view: &PartDesignView) -> PartDesignViewInfo {
    PartDesignViewInfo {
        id: view.id(),
        name: view.name(),
        built_in: view.built_in(),
        primary: view.primary(),
        active: view.active(),
        locked: view.locked(),
        published: view.published(),
        autosave_camera: view.autosave_camera(),
        annotation_scale: view.annotation_scale(),
        standard_orientation: view.standard_orientation(),
        camera: view.camera().cloned().map(Box::new),
        hidden_body_keys: Some(view.hidden_body_keys().iter().cloned().collect()),
        hidden_collection_i_ds: (!view.hidden_collection_ids().is_empty())
            .then(|| view.hidden_collection_ids().iter().cloned().collect()),
    }
}
