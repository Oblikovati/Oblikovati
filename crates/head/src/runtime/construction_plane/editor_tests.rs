// SPDX-License-Identifier: GPL-2.0-only
//! The Construction Plane Editor on the live runtime (#4405).
use super::{super::WORLD, *};
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_box},
};
use oblikovati_api::wire::{METHOD_TRANSACTION_UNDO, METHOD_WORK_PLANES_CREATE};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The window over a part with a plane that is 1 cm above the XY plane.
fn running() -> (Runtime, String) {
    let mut rt = runtime_over_box();
    let plane = json!({ "kind": "plane-offset", "refs": ["origin/plane/xy"], "offset": "10 mm" });
    call_wire(&mut rt, METHOD_WORK_PLANES_CREATE, plane);
    frame(&mut rt);
    rt.start_command(EDITOR).unwrap();
    frame(&mut rt);
    let name = own_plane(&mut rt).expect("the new plane").name;
    (rt, name)
}

fn own_plane(rt: &mut Runtime) -> Option<WorkPlaneInfo> {
    let planes = rt.listed_planes().unwrap();
    planes.into_iter().find(|plane| !plane.is_origin)
}

fn press(rt: &mut Runtime, button: &str) {
    change(rt, button, PanelValue::Toggle(true));
    frame(rt);
}

fn choose(rt: &mut Runtime, row: &str) {
    change(rt, PLANE, PanelValue::Choice(row.into()));
}

fn height(rt: &Runtime) -> Option<f64> {
    rt.working_plane().map(|plane| plane.origin[2])
}

#[test]
fn activate_uses_the_axes_of_the_row() {
    let _lease = crate::test_context::acquire();
    let (mut rt, name) = running();
    assert_eq!(height(&rt), None);
    choose(&mut rt, &name);
    press(&mut rt, ACTIVATE);
    assert_eq!(height(&rt), Some(1.0));
    choose(&mut rt, WORLD_ROW);
    press(&mut rt, ACTIVATE);
    assert_eq!((height(&rt), rt.status_message.as_str()), (None, WORLD));
}

#[test]
fn the_default_planes_stay() {
    let _lease = crate::test_context::acquire();
    let (mut rt, _) = running();
    let count = rt.listed_planes().unwrap().len();
    choose(&mut rt, "XY Plane");
    press(&mut rt, DELETE);
    assert_eq!(rt.status_message, PROTECTED);
    assert_eq!(rt.listed_planes().unwrap().len(), count);
    let spec = rt.shell.property_panel().active_spec().unwrap();
    assert!(spec.disabled_fields.contains(NAME));
}

#[test]
fn a_deleted_plane_leaves_the_list_and_undo_gives_it_back() {
    let _lease = crate::test_context::acquire();
    let (mut rt, name) = running();
    choose(&mut rt, &name);
    press(&mut rt, ACTIVATE);
    press(&mut rt, DELETE);
    assert!(own_plane(&mut rt).is_none());
    assert_eq!(height(&rt), None);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(own_plane(&mut rt).is_some());
}

#[test]
fn ok_gives_the_name_the_distance_and_the_visibility_as_one_step() {
    let _lease = crate::test_context::acquire();
    let (mut rt, name) = running();
    choose(&mut rt, &name);
    let label = scalars(&own_plane(&mut rt).unwrap())
        .next()
        .unwrap()
        .label
        .clone();
    change(&mut rt, NAME, PanelValue::Text("datum".into()));
    change(&mut rt, &label, PanelValue::Expression("25 mm".into()));
    change(&mut rt, VISIBLE, PanelValue::Toggle(false));
    assert_eq!(own_plane(&mut rt).unwrap().name, name, "not before OK");
    assert!(rt.commit_head_owned_contextual_panel(false));
    let plane = own_plane(&mut rt).unwrap();
    assert_eq!((plane.name.as_str(), plane.visible), ("datum", false));
    assert!((plane.origin.unwrap()[2] - 2.5).abs() < 1e-9);
    assert!(!rt.plane_editor_is_open());
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(own_plane(&mut rt).unwrap().name, name);
}

#[test]
fn a_wrong_distance_keeps_the_window_open() {
    let _lease = crate::test_context::acquire();
    let (mut rt, name) = running();
    choose(&mut rt, &name);
    let label = scalars(&own_plane(&mut rt).unwrap())
        .next()
        .unwrap()
        .label
        .clone();
    change(&mut rt, &label, PanelValue::Expression("10 kg +".into()));
    assert!(rt.commit_head_owned_contextual_panel(false));
    assert!(rt.plane_editor_is_open());
    assert_ne!(rt.status_message, PROMPT);
}
