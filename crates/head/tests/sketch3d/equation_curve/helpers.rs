// SPDX-License-Identifier: GPL-2.0-only
//! Wayland-safe input, projection, overlay, and geometry helpers for 3D Sketch Equation Curve BDD.
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::{SpatialSketch, SpatialSketchEquationCurve};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const EQ_WINDOW: &str = "Equation Curve";

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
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

pub(super) fn first_equation_curve(
    world: &mut ApplicationWorld,
) -> (SpatialSketch, SpatialSketchEquationCurve) {
    let sketch = active_spatial_sketch(world);
    let curve = sketch
        .equation_curves()
        .first()
        .cloned()
        .expect("expected an accepted 3D Equation Curve");
    (sketch, curve)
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

pub(super) fn press_physical_key(
    world: &mut ApplicationWorld,
    key: ViewportPhysicalKey,
    modifiers: ViewportModifiers,
) {
    let down = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: true,
        modifiers,
        command: None,
    });
    let up = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: false,
        modifiers: ViewportModifiers::default(),
        command: None,
    });
    world.pump(vec![down, up]);
    world.pump(Vec::new());
}

pub(super) fn click_ribbon_equation_curve(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let btn = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("EquationCurve") || run.text.contains("Equation Curve"))
        .map(|run| diagnostics::pointer_pixels(run.center()))
        .expect("expected Equation Curve button in 3D Sketch ribbon Draw panel");
    wayland_click(world, btn);
}

pub(super) fn click_window_label_field(
    world: &mut ApplicationWorld,
    label_needle: &str,
    offset_x: f32,
) {
    world.pump(Vec::new());
    let run = world.run_in_window(EQ_WINDOW, label_needle).clone();
    let click_pt = diagnostics::pointer_pixels([run.maximum[0] + offset_x, run.center()[1]]);
    wayland_click(world, click_pt);
}

pub(super) fn type_into_focused_field(
    world: &mut ApplicationWorld,
    text: &str,
    commit_with_enter: bool,
) {
    let ctrl = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    press_physical_key(world, ViewportPhysicalKey::A, ctrl);
    press_physical_key(
        world,
        ViewportPhysicalKey::Backspace,
        ViewportModifiers::default(),
    );
    let events: Vec<_> = text
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
    if commit_with_enter {
        press_physical_key(
            world,
            ViewportPhysicalKey::Enter,
            ViewportModifiers::default(),
        );
        // Click empty area of the toolbar header to blur the input field cleanly.
        if let Some((pos, _)) = diagnostics::window_geometry(EQ_WINDOW) {
            wayland_click(world, diagnostics::pointer_pixels([pos[0] + 4.0, pos[1] + 4.0]));
        }
    }
}

pub(super) fn open_command_search_and_type(world: &mut ApplicationWorld, query: &str) {
    let (pos, size) = diagnostics::window_geometry("##application-ribbon")
        .expect("expected ##application-ribbon geometry");
    let title_y = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Oblikovati"))
        .map(|run| run.center()[1])
        .unwrap_or(pos[1] + 14.0);
    let button = diagnostics::pointer_pixels([pos[0] + size[0] - 168.0, title_y]);
    wayland_click(world, button);
    let events: Vec<_> = query
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

pub(super) fn is_blue(color: &oblikovati_model::theme::Rgba) -> bool {
    color.b > 0.8 && color.r < 0.35
}

pub(super) fn is_purple(color: &oblikovati_model::theme::Rgba) -> bool {
    color.r > 0.5 && color.b > 0.7 && color.g < 0.5
}

pub(super) fn is_cyan(color: &oblikovati_model::theme::Rgba) -> bool {
    color.b > 0.7 && color.g > 0.6 && color.r < 0.35
}

pub(super) fn is_preview_white(color: &oblikovati_model::theme::Rgba) -> bool {
    color.r > 0.85 && color.g > 0.85 && color.b > 0.85
}

pub(super) fn eq_curve_interior_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (_, curve) = first_equation_curve(world);
    let pts = curve.sample_points(32).expect("sample equation curve");
    pts[pts.len() / 2]
}

pub(super) fn eq_curve_end_point(world: &mut ApplicationWorld) -> [f64; 3] {
    let (sketch, curve) = first_equation_curve(world);
    sketch
        .point(curve.end_point)
        .expect("equation curve t=1 endpoint")
        .position
}

pub(super) fn right_click_2d_equation_curve_interior(world: &mut ApplicationWorld) {
    let curve = world
        .edited_geometry()
        .equation_curves()
        .last()
        .expect("2D curve")
        .clone();
    let px = world.sketch_pixel_of(curve.samples[curve.samples.len() / 2]);
    let m = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: px,
            modifiers: m,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Right,
            pressed: true,
            position: px,
            modifiers: m,
        }),
    ]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: false,
        position: px,
        modifiers: m,
    })]);
    world.pump(Vec::new());
}

pub(super) fn assert_2d_equation_curve_selected(
    world: &mut ApplicationWorld,
    expect_construction: Option<bool>,
) {
    let edit = world.app().owner.active_sketch_edit().expect("sketch edit");
    let curve = world
        .edited_geometry()
        .equation_curves()
        .last()
        .expect("2D curve")
        .clone();
    let picks = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session")
        .selected_sketch_picks(edit.sketch);
    assert_eq!(picks.len(), 1);
    assert_eq!(
        picks[0].target(),
        oblikovati_session::selection::SketchPickTarget::Entity(curve.id)
    );
    if let Some(expected) = expect_construction {
        assert_eq!(
            world
                .edited_geometry()
                .is_construction(curve.id)
                .expect("construction"),
            expected
        );
    }
}
