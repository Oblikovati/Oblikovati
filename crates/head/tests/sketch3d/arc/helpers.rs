// SPDX-License-Identifier: GPL-2.0-only
//! Wayland-safe input, flyout, projection, and inspection helpers for 3D Sketch Arc BDD.
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::{SpatialSketch, SpatialSketchArc};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

pub(super) fn wayland_click(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

pub(super) fn wayland_right_click(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

pub(super) fn project_model_pixel(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"))
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    wayland_click(world, pixel);
}

pub(super) fn right_click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    wayland_right_click(world, pixel);
}

pub(super) fn press_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    let modifiers = ViewportModifiers::default();
    let down = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: true,
        command: None,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: false,
        command: None,
        modifiers,
    });
    world.pump(vec![down, up]);
    world.pump(Vec::new());
}

pub(super) fn spatial_state(world: &mut ApplicationWorld) -> GuiSpatialLineState {
    world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch state")
}

pub(super) fn active_spatial_sketch(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

pub(super) fn dispatch_spatial(world: &mut ApplicationWorld, action: GuiSpatialSketchAction) {
    world.app().owner.dispatch_spatial_action_for_test(action);
    world.pump(Vec::new());
}

pub(super) fn orient_front_view(world: &mut ApplicationWorld) {
    let current = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    let front = crate::view_orientation::oriented(
        &current,
        oblikovati_gui::GuiOrientCommand::Face(oblikovati_gui::GuiCubeFace::Front),
    );
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, front).unwrap();
    world.pump(Vec::new());
}

pub(super) fn click_start_3d_sketch(world: &mut ApplicationWorld) {
    let squeezed = super::super::world::squeezed("Start 3D Sketch");
    for _ in 0..8 {
        world.pump(Vec::new());
        let button = world
            .run_in_window("##application-ribbon", "Start2DSketch")
            .clone();
        let arrow = world
            .frame
            .runs
            .iter()
            .filter(|run| run.list == button.list && matches!(run.text.as_str(), "▼" | "v"))
            .filter(|run| {
                run.minimum[0] > button.maximum[0]
                    && run.minimum[0] - button.maximum[0] < 40.0
                    && (run.center()[1] - button.center()[1]).abs() < 40.0
            })
            .min_by(|a, b| a.minimum[0].total_cmp(&b.minimum[0]))
            .unwrap_or_else(|| panic!("expected Start 2D Sketch drop-down arrow"))
            .center();
        wayland_click(world, diagnostics::pointer_pixels(arrow));
        if let Some(item) = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|run| {
                run.list != button.list && super::super::world::squeezed(&run.text) == squeezed
            })
            .map(|run| run.center())
        {
            wayland_click(world, diagnostics::pointer_pixels(item));
            if world.state().active_spatial_sketch.is_some() {
                orient_front_view(world);
                return;
            }
        }
    }
    panic!("expected Start 3D Sketch to activate 3D sketch");
}

pub(super) fn click_arc_flyout_arrow(world: &mut ApplicationWorld) {
    for _ in 0..8 {
        world.pump(Vec::new());
        let button = world.run_in_window("##application-ribbon", "Arc").clone();
        let arrow = world
            .frame
            .runs
            .iter()
            .filter(|run| run.list == button.list && matches!(run.text.as_str(), "▼" | "v"))
            .filter(|run| {
                run.minimum[0] >= button.maximum[0] - 4.0
                    && run.minimum[0] - button.maximum[0] < 96.0
                    && (run.center()[1] - button.center()[1]).abs() < 64.0
            })
            .min_by(|a, b| a.minimum[0].total_cmp(&b.minimum[0]))
            .unwrap_or_else(|| {
                panic!(
                    "expected Arc flyout arrow in 3D Sketch Draw panel, saw {}",
                    world.text()
                )
            })
            .center();
        wayland_click(world, diagnostics::pointer_pixels(arrow));
        if world.text().contains("ArcThreePoint") || world.text().contains("Arc Three Point") {
            return;
        }
    }
    panic!(
        "expected Arc flyout menu to open with Arc Three Point / Arc Center Point, saw {}",
        world.text()
    );
}

pub(super) fn click_arc_flyout_choice(world: &mut ApplicationWorld, label: &str) {
    let squeezed = super::super::world::squeezed(label);
    for attempt in 0..8 {
        if attempt > 0 {
            click_arc_flyout_arrow(world);
        }
        if let Some(item) = world
            .frame
            .runs
            .iter()
            .rev()
            .find(|run| super::super::world::squeezed(&run.text) == squeezed)
            .map(|run| run.center())
        {
            wayland_click(world, diagnostics::pointer_pixels(item));
            if spatial_state(world).arc_mode.is_some() {
                return;
            }
        }
    }
    panic!(
        "expected {label:?} in Arc flyout to activate 3D Arc tool, saw {}",
        world.text()
    );
}

pub(super) fn first_arc(world: &mut ApplicationWorld) -> (SpatialSketch, SpatialSketchArc) {
    let sketch = active_spatial_sketch(world);
    let arc = *sketch.arcs().last().expect("expected a 3D arc in sketch");
    (sketch, arc)
}

pub(super) fn arc_body_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, arc) = first_arc(world);
    let (center, start, _) = sketch.arc_points(&arc).expect("arc points");
    arc.point_at_fraction(center, start, 0.5)
}

pub(super) fn arc_center_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, arc) = first_arc(world);
    sketch.arc_points(&arc).expect("arc points").0
}

pub(super) fn arc_start_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, arc) = first_arc(world);
    sketch.arc_points(&arc).expect("arc points").1
}

pub(super) fn expect_status_prompt(world: &mut ApplicationWorld, expected: &str) {
    let bar = super::super::world::squeezed(&world.window_text("##status-bar"));
    let want = super::super::world::squeezed(expected);
    assert!(
        bar.contains(&want),
        "expected status prompt {expected:?}, saw {:?}",
        world.window_text("##status-bar")
    );
}

pub(super) fn create_three_point_arc_in_open_space(world: &mut ApplicationWorld) {
    click_arc_flyout_arrow(world);
    click_arc_flyout_choice(world, "Arc Three Point");
    click_model_point(world, [1.0, 0.0, 0.0]);
    click_model_point(world, [3.0, 0.0, 0.0]);
    click_model_point(world, [2.0, 1.0, 0.0]);
    // End arc placement cleanly (clear pick cue if present, then exit tool).
    for _ in 0..2 {
        if spatial_state(world).arc_mode.is_none() {
            break;
        }
        press_key(world, ViewportPhysicalKey::Escape);
    }
    assert!(spatial_state(world).arc_mode.is_none());
    assert!(!active_spatial_sketch(world).arcs().is_empty());
}
