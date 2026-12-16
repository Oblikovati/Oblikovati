// SPDX-License-Identifier: GPL-2.0-only
use crate::{HeadWindow, ScriptDocumentOwner};
use oblikovati_api::{Error, client::Caller};
use std::{
    cell::{Cell, RefCell},
    collections::BTreeMap,
};

/// Combine document calls with owner-thread viewport automation.
pub(crate) struct WindowCaller<'a, D> {
    owner: RefCell<&'a mut D>,
    window: RefCell<&'a mut dyn HeadWindow>,
    window_changed: Cell<bool>,
    camera_slots: BTreeMap<u64, u64>,
}

impl<'a, D> WindowCaller<'a, D> {
    /// Bind one document caller and its live window; example: `WindowCaller::new(owner, window, slots)`.
    pub(crate) fn new(
        owner: &'a mut D,
        window: &'a mut dyn HeadWindow,
        camera_slots: BTreeMap<u64, u64>,
    ) -> Self {
        Self {
            owner: RefCell::new(owner),
            window: RefCell::new(window),
            window_changed: Cell::new(false),
            camera_slots,
        }
    }

    pub(crate) fn window_changed(&self) -> bool {
        self.window_changed.get()
    }
}

impl<D: ScriptDocumentOwner> Caller for WindowCaller<'_, D> {
    fn call(&self, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
        let mut window = self.window.borrow_mut();
        let mut owner = self.owner.borrow_mut();
        if method == oblikovati_api::wire::METHOD_COMMANDS_EXECUTE {
            let value = crate::frames::execute_command(&mut **window, &mut **owner, request)?;
            self.window_changed.set(true);
            return Ok(value);
        }
        let model = owner.script_host();
        use oblikovati_api::wire::{METHOD_VIEW_GET_CAMERA, METHOD_VIEW_SET_CAMERA};
        if matches!(method, METHOD_VIEW_GET_CAMERA | METHOD_VIEW_SET_CAMERA) {
            let reply = crate::camera_automation::apply(
                &model,
                &mut **window,
                &self.camera_slots,
                method,
                request,
            );
            if reply.is_ok() && method == METHOD_VIEW_SET_CAMERA {
                self.window_changed.set(true);
            }
            return reply;
        }
        if let Some(reply) = crate::viewport_automation::apply(&mut **window, method, request) {
            if reply.is_ok() && updates_window(method) {
                self.window_changed.set(true);
            }
            return reply;
        }
        let reply = model.call(method, request)?;
        let ref_key = if method == oblikovati_api::wire::METHOD_SKETCH3_D_EDIT {
            parse_ref_key_sketch_id(&model, request)
        } else {
            None
        };
        drop(model);
        self.post_wire_sync(method, reply, ref_key, &mut **window, &mut **owner)
    }
}

impl<D: ScriptDocumentOwner> WindowCaller<'_, D> {
    fn post_wire_sync(
        &self,
        method: &str,
        reply: Vec<u8>,
        sketch_id: Option<u64>,
        window: &mut dyn HeadWindow,
        owner: &mut D,
    ) -> Result<Vec<u8>, Error> {
        use oblikovati_api::wire::{
            METHOD_SKETCH3_D_EDIT, METHOD_SKETCH3_D_EXIT_EDIT, METHOD_SKETCH3_D_GET,
            METHOD_SKETCH3_D_LIST, METHOD_STATUS_GET_TEXT,
        };
        if method == METHOD_SKETCH3_D_EDIT {
            let _ = crate::frames::dispatch_spatial_sketch_wire_edit(window, owner, sketch_id);
            self.window_changed.set(true);
        } else if method == METHOD_SKETCH3_D_EXIT_EDIT {
            let _ = crate::frames::dispatch_spatial_sketch_wire_edit(window, owner, None);
            self.window_changed.set(true);
        } else if matches!(method, METHOD_SKETCH3_D_LIST | METHOD_SKETCH3_D_GET) {
            return overlay_live_sketch3d_editing(method, reply, owner);
        } else if method == METHOD_STATUS_GET_TEXT {
            return fallback_live_status_reply(reply, owner);
        }
        Ok(reply)
    }
}

fn overlay_live_sketch3d_editing<D: ScriptDocumentOwner>(
    method: &str,
    reply: Vec<u8>,
    owner: &mut D,
) -> Result<Vec<u8>, Error> {
    use oblikovati_api::wire::{METHOD_SKETCH3_D_LIST, Sketch3DInfo};
    let Some(active) = owner
        .gui_command_state()
        .ok()
        .and_then(|st| st.active_spatial_sketch)
    else {
        return Ok(reply);
    };
    let model = owner.script_host();
    if method == METHOD_SKETCH3_D_LIST {
        return overlay_list_editing(reply, &model, active.0);
    }
    if let Ok(mut info) = serde_json::from_slice::<Sketch3DInfo>(&reply) {
        info.editing = sketch_id_for_index(&model, info.index) == Some(active.0);
        return oblikovati_automation::encode_wire_reply(&info);
    }
    Ok(reply)
}

fn overlay_list_editing<C: Caller>(
    reply: Vec<u8>,
    model: &C,
    active_id: u64,
) -> Result<Vec<u8>, Error> {
    use oblikovati_api::wire::ListSketches3DResult;
    let Ok(mut list) = serde_json::from_slice::<ListSketches3DResult>(&reply) else {
        return Ok(reply);
    };
    for item in list.sketches.iter_mut().flatten() {
        item.editing = sketch_id_for_index(model, item.index) == Some(active_id);
    }
    oblikovati_automation::encode_wire_reply(&list)
}

fn sketch_id_for_index<C: Caller>(model: &C, sketch_index: i64) -> Option<u64> {
    let req = serde_json::to_vec(&oblikovati_api::wire::Sketch3DArgs { sketch_index }).ok()?;
    parse_ref_key_sketch_id(model, &req)
}

fn parse_ref_key_sketch_id<C: Caller>(model: &C, request: &[u8]) -> Option<u64> {
    use oblikovati_api::wire::{METHOD_SKETCH3_D_REFERENCE_KEY, SketchReferenceKeyResult};
    let raw = model.call(METHOD_SKETCH3_D_REFERENCE_KEY, request).ok()?;
    let decoded: SketchReferenceKeyResult = serde_json::from_slice(&raw).ok()?;
    decoded.reference_key.rsplit(':').next()?.parse().ok()
}

fn fallback_live_status_reply<D: ScriptDocumentOwner>(
    reply: Vec<u8>,
    owner: &mut D,
) -> Result<Vec<u8>, Error> {
    use oblikovati_api::wire::StatusTextResult;
    if let Ok(parsed) = serde_json::from_slice::<StatusTextResult>(&reply)
        && !parsed.text.is_empty()
    {
        return Ok(reply);
    }
    let state = owner.gui_command_state().map_err(Error)?;
    let text = live_status_from_command_state(&state);
    oblikovati_automation::encode_wire_reply(&StatusTextResult { text })
}

fn live_status_from_command_state(state: &oblikovati_gui::GuiCommandState) -> String {
    if let Some(p) = state
        .spatial_line
        .as_ref()
        .and_then(|l| l.status_prompt.as_deref())
    {
        return p.to_owned();
    }
    if let Some(p) = state.work_axis_prompt.as_deref() {
        return p.to_owned();
    }
    if state.active_spatial_sketch.is_some() || !state.documents.is_empty() {
        return "Ready".into();
    }
    String::new()
}

fn updates_window(method: &str) -> bool {
    matches!(
        method,
        oblikovati_api::wire::METHOD_VIEWPORT_CAPTURE
            | oblikovati_api::wire::METHOD_VIEWPORT_CAPTURE_WINDOW
            | oblikovati_api::wire::METHOD_VIEWPORT_SET_NORMAL_DEBUG
            | oblikovati_api::wire::METHOD_VIEWPORT_SET_MESH_COLORS
    )
}
