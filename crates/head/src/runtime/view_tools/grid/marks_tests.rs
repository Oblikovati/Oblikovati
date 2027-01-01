// SPDX-License-Identifier: GPL-2.0-only
//! The labels and the corner grid on the live runtime (#4405).
use super::super::{CORNER as CORNER_FIELD, LABELS, SPACING};
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, frame, runtime_over_box};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The labels and the number of lines of the corner grid.
fn marks(rt: &Runtime) -> (Vec<String>, usize) {
    let mut commands = GuiCommandState::default();
    rt.draw_grid_marks(&mut commands);
    let (labels, lines): (Vec<_>, Vec<_>) = commands
        .gizmo_lines
        .into_iter()
        .partition(|(pixels, ..)| pixels.len() == 1);
    let labels = labels.into_iter().map(|(.., text)| text);
    (labels.collect(), lines.len())
}

fn set_grid(rt: &mut Runtime, fields: &[(&str, PanelValue)]) {
    rt.start_command("View.GridPreset").unwrap();
    frame(rt);
    for (field, value) in fields {
        change(rt, field, value.clone());
    }
    assert!(rt.commit_view_form(false));
}

#[test]
fn the_labels_are_coordinates_in_the_units_of_the_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let spacing = (SPACING, PanelValue::Text("10".into()));
    set_grid(&mut rt, std::slice::from_ref(&spacing));
    assert!(marks(&rt).0.is_empty(), "Labels is off at the start");
    set_grid(&mut rt, &[spacing, (LABELS, PanelValue::Toggle(true))]);
    let labels = marks(&rt).0;
    assert!(labels.contains(&"0".to_owned()), "{labels:?}");
    let values = labels.iter().map(|text| text.parse::<f64>().unwrap());
    assert!(values.clone().any(|value| value != 0.0), "{labels:?}");
    assert!(
        values.into_iter().all(|value| value % 10.0 == 0.0),
        "{labels:?}"
    );
}

#[test]
fn only_a_perspective_view_has_the_corner_grid() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    set_grid(&mut rt, &[]);
    rt.workspace.camera_mut().orthographic = true;
    assert_eq!(marks(&rt).1, 0);
    rt.workspace.camera_mut().orthographic = false;
    assert_eq!(marks(&rt).1, 10, "5 lines in each direction");
    set_grid(&mut rt, &[(CORNER_FIELD, PanelValue::Toggle(false))]);
    assert_eq!(marks(&rt).1, 0);
}

#[test]
fn near_labels_are_left_out() {
    let places = [0, 10, 39, 40, 85].map(|x| (x, [x, 0]));
    let kept: Vec<i32> = thinned(places.into_iter()).iter().map(|it| it.0).collect();
    assert_eq!(kept, [0, 40, 85]);
}

#[test]
fn the_corner_grid_follows_the_directions_of_the_plane() {
    let lines = corner_lines([100.0, 100.0], [[10.0, 0.0], [0.0, -5.0]]);
    assert_eq!(lines.len(), 10);
    assert!(lines.contains(&[[80, 110], [120, 110]]), "{lines:?}");
    assert!(lines.contains(&[[80, 110], [80, 90]]), "{lines:?}");
}
