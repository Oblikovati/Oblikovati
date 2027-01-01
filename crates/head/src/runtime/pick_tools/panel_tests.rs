// SPDX-License-Identifier: GPL-2.0-only
//! The tools with a panel, in a window with curves and surfaces (#4405).
use crate::runtime::pick_tools::tests::{
    Runtime, add_patch, click, drag, run, runtime_with_two_levels,
};
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, look_down, runtime_over_rectangle},
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::PropertyPanelEvent;
use oblikovati_viewport::ViewportButton::Left;
use serde_json::{Value, json};

/// The open panel covers the left part of the small window, thus the drag starts at the right side.
fn box_beside_the_panel(rt: &mut Runtime) {
    drag(rt, Left, [[2.2, -0.9], [-1.5, 1.5]]);
}

fn add(rt: &mut Runtime, kind: &str, args: Value) {
    call_wire(rt, "features.add", json!({ "kind": kind, "args": args }));
    frame(rt);
}

fn change(rt: &mut Runtime, field: &str, value: PanelValue) {
    let field_id = field.into();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged { field_id, value });
    frame(rt);
}

fn add_line(rt: &mut Runtime, from: f64, to: f64) {
    let middle = (from + to) / 2.0;
    let points = [from, middle, to].map(|x| [x, 0.5, 0.0]);
    add(
        rt,
        "editPointCurve",
        json!({ "points": points, "degree": 2 }),
    );
}

#[test]
fn a_chain_goes_over_a_gap_when_the_panel_permits_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    add_line(&mut rt, -1.0, 0.0);
    add_line(&mut rt, 0.0, 1.0);
    add_line(&mut rt, 1.005, 1.5);
    run(&mut rt, "Select.PickChain");
    assert!(rt.pick_panel_is_open());
    click(&mut rt, Left, [-0.5, 0.5]);
    assert_eq!(
        rt.selected_model_items().len(),
        2,
        "{}",
        rt.status_message()
    );
    change(
        &mut rt,
        "Maximum Gap G0",
        PanelValue::Expression("0.1 mm".into()),
    );
    assert_eq!(rt.selected_model_items().len(), 3);
    change(&mut rt, "Curves", PanelValue::Toggle(false));
    assert!(rt.selected_model_items().is_empty(), "the mask");
    change(&mut rt, "Clear", PanelValue::Toggle(true));
    change(&mut rt, "Reset", PanelValue::Toggle(true));
    assert!(rt.selected_model_items().is_empty(), "no start");
}

#[test]
fn an_edit_point_steps_along_the_curve() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    add_line(&mut rt, -1.0, 1.0);
    run(&mut rt, "Select.PickEditPoint");
    click(&mut rt, Left, [-1.0, 0.5]);
    let picked = rt.selected_model_items().to_vec();
    assert!(
        picked.len() == 1 && picked[0].starts_with("ep:"),
        "{picked:?}"
    );
    assert_eq!(
        rt.shown_hulls().unwrap()[1].len(),
        rt.cv_nets().unwrap()[1].size()[0]
    );
}

#[test]
fn only_visual_curves_on_a_surface_when_geometry_is_off() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    add_patch(&mut rt, [-1.0, 0.1], [1.0, 0.9], 0.0);
    let face = rt.listed_bodies().unwrap()[0]
        .face_keys
        .clone()
        .unwrap()
        .remove(0);
    for (usage, across) in [("geometry", 0.3), ("visual", 0.7)] {
        let places = [[0.2, across], [0.5, across], [0.8, across]];
        let surface = json!({ "referenceKey": face });
        let args = json!({ "surface": surface, "uvPoints": places, "usage": usage });
        add(&mut rt, "curveOnSurface", args);
    }
    run(&mut rt, "Select.PickCurveOnSurface");
    box_beside_the_panel(&mut rt);
    assert_eq!(rt.selected_model_items().len(), 2);
    run(&mut rt, "Select.PickNothing");
    run(&mut rt, "Select.PickCurveOnSurface");
    change(&mut rt, "Geometry", PanelValue::Toggle(false));
    box_beside_the_panel(&mut rt);
    assert_eq!(rt.selected_model_items(), ["body/2"]);
}

#[test]
fn the_filters_of_pick_component_let_only_their_types_through() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    add_line(&mut rt, -1.0, 0.0);
    run(&mut rt, "Select.PickComponent");
    change(&mut rt, "Surfaces", PanelValue::Toggle(false));
    box_beside_the_panel(&mut rt);
    assert_eq!(rt.selected_model_items(), ["body/2"]);
    change(&mut rt, "Surfaces", PanelValue::Toggle(true));
    change(
        &mut rt,
        "Surface Types",
        PanelValue::Choice("Trimmed".into()),
    );
    box_beside_the_panel(&mut rt);
    assert!(rt.selected_model_items().is_empty(), "no trimmed surface");
}

#[test]
fn a_typed_name_picks_and_ok_keeps_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    run(&mut rt, "Select.PickObject");
    change(&mut rt, "Name", PanelValue::Text("no_*".into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(rt.pick_panel_is_open() && rt.status_message().contains("no_*"));
    change(&mut rt, "Name", PanelValue::Text("*".into()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Confirm);
    assert!(rt.pick_panel_is_open(), "Enter keeps the panel");
    assert_eq!(rt.selected_model_items().len(), 2);
    change(&mut rt, "Name", PanelValue::Text(String::new()));
    rt.handle_property_panel_event(&PropertyPanelEvent::Ok);
    assert!(!rt.pick_panel_is_open() && rt.pick_tool_runs());
    assert_eq!(rt.selected_model_items().len(), 2);
}

#[test]
fn the_panel_of_pick_object_changes_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    run(&mut rt, "Select.PickObject");
    change(
        &mut rt,
        "Box-select with click-drag",
        PanelValue::Toggle(false),
    );
    box_beside_the_panel(&mut rt);
    assert!(rt.selected_model_items().is_empty());
    change(&mut rt, "Left Button", PanelValue::Choice("Add".into()));
    change(
        &mut rt,
        "Selecting with click-release",
        PanelValue::Toggle(false),
    );
    for _ in 0..2 {
        click(&mut rt, Left, [0.6, 0.5]);
        assert_eq!(rt.selected_model_items(), ["body/0"]);
    }
}

#[test]
fn a_lasso_takes_only_the_cvs_inside_its_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    run(&mut rt, "Select.PickCv");
    box_beside_the_panel(&mut rt);
    assert!(rt.selected_model_items().len() > 4);
    run(&mut rt, "Select.PickNothing");
    run(&mut rt, "Select.PickCv");
    change(&mut rt, "Use Lasso", PanelValue::Toggle(true));
    // A line without an area has nothing inside, and the box around it would have many CVs.
    box_beside_the_panel(&mut rt);
    assert!(rt.selected_model_items().is_empty());
}

fn part_keys(rt: &mut Runtime) -> Vec<(Vec<String>, Vec<String>)> {
    let bodies = rt.listed_bodies().unwrap().into_iter();
    let keys = bodies.map(|it| [it.face_keys, it.edge_keys].map(Option::unwrap_or_default));
    keys.map(Into::into).collect()
}

#[test]
fn a_click_takes_one_edge_of_a_trimmed_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    add_patch(&mut rt, [-1.0, 0.1], [1.0, 0.9], 0.0);
    run(&mut rt, "Select.PickCurveOnSurface");
    click(&mut rt, Left, [1.0, 0.5]);
    assert!(rt.selected_model_items().is_empty(), "no trim");
    let line = json!({ "shape": "line", "points": [[0.5, -1.0, 0.0], [0.5, 2.0, 0.0]] });
    add(&mut rt, "keypointCurve", line);
    let keys = part_keys(&mut rt);
    let [face, edge] = [&keys[0].0[0], &keys[1].1[0]];
    let trim = json!({ "targetFaceKey": face, "toolRef": edge, "trimMode": "keepInside" });
    add(&mut rt, "trim", trim);
    run(&mut rt, "Select.PickCurveOnSurface");
    click(&mut rt, Left, [0.5, 0.5]);
    let picked = rt.selected_model_items().to_vec();
    assert!(
        picked.len() == 1 && picked[0].starts_with("edge:"),
        "{picked:?}"
    );
}

#[test]
fn a_reference_is_a_body_of_another_file() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_rectangle();
    let block = json!({ "sketchIndex": 0, "distance": "1 mm" });
    add(&mut rt, "extrude", block);
    let save = json!({ "newFullDocumentName": "/parts/source.opd", "document": 0 });
    call_wire(&mut rt, "documents.saveAs", save);
    call_wire(
        &mut rt,
        "documents.create",
        json!({ "type": "part", "name": "User" }),
    );
    add(
        &mut rt,
        "derive",
        json!({ "sourcePath": "/parts/source.opd" }),
    );
    look_down(&mut rt);
    run(&mut rt, "Select.PickReference");
    click(&mut rt, Left, [1.0, 0.5]);
    assert_eq!(rt.selected_model_items(), ["body/0"]);
}
