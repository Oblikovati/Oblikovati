// SPDX-License-Identifier: GPL-2.0-only
//! Transform CV on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_rectangle},
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A surface through 4 by 4 points at 1 cm, with the height of each column.
fn add_surface(rt: &mut Runtime, heights: [f64; 4], lift: f64) {
    let row = |y: u8| (0u8..4).map(move |x| json!([x, y, heights[usize::from(x)] + lift]));
    let rows: Vec<Vec<Value>> = (0u8..4).map(|y| row(y).collect()).collect();
    let add = json!({ "kind": "networkSurface", "args": { "uCurves": rows } });
    call_wire(rt, "features.add", add);
    frame(rt);
}

/// A surface with the CVs `cells` picked, and the tool runs with these choices.
fn picked(cells: &[[usize; 2]], choices: &[(&str, &str)]) -> Runtime {
    let mut rt = runtime_over_rectangle();
    add_surface(&mut rt, [0.0, 0.5, 0.5, 0.0], 0.0);
    rt.start_command(COMMAND).unwrap();
    for (field, option) in choices {
        assert!(rt.edit_transform_panel(field, &PanelValue::Choice((*option).into())));
    }
    let start = owner(&mut rt, 0);
    let items = cells.iter().map(|[u, v]| format!("{start}{u}:{v}"));
    rt.select_items(items.collect());
    rt
}

/// The start of the items of the surface number `index`.
fn owner(rt: &mut Runtime, index: usize) -> String {
    let bodies = rt.shown_bodies().unwrap();
    let mut surfaces = bodies.iter().filter(|it| it.face_keys.is_some());
    let body = surfaces.nth(index).expect("a surface");
    format!("cv:{}:{}:", body.key, body.face_keys.as_ref().unwrap()[0])
}

/// The place in mm of a CV of the first surface.
fn cv(rt: &mut Runtime, [u, v]: [usize; 2]) -> Place {
    let item = format!("{}{u}:{v}", owner(rt, 0));
    rt.vertex_place(&item).unwrap().map(|at| at * 10.0)
}

fn assert_at(rt: &mut Runtime, cell: [usize; 2], expected: Place) {
    let found = cv(rt, cell);
    let gap = oblikovati_foundation::Vec3::dist(found, expected);
    assert!(gap < 1e-6, "{cell:?}: expected {expected:?}, got {found:?}");
}

fn shifted(at: Place, by: Place) -> Place {
    oblikovati_foundation::Vec3::add(at, by)
}

fn type_line(rt: &mut Runtime, line: &str) {
    assert_eq!(rt.submit_repl_line(line).error, "", "{line}");
}

fn press(rt: &mut Runtime, is_down: bool, position: [i32; 2], shift: bool) -> bool {
    rt.try_route_transform_drag(&ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: is_down,
        position,
        modifiers: ViewportModifiers {
            shift,
            ..Default::default()
        },
    }))
}

fn drag(rt: &mut Runtime, pixels: i32, shift: bool) {
    let from = rt.end_pixel([0.5, 0.5, 0.0]).expect("in the view");
    let to = [from[0] + pixels, from[1]];
    assert!(press(rt, true, from, shift));
    let motion = ViewportInput::Motion {
        position: to,
        modifiers: Default::default(),
    };
    assert!(rt.try_route_transform_drag(&ViewportEvent::Input(motion)));
    assert!(press(rt, false, to, shift));
}

#[test]
fn an_absolute_entry_moves_the_centroid_and_a_relative_one_steps() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked(&[[1, 1], [2, 1]], &[]);
    assert!(
        rt.status_message()
            .ends_with("Enter unconstrained movement (x,y,z) (ABS):")
    );
    let [a, b] = [[1, 1], [2, 1]].map(|cell| cv(&mut rt, cell));
    type_line(&mut rt, "r 1 2 3");
    assert_at(&mut rt, [1, 1], shifted(a, [1.0, 2.0, 3.0]));
    type_line(&mut rt, "0 0 0");
    let half: Place = std::array::from_fn(|i| (a[i] - b[i]) / 2.0);
    assert_at(&mut rt, [1, 1], half);
    assert_at(&mut rt, [2, 1], half.map(|it| -it));
    rt.start_command("Edit.Undo").unwrap();
    assert_at(&mut rt, [1, 1], shifted(a, [1.0, 2.0, 3.0]));
}

/// FUNCTIONAL.md P3-5: a locked axis does not move.
#[test]
fn a_locked_axis_stays() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked(&[[1, 1]], &[]);
    let start = cv(&mut rt, [1, 1]);
    assert!(rt.edit_transform_panel("X", &PanelValue::Toggle(true)));
    type_line(&mut rt, "r 4");
    assert_at(&mut rt, [1, 1], shifted(start, [0.0, 4.0, 4.0]));
}

#[test]
fn a_turn_and_a_scale_go_about_the_pivot() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked(&[[1, 1], [2, 1]], &[("Transform", "Rotate")]);
    let [arm, pivot] = [[1, 1], [2, 1]].map(|cell| cv(&mut rt, cell));
    type_line(&mut rt, "0 0 180");
    let [x, y, z] = arm;
    assert_at(&mut rt, [1, 1], [2.0 * pivot[0] - x, 2.0 * pivot[1] - y, z]);
    assert_at(&mut rt, [2, 1], pivot);
    type_line(&mut rt, "0 0 180");
    for (field, option) in [("Transform", "Pivot"), ("Transform", "Scale")] {
        if option == "Scale" {
            type_line(&mut rt, "0 0 0");
        }
        rt.edit_transform_panel(field, &PanelValue::Choice(option.into()));
    }
    type_line(&mut rt, "2");
    assert_at(&mut rt, [1, 1], arm.map(|at| 2.0 * at));
    assert!(rt.submit_repl_line("0").error.contains("not 0"));
}

/// The patch is an arch, thus the normals at its two sides are different.
#[test]
fn parallel_uses_the_normal_of_the_active_cv_and_nuv_each_own_one() {
    let _lease = crate::test_context::acquire();
    let cells = [[1, 0], [1, 3], [0, 1], [3, 1]];
    let steps = |mode: &str| {
        let mut rt = picked(&cells, &[("Mode", mode)]);
        let before = cells.map(|cell| cv(&mut rt, cell));
        type_line(&mut rt, "5 0 0");
        let mut index = 0;
        cells.map(|cell| {
            let after = cv(&mut rt, cell);
            index += 1;
            oblikovati_foundation::Vec3::sub(after, before[index - 1])
        })
    };
    let dist = oblikovati_foundation::Vec3::dist;
    let [parallel, own] = ["Parallel", "NUV"].map(steps);
    for step in parallel.iter().chain(&own) {
        assert!((dist(*step, [0.0; 3]) - 5.0).abs() < 1e-6, "{step:?}");
    }
    assert!(parallel.iter().all(|it| dist(*it, parallel[3]) < 1e-6));
    assert!(dist(own[3], parallel[3]) < 1e-6);
    assert!(own.iter().any(|it| dist(*it, own[3]) > 1.0), "{own:?}");
}

#[test]
fn a_slide_ends_on_the_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked(&[[1, 1]], &[("Mode", "Slide")]);
    let key = owner(&mut rt, 0);
    let face: Vec<String> = key.split(':').map(str::to_owned).collect();
    let before = call_wire(&mut rt, "body.list", json!({}));
    assert!(before["bodies"].is_array());
    let moved = cv(&mut rt, [1, 1]);
    let face = [face[1].as_str(), face[2].as_str()];
    let near = moved.map(|it| it / 10.0).to_vec();
    let near = rt.evaluate_face(face, "closestPoint", near).unwrap();
    let on = rt.evaluate_face(face, "pointAtParam", near.u_vs.unwrap());
    let on: Place = on.unwrap().points.unwrap().try_into().unwrap();
    type_line(&mut rt, "0 0");
    assert_at(&mut rt, [1, 1], on.map(|it| it * 10.0));
}

/// FUNCTIONAL.md P3-3: the share is (1 - d / radius) squared.
#[test]
fn prop_mod_moves_the_near_cvs_less() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked(&[[1, 1]], &[("Transform", "Prop Mod")]);
    let radius = PanelValue::Expression("20 mm".into());
    assert!(rt.edit_transform_panel("Radius", &radius));
    let cells = [[1, 1], [1, 2], [3, 3]];
    let before = cells.map(|cell| cv(&mut rt, cell));
    type_line(&mut rt, "0 0 4");
    for (cell, at) in cells.into_iter().zip(before) {
        let gap = oblikovati_foundation::Vec3::dist(at, before[0]);
        let height = 4.0 * (1.0 - gap / 20.0).max(0.0).powi(2);
        assert_at(&mut rt, cell, shifted(at, [0.0, 0.0, height]));
    }
    drag(&mut rt, 500, true);
    let choices = rt.running_choices().unwrap();
    assert_eq!(rt.falloff_radius(&choices), Ok(25.0));
    assert_eq!(rt.selected_model_items().len(), 1);
}

#[test]
fn a_projection_goes_along_the_view_and_tells_about_a_miss() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked(&[[1, 1]], &[("Mode", "Project")]);
    assert!(
        rt.submit_repl_line("1 2 3")
            .error
            .contains("Pick target surface")
    );
    add_surface(&mut rt, [0.0; 4], -2.0);
    let [body, face] = {
        let own = owner(&mut rt, 1);
        let words: Vec<_> = own.split(':').map(str::to_owned).collect();
        [words[1].clone(), words[2].clone()]
    };
    let hit = oblikovati_api::wire::ViewportPickedEvent {
        body_key: body,
        face_key: face,
        ..Default::default()
    };
    (rt.current_camera.eye, rt.current_camera.target) = ([1.0, 1.0, 20.0], [1.0, 1.0, 0.0]);
    rt.current_camera.up = [0.0, 1.0, 0.0];
    let [x, y, _] = cv(&mut rt, [1, 1]);
    rt.project_cvs(&hit).unwrap();
    assert_at(&mut rt, [1, 1], [x, y, -20.0]);
    type_outside(&mut rt);
    let outside = cv(&mut rt, [1, 1]);
    rt.edit_transform_panel("Mode", &PanelValue::Choice("Project".into()));
    rt.project_cvs(&hit).unwrap();
    assert!(rt.status_message().contains("1 of 1 CVs are not over"));
    assert_at(&mut rt, [1, 1], outside);
}

fn type_outside(rt: &mut Runtime) {
    rt.edit_transform_panel("Mode", &PanelValue::Choice("XYZ".into()));
    type_line(rt, "500 0 0");
}

#[test]
fn a_drag_uses_the_sensitivity_and_a_click_changes_the_picks() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked(&[[1, 1]], &[("Mouse Sensitivity", "10")]);
    let start = cv(&mut rt, [1, 1]);
    drag(&mut rt, 50, false);
    assert_at(&mut rt, [1, 1], shifted(start, [5.0, 0.0, 0.0]));
    let at = cv(&mut rt, [1, 1]).map(|it| it / 10.0);
    let pixel = rt.end_pixel(at).expect("in the view");
    assert!(press(&mut rt, true, pixel, false) && press(&mut rt, false, pixel, false));
    assert!(rt.selected_model_items().is_empty());
}

#[test]
fn the_tool_needs_a_picked_cv_and_ends_with_escape() {
    let _lease = crate::test_context::acquire();
    let mut rt = picked(&[], &[]);
    assert!(rt.submit_repl_line("1 2 3").error.contains("pick CVs"));
    assert!(rt.transform_panel_is_open() && rt.pick_tool_runs());
    assert!(rt.commit_transform_panel(false));
    assert!(!rt.transform_panel_is_open() && !rt.pick_tool_runs());
    rt.start_command(COMMAND).unwrap();
    rt.escape_active_interaction();
    assert!(!rt.pick_tool_runs());
}
