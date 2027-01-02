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
        (
            json!({"mode": "meanCurvature", "minValue": 3.5, "maxValue": 1.25}),
            "[Some(3.5), Some(1.25)]",
        ),
        (
            json!({"mode": "gaussianCurvature", "minValue": 2.0, "maxValue": 2.0}),
            "[Some(2.0), Some(2.0)]",
        ),
        (
            json!({"mode": "gaussianCurvature", "maxValue": 2.0}),
            "[None, Some(2.0)]",
        ),
    ] {
        let args = serde_json::to_vec(&args).unwrap();
        let mut picture = || Err("no picture".to_owned());
        let refused = rt.dispatch_wire(METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, &args, &mut picture);
        let cause = refused.unwrap_err().0;
        assert!(cause.contains(name), "{cause}");
    }
}

fn shown_labels(rt: &mut Runtime) -> Vec<String> {
    let mut output = rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
    for _ in 0..2 {
        output = rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
    }
    let widgets = output.accessible_widgets.into_iter();
    widgets.map(|widget| widget.label).collect()
}

#[test]
fn a_curvature_map_with_a_range_has_a_legend_until_the_shading_ends() {
    let _guard = lock_gui_runtime();
    let mut rt = runtime_with_part();
    let range = json!({"mode": "gaussianCurvature", "minValue": -0.5, "maxValue": 1.5});
    call_wire(&mut rt, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, range);
    let shader = rt.surface_shader().unwrap();
    assert_eq!(shader.curvature.value_range, Some([-0.5, 1.5]));
    let legend = rt.shading_legend().unwrap();
    assert_eq!((legend.spec.min, legend.spec.max), (-0.5, 1.5));
    // At 3/8 of the range the blue light is a half. The view shows it as 188 of 255.
    for (step, color) in [(0, [0, 0, 255]), (12, [0, 255, 188]), (32, [255, 0, 0])] {
        let [red, green, blue, _] = legend.colors[step].map(|it| (it * 255.0).round() as u8);
        assert_eq!([red, green, blue], color, "step {step}");
    }
    let title = "Gaussian Curvature [1/cm^2]".to_owned();
    let labels = shown_labels(&mut rt);
    assert!(labels.contains(&title), "{labels:?}");
    for args in [json!({"mode": "gaussianCurvature"}), json!({"mode": "off"})] {
        call_wire(&mut rt, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, args);
        assert!(rt.shading_legend().is_none());
        assert!(!shown_labels(&mut rt).contains(&title));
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
