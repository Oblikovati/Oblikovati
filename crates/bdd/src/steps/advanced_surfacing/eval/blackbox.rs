// SPDX-License-Identifier: GPL-2.0-only
//! Real black-box wire RPC and native OS input action helpers for
//! Advanced Surfacing Cucumber steps (#4304).

pub(crate) use super::blackbox_assert::*;

use crate::world::BddWorld;
use oblikovati_api::{
    json::JsonValue,
    types::{DisplayModeEnum, LightDefinitionTypeEnum, ViewOrientationTypeEnum},
    wire::{
        AddFeatureArgs, AddLightArgs, CreateAppearanceArgs, CreateDocumentArgs,
        DiagnosticShadingArgs, SetDisplayModeArgs, SetEnvironmentArgs, SetNormalDebugArgs,
        SetOrientationArgs, SymmetrySetArgs, UpdateDocumentArgs, featureargs,
    },
};
use serde_json::{Value, json};

/// Ensure a live `oblikovati` process is running with at least one open part document.
pub(crate) fn ensure_live_part(world: &mut BddWorld) {
    if world.process.is_none() {
        world
            .launch_app(&[])
            .expect("launch live oblikovati process");
    }
    let client = world.client().expect("wire client");
    let docs = client.documents().list().expect("documents.list");
    if docs.documents.unwrap_or_default().is_empty() {
        let info = client
            .documents()
            .create(&CreateDocumentArgs {
                type_: "part".into(),
                name: "SurfacingPart".into(),
                ..Default::default()
            })
            .expect("documents.create(part)");
        world.shell.active_document_id = Some(info.id);
        world.shell.active_document_name = Some(info.name);
    }
}

/// Add a real surfacing/freeform feature via `features.add` and return its JSON reply.
pub(crate) fn add_surfacing_feature(world: &mut BddWorld, kind: &str, args: Value) -> Value {
    ensure_live_part(world);
    let encoded = JsonValue::parse(&args.to_string()).expect("valid feature JSON args");
    let reply = world
        .client()
        .expect("wire client")
        .features()
        .add(&AddFeatureArgs {
            kind: kind.to_owned(),
            args: encoded,
        })
        .unwrap_or_else(|e| panic!("features.add({kind}) failed: {e}"));
    serde_json::to_value(&reply).expect("serialize feature reply")
}

/// Create a live NURBS freeform plane surface patch via `features.add(freeformPlane)`.
pub(crate) fn ensure_surface_patch(world: &mut BddWorld, name: &str) {
    add_surfacing_feature(
        world,
        featureargs::KIND_FREEFORM_PLANE,
        json!({ "length": 12.0, "width": 12.0, "name": name }),
    );
}

/// Create a live SubD/freeform box body via `features.add(freeformBox)`.
pub(crate) fn ensure_subd_body(world: &mut BddWorld, name: &str) {
    add_surfacing_feature(
        world,
        featureargs::KIND_FREEFORM_BOX,
        json!({ "length": 10.0, "width": 8.0, "height": 6.0, "name": name }),
    );
}

/// Create a live CV curve via `features.add(cvCurve)`.
pub(crate) fn ensure_cv_curve(world: &mut BddWorld, name: &str) {
    add_surfacing_feature(
        world,
        featureargs::KIND_CV_CURVE,
        json!({
            "points": [[0.0, 0.0, 0.0], [5.0, 3.0, 0.0], [10.0, 0.0, 0.0]],
            "name": name
        }),
    );
}

/// Set live diagnostic shading mode (`zebra`, `gaussianCurvature`, `draftAngle`, `off`, etc.).
pub(crate) fn set_diagnostic_shading(world: &mut BddWorld, mode: &str) {
    ensure_live_part(world);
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

/// Click a live accessible UI widget via AT-SPI + X11 XTest.
pub(crate) fn click_ui(world: &mut BddWorld, label: &str) {
    ensure_live_part(world);
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"));
}

/// Double-click a live accessible UI widget via AT-SPI + X11 XTest.
pub(crate) fn double_click_ui(world: &mut BddWorld, label: &str) {
    ensure_live_part(world);
    world
        .double_click_widget(label)
        .unwrap_or_else(|e| panic!("double_click_widget({label:?}) failed: {e}"));
}

/// Tap a named key via native OS input.
pub(crate) fn tap_named_key(world: &mut BddWorld, key: &str) {
    ensure_live_part(world);
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key:?}) failed: {e}"));
}

/// Type printable text via native OS input (Linux X11 XTest).
pub(crate) fn type_ui_text(world: &mut BddWorld, text: &str) {
    ensure_live_part(world);
    #[cfg(target_os = "linux")]
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
    #[cfg(not(target_os = "linux"))]
    let _ = text;
}

/// Toggle live symmetry state via `symmetry.set`.
pub(crate) fn set_live_symmetry(world: &mut BddWorld, enabled: bool) {
    ensure_live_part(world);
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
    ensure_live_part(world);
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
    ensure_live_part(world);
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
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .view()
        .set_normal_debug(&SetNormalDebugArgs { on })
        .expect("view.setNormalDebug");
}

/// Add a live studio light via `lighting.addLight`.
pub(crate) fn add_studio_light(world: &mut BddWorld, kind: LightDefinitionTypeEnum) {
    ensure_live_part(world);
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
    ensure_live_part(world);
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
    ensure_live_part(world);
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
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .transactions()
        .undo()
        .expect("transactions.undo");
}

/// Redo the last live transaction via `transactions.redo`.
pub(crate) fn redo_live_transaction(world: &mut BddWorld) {
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .transactions()
        .redo()
        .expect("transactions.redo");
}

/// Rebuild the active document via `documents.rebuild`.
pub(crate) fn rebuild_live_document(world: &mut BddWorld) {
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .documents()
        .rebuild(&UpdateDocumentArgs::default())
        .expect("documents.rebuild");
}

/// Clear the active selection via `model.clearSelection`.
pub(crate) fn clear_live_selection(world: &mut BddWorld) {
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .model()
        .clear_selection()
        .expect("model.clearSelection");
}
