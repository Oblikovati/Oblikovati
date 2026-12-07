// SPDX-License-Identifier: GPL-2.0-only
//! Wayland-safe input and inspection helpers for 3D Sketch Line BDD scenarios.
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportNavigation,
    ViewportPhysicalKey,
};

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

/// Pair Motion + Button press in one pump and Motion + Button release in the next pump
/// so synthetic Wayland clicks are immune to concurrent focus contention.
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

pub(super) fn press_key(
    world: &mut ApplicationWorld,
    key: ViewportPhysicalKey,
    control: bool,
    shift: bool,
) {
    let modifiers = ViewportModifiers {
        control,
        shift,
        ..Default::default()
    };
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
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![down, up]);
    world.pump(Vec::new());
}

pub(super) fn type_digits(world: &mut ApplicationWorld, text: &str) {
    for ch in text.chars() {
        let key = match ch {
            '0' => ViewportPhysicalKey::Alpha0,
            '1' => ViewportPhysicalKey::Alpha1,
            '2' => ViewportPhysicalKey::Alpha2,
            '3' => ViewportPhysicalKey::Alpha3,
            '4' => ViewportPhysicalKey::Alpha4,
            '5' => ViewportPhysicalKey::Alpha5,
            '6' => ViewportPhysicalKey::Alpha6,
            '7' => ViewportPhysicalKey::Alpha7,
            '8' => ViewportPhysicalKey::Alpha8,
            '9' => ViewportPhysicalKey::Alpha9,
            '.' => ViewportPhysicalKey::Period,
            '-' => ViewportPhysicalKey::Minus,
            other => panic!("unexpected numeric character {other:?}"),
        };
        press_key(world, key, false, false);
    }
}

pub(super) fn click_ribbon_split_start_3d(world: &mut ApplicationWorld) {
    let squeezed = super::super::world::squeezed("Start 3D Sketch");
    for _ in 0..3 {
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
            .unwrap_or_else(|| {
                panic!(
                    "expected Start 2D Sketch drop-down arrow, saw {}",
                    world.text()
                )
            })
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
                return;
            }
        }
    }
    panic!(
        "expected Start 3D Sketch in split menu to activate 3D sketch, saw {}",
        world.text()
    );
}

pub(super) fn click_3d_line_button(world: &mut ApplicationWorld) {
    for _ in 0..3 {
        let center = world.run_in_window("##application-ribbon", "Line").center();
        wayland_click(world, diagnostics::pointer_pixels(center));
        if spatial_line_state(world).active {
            return;
        }
    }
    assert!(
        spatial_line_state(world).active,
        "expected Line button to activate 3D Line tool"
    );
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

pub(super) fn orient_top_view(world: &mut ApplicationWorld) {
    let current = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    let top = crate::view_orientation::oriented(
        &current,
        oblikovati_gui::GuiOrientCommand::Face(oblikovati_gui::GuiCubeFace::Top),
    );
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, top).unwrap();
    let _ = crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Fit { margin: 0.2 },
    );
    world.pump(Vec::new());
}

pub(super) fn spatial_line_state(world: &mut ApplicationWorld) -> GuiSpatialLineState {
    world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch spatial_line state")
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

pub(super) fn create_and_enter_empty_3d_sketch(world: &mut ApplicationWorld, front: bool) {
    click_ribbon_split_start_3d(world);
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected an active 3D sketch"
    );
    if front {
        orient_front_view(world);
    }
}

pub(super) fn create_two_connected_segments_and_exit(world: &mut ApplicationWorld) {
    click_3d_line_button(world);
    click_model_point(world, [-2.0, 0.0, 0.0]);
    click_model_point(world, [0.0, 0.0, 0.0]);
    click_model_point(world, [2.0, 1.5, 0.0]);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
}

pub(super) fn try_2d_junction_click(world: &mut ApplicationWorld) -> bool {
    if world.app().owner.active_sketch_edit().is_none() {
        return false;
    }
    let pt = {
        let geometry = world.edited_geometry();
        geometry
            .constraints()
            .iter()
            .find_map(|c| match c.relation {
                oblikovati_model::sketch::PlanarConstraint::PointOnLine { point, .. } => {
                    geometry.point(point).ok().map(|p| p.position)
                }
                _ => None,
            })
            .expect("expected 2D PointOnLine T-junction")
    };
    world.select_line_tool();
    let px = world.sketch_pixel_of(pt);
    world.sketch_click(px);
    true
}

pub(super) fn try_2d_candidate_list_closed(world: &mut ApplicationWorld) -> bool {
    if world.app().owner.active_sketch_edit().is_none() {
        return false;
    }
    assert!(
        diagnostics::window_geometry("Select Other").is_none()
            && diagnostics::window_geometry("##sketch-pick-candidates").is_none(),
        "expected ordinary 2D sketch-selection candidate list to be closed"
    );
    true
}
