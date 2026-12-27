// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire and AccessKit assertion helpers for Advanced Surfacing BDD steps (#4401).

use super::shared::list_model_features;
use crate::{driver::WireCaller, world::BddWorld};
use oblikovati_api::{
    client::Client,
    json::EmptyObject,
    types::DisplayModeEnum,
    wire::{
        BodyInfo, BodyRangeBoxArgs, FreeformGetCageArgs, ListViewsArgs, MassPropertiesArgs,
        ModelHealthArgs,
    },
};

fn cli(world: &BddWorld) -> Client<&WireCaller> {
    world.client().expect("wire client")
}

/// Query live bodies from `body.list`.
pub(crate) fn live_bodies(world: &BddWorld) -> Vec<BodyInfo> {
    cli(world)
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default()
}

/// Assert `model.tree` contains a healthy feature whose name or kind matches `needle`.
pub(crate) fn assert_feature_healthy(world: &BddWorld, needle: &str) {
    let features = list_model_features(world);
    let low = needle.to_ascii_lowercase();
    let matched = features.iter().find(|f| {
        f.name.to_ascii_lowercase().contains(&low) || f.kind.to_ascii_lowercase().contains(&low)
    });
    let f = matched.unwrap_or_else(|| {
        panic!(
            "expected feature matching {needle:?} in model.tree, got {:?}",
            features
                .iter()
                .map(|f| (&f.name, &f.kind))
                .collect::<Vec<_>>()
        )
    });
    assert!(
        f.health.is_empty() || f.health.eq_ignore_ascii_case("ok"),
        "expected feature {:?} healthy, got health={:?}",
        f.name,
        f.health
    );
}

/// Assert `model.tree` has at least `min` features and all reported features are healthy.
pub(crate) fn assert_features_healthy_min(world: &BddWorld, min: usize) {
    let features = list_model_features(world);
    assert!(
        features.len() >= min,
        "expected >= {min} features in model.tree, got {}",
        features.len()
    );
    let sick: Vec<_> = features
        .iter()
        .filter(|f| !f.health.is_empty() && !f.health.eq_ignore_ascii_case("ok"))
        .map(|f| (&f.name, &f.health))
        .collect();
    assert!(
        sick.is_empty(),
        "expected all features healthy, got {sick:?}"
    );
}

/// Assert at least `min` live bodies exist and the first body has a finite non-degenerate range box.
pub(crate) fn assert_bodies_finite(world: &BddWorld, min: usize) {
    let bodies = live_bodies(world);
    assert!(
        bodies.len() >= min,
        "expected >= {min} bodies in body.list, got {}",
        bodies.len()
    );
    if let Some(first) = bodies.first() {
        assert_range_box_nonzero(world, first.index);
    }
}

/// Assert `body.range_box` for `body_index` is finite with at least one non-zero extent.
pub(crate) fn assert_range_box_nonzero(world: &BddWorld, body_index: i64) {
    let rb = cli(world)
        .body()
        .range_box(&BodyRangeBoxArgs {
            body_index,
            ..Default::default()
        })
        .expect("body.range_box");
    let min = rb.min.unwrap_or_default();
    let max = rb.max.unwrap_or_default();
    assert!(
        min.len() == 3 && max.len() == 3 && min.iter().chain(&max).all(|v| v.is_finite()),
        "expected finite 3D range_box on body {body_index}, got min={min:?} max={max:?}"
    );
    let nonzero = (0..3).any(|i| (max[i] - min[i]).abs() > 1e-6);
    assert!(
        nonzero,
        "expected non-degenerate range_box on body {body_index}, got min={min:?} max={max:?}"
    );
}

/// Assert at least one body in `body.list` has at least `min_faces` faces and `min_edges` edges.
pub(crate) fn assert_body_topology_min(world: &BddWorld, min_faces: i64, min_edges: i64) {
    let bodies = live_bodies(world);
    let ok = bodies
        .iter()
        .any(|b| b.faces >= min_faces && b.edges >= min_edges);
    assert!(
        ok,
        "expected a body with >= {min_faces} faces and >= {min_edges} edges, got {:?}",
        bodies
            .iter()
            .map(|b| (&b.name, b.faces, b.edges))
            .collect::<Vec<_>>()
    );
}

/// Assert at least `min` work surfaces exist in `work_surfaces.list`.
pub(crate) fn assert_work_surfaces_min(world: &BddWorld, min: usize) {
    let surfaces = cli(world)
        .work_surfaces()
        .list()
        .expect("work_surfaces.list")
        .surfaces
        .unwrap_or_default();
    assert!(
        surfaces.len() >= min,
        "expected >= {min} work surfaces, got {}",
        surfaces.len()
    );
}

/// Assert the latest freeform feature has a valid cage with at least `min_faces` faces.
pub(crate) fn assert_freeform_cage_min_faces(world: &BddWorld, min_faces: usize) {
    let features = list_model_features(world);
    let ff = features
        .iter()
        .rev()
        .find(|f| f.kind.eq_ignore_ascii_case("freeform"))
        .unwrap_or_else(|| panic!("expected a freeform feature in model.tree"));
    let cage = cli(world)
        .freeform()
        .get_cage(&FreeformGetCageArgs { id: ff.id })
        .expect("freeform.get_cage");
    let verts = cage.vertices.unwrap_or_default();
    let faces = cage.faces.unwrap_or_default();
    assert!(
        !verts.is_empty() && faces.len() >= min_faces,
        "expected freeform cage with >= {min_faces} faces, got {} verts and {} faces",
        verts.len(),
        faces.len()
    );
}

/// Assert `analysis.model_health` is ok with zero sick features and at least `min_bodies` finite bodies.
pub(crate) fn assert_surface_health_and_bodies(world: &BddWorld, min_bodies: usize) {
    let health = cli(world)
        .analysis()
        .model_health(&ModelHealthArgs::default())
        .expect("analysis.model_health");
    assert_eq!(health.overall, "ok", "expected ok model health: {health:?}");
    assert_eq!(health.sick_count, 0, "expected 0 sick features: {health:?}");
    assert_bodies_finite(world, min_bodies);
}

/// Assert `analysis.mass_properties` returns finite surface area and volume.
pub(crate) fn assert_mass_properties_finite(world: &BddWorld) {
    let props = cli(world)
        .analysis()
        .mass_properties(&MassPropertiesArgs::default())
        .expect("analysis.mass_properties");
    assert!(
        props.surface_area_mm2.is_finite() && props.volume_mm3.is_finite(),
        "expected finite mass properties, got area={} vol={}",
        props.surface_area_mm2,
        props.volume_mm3
    );
}

/// Assert `model.reference_keys` reports at least `min_bodies` body reference keys.
pub(crate) fn assert_reference_keys_min(world: &BddWorld, min_bodies: usize) {
    let keys = cli(world)
        .model()
        .reference_keys()
        .expect("model.reference_keys");
    let count = keys.bodies.unwrap_or_default().len();
    assert!(
        count >= min_bodies,
        "expected >= {min_bodies} body reference keys, got {count}"
    );
}

/// Assert `transactions.state` matches `can_undo` and/or `can_redo`.
pub(crate) fn assert_undo_state(world: &BddWorld, can_undo: Option<bool>, can_redo: Option<bool>) {
    let state = cli(world)
        .transactions()
        .state()
        .expect("transactions.state");
    if let Some(expected) = can_undo {
        assert_eq!(
            state.can_undo, expected,
            "expected can_undo={expected}, got {state:?}"
        );
    }
    if let Some(expected) = can_redo {
        assert_eq!(
            state.can_redo, expected,
            "expected can_redo={expected}, got {state:?}"
        );
    }
}

/// Assert `model.selection` has at least `min` selected items.
pub(crate) fn assert_selection_at_least(world: &BddWorld, min: i64) {
    let sel = cli(world).model().selection().expect("model.selection");
    assert!(
        sel.count >= min,
        "expected >= {min} selected items, got {}",
        sel.count
    );
}

/// Assert `model.selection` has exactly `expected` selected items.
pub(crate) fn assert_selection_exact(world: &BddWorld, expected: i64) {
    let sel = cli(world).model().selection().expect("model.selection");
    assert_eq!(
        sel.count, expected,
        "expected exactly {expected} selected items, got {}",
        sel.count
    );
}

/// Assert the camera eye, target, up, and fov are finite with a positive viewing distance.
pub(crate) fn assert_camera_pose_valid(world: &BddWorld) {
    let cam = cli(world).view().camera().expect("view.camera");
    let vals = [
        cam.eye.x,
        cam.eye.y,
        cam.eye.z,
        cam.target.x,
        cam.target.y,
        cam.target.z,
        cam.fov,
    ];
    assert!(
        vals.iter().all(|v| v.is_finite()) && cam.fov > 0.0,
        "expected finite camera pose with fov > 0, got {cam:?}"
    );
    let dx = cam.eye.x - cam.target.x;
    let dy = cam.eye.y - cam.target.y;
    let dz = cam.eye.z - cam.target.z;
    assert!(
        (dx * dx + dy * dy + dz * dz).sqrt() > 1e-6,
        "expected non-zero camera viewing distance, got {cam:?}"
    );
}

/// Assert the live viewport display mode equals `expected` (when `Some`) and is non-zero.
pub(crate) fn assert_viewport_display_mode(world: &BddWorld, expected: Option<DisplayModeEnum>) {
    let view = cli(world).view().display_mode().expect("view.display_mode");
    if let Some(mode) = expected {
        assert_eq!(
            view.mode, mode,
            "expected display mode {mode:?}, got {view:?}"
        );
    } else {
        assert_ne!(
            view.mode.0, 0,
            "expected non-zero display mode, got {view:?}"
        );
    }
}

/// Assert `view.clipping_planes` is queryable and has at least `min` configured planes.
pub(crate) fn assert_clipping_planes_min(world: &BddWorld, min: usize) {
    let planes = cli(world)
        .view()
        .clipping_planes()
        .expect("view.clipping_planes")
        .planes
        .unwrap_or_default();
    assert!(
        planes.len() >= min,
        "expected >= {min} clipping planes, got {}",
        planes.len()
    );
}

/// Assert `views.list` returns at least `min` views.
pub(crate) fn assert_views_min(world: &BddWorld, min: usize) {
    let views = cli(world)
        .views()
        .list(&ListViewsArgs::default())
        .expect("views.list")
        .views
        .unwrap_or_default();
    assert!(
        views.len() >= min,
        "expected >= {min} views, got {}",
        views.len()
    );
}

/// Assert `lighting.lights` returns at least `min` lights and active lighting style is non-empty.
pub(crate) fn assert_lighting_min(world: &BddWorld, min: usize) {
    let client = cli(world);
    let lights = client
        .lighting()
        .lights()
        .expect("lighting.lights")
        .lights
        .unwrap_or_default();
    assert!(
        lights.len() >= min,
        "expected >= {min} lights, got {}",
        lights.len()
    );
    let style = client.lighting().style().expect("lighting.style");
    assert!(
        !style.name.is_empty(),
        "expected non-empty active lighting style"
    );
}

/// Assert `environment.get` returns a non-empty preset (and matches `expected` when `Some`).
pub(crate) fn assert_environment_active(world: &BddWorld, expected: Option<&str>) {
    let env = cli(world).environment().get().expect("environment.get");
    assert!(
        !env.preset.is_empty(),
        "expected non-empty environment preset"
    );
    if let Some(name) = expected {
        assert!(
            env.preset
                .to_ascii_lowercase()
                .contains(&name.to_ascii_lowercase()),
            "expected environment preset matching {name:?}, got {:?}",
            env.preset
        );
    }
}

/// Assert `appearances.list` has at least `min` entries (and contains `needle` when `Some`).
pub(crate) fn assert_appearances_state(world: &BddWorld, min: usize, needle: Option<&str>) {
    let items = cli(world)
        .appearances()
        .list()
        .expect("appearances.list")
        .appearances
        .unwrap_or_default();
    assert!(
        items.len() >= min,
        "expected >= {min} appearances, got {}",
        items.len()
    );
    if let Some(name) = needle {
        let low = name.to_ascii_lowercase();
        assert!(
            items
                .iter()
                .any(|a| a.display_name.to_ascii_lowercase().contains(&low)
                    || a.id.to_ascii_lowercase().contains(&low)),
            "expected appearance matching {name:?} in {} entries",
            items.len()
        );
    }
}

/// Assert `collections.list` has at least `min` layers/collections (and contains `needle` when `Some`).
pub(crate) fn assert_collections_state(world: &BddWorld, min: usize, needle: Option<&str>) {
    let items = cli(world)
        .collections()
        .list(&EmptyObject::default())
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    assert!(
        items.len() >= min,
        "expected >= {min} collections/layers, got {}",
        items.len()
    );
    if let Some(name) = needle {
        let low = name.to_ascii_lowercase();
        assert!(
            items
                .iter()
                .any(|c| c.name.to_ascii_lowercase().contains(&low)),
            "expected collection matching {name:?}, got {:?}",
            items.iter().map(|c| &c.name).collect::<Vec<_>>()
        );
    }
}

/// Assert `documents.list` reports at least `min` open documents with an active document.
pub(crate) fn assert_open_documents_min(world: &BddWorld, min: usize) {
    let docs = cli(world)
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.len() >= min && docs.iter().any(|d| d.active),
        "expected >= {min} open documents with an active one, got {}",
        docs.len()
    );
}

/// Assert `options.groups` returns at least `min` preference option groups.
pub(crate) fn assert_option_groups_min(world: &BddWorld, min: usize) {
    let groups = cli(world)
        .options()
        .groups()
        .expect("options.groups")
        .groups
        .unwrap_or_default();
    assert!(
        groups.len() >= min,
        "expected >= {min} option groups, got {}",
        groups.len()
    );
}

/// Assert `work_planes.list` returns at least `min` work planes.
pub(crate) fn assert_work_planes_min(world: &BddWorld, min: usize) {
    let planes = cli(world)
        .work_planes()
        .list()
        .expect("work_planes.list")
        .planes
        .unwrap_or_default();
    assert!(
        planes.len() >= min,
        "expected >= {min} work planes, got {}",
        planes.len()
    );
}

/// Assert `work_points.list` returns at least `min` work points.
pub(crate) fn assert_work_points_min(world: &BddWorld, min: usize) {
    let pts = cli(world)
        .work_points()
        .list()
        .expect("work_points.list")
        .points
        .unwrap_or_default();
    assert!(
        pts.len() >= min,
        "expected >= {min} work points, got {}",
        pts.len()
    );
}

/// Assert an interactive surfacing command/tool is active or a panel/status reflects it.
pub(crate) fn assert_interaction_or_status_active(world: &BddWorld) {
    let client = cli(world);
    let state = client.interaction().state().expect("interaction.state");
    let status = client.status().text().expect("status.text").text;
    let active = !state.active_command.is_empty()
        || !state.active_tool.is_empty()
        || !status.trim().is_empty();
    assert!(
        active,
        "expected active command/tool or status, got state={state:?} status={status:?}"
    );
}

pub(crate) use super::domain_checks::{
    assert_active_tool_running, assert_mass_properties_approx, assert_multiple_documents_open,
    assert_no_bodies,
};
