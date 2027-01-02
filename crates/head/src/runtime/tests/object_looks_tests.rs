// SPDX-License-Identifier: GPL-2.0-only
//! Bounding Box, Transparency, and Draw Style on the live runtime (#4405).
use super::{
    call_wire,
    part_panel_picks_tests::{change, click_at, frame, runtime_over_box},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_TRANSACTION_UNDO};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

/// Enter `value` in one field of the panel of `command`, and accept it.
fn set(rt: &mut Runtime, command: &str, [field, value]: [&str; 2]) {
    run(rt, command);
    set_open(rt, [field, value]);
}

/// As `set`, when the panel is already open.
fn set_open(rt: &mut Runtime, [field, value]: [&str; 2]) {
    change(rt, field, PanelValue::Text(value.into()));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

/// The user interface takes the parts of one click in more than one frame.
fn click_and_settle(rt: &mut Runtime, at: [f64; 2]) {
    click_at(rt, at);
    frame(rt);
    frame(rt);
}

fn opacities(rt: &Runtime) -> Vec<f32> {
    let triangles = rt.current_scene().triangles.iter();
    triangles.map(|triangle| triangle.color[3]).collect()
}

#[test]
fn a_boxed_body_shows_and_takes_clicks_only_at_the_lines_of_its_box() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert!(rt.start_command("View.BoundingBox").is_err(), "no pick");
    click_and_settle(&mut rt, [1.0, 0.5]);
    run(&mut rt, "View.BoundingBox");
    assert!(rt.current_scene().triangles.is_empty());
    rt.clear_model_items();
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert!(rt.selected_model_items().is_empty(), "inside the box");
    click_and_settle(&mut rt, [0.0, 0.7]);
    assert_eq!(rt.selected_model_items(), ["body/0"]);
    let lines = rt.take_work_overlay().expect("a new overlay").lines;
    assert!(lines.len() >= 12, "{} lines", lines.len());
    run(&mut rt, "View.BoundingBox");
    assert!(!rt.current_scene().triangles.is_empty(), "as usual again");
}

#[test]
fn the_transparency_changes_the_faces_and_a_wrong_number_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    set(&mut rt, "View.Transparency", ["Surfaces", "50"]);
    assert!(opacities(&rt).iter().all(|opacity| *opacity == 0.5));
    set(&mut rt, "View.Transparency", ["Surfaces", "120"]);
    assert!(rt.status_message.contains("expected a number"));
    assert!(rt.shell.property_panel().active_spec().is_some());
    set(&mut rt, "View.Transparency", ["Surfaces", "100"]);
    assert!(opacities(&rt).is_empty());
}

#[test]
fn a_click_goes_through_a_clear_face_to_the_curve_behind_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.5, 0.5, -1.0], [1.5, 0.5, -1.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert!(rt.selected_model_items()[0].starts_with("face:"));
    set(&mut rt, "View.Transparency", ["Surfaces", "100"]);
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert_eq!(rt.selected_model_items(), ["body/1"]);
    click_and_settle(&mut rt, [1.0, 0.8]);
    assert!(rt.selected_model_items().is_empty(), "only a clear face");
}

#[test]
fn the_draw_style_changes_the_width_of_the_curves() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.0, -0.5, 0.0], [2.0, -0.5, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    set(&mut rt, "View.DrawStyle", ["Curve Line Width", "4"]);
    let lines = rt.take_work_overlay().expect("a new overlay").lines;
    let widths: Vec<_> = lines.iter().map(|line| line.width).collect();
    assert_eq!(widths, [4.0]);
}

#[test]
fn a_template_has_the_reference_color_and_only_pick_template_selects_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    set(&mut rt, "View.DrawStyle", ["Reference Color", "0 0 255"]);
    assert!(rt.start_command("View.Template").is_err(), "no pick");
    click_and_settle(&mut rt, [1.0, 0.5]);
    run(&mut rt, "View.Template");
    let is_blue = |rt: &Runtime| {
        let scene = rt.current_scene();
        let edges: Vec<_> = scene.edge_colors.values().collect();
        assert!(edges.iter().all(|color| **color == [0.0, 0.0, 1.0]));
        let is_blue = |color: [f32; 4]| color == [0.0, 0.0, 1.0, 1.0];
        let all = scene.triangles.iter().all(|it| is_blue(it.color));
        assert_eq!(
            all,
            edges.len() == 6,
            "the edges have the color of the faces"
        );
        all
    };
    assert!(is_blue(&rt));
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert!(rt.selected_model_items().is_empty(), "a template");
    run(&mut rt, "Select.PickTemplate");
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert_eq!(rt.selected_model_items(), ["body/0"]);
    run(&mut rt, "View.Template");
    assert!(!is_blue(&rt), "normal again");
    run(&mut rt, "Select.PickObject");
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert_eq!(rt.selected_model_items(), ["body/0"]);
}

#[test]
fn undo_makes_a_template_normal_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    click_and_settle(&mut rt, [1.0, 0.5]);
    run(&mut rt, "View.Template");
    assert_eq!(rt.template_bodies().len(), 1);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    frame(&mut rt);
    assert_eq!(rt.template_bodies(), []);
}

/// A box with a line behind it.
fn runtime_over_hidden_line() -> Runtime {
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.5, 0.5, -1.0], [1.5, 0.5, -1.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    rt
}

/// The camera of the document has the look, thus the file has it. View Previous is no Undo of it.
#[test]
fn the_view_keeps_xray_with_a_start_value_that_a_bright_face_shows() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_hidden_line();
    run(&mut rt, "View.Front");
    run(&mut rt, "View.Xray");
    change(&mut rt, "Curves", PanelValue::Toggle(true));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(&mut rt);
    assert_eq!(rt.workspace().camera().optics.xray, Some(0.5));
    run(&mut rt, "View.Previous");
    assert_eq!(rt.xray_opacity(), Some(0.5));
    set(&mut rt, "View.Xray", ["Visibility", "0.3"]);
    assert_eq!(rt.workspace().camera().optics.xray, Some(0.3));
}

/// Only the picture is new: the document has no change and no step for Undo.
#[test]
fn draw_precision_changes_the_picture_and_not_the_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let args = json!({"shape": "cylinder", "radius": "50 mm", "height": "20 mm"});
    let round = json!({"kind": "surfacePrimitive", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, round);
    frame(&mut rt);
    let document = |rt: &Runtime| rt.workspace().active_document().unwrap().generation();
    let (usual, generation) = (opacities(&rt).len(), document(&rt));
    set(&mut rt, "View.DrawPrecision", ["Draw Precision", "1"]);
    assert!(opacities(&rt).len() > 2 * usual);
    assert_eq!(rt.workspace().view_looks().draw_precision, 1.0);
    set(&mut rt, "View.DrawPrecision", ["Draw Precision", "0.5"]);
    assert_eq!(opacities(&rt).len(), usual);
    assert_eq!(document(&rt), generation);
    set(&mut rt, "View.DrawPrecision", ["Draw Precision", "1.5"]);
    assert!(rt.status_message.contains("expected a number"));
}

#[test]
fn xray_shows_and_picks_the_curve_behind_a_face() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_hidden_line();
    run(&mut rt, "View.Xray");
    change(&mut rt, "Curves", PanelValue::Toggle(true));
    set_open(&mut rt, ["Visibility", "0.5"]);
    let lines = rt.take_work_overlay().expect("a new overlay").lines;
    let looks = lines.iter().map(|it| (it.over_faces, it.color.a));
    assert_eq!(looks.collect::<Vec<_>>(), [(true, 0.5), (false, 1.0)]);
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert_eq!(rt.selected_model_items(), ["body/1"]);
    click_and_settle(&mut rt, [1.0, 0.8]);
    assert!(rt.selected_model_items()[0].starts_with("face:"));
    set(&mut rt, "View.Xray", ["Visibility", "0"]);
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert!(rt.selected_model_items()[0].starts_with("face:"), "no line");
    set(&mut rt, "View.Xray", ["Visibility", "2"]);
    assert!(rt.status_message.contains("expected a number"));
}

#[test]
fn toggle_translucent_changes_only_the_form_in_the_freeform_environment() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let solid = opacities(&rt).len();
    let form = json!({"kind": "freeformBox", "args": {"sizeX": "5 cm"}});
    call_wire(&mut rt, METHOD_FEATURES_ADD, form);
    frame(&mut rt);
    let all = opacities(&rt).len();
    run(&mut rt, "Freeform.EditForm");
    run(&mut rt, "Freeform.ToggleTranslucent");
    let faded = opacities(&rt).into_iter().filter(|it| *it == 0.5).count();
    assert!(all > solid);
    assert_eq!(faded, all - solid, "the box stays opaque");
    run(&mut rt, "Freeform.Finish");
    assert!(opacities(&rt).iter().all(|opacity| *opacity == 1.0));
}

#[test]
fn the_anti_alias_changes_the_samples_and_the_width_of_a_picked_body() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert_eq!(rt.view_look().samples, 0);
    run(&mut rt, "View.ShadedAntiAlias");
    change(&mut rt, "Anti-Alias", PanelValue::Toggle(true));
    set_open_choice(&mut rt, "8x");
    assert_eq!(rt.view_look().samples, 8);
    click_and_settle(&mut rt, [1.0, 0.5]);
    set(
        &mut rt,
        "View.WireframeAntiAlias",
        ["Double Line Width", "7"],
    );
    let lines = rt.take_work_overlay().expect("a new overlay").lines;
    assert!(!lines.is_empty() && lines.iter().all(|line| line.width == 7.0));
    set(
        &mut rt,
        "View.WireframeAntiAlias",
        ["Double Line Width", "0"],
    );
    assert!(rt.status_message.contains("expected a number from 1 to 20"));
}

/// Choose the samples in the open panel, and accept it.
fn set_open_choice(rt: &mut Runtime, samples: &str) {
    change(
        rt,
        "Hardware Anti-Alias",
        PanelValue::Choice(samples.into()),
    );
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}
