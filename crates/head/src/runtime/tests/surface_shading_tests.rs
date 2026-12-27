// SPDX-License-Identifier: GPL-2.0-only
//! The Inspect commands color the faces, and each surface command has one panel (#4308).

use super::*;
use oblikovati_api::wire::METHOD_INSPECT_SET_DIAGNOSTIC_SHADING;
use oblikovati_viewport::DiagnosticShaderMode;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime_with_part() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Plate", "10 mm");
    rt
}

#[test]
fn an_inspect_command_turns_its_colors_on_and_off() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    for (command, mode) in [
        ("Inspect.Zebra", DiagnosticShaderMode::Zebra),
        ("Inspect.Isophotes", DiagnosticShaderMode::Isophote),
        (
            "Inspect.GaussianCurvature",
            DiagnosticShaderMode::GaussianCurvature,
        ),
        ("Inspect.MeanCurvature", DiagnosticShaderMode::MeanCurvature),
        ("Inspect.DraftAngle", DiagnosticShaderMode::DraftAngle),
    ] {
        rt.start_command(command).unwrap();
        assert_eq!(rt.surface_shader().map(|it| it.mode), Some(mode));
    }
    rt.start_command("Inspect.DraftAngle").unwrap();
    assert!(rt.surface_shader().is_none());
    assert!(!rt.shell().property_panel().is_open());
}

#[test]
fn shading_without_a_part_is_refused() {
    let _guard = lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    let cause = rt.start_command("Surface.ZebraAnalysis").unwrap_err();
    assert!(cause.contains("expected an active part"), "{cause}");
}

#[test]
fn the_options_of_the_api_reach_the_colors_or_are_refused() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let mut shade = |args| {
        call_wire(&mut rt, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, args);
        rt.surface_shader()
    };
    let zebra = shade(json!({"mode": "zebra", "stripeCount": 32}));
    assert_eq!(zebra.unwrap().zebra.repeats, 2.0);
    let draft =
        shade(json!({"mode": "draft", "pullDirection": [0.0, 1.0, 0.0], "draftAngleDeg": 3.0}));
    let draft = draft.unwrap().draft;
    assert_eq!(draft.pull_direction, [0.0, 1.0, 0.0]);
    assert_eq!(draft.negative_threshold_deg, -3.0);
    for (args, name) in [
        (
            json!({"mode": "zebra", "bodyKeys": ["b"], "minValue": 1.0}),
            "bodyKeys, minValue",
        ),
        (json!({"mode": "minRadius"}), "minRadius"),
    ] {
        let args = serde_json::to_vec(&args).unwrap();
        let mut picture = || Err("no picture".to_owned());
        let refused = rt.dispatch_wire(METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, &args, &mut picture);
        let cause = refused.unwrap_err().0;
        assert!(cause.contains(name), "{cause}");
    }
}

#[test]
fn each_surface_command_opens_its_own_panel() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    for (command, panel) in [
        ("Surface.Patch", "Surface.BoundaryPatch"),
        ("Surface.Trim", "Surface.Trim"),
        ("Surface.Extend", "Surface.Extend"),
        ("Surface.Stitch", "Surface.Stitch"),
        ("Surface.Sculpt", "Modify.Sculpt"),
        ("Surface.Ruled", "Surface.RuledSurface"),
        ("Surface.ReplaceFace", "Modify.ReplaceFace"),
        ("Surface.DeleteFace", "Modify.DeleteFace"),
        ("Surface.ThickenOffset", "Modify.ThickenOffset"),
        ("Surface.Offset", "Surface.Offset"),
        ("Freeform.Box", "Freeform.Box"),
        ("Freeform.Plane", "Freeform.Plane"),
        ("Freeform.QuadBall", "Freeform.QuadBall"),
    ] {
        rt.start_command(command).unwrap();
        let spec = rt.shell().property_panel().active_spec().unwrap();
        assert_eq!(spec.command_id, panel, "{command}");
    }
    let cause = rt.start_command("Surface.CurvatureComb").unwrap_err();
    assert!(
        cause.contains("expected a selected sketch curve"),
        "{cause}"
    );
}

#[test]
fn symmetry_show_zebra_activates_live_zebra_shader() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    assert!(rt.surface_shader().is_none());
    call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_SYMMETRY_SET,
        json!({"enabled": true, "workPlaneRef": "origin/plane/xz", "showZebra": true}),
    );
    assert_eq!(
        rt.surface_shader().map(|it| it.mode),
        Some(DiagnosticShaderMode::Zebra)
    );
    call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_SYMMETRY_SET,
        json!({"enabled": false, "workPlaneRef": "origin/plane/xz", "showZebra": true}),
    );
    assert!(rt.surface_shader().is_none());
}
