// SPDX-License-Identifier: GPL-2.0-only
//! `features/sketch/point`: cross-sketch 2D point placement at a visible 3D sketch point location.
use super::super::super::{ApplicationWorld, diagnostics};
use cucumber::{given, then, when};
use oblikovati_viewport::{ViewportEvent, ViewportInput};

/// Saved 3D Sketch1 point in `point-on-face-unique-candidate.opd`: (-20, -12.5, 20) mm in cm.
const SPATIAL_POINT_CM: [f64; 3] = [-2.0, -1.25, 2.0];
const SKETCH2_POINT_CM: [f64; 2] = [-2.0, -1.25];

#[given("Sketch2 is being edited on a fixed plane coincident with the top planar face")]
fn edit_sketch2_on_top_face(world: &mut ApplicationWorld) {
    let center = world.run_in_window("Model", "Sketch2").center();
    let position = diagnostics::pointer_pixels(center);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: Default::default(),
    })]);
    world.double_click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("expected Sketch2 edit active");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("active document session");
    let sketch = session
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("Sketch2 in snapshot");
    assert_eq!(sketch.name(), "Sketch2", "expected Sketch2 to be active");
    world.expect_ready();
}

#[given("the saved 3D sketch point at (-20, -12.5, 20) mm on that face is visible")]
fn saved_3d_point_visible(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("active Sketch2 edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("active document session");
    let snapshot = session.snapshot();
    let has_point = snapshot.sketches.spatial_sketches().iter().any(|spatial| {
        spatial.visible()
            && spatial.points().iter().any(|point| {
                let d = [
                    point.position[0] - SPATIAL_POINT_CM[0],
                    point.position[1] - SPATIAL_POINT_CM[1],
                    point.position[2] - SPATIAL_POINT_CM[2],
                ];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() < 1e-4
            })
    });
    assert!(
        has_point,
        "expected visible saved 3D sketch point at (-20, -12.5, 20) mm"
    );
    let overlays = world.app().owner.datum_overlay_for_test();
    let has_overlay = overlays.axes.iter().any(|axis| {
        let [start, end] = axis.endpoints;
        let mid = [
            (start[0] + end[0]) * 0.5,
            (start[1] + end[1]) * 0.5,
            (start[2] + end[2]) * 0.5,
        ];
        let d = [
            mid[0] - SPATIAL_POINT_CM[0],
            mid[1] - SPATIAL_POINT_CM[1],
            mid[2] - SPATIAL_POINT_CM[2],
        ];
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt() < 0.25
    });
    assert!(
        has_overlay,
        "expected visible 3D sketch point marker overlay at (-20, -12.5, 20) mm"
    );
}

#[when("the user clicks the point's viewport location")]
fn click_shared_point_location(world: &mut ApplicationWorld) {
    let pixel = world.sketch_pixel_of(SKETCH2_POINT_CM);
    world.hover(pixel);
    world.sketch_click(pixel);
    world.pump(Vec::new());
}

#[when("presses Escape")]
fn press_escape_short(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
}

#[then(expr = "a pick cue identifies {string}")]
fn pick_cue_identifies(world: &mut ApplicationWorld, expected: String) {
    if let Some(cue) = world.state().sketch_pick_cue {
        assert!(
            cue.text.contains(&expected),
            "expected pick cue containing {expected:?}, got {:?}",
            cue.text
        );
        return;
    }
    let cue = world
        .app()
        .owner
        .part_overlap_state_for_test()
        .cue
        .or_else(|| world.state().spatial_line.and_then(|s| s.pick_cue))
        .unwrap_or_else(|| panic!("expected active pick cue containing {expected:?}"));
    assert!(
        cue.contains(&expected),
        "expected pick cue containing {expected:?}, got {cue:?}"
    );
}

#[then("the pick cue closes")]
fn pick_cue_closes(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_pick_cue.is_none(),
        "expected pick cue to close, still saw {:?}",
        world.state().sketch_pick_cue
    );
}

#[then("the placed sketch point remains visible at the shared viewport location")]
fn placed_point_remains_at_shared_location(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let placed = geometry.points().iter().find(|point| {
        (point.position[0] - SKETCH2_POINT_CM[0]).hypot(point.position[1] - SKETCH2_POINT_CM[1])
            < 0.15
    });
    assert!(
        placed.is_some(),
        "expected placed 2D sketch point near {SKETCH2_POINT_CM:?}, saw {:?}",
        geometry
            .points()
            .iter()
            .map(|point| point.position)
            .collect::<Vec<_>>()
    );
}
