// SPDX-License-Identifier: GPL-2.0-only
//! The documents, the wire calls, and the pictures that the tests of the runtime share.

use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_FEATURES_ADD, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
};
use oblikovati_viewport::ViewportCapture;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::sync::{Mutex, MutexGuard};

static GUI_CONTEXT_LOCK: Mutex<()> = Mutex::new(());

/// The name under which a document in memory keeps `path`; on Windows these files are on `C:`.
pub(in crate::runtime) fn kept_path(path: &str) -> String {
    if cfg!(windows) {
        format!("C:{}", path.replace('/', r"\"))
    } else {
        path.to_owned()
    }
}

pub(in crate::runtime) fn lock_gui_runtime() -> MutexGuard<'static, ()> {
    GUI_CONTEXT_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub(in crate::runtime) fn dummy_capture() -> Result<ViewportCapture, String> {
    Ok(ViewportCapture {
        view_id: 1,
        scene_generation: 1,
        camera_generation: 1,
        surface_generation: 1,
        overlay_generation: 1,
        extent: [4, 4],
        rgba: vec![200u8; 4 * 4 * 4],
    })
}

pub(in crate::runtime) fn call_wire<F: oblikovati_workspace::DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    method: &str,
    args: Value,
) -> Value {
    let mut cap = dummy_capture;
    let raw = rt
        .dispatch_wire(
            method,
            serde_json::to_string(&args).unwrap().as_bytes(),
            &mut cap,
        )
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_slice(&raw).unwrap()
}

pub(in crate::runtime) fn author_extruded_part(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    name: &str,
    distance: &str,
) {
    let _ = call_wire(
        rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": name}),
    );
    let sk = call_wire(rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let sid = sk["sketchIndex"].as_i64().unwrap();
    for [a, b] in [
        [[0.0, 0.0], [2.0, 0.0]],
        [[2.0, 0.0], [2.0, 1.0]],
        [[2.0, 1.0], [0.0, 1.0]],
        [[0.0, 1.0], [0.0, 0.0]],
    ] {
        call_wire(
            rt,
            METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": sid, "kind": "line", "points": [a, b]}),
        );
    }
    call_wire(
        rt,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sid, "distance": distance}}),
    );
}
