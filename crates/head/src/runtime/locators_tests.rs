// SPDX-License-Identifier: GPL-2.0-only
//! The tools that measure, on the live runtime (#4405).
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_rectangle},
};
use crate::runtime::{DesktopRuntime, model_selection::tool_clicks::ToolPick};
use oblikovati_command_core::{OriginItem, PanelControlSpec, PanelValue};
use oblikovati_gui::GuiBrowserChoice;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

pub(super) type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const DISTANCE: &str = "Inspect.MeasureDistance";

fn runtime_with_line() -> Runtime {
    let mut rt = runtime_over_rectangle();
    let args = json!({ "shape": "line", "points": [[0, 0, 0], [1, 0, 0]] });
    let add = json!({ "kind": "keypointCurve", "args": args });
    call_wire(&mut rt, "features.add", add);
    frame(&mut rt);
    rt
}

pub(super) fn click(rt: &mut Runtime, at: [f64; 3]) {
    let pixel = rt.badge_pixel(at).expect("a place in the view");
    assert!(rt.try_route_locator_click(pixel));
    frame(rt);
}

pub(super) fn labels(rt: &Runtime) -> Vec<String> {
    let lines = rt.build_frame_commands().backed_labels.into_iter();
    let labels = lines.map(|(_, _, label)| label);
    labels.filter(|label| !label.is_empty()).collect()
}

pub(super) fn measured() -> Runtime {
    let mut rt = runtime_with_line();
    rt.start_command(DISTANCE).unwrap();
    assert_eq!(rt.status_message(), "Select the first point");
    click(&mut rt, [0.0; 3]);
    assert_eq!(rt.status_message(), "Select the second point");
    click(&mut rt, [1.0, 0.0, 0.0]);
    rt
}

pub(super) fn step(rt: &mut Runtime, redo: bool) {
    let part = rt.workspace().active_document_id().unwrap();
    let done = if redo {
        rt.workspace.redo(part)
    } else {
        rt.workspace.undo(part)
    };
    done.unwrap();
    frame(rt);
}

fn runtime_with_sides(far: f64) -> Runtime {
    let mut rt = runtime_over_rectangle();
    for start in [0.0, far] {
        let row = |y: f64| [start, start + 1.0, start + 2.0].map(|x| [x, y, 0.0]);
        let args = json!({ "uCurves": [row(0.0), row(1.0), row(2.0)] });
        call_wire(
            &mut rt,
            "features.add",
            json!({ "kind": "networkSurface", "args": args }),
        );
    }
    frame(&mut rt);
    rt.start_command("Inspect.SurfaceContinuity").unwrap();
    click(&mut rt, [0.6, 0.7, 0.0]);
    click(&mut rt, [far + 1.4, 0.7, 0.0]);
    rt
}

pub(super) fn kept(rt: &Runtime) -> usize {
    let part = rt.workspace().active_document().unwrap().as_part().unwrap();
    part.document().locator_names().len()
}

#[test]
fn a_check_without_a_shared_edge_tells_the_reason_and_leaves_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_sides(3.0);
    assert!(rt.commit_locator_panel(false));
    assert_eq!(rt.status_message(), "No shared edges within tolerance");
    assert_eq!(kept(&rt), 0);
}

#[test]
fn the_labels_of_one_station_are_below_each_other() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_sides(2.0);
    rt.edit_locator_panel("Show Max Labels", &PanelValue::Toggle(true));
    frame(&mut rt);
    let lines = rt.build_frame_commands().backed_labels.into_iter();
    let largest = lines.filter(|(_, _, label)| label.starts_with("Largest"));
    let places: Vec<_> = largest.map(|(path, _, _)| path[0]).collect();
    assert_eq!(places.len(), 3);
    let is_free = |pair: &[[i32; 2]]| (pair[0][1] - pair[1][1]).abs() >= 18;
    assert!(places.windows(2).all(is_free), "{places:?}");
}

/// The second of three labels goes with the pointer, and it does not jump to the first line.
#[test]
fn a_label_below_a_label_moves_from_its_own_line() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_sides(2.0);
    rt.edit_locator_panel("Show Max Labels", &PanelValue::Toggle(true));
    assert!(rt.commit_locator_panel(false));
    frame(&mut rt);
    let place = |rt: &Runtime| {
        let mut lines = rt.build_frame_commands().backed_labels.into_iter();
        let label = lines.find(|(_, _, label)| label.starts_with("Largest Angle"));
        label.unwrap().0[0]
    };
    let start = place(&rt);
    rt.start_command("Inspect.MoveLocator").unwrap();
    let pressed = [start[0] + 30, start[1] + 15];
    assert!(rt.press_locator_label(pressed));
    rt.release_locator_label([pressed[0] + 50, pressed[1] - 40]);
    frame(&mut rt);
    let end = place(&rt);
    let off = [end[0] - start[0] - 50, end[1] - start[1] + 40];
    assert!(off.iter().all(|it| it.abs() <= 1), "{start:?} to {end:?}");
}

#[test]
fn a_check_without_persistence_goes_with_its_tool() {
    let _lease = crate::test_context::acquire();
    for persists in [true, false] {
        let mut rt = runtime_with_sides(2.0);
        rt.edit_locator_panel("Locator Persistence", &PanelValue::Toggle(persists));
        assert!(rt.commit_locator_panel(false));
        assert_eq!(kept(&rt), usize::from(persists));
    }
}

#[test]
fn all_locators_go_in_one_step_and_cancel_deletes_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    click(&mut rt, [0.0; 3]);
    click(&mut rt, [1.0, 0.0, 0.0]);
    rt.start_command("Inspect.DeleteLocators").unwrap();
    assert_eq!(kept(&rt), 2);
    let before = steps(&mut rt);
    assert!(rt.cancel_head_contextual_panel());
    assert_eq!((kept(&rt), steps(&mut rt)), (2, before));
    rt.start_command("Inspect.DeleteLocators").unwrap();
    change(&mut rt, "Distance", PanelValue::Toggle(false));
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert_eq!(kept(&rt), 2, "the type is off");
    assert!(rt.status_message().contains("Nothing to delete"));
    change(&mut rt, "Distance", PanelValue::Toggle(true));
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert_eq!((kept(&rt), steps(&mut rt)), (0, before + 1));
    step(&mut rt, false);
    assert_eq!(kept(&rt), 2);
}

/// The tool starts with all surfaces. In the other mode each click adds a surface to one locator.
#[test]
fn a_curvature_check_measures_all_surfaces_or_the_selected_ones() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_sides(2.0);
    assert!(rt.commit_locator_panel(false));
    let before = kept(&rt);
    rt.start_command("Inspect.MinMaxCurvature").unwrap();
    frame(&mut rt);
    let is_shown = |rt: &Runtime| labels(rt).contains(&"constant: 0/mm".to_owned());
    assert!(is_shown(&rt), "{:?}", labels(&rt));
    click(&mut rt, [0.6, 0.7, 0.0]);
    rt.edit_locator_panel("scope", &PanelValue::Choice("Active".into()));
    frame(&mut rt);
    assert_eq!(rt.status_message(), "Select surfaces");
    assert!(!is_shown(&rt), "{:?}", labels(&rt));
    click(&mut rt, [0.6, 0.7, 0.0]);
    click(&mut rt, [3.4, 0.7, 0.0]);
    assert!(is_shown(&rt), "{:?}", labels(&rt));
    assert_eq!(kept(&rt), before);
    assert!(rt.commit_locator_panel(false));
    assert_eq!(kept(&rt), before + 1);
}

/// The panel shows the kept options, and OK makes one step. A look without a change makes none.
#[test]
fn a_double_click_on_a_label_opens_its_locator_for_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    assert!(rt.commit_locator_panel(false));
    frame(&mut rt);
    let before = steps(&mut rt);
    let lines = rt.build_frame_commands().backed_labels;
    let [x, y] = lines.iter().find(|line| line.2 == "10 mm").unwrap().0[0];
    let on_text = [x + 20, y + 15];
    assert!(!rt.try_route_locator_click(on_text), "one click");
    assert!(rt.try_route_locator_click(on_text));
    assert!(rt.locator_panel_is_open());
    rt.edit_locator_panel("prefix", &PanelValue::Toggle(true));
    frame(&mut rt);
    assert_eq!(labels(&rt), ["Distance: 10 mm"]);
    assert_eq!(steps(&mut rt), before);
    assert!(rt.commit_locator_panel(false));
    frame(&mut rt);
    assert_eq!((kept(&rt), steps(&mut rt)), (1, before + 1));
    let id = rt.frame.locators.drawn[0].row.id;
    let choice = GuiBrowserChoice::EditLocator(id);
    rt.locator_choice(&choice).unwrap().unwrap();
    assert!(rt.commit_locator_panel(false));
    assert_eq!(steps(&mut rt), before + 1);
    step(&mut rt, false);
    assert_eq!(labels(&rt), ["10 mm"]);
}

/// A drag of the marker is one step, and it does not measure a second curve.
#[test]
fn the_marker_of_an_arc_length_follows_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    rt.start_command("Inspect.MeasureArcLength").unwrap();
    let place = [0.3, 0.0, 0.0];
    click(&mut rt, place);
    let before = steps(&mut rt);
    let [from, to] = [place, [0.7, 0.0, 0.0]].map(|at| rt.badge_pixel(at).unwrap());
    let partial = |rt: &Runtime| {
        let label = labels(rt).remove(0);
        let number = label.strip_prefix("Partial Length: ").unwrap();
        number.trim_end_matches(" mm").parse::<f64>().unwrap()
    };
    assert!(rt.try_route_locator_click(from));
    rt.drag_locator_marker(to);
    let held = partial(&rt);
    assert!((held - 7.0).abs() < 0.2, "{held} mm while the user drags");
    assert_eq!(steps(&mut rt), before);
    rt.release_locator_marker();
    frame(&mut rt);
    assert_eq!(partial(&rt), held);
    assert_eq!((steps(&mut rt), kept(&rt)), (before + 1, 1));
}

#[test]
fn unpick_forgets_the_edge_and_next_keeps_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_sides(2.0);
    rt.start_command("Inspect.AngularDeviation").unwrap();
    let before = kept(&rt);
    let unpick_is_enabled = |rt: &Runtime| {
        let spec = rt.shell.property_panel().active_spec().unwrap();
        let mut controls = spec.sections.iter().flat_map(|section| &section.controls);
        controls.any(
            |it| matches!(it, PanelControlSpec::Button { id, enabled: true, .. } if id == "unpick"),
        )
    };
    let on_edge = [2.0, 0.7, 0.0];
    click(&mut rt, on_edge);
    assert!(unpick_is_enabled(&rt));
    rt.edit_locator_panel("unpick", &PanelValue::Toggle(true));
    assert!(!unpick_is_enabled(&rt));
    rt.edit_locator_panel("next", &PanelValue::Toggle(true));
    assert_eq!(kept(&rt), before, "nothing is selected");
    click(&mut rt, on_edge);
    rt.edit_locator_panel("next", &PanelValue::Toggle(true));
    assert_eq!(kept(&rt), before + 1);
    assert!(rt.locator_panel_is_open() && !unpick_is_enabled(&rt));
}

#[test]
fn two_clicks_measure_and_the_prefix_changes_the_label_at_once() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    assert_eq!(labels(&rt), ["10 mm"]);
    change(&mut rt, "prefix", PanelValue::Toggle(true));
    frame(&mut rt);
    assert_eq!(labels(&rt), ["Distance: 10 mm"]);
    assert!(rt.commit_head_owned_contextual_panel(false));
    frame(&mut rt);
    assert_eq!(labels(&rt), ["Distance: 10 mm"], "OK keeps the value");
}

/// The line of a click beside the middle of the view is not parallel to the view.
#[test]
fn a_projected_length_uses_the_direction_of_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    rt.start_command(DISTANCE).unwrap();
    change(&mut rt, "mode", PanelValue::Choice("Projected".into()));
    for at in [[0.0; 3], [1.0, 0.0, 0.0]] {
        click(&mut rt, at);
    }
    let camera = &rt.current_camera;
    let view: Vec<f64> = (0..3).map(|i| camera.target[i] - camera.eye[i]).collect();
    let length = view.iter().map(|part| part * part).sum::<f64>().sqrt();
    let expected = 10.0 * (1.0 - (view[0] / length).powi(2)).sqrt();
    let label = labels(&rt).remove(0);
    let shown: f64 = label.trim_end_matches(" mm").parse().unwrap();
    assert!((shown - expected).abs() < 0.01, "{label}, not {expected}");
}

pub(super) fn steps(rt: &mut Runtime) -> usize {
    let part = rt.workspace().active_document_id().unwrap();
    let undone = std::iter::from_fn(|| rt.workspace.undo(part).ok()).count();
    for _ in 0..undone {
        rt.workspace.redo(part).unwrap();
    }
    undone
}

#[test]
fn a_new_locator_is_one_step_of_the_history() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    assert!(rt.commit_head_owned_contextual_panel(false));
    step(&mut rt, false);
    assert!(labels(&rt).is_empty());
    step(&mut rt, true);
    assert_eq!(labels(&rt), ["10 mm"]);
}

#[test]
fn cancel_after_the_last_click_leaves_no_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    let before = steps(&mut rt);
    rt.start_command(DISTANCE).unwrap();
    for at in [[0.0; 3], [1.0, 0.0, 0.0]] {
        click(&mut rt, at);
    }
    change(&mut rt, "prefix", PanelValue::Toggle(true));
    assert_eq!(labels(&rt), ["Distance: 10 mm"]);
    assert!(rt.cancel_head_contextual_panel());
    frame(&mut rt);
    assert!(labels(&rt).is_empty());
    assert_eq!(steps(&mut rt), before);
}

#[test]
fn the_next_measurement_and_another_command_keep_the_finished_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    let before = steps(&mut rt);
    click(&mut rt, [1.0, 0.0, 0.0]);
    assert_eq!(steps(&mut rt), before + 1);
    click(&mut rt, [0.0; 3]);
    rt.start_command("Inspect.MeasureRadius").unwrap();
    frame(&mut rt);
    assert_eq!(steps(&mut rt), before + 2);
    assert_eq!(labels(&rt), ["10 mm", "10 mm"]);
}

#[test]
fn an_annotation_shows_its_words_beside_its_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    rt.start_command("Inspect.Annotate").unwrap();
    click(&mut rt, [0.0; 3]);
    change(&mut rt, "text", PanelValue::Text("datum A".into()));
    assert!(rt.commit_head_owned_contextual_panel(false));
    frame(&mut rt);
    let lines = rt.build_frame_commands().backed_labels;
    let note = lines.iter().find(|line| line.2 == "datum A").unwrap();
    let at = rt.badge_pixel([0.0; 3]).unwrap();
    assert!(
        note.0.len() == 2 && note.0[1] == at && note.0[0] != at,
        "{note:?}"
    );
}

#[test]
fn a_tool_without_options_opens_no_panel_and_escape_ends_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    rt.start_command("Inspect.MeasureRadius").unwrap();
    assert!(!rt.locator_panel_is_open());
    assert!(
        rt.status_message()
            .starts_with("Select curve to get radius")
    );
    click(&mut rt, [0.5, 0.0, 0.0]);
    assert_eq!(labels(&rt), ["infinity"]);
    assert!(rt.end_locator_tool());
    frame(&mut rt);
    assert_eq!(labels(&rt), ["infinity"]);
}

/// The first item is a row of the browser, and the second one is a click in the view.
#[test]
fn a_plane_row_of_the_browser_goes_to_the_tool_that_waits_for_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    let plane = GuiBrowserChoice::Origin(OriginItem::YzPlane);
    let pick = ToolPick::Row(&plane);
    assert!(rt.take_pick_for_open_tool(pick).is_none(), "no tool waits");
    rt.start_command("Inspect.PlaneDeviation").unwrap();
    assert!(matches!(rt.take_pick_for_open_tool(pick), Some(Ok(()))));
    click(&mut rt, [0.5, 0.0, 0.0]);
    assert_eq!(labels(&rt), ["Min: 0 mm", "Mean: 5 mm", "Max: 10 mm"]);
    change(&mut rt, "Mean", PanelValue::Toggle(false));
    assert_eq!(labels(&rt), ["Min: 0 mm", "Max: 10 mm"]);
    assert!(rt.commit_head_owned_contextual_panel(false));
    frame(&mut rt);
    assert_eq!(labels(&rt), ["Min: 0 mm", "Max: 10 mm"]);
}

/// The prompt of Curve to Curve offers this. A click on a curve does not open a locator.
#[test]
fn a_click_on_a_label_opens_its_locator_while_the_first_curve_is_missing() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    assert!(rt.commit_locator_panel(false));
    frame(&mut rt);
    rt.start_command("Inspect.CurveDeviation").unwrap();
    assert!(rt.status_message().contains("pick another locator"));
    frame(&mut rt);
    let lines = rt.build_frame_commands().backed_labels;
    let [x, y] = lines.iter().find(|line| line.2 == "10 mm").unwrap().0[0];
    assert!(rt.try_route_locator_click([x + 20, y + 15]));
    let id = rt.frame.locators.drawn[0].row.id;
    assert_eq!(rt.edited_locator(), Some(id));
    assert_eq!(kept(&rt), 1);
}
