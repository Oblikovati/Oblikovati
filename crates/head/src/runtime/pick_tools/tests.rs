// SPDX-License-Identifier: GPL-2.0-only
//! The selection tools on the live runtime, with the buttons of the pointer (#4405).
use super::PickChange;
use crate::runtime::{
    DesktopRuntime,
    model_selection::tool_clicks::ToolPick,
    tests::{
        call_wire,
        part_panel_picks_tests::{frame, pixel_at, runtime_over_rectangle},
    },
};
use oblikovati_api::types::DIRECTIONAL_LIGHT;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

pub(super) type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A flat surface from `low` to `high` with five by five points.
pub(super) fn add_patch(rt: &mut Runtime, low: [f64; 2], high: [f64; 2], height: f64) {
    let at = |axis: usize, step: usize| low[axis] + (high[axis] - low[axis]) * step as f64 / 4.0;
    let row = |y: usize| -> Vec<_> { (0..5).map(|x| [at(0, x), at(1, y), height]).collect() };
    let rows: Vec<_> = (0..5).map(row).collect();
    let add = json!({ "kind": "networkSurface", "args": { "uCurves": rows } });
    call_wire(rt, "features.add", add);
    frame(rt);
}

/// The surface `body/0` hides `body/1` in the view from above.
pub(super) fn runtime_with_two_levels() -> Runtime {
    let mut rt = runtime_over_rectangle();
    add_patch(&mut rt, [0.2, 0.1], [1.0, 0.9], 1.0);
    add_patch(&mut rt, [0.2, 0.1], [1.0, 0.9], 0.0);
    rt
}

pub(super) fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

/// Hold `button` from one place of the XY plane to another. The same place is a click.
pub(super) fn drag(rt: &mut Runtime, button: ViewportButton, places: [[f64; 2]; 2]) {
    let modifiers = ViewportModifiers::default();
    let [from, to] = places.map(|at| pixel_at(rt, at));
    let press = |position, pressed| {
        ViewportEvent::Input(ViewportInput::Button {
            button,
            pressed,
            position,
            modifiers,
        })
    };
    let position = to;
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers,
    });
    for event in [press(from, true), motion, press(to, false)] {
        rt.route_viewport_events(&[event]);
        frame(rt);
    }
}

pub(super) fn click(rt: &mut Runtime, button: ViewportButton, at: [f64; 2]) {
    drag(rt, button, [at, at]);
}

pub(super) fn box_around_all(rt: &mut Runtime) {
    drag(rt, ViewportButton::Left, [[-1.5, 1.5], [2.2, -0.9]]);
}

#[test]
fn a_change_adds_removes_and_completes_a_group() {
    let words = |text: &str| -> Vec<String> { text.split_whitespace().map(Into::into).collect() };
    let changed = |change: PickChange, hit: &str| change.apply(&words("a b"), words(hit)).join(" ");
    assert_eq!(changed(PickChange::Replace, "c"), "c");
    assert_eq!(changed(PickChange::Add, "b c"), "a b c");
    assert_eq!(changed(PickChange::Unpick, "b c"), "a");
    assert_eq!(changed(PickChange::Toggle, "b c"), "a b c");
    assert_eq!(changed(PickChange::Toggle, "a b"), "");
}

#[test]
fn a_box_without_a_tool_selects_the_bodies_and_tells_their_number() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    box_around_all(&mut rt);
    assert_eq!(rt.selected_model_items(), ["body/0", "body/1"]);
    assert_eq!(rt.status_message(), "2 picked surfaces");
    drag(&mut rt, ViewportButton::Left, [[0.5, 1.2], [2.2, -0.2]]);
    assert!(rt.selected_model_items().is_empty(), "only complete ones");
    drag(&mut rt, ViewportButton::Left, [[2.2, -0.2], [0.5, 1.2]]);
    assert_eq!(rt.selected_model_items().len(), 2, "crossing");
}

/// Such a drag replaced the selection when the button went up (#4405).
#[test]
fn a_drag_of_a_navigation_command_selects_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    run(&mut rt, "View.Pan");
    // The window tells about the command one frame after its start.
    frame(&mut rt);
    box_around_all(&mut rt);
    assert!(rt.selected_model_items().is_empty());
}

/// A label or a handle that took the press keeps the drag (#4405).
#[test]
fn a_drag_that_another_tool_took_selects_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    run(&mut rt, "Inspect.MoveLocator");
    box_around_all(&mut rt);
    assert!(rt.selected_model_items().is_empty());
}

#[test]
fn pick_visible_leaves_out_a_hidden_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    run(&mut rt, "Select.PickVisible");
    assert!(
        rt.status_message()
            .contains("[Left Toggle] [Middle Add] [Right Unpick]")
    );
    box_around_all(&mut rt);
    assert_eq!(rt.selected_model_items(), ["body/0"]);
}

#[test]
fn pick_by_layer_completes_the_layer_and_then_unpicks_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    add_patch(&mut rt, [-1.0, 0.1], [-0.2, 0.9], 0.0);
    let bodies = rt.listed_bodies().unwrap();
    let keys = [&bodies[0].key, &bodies[2].key];
    let layer = json!({"name": "A", "bodyKeys": keys});
    call_wire(&mut rt, "collections.create", layer);
    frame(&mut rt);
    run(&mut rt, "Select.PickByLayer");
    assert!(rt.status_message().contains("surfaces, faces or shells"));
    click(&mut rt, ViewportButton::Left, [0.6, 0.5]);
    assert_eq!(rt.selected_model_items(), ["body/0", "body/2"]);
    click(&mut rt, ViewportButton::Left, [-0.6, 0.5]);
    assert!(rt.selected_model_items().is_empty());
}

#[test]
fn pick_by_shader_takes_the_bodies_with_the_same_appearance() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    add_patch(&mut rt, [-1.0, 0.1], [-0.2, 0.9], 0.0);
    let red = rt.workspace.create_colored_appearance("Red", [255, 0, 0]);
    let red = red.unwrap();
    for body in [0, 2] {
        let key = rt.listed_bodies().unwrap()[body].key.clone();
        let args = json!({"scope": "body", "key": key, "appearanceId": red});
        call_wire(&mut rt, "model.assignAppearance", args);
    }
    frame(&mut rt);
    run(&mut rt, "Select.PickByShader");
    assert!(rt.status_message().contains("surfaces, faces or shells"));
    click(&mut rt, ViewportButton::Left, [0.6, 0.5]);
    assert_eq!(rt.selected_model_items(), ["body/0", "body/2"]);
    click(&mut rt, ViewportButton::Left, [-0.6, 0.5]);
    assert!(rt.selected_model_items().is_empty());
}

#[test]
fn the_buttons_toggle_add_and_unpick() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    run(&mut rt, "Select.PickObject");
    let at = [0.6, 0.5];
    let wanted = [
        (ViewportButton::Left, 1),
        (ViewportButton::Left, 0),
        (ViewportButton::Middle, 1),
        (ViewportButton::Middle, 1),
        (ViewportButton::Right, 0),
    ];
    for (button, count) in wanted {
        click(&mut rt, button, at);
        assert_eq!(rt.selected_model_items().len(), count, "{button:?}");
    }
    rt.escape_active_interaction();
    assert!(rt.frame.pick_tools.tool.is_none());
}

#[test]
fn a_cv_grows_to_its_ring_and_shrinks_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    call_wire(
        &mut rt,
        "body.setVisible",
        json!({"bodyIndex": 1, "visible": false}),
    );
    run(&mut rt, "Select.PickCv");
    let net = rt.cv_nets().unwrap()[0].clone();
    let [x, y, _] = net.place([2, 2]);
    click(&mut rt, ViewportButton::Left, [x, y]);
    let middle = [net.item([2, 2])];
    assert_eq!(rt.selected_model_items(), middle, "{}", rt.status_message());
    assert_eq!(
        *rt.outline_of(&middle[0]).unwrap(),
        [[net.place([2, 2]); 2]]
    );
    run(&mut rt, "Select.Grow");
    assert_eq!(rt.selected_model_items().len(), 9);
    run(&mut rt, "Select.Shrink");
    assert_eq!(rt.selected_model_items(), middle);
    run(&mut rt, "Select.PickNothing");
    assert_eq!(rt.status_message(), "Ready");
    assert!(rt.start_command("Select.Grow").is_err(), "no picked CV");
}

#[test]
fn an_arrow_key_moves_the_picked_cv_along_u() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    run(&mut rt, "Select.PickCv");
    let net = rt.cv_nets().unwrap()[0].clone();
    let press = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::RightArrow,
        pressed: true,
        modifiers: ViewportModifiers::default(),
        layout_key: ViewportPhysicalKey::RightArrow,
        command: None,
    });
    assert!(!rt.try_route_pick_tool(&press), "nothing is picked");
    let last = net.cells().last().unwrap()[0];
    rt.show_picked(vec![net.item([last - 1, 3])]);
    for _ in 0..2 {
        assert!(rt.try_route_pick_tool(&press));
        assert_eq!(rt.selected_model_items(), [net.item([last, 3])]);
    }
}

#[test]
fn a_hull_segment_a_face_and_a_row_give_their_cvs() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    call_wire(
        &mut rt,
        "body.setVisible",
        json!({"bodyIndex": 1, "visible": false}),
    );
    run(&mut rt, "Select.PickEdge");
    let net = rt.cv_nets().unwrap()[0].clone();
    let middle = |a: [usize; 2], b: [usize; 2]| {
        let [a, b] = [a, b].map(|cell| net.place(cell));
        [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0]
    };
    let row = net.row_through([1, 1], 0).len();
    let wanted = [
        ("Select.PickEdge", middle([1, 1], [2, 1]), 2),
        ("Select.PickFace", middle([1, 1], [2, 2]), 4),
        ("Select.PickHull", middle([1, 1], [2, 1]), row),
    ];
    for (command, at, count) in wanted {
        run(&mut rt, "Select.PickNothing");
        run(&mut rt, command);
        click(&mut rt, ViewportButton::Left, at);
        let picked = rt.selected_model_items();
        assert_eq!(picked.len(), count, "{command}: {picked:?}");
    }
}

#[test]
fn the_tools_for_subdivision_bodies_take_loops_and_no_nurbs_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    let add = json!({"sizeX": "10 mm", "sizeY": "8 mm", "sizeZ": "6 mm"});
    call_wire(
        &mut rt,
        "features.add",
        json!({"kind": "freeformBox", "args": add}),
    );
    frame(&mut rt);
    let refused = rt.start_command("Select.PickSubdivEdgeLoopFromEdge");
    assert_eq!(refused.unwrap_err(), "Cannot select loop(s).");
    run(&mut rt, "Select.PickSubdiv");
    box_around_all(&mut rt);
    assert_eq!(rt.selected_model_items(), ["body/2"]);
    let body = rt
        .bodies_of(super::BodyKind::Subdivision)
        .unwrap()
        .remove(0);
    let edge = format!("edge:{}", body.edge_keys.unwrap()[0]);
    rt.show_picked(vec![edge.clone()]);
    run(&mut rt, "Select.PickSubdivEdgeLoopFromEdge");
    let picked = rt.selected_model_items();
    assert!(picked.contains(&edge) && picked.len() > 1, "{picked:?}");
    run(&mut rt, "Select.PickNothing");
    run(&mut rt, "Select.PickFaceLoop");
    click(&mut rt, ViewportButton::Left, [0.05, 0.1]);
    let picked = rt.selected_model_items().to_vec();
    assert!(picked.iter().all(|item| item.starts_with("face:")));
    // Four sides with two faces of the cage, and each of them is two faces of the body.
    assert_eq!(picked.len(), 16, "{picked:?} {}", rt.status_message());
    assert_closed_loop(&mut rt, &picked);
}

/// Each face touches the next one, the last one touches the first, and no face is there two times.
fn assert_closed_loop(rt: &mut Runtime, faces: &[String]) {
    let edges = faces.iter().map(|face| {
        let edges = rt
            .workspace
            .edge_group(std::slice::from_ref(face), "Loop", [0.0; 3]);
        edges.unwrap()
    });
    let edges: Vec<Vec<String>> = edges.collect();
    let touches =
        |a: usize, b: usize| a != b && edges[a].iter().any(|edge| edges[b].contains(edge));
    let mut path = vec![0];
    while let Some(next) =
        (0..faces.len()).find(|at| !path.contains(at) && touches(path[path.len() - 1], *at))
    {
        path.push(next);
    }
    assert_eq!(path.len(), faces.len(), "the path {path:?} leaves the loop");
    assert!(touches(path[path.len() - 1], path[0]), "{path:?} is open");
    for at in 0..faces.len() {
        let next = (0..faces.len()).filter(|other| touches(at, *other));
        assert_eq!(next.count(), 2, "{}", faces[at]);
    }
    let different: std::collections::BTreeSet<&String> = faces.iter().collect();
    assert_eq!(different.len(), faces.len(), "{faces:?}");
}

#[test]
fn pick_all_takes_the_bodies_and_the_lights() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    call_wire(
        &mut rt,
        "lighting.addLight",
        json!({"definitionType": DIRECTIONAL_LIGHT.0}),
    );
    let hidden = rt.bodies_of(super::BodyKind::Normal).unwrap()[0]
        .key
        .clone();
    let layer = json!({"name": "Hidden", "bodyKeys": [hidden]});
    let layer = call_wire(&mut rt, "collections.create", layer);
    let id = &layer["collection"]["id"];
    call_wire(
        &mut rt,
        "collections.setProperties",
        json!({"id": id, "visible": false}),
    );
    run(&mut rt, "Select.PickAllObjects");
    let items = rt.selected_model_items();
    assert!(items.contains(&"body/1".to_owned()), "{items:?}");
    assert!(!items.contains(&"body/0".to_owned()), "a hidden layer");
    assert!(
        items.iter().any(|item| item.starts_with("light:")),
        "{items:?}"
    );
    assert!(rt.take_work_overlay().is_some());
    assert!(!rt.status_message().contains("cannot be shown"));
}

#[test]
fn a_row_of_the_browser_is_a_pick_only_for_a_tool_that_takes_its_body() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_two_levels();
    let first = rt.bodies_of(super::BodyKind::Normal).unwrap().remove(0);
    let row = GuiBrowserChoice::ToggleFeatureSelection(DatumFeatureId(first.feature_id));
    let pick = ToolPick::Row(&row);
    assert!(rt.take_pick_for_open_tool(pick).is_none(), "no tool");
    run(&mut rt, "Select.PickObject");
    for count in [1, 0] {
        assert_eq!(rt.take_pick_for_open_tool(pick), Some(Ok(())));
        assert_eq!(rt.selected_model_items().len(), count);
    }
    run(&mut rt, "Select.PickSubdiv");
    assert_eq!(rt.take_pick_for_open_tool(pick), Some(Ok(())));
    assert!(rt.selected_model_items().is_empty(), "a NURBS surface");
}
