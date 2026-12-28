// SPDX-License-Identifier: GPL-2.0-only
//! Domain-specific black-box wire and AccessKit verification helpers for `steps/shell/` (#4429).

use crate::{a11y::collect_accessible_text, world::BddWorld};
use oblikovati_api::{json::EmptyObject, types::ProjectionTypeEnum, wire::DocumentInfo};

/// Assert the ribbon tab `tab_name` is selected in the live AccessKit tree.
pub(crate) fn ribbon_tab_selected(world: &BddWorld, tab_name: &str) {
    crate::steps::shell::live_controls::eventually("ribbon tab selected", || {
        let tab = crate::steps::shell::live_controls::control(world, "tab", tab_name)?;
        if tab.checked {
            Ok(())
        } else {
            Err(format!(
                "ribbon tab {tab_name:?}: expected selected/checked, got {tab:?}"
            ))
        }
    });
}

/// Assert the live wire ribbon exposes every panel name in `panels`.
pub(crate) fn ribbon_has_panels(world: &BddWorld, panels: &[&str]) {
    let tabs = world
        .client()
        .expect("wire client")
        .ribbon()
        .list()
        .expect("ribbon.list")
        .tabs
        .unwrap_or_default();
    let names: Vec<String> = tabs
        .into_iter()
        .flat_map(|t| t.panels.unwrap_or_default())
        .map(|p| p.name.to_ascii_lowercase())
        .collect();
    for panel in panels {
        assert!(
            names
                .iter()
                .any(|n| n.contains(&panel.to_ascii_lowercase())),
            "expected ribbon panel {panel:?} in {names:?}"
        );
    }
}

/// Assert the wire selection count equals `expected`.
pub(crate) fn selection_count(world: &BddWorld, expected: i64) {
    crate::steps::shell::live_controls::eventually("model.selection count", || {
        let sel = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .model()
            .selection()
            .map_err(|e| format!("model.selection: {e:?}"))?;
        if sel.count == expected {
            Ok(())
        } else {
            Err(format!(
                "model.selection: expected {expected} selected item(s), got {sel:?}"
            ))
        }
    });
}

/// Assert at least `min` items are selected in the live model.
pub(crate) fn selection_at_least(world: &BddWorld, min: i64) {
    crate::steps::shell::live_controls::eventually("model.selection at least", || {
        let sel = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .model()
            .selection()
            .map_err(|e| format!("model.selection: {e:?}"))?;
        if sel.count >= min {
            Ok(())
        } else {
            Err(format!(
                "model.selection: expected >= {min} selected item(s), got {sel:?}"
            ))
        }
    });
}

/// Assert the active document's model tree root name contains `needle`.
pub(crate) fn model_tree_root_contains(world: &BddWorld, needle: &str) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(
        tree.document
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "model.tree: expected root to contain {needle:?}, got {:?}",
        tree.document
    );
}

/// Assert the model tree has at least `sketches` sketches and `bodies` bodies.
pub(crate) fn model_tree_counts(world: &BddWorld, min_sketches: i64, min_bodies: i64) {
    let tree = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree");
    assert!(
        tree.sketches >= min_sketches && tree.bodies >= min_bodies,
        "model.tree: expected >= {min_sketches} sketches and >= {min_bodies} bodies, got {tree:?}"
    );
}

/// Assert the active wire interaction has no active command or tool running.
pub(crate) fn interaction_idle(world: &BddWorld) {
    let state = world
        .client()
        .expect("wire client")
        .interaction()
        .state()
        .expect("interaction.state");
    assert!(
        state.active_command.is_empty() && state.active_tool.is_empty(),
        "interaction.state: expected idle, got {state:?}"
    );
}

/// Assert the active document exists and return its `DocumentInfo`.
pub(crate) fn active_doc(world: &BddWorld) -> DocumentInfo {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    docs.into_iter()
        .find(|d| d.active)
        .expect("expected an active document in documents.list")
}

/// Assert the active document's dirty flag equals `expected`.
pub(crate) fn active_doc_dirty(world: &BddWorld, expected: bool) {
    let doc = active_doc(world);
    assert_eq!(
        doc.dirty, expected,
        "active document {:?}: expected dirty={expected}, got {}",
        doc.name, doc.dirty
    );
}

/// Assert the live viewport has `expected` active section clipping plane(s).
pub(crate) fn clipping_plane_count(world: &BddWorld, expected: usize) {
    crate::steps::shell::live_controls::eventually("view.clippingPlanes", || {
        let planes = world
            .client()
            .map_err(|e| format!("wire client: {e}"))?
            .view()
            .clipping_planes()
            .map_err(|e| format!("view.clippingPlanes: {e}"))?
            .planes
            .unwrap_or_default();
        (planes.len() == expected).then_some(()).ok_or_else(|| {
            format!(
                "expected {expected} plane(s), got {} ({planes:?})",
                planes.len()
            )
        })
    });
}

/// Assert the live camera projection matches `expected`.
pub(crate) fn camera_projection(world: &BddWorld, expected: ProjectionTypeEnum) {
    crate::steps::shell::live_controls::eventually("view.getCamera projection", || {
        let cam = world
            .client()
            .map_err(|e| format!("wire client: {e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        if cam.projection == expected {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected projection {expected:?}, got {:?}",
                cam.projection
            ))
        }
    });
}

/// Assert the live camera eye-to-target distance is finite and positive.
pub(crate) fn camera_distance_valid(world: &BddWorld) -> f64 {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let dx = cam.eye.x - cam.target.x;
    let dy = cam.eye.y - cam.target.y;
    let dz = cam.eye.z - cam.target.z;
    let dist = (dx * dx + dy * dy + dz * dz).sqrt();
    assert!(
        dist.is_finite() && dist > 1e-6,
        "view.getCamera: expected finite positive distance, got {dist} ({cam:?})"
    );
    dist
}

/// Assert the active model state name contains `needle`.
pub(crate) fn active_model_state_contains(world: &BddWorld, needle: &str) {
    let states = world
        .client()
        .expect("wire client")
        .model_states()
        .list(&EmptyObject::default())
        .expect("modelStates.list")
        .model_states
        .unwrap_or_default();
    let active = states
        .iter()
        .find(|s| s.active)
        .expect("expected an active model state");
    assert!(
        active
            .name
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "modelStates.list: expected active state containing {needle:?}, got {active:?}"
    );
}

/// Assert a model state matching `needle` is present or absent.
pub(crate) fn model_state_present(world: &BddWorld, needle: &str, present: bool) {
    let states = world
        .client()
        .expect("wire client")
        .model_states()
        .list(&EmptyObject::default())
        .expect("modelStates.list")
        .model_states
        .unwrap_or_default();
    let found = states.iter().any(|s| {
        s.name
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase())
    });
    assert_eq!(
        found, present,
        "modelStates.list: expected {needle:?} present={present}, got {states:?}"
    );
}

/// Assert the accessible UI tree omits `needle` (case-insensitive).
pub(crate) fn accessible_omits(world: &BddWorld, needle: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let text = collect_accessible_text(&nodes).to_ascii_lowercase();
    assert!(
        !text.contains(&needle.to_ascii_lowercase()),
        "accessible UI: expected {needle:?} to be absent"
    );
}

/// Record the current live camera pose in `cameras_before_navigation` for delta checks.
pub(crate) fn record_camera_before(world: &mut BddWorld) {
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    world.shell.cameras_before_navigation.push(cam);
}

fn camera_distance(cam: &oblikovati_api::wire::CameraView) -> f64 {
    let dx = cam.eye.x - cam.target.x;
    let dy = cam.eye.y - cam.target.y;
    let dz = cam.eye.z - cam.target.z;
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn camera_unit_dir(cam: &oblikovati_api::wire::CameraView) -> [f64; 3] {
    let dist = camera_distance(cam);
    assert!(
        dist.is_finite() && dist > 1e-6,
        "view.getCamera: expected finite positive distance, got {dist}"
    );
    [
        (cam.eye.x - cam.target.x) / dist,
        (cam.eye.y - cam.target.y) / dist,
        (cam.eye.z - cam.target.z) / dist,
    ]
}

/// Assert the camera eye-to-target distance decreased relative to the recorded pre-input camera.
pub(crate) fn camera_zoomed_in(world: &BddWorld) {
    let before = world
        .shell
        .cameras_before_navigation
        .last()
        .expect("camera before zoom must be recorded")
        .clone();
    let before_dist = camera_distance(&before);
    crate::steps::shell::live_controls::eventually("view.getCamera zoom-in", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        let now_dist = camera_distance(&now);
        if now_dist.is_finite() && now_dist < before_dist - 1e-6 {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected zoom-in distance < {before_dist}, got {now_dist}"
            ))
        }
    });
}

/// Assert the camera viewing direction changed relative to the recorded pre-input camera.
pub(crate) fn camera_orientation_changed(world: &BddWorld) {
    let before = world
        .shell
        .cameras_before_navigation
        .last()
        .expect("camera before rotation must be recorded")
        .clone();
    let a = camera_unit_dir(&before);
    crate::steps::shell::live_controls::eventually("view.getCamera orientation change", || {
        let now = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .view()
            .camera()
            .map_err(|e| format!("view.getCamera: {e:?}"))?;
        let b = camera_unit_dir(&now);
        let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        if dot < 1.0 - 1e-4 {
            Ok(())
        } else {
            Err(format!(
                "view.getCamera: expected camera orientation to change, before={a:?} now={b:?}"
            ))
        }
    });
}

/// Assert the camera viewing direction returned to the recorded pre-input camera.
pub(crate) fn camera_orientation_restored(world: &BddWorld) {
    let before = world
        .shell
        .cameras_before_navigation
        .last()
        .expect("camera before rotation must be recorded");
    let now = world
        .client()
        .expect("wire client")
        .view()
        .camera()
        .expect("view.getCamera");
    let a = camera_unit_dir(before);
    let b = camera_unit_dir(&now);
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    assert!(
        dot > 1.0 - 1e-3,
        "view.getCamera: expected camera orientation restored, before={a:?} now={b:?}"
    );
}

/// Assert a field or control matching `label` is visible and has a non-empty value.
pub(crate) fn field_non_empty(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let needle = label.to_ascii_lowercase();
    let found = nodes
        .iter()
        .find(|n| n.name.to_ascii_lowercase().contains(&needle) && !n.value.trim().is_empty());
    assert!(
        found.is_some(),
        "field {label:?}: expected a visible control with non-empty value"
    );
}

/// Assert a visible widget matching `label` has bounding-box height within `[min_px, max_px]`.
pub(crate) fn widget_height_in_range(world: &BddWorld, label: &str, min_px: f64, max_px: f64) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let needle = label.to_ascii_lowercase();
    let node = nodes
        .iter()
        .find(|n| n.name.to_ascii_lowercase().contains(&needle))
        .unwrap_or_else(|| panic!("widget {label:?}: expected in AccessKit tree"));
    let [_, _, _, height] = node
        .bounds
        .unwrap_or_else(|| panic!("widget {label:?}: expected bounding box in AccessKit tree"));
    let h = f64::from(height);
    assert!(
        (min_px..=max_px).contains(&h),
        "widget {label:?}: expected height in {min_px}..={max_px}px, got {h}px"
    );
}

/// Assert the active document's name contains `needle` (case-insensitive).
pub(crate) fn active_doc_name_contains(world: &BddWorld, needle: &str) {
    let doc = active_doc(world);
    assert!(
        doc.name
            .to_ascii_lowercase()
            .contains(&needle.to_ascii_lowercase()),
        "active document: expected name containing {needle:?}, got {:?}",
        doc.name
    );
}

/// Assert `documents.list` has at least one open document of wire type `doc_type`.
pub(crate) fn open_document_exists(world: &BddWorld, doc_type: &str) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.iter().any(|d| d.type_ == doc_type),
        "documents.list: expected an open {doc_type:?} document, got {docs:?}"
    );
}

/// Assert `documents.list` has at least `min` open documents.
pub(crate) fn open_document_count_at_least(world: &BddWorld, min: usize) {
    let docs = world
        .client()
        .expect("wire client")
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.len() >= min,
        "documents.list: expected >= {min} open document(s), got {}",
        docs.len()
    );
}
