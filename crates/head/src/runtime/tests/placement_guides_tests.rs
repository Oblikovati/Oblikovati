// SPDX-License-Identifier: GPL-2.0-only
//! The guides of the 3D Line command and their keys (#4430). The view looks along Z.

use super::part_panel_picks_tests::{click_at, frame, runtime_over_box};
use crate::runtime::{DesktopRuntime, work_overlay::WorkOverlay};
use oblikovati_viewport::{ViewportModifiers, ViewportPhysicalKey as Key};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn line_runtime() -> Runtime {
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Line").expect("3D Line");
    frame(&mut rt);
    rt
}

fn switch_plane(rt: &mut Runtime) {
    let shift = ViewportModifiers {
        shift: true,
        ..Default::default()
    };
    assert!(rt.route_physical_key(Key::Space, shift, true));
}

fn toggle_ortho(rt: &mut Runtime) {
    let control = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    assert!(rt.route_physical_key(Key::R, control, true));
}

fn overlay(rt: &mut Runtime) -> WorkOverlay {
    rt.take_work_overlay().expect("a new overlay")
}

/// The normal axes of the markers with the amber color.
fn amber(overlay: &WorkOverlay) -> Vec<usize> {
    let is_amber = |it: &usize| overlay.planes[*it].fill.r > 0.9;
    (0..3).filter(is_amber).collect()
}

#[test]
fn the_guides_are_in_the_view_only_while_line_is_active() {
    let _lease = crate::test_context::acquire();
    let mut rt = line_runtime();
    let shown = overlay(&mut rt);
    assert_eq!((shown.planes.len(), shown.lines.len()), (3, 5));
    rt.escape_active_interaction();
    let after = overlay(&mut rt);
    assert_eq!((after.planes.len(), after.lines.len()), (0, 0));
}

/// The origin of the triad must follow the last point of the arc also (arc:11).
#[test]
fn the_guides_of_an_arc_are_at_its_last_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command("Sketch3D.Arc").expect("3D Arc");
    frame(&mut rt);
    let first = overlay(&mut rt);
    assert_eq!((first.planes.len(), first.lines.len()), (3, 5));
    click_at(&mut rt, [3.0, 0.5]);
    frame(&mut rt);
    let next = overlay(&mut rt);
    let moved = next.planes[0].corners[0][0] - first.planes[0].corners[0][0];
    // The click has the place of its pixel.
    assert!((moved - 3.0).abs() < 0.02, "{moved}");
    rt.escape_active_interaction();
    rt.escape_active_interaction();
    assert!(overlay(&mut rt).planes.is_empty());
}

#[test]
fn shift_space_selects_each_plane_and_comes_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = line_runtime();
    let initial = overlay(&mut rt);
    assert!(amber(&initial).is_empty());
    let steps = [2, 0, 1].map(|normal| {
        switch_plane(&mut rt);
        let step = overlay(&mut rt);
        assert_eq!(amber(&step), [normal]);
        step
    });
    assert!(steps[0].lines != steps[1].lines, "the guide lines turn");
    switch_plane(&mut rt);
    assert_eq!(overlay(&mut rt), initial);
}

#[test]
fn control_r_hides_the_guide_lines_and_the_triad_gets_dashes() {
    let _lease = crate::test_context::acquire();
    let mut rt = line_runtime();
    let initial = overlay(&mut rt);
    toggle_ortho(&mut rt);
    let hidden = overlay(&mut rt);
    assert_eq!(hidden.lines.len(), 3);
    assert!(hidden.lines.iter().all(|line| !line.selected));
    toggle_ortho(&mut rt);
    assert_eq!(overlay(&mut rt), initial);
}

#[test]
fn a_plane_that_the_view_shows_as_a_line_takes_no_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = line_runtime();
    switch_plane(&mut rt);
    switch_plane(&mut rt);
    click_at(&mut rt, [3.0, 0.5]);
    assert!(rt.sketch3d_panels.selector_picks("points").is_empty());
    let status = rt.status_message();
    assert!(status.contains("YZ plane as a line"), "{status}");
}

#[test]
fn the_keys_of_the_guides_also_work_from_the_length_field() {
    let _lease = crate::test_context::acquire();
    let mut rt = line_runtime();
    click_at(&mut rt, [3.0, 0.5]);
    frame(&mut rt);
    let _at_the_first_point = rt.take_work_overlay();
    rt.frame.want_text_input = true;
    switch_plane(&mut rt);
    assert_eq!(amber(&overlay(&mut rt)), [2]);
}

#[test]
fn a_new_line_command_starts_with_the_plane_that_faces_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = line_runtime();
    switch_plane(&mut rt);
    rt.escape_active_interaction();
    rt.start_command("Sketch3D.Line").expect("3D Line");
    assert!(amber(&overlay(&mut rt)).is_empty());
}
