// SPDX-License-Identifier: GPL-2.0-only
//! Real black-box wire RPC and native OS input action helpers for
//! Advanced Surfacing Cucumber steps (#4304), delegating shared primitives to `shared.rs`.

pub(crate) use super::blackbox_assert::*;

use crate::{steps::advanced_surfacing::shared, world::BddWorld};
use oblikovati_api::{
    types::{DisplayModeEnum, LightDefinitionTypeEnum, ViewOrientationTypeEnum},
    wire::{
        AddLightArgs, CreateAppearanceArgs, DiagnosticShadingArgs, SetDisplayModeArgs,
        SetEnvironmentArgs, SetNormalDebugArgs, SetOrientationArgs, SymmetrySetArgs,
        UpdateDocumentArgs, featureargs,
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
        featureargs::KIND_FREEFORM_PLANE | featureargs::KIND_FREEFORM_BOX => "freeform",
        featureargs::KIND_CV_CURVE => "surfacing",
        _ => unreachable!("unsupported add_kind {add_kind:?}"),
    }
}

pub(super) fn validate_existing_feature_kind(
    name: &str,
    add_kind: &str,
    tree_kind: &str,
    recorded_add_kind: Option<&str>,
) -> Result<(), String> {
    if let Some(recorded) = recorded_add_kind
        && recorded != add_kind
    {
        return Err(format!(
            "feature {name:?} was authored as {recorded:?}, expected {add_kind:?}"
        ));
    }
    let expected = expected_tree_kind(add_kind);
    if tree_kind == add_kind || tree_kind == expected {
        return Ok(());
    }
    Err(format!(
        "feature {name:?} already exists with kind {tree_kind:?}, expected {add_kind:?} ({expected:?})"
    ))
}

fn ensure_named_feature(world: &mut BddWorld, kind: &str, payload: serde_json::Value, name: &str) {
    ensure_part_doc(world);
    let trimmed = name.trim();
    if !trimmed.is_empty()
        && let Some(existing) = shared::list_model_features(world)
            .into_iter()
            .find(|f| f.name == trimmed)
    {
        let recorded = world
            .part
            .named_feature_kinds
            .get(trimmed)
            .map(String::as_str);
        if let Err(msg) = validate_existing_feature_kind(trimmed, kind, &existing.kind, recorded) {
            panic!("{msg}");
        }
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
