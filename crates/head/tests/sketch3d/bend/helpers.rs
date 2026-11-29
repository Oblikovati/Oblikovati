// SPDX-License-Identifier: GPL-2.0-only
//! Wayland-safe input, camera framing, projection, and inspection helpers for 3D Sketch Bend BDD.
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
    world.pump(vec![motion]);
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
    world.pump(vec![motion]);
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

pub(super) fn frame_front_view(world: &mut ApplicationWorld, target: [f64; 3], distance: f64) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = target;
    cam.eye = [target[0], target[1], target[2] + distance];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

pub(super) fn click_start_3d_sketch_named(world: &mut ApplicationWorld, name: &str) {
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
                let doc = active_doc(world);
                world
                    .app()
                    .owner
                    .rename_active_spatial_sketch_for_test(doc, name);
                frame_front_view(world, [0.0, 0.0, 0.0], 14.0);
                return;
            }
        }
    }
    panic!("expected Start 3D Sketch to activate 3D sketch {name:?}");
}

pub(super) fn click_bend_button(world: &mut ApplicationWorld) {
    let center = world.run_in_window("##application-ribbon", "Bend").center();
    wayland_click(world, diagnostics::pointer_pixels(center));
    assert!(
        spatial_state(world).bend_active,
        "expected Bend palette to open after clicking Bend"
    );
}

pub(super) fn create_line_segment(world: &mut ApplicationWorld, start: [f64; 3], end: [f64; 3]) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, start);
    click_model_point(world, end);
    press_key(world, ViewportPhysicalKey::Escape);
}

pub(super) fn first_bend_arc(world: &mut ApplicationWorld) -> (SpatialSketch, SpatialSketchArc) {
    let sketch = active_spatial_sketch(world);
    let arc = *sketch.arcs().first().expect("expected a bend arc");
    (sketch, arc)
}

pub(super) fn bend_body_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, arc) = first_bend_arc(world);
    let (center, start, _) = sketch.arc_points(&arc).expect("bend arc points");
    arc.point_at_fraction(center, start, 0.5)
}

pub(super) fn adjoining_line_midpoint(world: &mut ApplicationWorld) -> [f64; 3] {
    let sketch = active_spatial_sketch(world);
    let line = sketch.lines().first().expect("expected adjoining line");
    let (a, b) = sketch.line_endpoints(line).expect("line endpoints");
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

pub(super) fn bend_near_junction_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, arc) = first_bend_arc(world);
    let (center, start, _) = sketch.arc_points(&arc).expect("bend arc points");
    // Slightly inside the bend from the tangent vertex so both bend and adjoining line are within
    // tolerance while remaining outside the tight point-pick radius around the exact vertex.
    arc.point_at_fraction(center, start, 0.36)
}
