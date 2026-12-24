// SPDX-License-Identifier: GPL-2.0-only
//! The user draws on the face of a component and machines it with the panels (#4428).

use super::{
    assembly_panel_picks_tests::{FIRST, Runtime, runtime_over_two_boxes},
    call_wire,
    part_panel_picks_tests::{click_at, frame, pixel_at},
};
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::*};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{
    GuiAssemblyFeature, GuiAssemblyFeatureChoice, GuiBrowserChoice, GuiShellAction,
    PropertyPanelEvent,
};
use serde_json::json;

/// The start of a sketch turns the view; the positions of the test need the first view.
fn look_down(rt: &mut Runtime) {
    let view = json!({
        "eye": [1, 0.5, 20], "target": [1, 0.5, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(rt, METHOD_VIEW_SET_CAMERA, view);
    frame(rt);
}

/// A circle with a radius of 0.2 cm on the top of the first box.
fn with_circle_on_the_box() -> Runtime {
    let mut rt = runtime_over_two_boxes();
    let pixel = pixel_at(&rt, FIRST);
    let document = rt.workspace().active_document_id().unwrap().raw();
    rt.handle_shell_action(&GuiShellAction::StartSketchAt {
        document,
        pixel,
        origin_plane: None,
    });
    assert!(rt.active_sketch().is_some(), "{}", rt.status_message());
    look_down(&mut rt);
    rt.start_command("Sketch.Circle").expect("circle tool");
    click_at(&mut rt, FIRST);
    click_at(&mut rt, [1.2, 0.5]);
    rt.handle_shell_action(&GuiShellAction::FinishSketch);
    look_down(&mut rt);
    rt
}

fn volume_cm3(rt: &mut Runtime) -> f64 {
    let request = json!({"includeAssembly": true});
    let mass = call_wire(rt, METHOD_ANALYSIS_MASS_PROPERTIES, request);
    mass["volumeMm3"].as_f64().unwrap() / 1000.0
}

fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    let field_id = field.to_owned();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged { field_id, value });
}

fn cut_the_box(rt: &mut Runtime) {
    rt.start_command("Assembly.Extrude").unwrap();
    frame(rt);
    click_at(rt, FIRST);
    let chosen = rt.assembly_viewport.items("profile").to_vec();
    assert_eq!(chosen.len(), 1, "{}", rt.status_message());
    change(rt, "distance", PanelValue::Expression("3 mm".into()));
    rt.commit_assembly_panel(false).expect("cut");
}

fn rows(rt: &mut Runtime) -> Vec<GuiAssemblyFeature> {
    rt.assembly_feature_rows().expect("rows")
}

fn choose(rt: &mut Runtime, choice: GuiAssemblyFeatureChoice) {
    let id = rows(rt)[0].id;
    let document = rt.workspace().active_document_id().unwrap().raw();
    let choice = GuiBrowserChoice::AssemblyFeature { id, choice };
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    frame(rt);
}

fn assert_removed(rt: &mut Runtime, depth: f64) {
    let removed = std::f64::consts::PI * 0.2 * 0.2 * depth;
    let volume = volume_cm3(rt);
    // One pixel of the test view is about 0.01 cm of the radius.
    assert!(
        (2.0 - volume - removed).abs() < 0.15 * removed + 1e-9,
        "{volume}"
    );
}

#[test]
fn the_mouse_draws_on_a_face_and_the_panel_cuts_the_component() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_circle_on_the_box();
    cut_the_box(&mut rt);
    assert_removed(&mut rt, 0.3);
    let rows = rows(&mut rt);
    assert_eq!((rows.len(), &rows[0].problem), (1, &None));
}

#[test]
fn the_browser_suppresses_and_edits_the_feature() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_circle_on_the_box();
    cut_the_box(&mut rt);
    choose(&mut rt, GuiAssemblyFeatureChoice::Suppress(true));
    assert!(rows(&mut rt)[0].suppressed);
    assert_removed(&mut rt, 0.0);
    choose(&mut rt, GuiAssemblyFeatureChoice::Suppress(false));
    choose(&mut rt, GuiAssemblyFeatureChoice::Edit);
    change(&mut rt, "size/0", PanelValue::Expression("4 mm".into()));
    rt.commit_assembly_panel(false).expect("changed");
    assert_removed(&mut rt, 0.4);
}

#[test]
fn a_feature_panel_without_a_selection_names_the_field() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    for (command, field) in [
        ("Assembly.Extrude", "profile"),
        ("Assembly.Revolve", "profile"),
        ("Assembly.Hole", "center"),
        ("Assembly.Fillet", "edges"),
        ("Assembly.Chamfer", "edges"),
    ] {
        rt.start_command(command).unwrap();
        frame(&mut rt);
        assert!(rt.commit_assembly_panel(false).is_none(), "{command}");
        let refused = rt.status_message();
        assert!(refused.contains(field), "{command}: {refused}");
    }
}

#[test]
fn a_chamfer_takes_an_edge_of_a_component() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    rt.start_command("Assembly.Chamfer").unwrap();
    frame(&mut rt);
    click_at(&mut rt, [1.0, 1.0]);
    let edges = rt.assembly_viewport.items("edges").to_vec();
    assert_eq!(edges.len(), 1, "{}", rt.status_message());
    change(&mut rt, "size", PanelValue::Expression("1 mm".into()));
    rt.commit_assembly_panel(false).expect("chamfered");
    let volume = volume_cm3(&mut rt);
    assert!(
        (volume - (2.0 - 0.5 * 0.1 * 0.1 * 2.0)).abs() < 1e-6,
        "{volume}"
    );
}
