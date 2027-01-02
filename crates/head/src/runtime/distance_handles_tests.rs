// SPDX-License-Identifier: GPL-2.0-only
//! A drag of the arrow at the end of an extrusion changes its distance (#4432).

use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_rectangle},
};
use oblikovati_api::{types::ORTHOGRAPHIC_PROJECTION, wire::METHOD_VIEW_SET_CAMERA};
use oblikovati_gui::GuiAccessibleRole;
use oblikovati_viewport::ViewportModifiers;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Look from the front: the rectangle is a line, and the extrusion goes up from it.
fn extrude_from_the_front() -> Runtime {
    let mut rt = runtime_over_rectangle();
    let view = json!({
        "eye": [1, -20, 0], "target": [1, 0, 0], "up": [0, 0, 1], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    rt.start_command("Create.Extrude").expect("extrude");
    frame(&mut rt);
    let document = rt.workspace().active_document().unwrap();
    let sketch = document.as_part().unwrap().document().sketches().sketches()[0].id();
    let profile = vec![format!("sketch:{}/profile/0", sketch.0)];
    set(&mut rt, "profiles", PanelValue::Selection(profile));
    rt
}

fn set(rt: &mut Runtime, field: &str, value: PanelValue) {
    let field_id = field.to_owned();
    rt.handle_property_panel_event(&PropertyPanelEvent::FieldChanged { field_id, value });
    frame(rt);
}

fn value(rt: &Runtime, field: &str) -> PanelValue {
    let tool = rt.workspace().repl().active_tool().expect("the panel");
    tool.commit_values()[field].clone()
}

fn button(position: [i32; 2], pressed: bool) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn motion(position: [i32; 2]) -> ViewportEvent {
    let modifiers = ViewportModifiers::default();
    ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers,
    })
}

/// The labels of the arrows that the view shows.
fn labels(rt: &Runtime) -> Vec<String> {
    let mut commands = GuiCommandState::default();
    rt.apply_distance_handles(&mut commands);
    let labels = commands.gizmo_lines.into_iter().map(|(_, _, label)| label);
    labels.filter(|label| !label.is_empty()).collect()
}

fn pixel(rt: &Runtime, height: f64) -> [i32; 2] {
    rt.handle_pixel([1.0, 0.5, height]).expect("in the view")
}

#[test]
fn a_drag_of_the_arrow_changes_the_distance_and_its_text() {
    let _lease = crate::test_context::acquire();
    let mut rt = extrude_from_the_front();
    assert_eq!(labels(&rt), ["10 mm"]);
    let [from, to] = [1.0, 2.0].map(|height| pixel(&rt, height));
    assert!(rt.try_route_distance_handle(&button(from, true)));
    assert!(rt.try_route_distance_handle(&motion(to)));
    assert!(rt.try_route_distance_handle(&button(to, false)));
    let typed = value(&rt, "distance");
    let PanelValue::Expression(text) = &typed else {
        panic!("{typed:?}")
    };
    assert_eq!(labels(&rt), std::slice::from_ref(text));
    let size: f64 = text.trim_end_matches(" mm").parse().unwrap();
    assert!((size - 20.0).abs() < 0.5, "{text}");
    assert!(
        !rt.try_route_distance_handle(&motion(from)),
        "the drag ended"
    );
    assert_eq!(value(&rt, "distance"), typed);
}

/// The pointer can go from the panel to the arrow between two frames.
#[test]
fn a_fast_press_after_a_move_from_the_panel_takes_the_arrow() {
    let _lease = crate::test_context::acquire();
    let mut rt = extrude_from_the_front();
    let end = pixel(&rt, 1.0);
    rt.frame.navigation.gui_has_pointer = true;
    assert!(rt.try_route_distance_handle(&button(end, true)));
}

/// The field of the distance keeps its old text when it does not lose the keyboard.
#[test]
fn the_gui_gets_the_press_and_the_release_of_a_drag() {
    let _lease = crate::test_context::acquire();
    let mut rt = extrude_from_the_front();
    let end = pixel(&rt, 1.0);
    let events = [button(end, true), button(end, false)];
    let mut expected = Vec::new();
    for event in &events {
        expected.extend(crate::runtime::input_routing::viewport_event_to_gui(event));
    }
    assert_eq!(rt.route_viewport_events(&events), expected);
    assert!(!rt.holds_distance_handle());
}

/// Click the middle of the field "Distance", and type `text` over its value.
fn type_distance(rt: &mut Runtime, text: &str) {
    let mut widgets = rt.frame.accessible_widgets.iter();
    let field =
        widgets.find(|it| it.role == GuiAccessibleRole::TextInput && it.label == "Distance");
    let [left, top, right, bottom] = field.expect("the field").bounds.map(|it| it as i32);
    let middle = [(left + right) / 2, (top + bottom) / 2];
    let click = [motion(middle), button(middle, true), button(middle, false)];
    let keys = text.chars().map(ViewportInput::Text);
    for event in click.into_iter().chain(keys.map(ViewportEvent::Input)) {
        rt.push_viewport_event(event);
        frame(rt);
    }
    frame(rt);
}

/// The window draws slowly, thus one frame gets the press and the complete move. The field had the
/// keyboard, and wrote its old text over the new distance when it lost the keyboard (#4405).
#[test]
fn a_fast_drag_keeps_its_distance_after_a_typed_one() {
    let _lease = crate::test_context::acquire();
    let mut rt = extrude_from_the_front();
    type_distance(&mut rt, "8 mm");
    assert_eq!(labels(&rt), ["8 mm"]);
    let [from, to] = [0.8, 2.0].map(|height| pixel(&rt, height));
    for event in [
        motion(from),
        button(from, true),
        motion(to),
        button(to, false),
    ] {
        rt.push_viewport_event(event);
    }
    for _ in 0..5 {
        frame(&mut rt);
    }
    let [label] = &labels(&rt)[..] else {
        panic!("expected one arrow")
    };
    let size: f64 = label.trim_end_matches(" mm").parse().unwrap();
    assert!((size - 20.0).abs() < 0.5, "{label}");
    assert_eq!(
        value(&rt, "distance"),
        PanelValue::Expression(label.clone())
    );
}

#[test]
fn a_press_beside_the_arrow_is_not_for_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = extrude_from_the_front();
    let beside = pixel(&rt, 0.5);
    assert!(!rt.try_route_distance_handle(&button(beside, true)));
    assert!(!rt.try_route_distance_handle(&motion(pixel(&rt, 2.0))));
    assert_eq!(labels(&rt), ["10 mm"]);
}

#[test]
fn each_side_of_an_asymmetric_extrusion_has_its_text() {
    let _lease = crate::test_context::acquire();
    let mut rt = extrude_from_the_front();
    set(
        &mut rt,
        "direction",
        PanelValue::Choice("Asymmetric".into()),
    );
    set(&mut rt, "distance2", PanelValue::Expression("6 mm".into()));
    assert_eq!(labels(&rt), ["10 mm", "6 mm"]);
    rt.cancel_part_panel();
    frame(&mut rt);
    assert!(labels(&rt).is_empty(), "the panel is closed");
}

/// Two level surfaces that meet at x = 1 cm, and the open panel of their alignment.
fn align_two_surfaces() -> Runtime {
    let mut rt = runtime_over_rectangle();
    let bodies = [1.0, 0.0].map(|x| {
        let row = |y: f64| [0.0, 1.0, 2.0, 3.0].map(|part| [x + part / 3.0, y, 0.0]);
        let curves = [0.0, 0.3, 0.6, 0.9].map(row);
        let args = json!({ "uCurves": curves });
        let add = json!({ "kind": "networkSurface", "args": args });
        let made = call_wire(&mut rt, "features.add", add);
        format!("body:{}", made["id"])
    });
    rt.start_command("Surface.Align").expect("align");
    frame(&mut rt);
    set(&mut rt, "surfaces", PanelValue::Selection(bodies.into()));
    set(&mut rt, "continuity", PanelValue::Choice("G1".into()));
    rt
}

#[test]
fn a_drag_of_a_tangent_changes_the_scale_of_its_end_only() {
    let _lease = crate::test_context::acquire();
    let mut rt = align_two_surfaces();
    assert_eq!(labels(&rt), ["Tangent 1", "Tangent 1"]);
    let start = &rt.frame.distance_handles.shown[0];
    let along = |scale| {
        Vec3::add(
            start.base,
            Vec3::scale(start.direction, scale * start.length),
        )
    };
    let ends = [1.0, 2.0].map(|scale| rt.handle_pixel(along(scale)).unwrap());
    assert!(rt.try_route_distance_handle(&button(ends[0], true)));
    assert!(rt.try_route_distance_handle(&motion(ends[1])));
    assert!(rt.try_route_distance_handle(&button(ends[1], false)));
    let PanelValue::Expression(scale) = value(&rt, "tangentScaleStart") else {
        panic!("expected a scale")
    };
    let number: f64 = scale.parse().unwrap();
    assert!((number - 2.0).abs() < 0.05, "{scale}");
    let unchanged = PanelValue::Expression("1".into());
    assert_eq!(value(&rt, "tangentScaleEnd"), unchanged);
    assert_eq!(value(&rt, "differentEndScales"), PanelValue::Toggle(true));
    assert_eq!(
        labels(&rt),
        [format!("Tangent {scale}"), "Tangent 1".into()]
    );
}

#[test]
fn an_arrow_toward_the_viewer_gives_no_length() {
    let handle = Arrow {
        field: "distance",
        base: [0.0; 3],
        direction: [0.0, 0.0, 1.0],
        length: 1.0,
        ratio: 20.0,
        suffix: " mm",
        word: "",
        turn: None,
    };
    let ray = |direction| ViewRay {
        origin: [0.0, -5.0, 3.0],
        direction,
    };
    assert_eq!(length_at(&handle, &ray([0.0, 0.0, -1.0])), None);
    assert_eq!(length_at(&handle, &ray([0.0, 1.0, 0.0])), Some(3.0));
    // The arrow is one half of a symmetric extrusion, and a drag never gives zero.
    assert_eq!(dragged_distance(&handle, 3.0, 0.004), 60.0);
    assert!(dragged_distance(&handle, -3.0, 0.004) > 0.0);
}

#[test]
fn a_drag_goes_in_steps_that_are_not_smaller_than_a_pixel() {
    for (pixel, step) in [(0.03, 0.05), (0.1, 0.1), (0.15, 0.2), (0.7, 1.0)] {
        let found = step_for(pixel);
        assert!((found - step).abs() < 1.0e-12, "{pixel}: {found}"); // tol:metric
    }
}

fn turning_arrow() -> Arrow {
    Arrow {
        field: "factor",
        base: [1.0, 0.0, 0.0],
        direction: [1.0, 0.0, 0.0],
        length: 1.0,
        ratio: 1.0,
        suffix: "",
        word: "Scale ",
        turn: Some(Turn {
            field: "angle",
            axis: [0.0, 0.0, 1.0],
            rest: [1.0, 0.0, 0.0],
        }),
    }
}

/// The pointer gives the distance and the angle of a Rotational Scale (#4405).
#[test]
fn an_arrow_that_turns_follows_the_pointer_in_its_plane() {
    let down = ViewRay {
        origin: [1.0, 2.0, 9.0],
        direction: [0.0, 0.0, -1.0],
    };
    let (length, degrees) = turned_to(&turning_arrow(), &down).unwrap();
    assert!((length - 2.0).abs() < 1e-9 && (degrees - 90.0).abs() < 1e-9);
    let along_plane = ViewRay {
        direction: [0.0, 1.0, 0.0],
        ..down
    };
    assert!(turned_to(&turning_arrow(), &along_plane).is_none());
}

#[test]
fn a_zero_has_no_sign() {
    assert_eq!(size_text(-0.0, " deg"), "0 deg");
    assert_eq!(size_text(-0.0001, " deg"), "0 deg");
    assert_eq!(size_text(-2.5, " deg"), "-2.5 deg");
}
