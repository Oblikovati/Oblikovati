// SPDX-License-Identifier: GPL-2.0-only
//! Real black-box wire RPC and native OS input action helpers for
//! Advanced Surfacing Cucumber steps (#4304), delegating shared primitives to `shared.rs`.

pub(crate) use super::blackbox_assert::*;

use crate::{steps::advanced_surfacing::shared, world::BddWorld};
use oblikovati_api::{
    types::{DisplayModeEnum, LightDefinitionTypeEnum, ViewOrientationTypeEnum},
    wire::{
        AddLightArgs, CreateAppearanceArgs, DiagnosticShadingArgs, FeatureInfo, FreeformCageFace,
        FreeformGetCageArgs, SetDisplayModeArgs, SetEnvironmentArgs, SetNormalDebugArgs,
        SetOrientationArgs, SymmetrySetArgs, UpdateDocumentArgs, featureargs,
    },
};
use serde_json::json;

pub(crate) use crate::steps::advanced_surfacing::shared::ensure_part_doc;

/// Ensure a live NURBS freeform plane surface patch named `name` exists (idempotent when `name`
/// already exists in `model.tree`).
pub(crate) fn ensure_surface_patch(world: &mut BddWorld, name: &str) {
    ensure_named_feature(
        world,
        featureargs::KIND_FREEFORM_PLANE,
        json!({ "sizeX": "12 cm", "sizeY": "12 cm" }),
        name,
    );
}

/// Ensure a live SubD/freeform box body named `name` exists (idempotent when `name` already exists
/// in `model.tree`).
pub(crate) fn ensure_subd_body(world: &mut BddWorld, name: &str) {
    ensure_named_feature(
        world,
        featureargs::KIND_FREEFORM_BOX,
        json!({ "sizeX": "10 cm", "sizeY": "8 cm", "sizeZ": "6 cm" }),
        name,
    );
}

/// Ensure a live CV curve named `name` exists (idempotent when `name` already exists in
/// `model.tree`).
pub(crate) fn ensure_cv_curve(world: &mut BddWorld, name: &str) {
    ensure_named_feature(
        world,
        featureargs::KIND_CV_CURVE,
        json!({
            "points": [[0.0, 0.0, 0.0], [5.0, 3.0, 0.0], [10.0, 0.0, 0.0]]
        }),
        name,
    );
}

fn expected_tree_kind(add_kind: &str) -> &'static str {
    match add_kind {
        featureargs::KIND_FREEFORM_PLANE
        | featureargs::KIND_FREEFORM_BOX
        | featureargs::KIND_FREEFORM_QUAD_BALL => "freeform",
        featureargs::KIND_CV_CURVE => "surfacing",
        _ => unreachable!("unsupported add_kind {add_kind:?}"),
    }
}

pub(super) fn validate_existing_feature_kind(
    name: &str,
    add_kind: &str,
    tree_kind: &str,
    resolved_add_kind: Option<&str>,
) -> Result<(), String> {
    if resolved_add_kind.is_some_and(|r| r != add_kind) {
        return Err(format!(
            "feature {name:?} has kind {resolved_add_kind:?}, expected {add_kind:?}"
        ));
    }
    if tree_kind == add_kind {
        return Ok(());
    }
    let expected = expected_tree_kind(add_kind);
    if tree_kind == "freeform" && resolved_add_kind != Some(add_kind) {
        return Err(format!(
            "feature {name:?} has ambiguous {tree_kind:?} kind (resolved {resolved_add_kind:?}), expected {add_kind:?}"
        ));
    }
    if tree_kind == expected {
        return Ok(());
    }
    Err(format!(
        "feature {name:?} exists with kind {tree_kind:?}, expected {add_kind:?} ({expected:?})"
    ))
}

fn cage_topology(faces: &[FreeformCageFace]) -> (bool, i64) {
    let mut edges = std::collections::BTreeMap::<(i64, i64), usize>::new();
    let mut used = std::collections::BTreeSet::<i64>::new();
    for verts in faces.iter().filter_map(|f| f.vertices.as_deref()) {
        for (i, &a) in verts.iter().enumerate() {
            used.insert(a);
            let b = verts[(i + 1) % verts.len()];
            *edges.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    let open = edges.values().any(|&c| c == 1);
    let chi = used.len() as i64 - edges.len() as i64 + faces.len() as i64;
    (open, chi)
}

fn face_unit_normal(verts: &[[f64; 3]], face: &FreeformCageFace) -> Option<[f64; 3]> {
    let ids = face.vertices.as_deref().filter(|v| v.len() >= 3)?;
    let p0 = *verts.get(usize::try_from(ids[0]).ok()?)?;
    let p1 = *verts.get(usize::try_from(ids[1]).ok()?)?;
    let p2 = *verts.get(usize::try_from(ids[2]).ok()?)?;
    let u = [p1[0] - p0[0], p1[1] - p0[1], p1[2] - p0[2]];
    let v = [p2[0] - p0[0], p2[1] - p0[1], p2[2] - p0[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    (len > 1e-12).then_some([n[0] / len, n[1] / len, n[2] / len])
}

fn is_parallel_to_any(axes: &[[f64; 3]], n: [f64; 3]) -> bool {
    axes.iter()
        .any(|a| (a[0] * n[0] + a[1] * n[1] + a[2] * n[2]).abs() > 0.9999)
}

fn box_axes(verts: &[[f64; 3]], faces: &[FreeformCageFace]) -> Option<[[f64; 3]; 3]> {
    let mut axes: Vec<[f64; 3]> = Vec::new();
    for face in faces {
        let n = face_unit_normal(verts, face)?;
        if !is_parallel_to_any(&axes, n) {
            axes.push(n);
        }
    }
    let [a, b, c] = axes.try_into().ok()?;
    let ortho = |u: [f64; 3], v: [f64; 3]| (u[0] * v[0] + u[1] * v[1] + u[2] * v[2]).abs() <= 1e-4;
    (ortho(a, b) && ortho(a, c) && ortho(b, c)).then_some([a, b, c])
}

fn axis_bounds(verts: &[[f64; 3]], a: [f64; 3]) -> (f64, f64) {
    verts
        .iter()
        .fold((f64::INFINITY, f64::NEG_INFINITY), |b, v| {
            let p = v[0] * a[0] + v[1] * a[1] + v[2] * a[2];
            (b.0.min(p), b.1.max(p))
        })
}

fn vertex_on_box_face(v: [f64; 3], axes: [[f64; 3]; 3], bounds: [(f64, f64); 3]) -> bool {
    axes.iter().zip(bounds).any(|(a, (lo, hi))| {
        let p = v[0] * a[0] + v[1] * a[1] + v[2] * a[2];
        (p - lo).abs() <= 1e-5 || (p - hi).abs() <= 1e-5
    })
}

fn is_box_cage(verts: &[[f64; 3]], faces: &[FreeformCageFace]) -> bool {
    let Some(axes) = box_axes(verts, faces) else {
        return false;
    };
    let bounds = axes.map(|a| axis_bounds(verts, a));
    bounds.iter().all(|(lo, hi)| hi - lo > 1e-6)
        && verts.iter().all(|&v| vertex_on_box_face(v, axes, bounds))
}

fn is_spherical_cage(verts: &[[f64; 3]]) -> bool {
    let n = verts.len() as f64;
    if n < 8.0 {
        return false;
    }
    let sum = verts
        .iter()
        .fold([0.0; 3], |a, v| [a[0] + v[0], a[1] + v[1], a[2] + v[2]]);
    let c = [sum[0] / n, sum[1] / n, sum[2] / n];
    let (mut min_r2, mut max_r2) = (f64::INFINITY, 0.0_f64);
    for v in verts {
        let r2 = (v[0] - c[0]).powi(2) + (v[1] - c[1]).powi(2) + (v[2] - c[2]).powi(2);
        min_r2 = min_r2.min(r2);
        max_r2 = max_r2.max(r2);
    }
    max_r2 > 1e-12 && (min_r2 / max_r2) > 0.95
}

pub(super) fn classify_cage_kind(
    verts: &[[f64; 3]],
    faces: &[FreeformCageFace],
) -> Option<&'static str> {
    if faces.is_empty() || verts.is_empty() {
        return None;
    }
    match cage_topology(faces) {
        (true, 1) => Some(featureargs::KIND_FREEFORM_PLANE),
        (true, 0) => Some("freeformCylinder"),
        (false, 2) if faces.len() >= 24 && is_spherical_cage(verts) => {
            Some(featureargs::KIND_FREEFORM_QUAD_BALL)
        }
        (false, 2) if faces.len() >= 6 && is_box_cage(verts, faces) => {
            Some(featureargs::KIND_FREEFORM_BOX)
        }
        _ => None,
    }
}

fn classify_live_freeform_kind(world: &BddWorld, id: u64) -> Option<&'static str> {
    let cage = world
        .client()
        .ok()?
        .freeform()
        .get_cage(&FreeformGetCageArgs { id })
        .ok()?;
    classify_cage_kind(cage.vertices.as_deref()?, cage.faces.as_deref()?)
}

pub(super) fn resolve_existing_kind(world: &BddWorld, existing: &FeatureInfo) -> Option<String> {
    if let Some(kind) = world.part.named_feature_kinds.get(&existing.name) {
        return Some(kind.clone());
    }
    if existing.kind == "freeform" {
        return classify_live_freeform_kind(world, existing.id).map(str::to_owned);
    }
    None
}

fn ensure_named_feature(world: &mut BddWorld, kind: &str, payload: serde_json::Value, name: &str) {
    ensure_part_doc(world);
    let trimmed = name.trim();
    if trimmed.is_empty() {
        shared::add_named_feature(world, kind, payload, name);
        return;
    }
    let features = shared::list_model_features(world);
    world
        .part
        .named_feature_kinds
        .retain(|k, _| features.iter().any(|f| f.name == *k));
    if let Some(existing) = features.iter().find(|f| f.name == trimmed) {
        let resolved = resolve_existing_kind(world, existing);
        validate_existing_feature_kind(trimmed, kind, &existing.kind, resolved.as_deref())
            .unwrap_or_else(|msg| panic!("{msg}"));
        return;
    }
    shared::add_named_feature(world, kind, payload, name);
}

/// Set live diagnostic shading mode (`zebra`, `gaussianCurvature`, `draftAngle`, `off`, etc.).
pub(crate) fn set_diagnostic_shading(world: &mut BddWorld, mode: &str) {
    ensure_part_doc(world);
    let reply = world
        .client()
        .expect("wire client")
        .inspect()
        .set_diagnostic_shading(&DiagnosticShadingArgs {
            mode: mode.to_owned(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("inspect.setDiagnosticShading({mode}) failed: {e}"));
    assert_eq!(reply.mode, mode);
}

/// Click a live accessible UI widget via native OS input.
pub(crate) fn click_ui(world: &mut BddWorld, label: &str) {
    ensure_part_doc(world);
    shared::click_ui_widget(world, label);
}

/// Double-click a live accessible UI widget via native OS input.
pub(crate) fn double_click_ui(world: &mut BddWorld, label: &str) {
    ensure_part_doc(world);
    world
        .double_click_widget(label)
        .unwrap_or_else(|e| panic!("double_click_widget({label:?}) failed: {e}"));
}

/// Tap a named key via native OS input.
pub(crate) fn tap_named_key(world: &mut BddWorld, key: &str) {
    ensure_part_doc(world);
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key:?}) failed: {e}"));
}

/// Type printable text via cross-platform native OS input.
pub(crate) fn type_ui_text(world: &mut BddWorld, text: &str) {
    ensure_part_doc(world);
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
}

/// Toggle live symmetry state via `symmetry.set`.
pub(crate) fn set_live_symmetry(world: &mut BddWorld, enabled: bool) {
    ensure_part_doc(world);
    let state = world
        .client()
        .expect("wire client")
        .symmetry()
        .set(&SymmetrySetArgs {
            enabled,
            ..Default::default()
        })
        .expect("symmetry.set");
    assert_eq!(state.enabled, enabled);
}

/// Set live viewport display mode via `view.setDisplayMode`.
pub(crate) fn set_viewport_display_mode(world: &mut BddWorld, mode: DisplayModeEnum) {
    ensure_part_doc(world);
    let reply = world
        .client()
        .expect("wire client")
        .view()
        .set_display_mode(&SetDisplayModeArgs { mode })
        .expect("view.setDisplayMode");
    assert_eq!(reply.mode, mode);
}

/// Set live viewport camera orientation via `view.setOrientation`.
pub(crate) fn set_viewport_orientation(world: &mut BddWorld, orientation: ViewOrientationTypeEnum) {
    ensure_part_doc(world);
    let cam = world
        .client()
        .expect("wire client")
        .view()
        .set_orientation(&SetOrientationArgs {
            orientation,
            fit: true,
            ..Default::default()
        })
        .expect("view.setOrientation");
    assert!(cam.fov > 0.0 && cam.fov.is_finite());
}

/// Toggle viewport normal debug overlay via `view.setNormalDebug`.
pub(crate) fn set_normal_debug(world: &mut BddWorld, on: bool) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .view()
        .set_normal_debug(&SetNormalDebugArgs { on })
        .expect("view.setNormalDebug");
}

/// Add a live studio light via `lighting.addLight`.
pub(crate) fn add_studio_light(world: &mut BddWorld, kind: LightDefinitionTypeEnum) {
    ensure_part_doc(world);
    let info = world
        .client()
        .expect("wire client")
        .lighting()
        .add_light(&AddLightArgs {
            definition_type: kind,
        })
        .expect("lighting.addLight");
    assert!(info.index >= 0);
}

/// Configure live studio environment preset via `environment.set`.
pub(crate) fn set_studio_environment(world: &mut BddWorld, preset: &str) {
    ensure_part_doc(world);
    let env = world
        .client()
        .expect("wire client")
        .environment()
        .set(&SetEnvironmentArgs {
            preset: preset.to_owned(),
            rotation: 0.0,
            intensity: 1.0,
            show_image: true,
        })
        .expect("environment.set");
    assert!(!env.preset.is_empty());
}

/// Create a live appearance/shader via `appearances.create`.
pub(crate) fn create_studio_appearance(world: &mut BddWorld, name: &str) {
    ensure_part_doc(world);
    let info = world
        .client()
        .expect("wire client")
        .appearances()
        .create(&CreateAppearanceArgs {
            base_id: "default".into(),
            name: name.to_owned(),
        })
        .expect("appearances.create");
    assert_eq!(info.display_name, name);
}

/// Ensure the active Part document has at least one undoable transaction on its undo stack.
pub(crate) fn ensure_undoable_surface_edit(world: &mut BddWorld) {
    ensure_part_doc(world);
    let state = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    if state.can_undo {
        return;
    }
    let _ = shared::add_feature(
        world,
        featureargs::KIND_FREEFORM_PLANE,
        json!({ "sizeX": "12 cm", "sizeY": "12 cm" }),
    );
}

/// Ensure the active Part document has at least one undone transaction on its redo stack.
pub(crate) fn ensure_redoable_surface_edit(world: &mut BddWorld) {
    ensure_part_doc(world);
    let state = world
        .client()
        .expect("wire client")
        .transactions()
        .state()
        .expect("transactions.state");
    if state.can_redo {
        return;
    }
    ensure_undoable_surface_edit(world);
    undo_live_transaction(world);
}

/// Undo the last live transaction via `transactions.undo`.
pub(crate) fn undo_live_transaction(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
}

/// Redo the last live transaction via `transactions.redo`.
pub(crate) fn redo_live_transaction(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo");
}

/// Rebuild the active document via `documents.rebuild`.
pub(crate) fn rebuild_live_document(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .rebuild(&UpdateDocumentArgs::default())
        .expect("documents.rebuild");
}

/// Clear the active selection via `model.clearSelection`.
pub(crate) fn clear_live_selection(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .model()
        .clear_selection()
        .expect("model.clearSelection");
}
