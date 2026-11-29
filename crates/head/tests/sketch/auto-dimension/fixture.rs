// SPDX-License-Identifier: GPL-2.0-only
//! Native window fixture and UI interaction helpers for `features/sketch/auto-dimension`.
use super::super::super::{ApplicationWorld, diagnostics};
use oblikovati_gui::GuiAutoDimensionStatus;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportKey, ViewportModifiers,
    ViewportPhysicalKey,
};

pub(super) const AUTO_DIM_WIN: &str = "Auto Dimension";

pub(super) fn open_auto_dimension_fixture(world: &mut ApplicationWorld, fixture: &str) {
    let name = format!("{fixture}.opd");
    let source = super::super::super::scenario_root()
        .join("fixtures/cad/auto-dimension")
        .join(&name);
    let path = world.scratch_folder().join(&name);
    std::fs::copy(&source, &path)
        .unwrap_or_else(|error| panic!("fixture {source:?}: expected a readable Part: {error}"));
    world.open_fixture(&path);
    let center = world.run_in_window("Model", "Sketch1").center();
    let position = diagnostics::pointer_pixels(center);
    hover(world, position);
    world.double_click(position);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.expect_ready();
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.75 })
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
    zoom_small_circle(world);
}

fn zoom_small_circle(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let Some(circle) = geometry.circles().first() else {
        return;
    };
    let center = geometry.point(circle.center).unwrap().position;
    let edge = [center[0] + circle.radius, center[1]];
    let c_px = world.sketch_pixel_of(center);
    let e_px = world.sketch_pixel_of(edge);
    let radius_px = f64::from(e_px[0] - c_px[0]).hypot(f64::from(e_px[1] - c_px[1]));
    if radius_px <= 0.5 || radius_px >= 60.0 {
        return;
    }
    let factor = (90.0 / radius_px.max(2.0)).min(20.0);
    world
        .app()
        .window
        .native
        .view
        .navigate(oblikovati_viewport::ViewportNavigation::Zoom {
            factor,
            anchor: Some(c_px),
        })
        .unwrap();
    world.pump(Vec::new());
    let c2 = world.sketch_pixel_of(center);
    let e2 = world.sketch_pixel_of(edge);
    let after_px = f64::from(e2[0] - c2[0]).hypot(f64::from(e2[1] - c2[1]));
    if after_px < radius_px {
        world
            .app()
            .window
            .native
            .view
            .navigate(oblikovati_viewport::ViewportNavigation::Zoom {
                factor: 1.0 / (factor * factor),
                anchor: Some(c_px),
            })
            .unwrap();
        world.pump(Vec::new());
    }
}

pub(super) fn hover(world: &mut ApplicationWorld, position: [i32; 2]) {
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })]);
}

pub(super) fn left_click(world: &mut ApplicationWorld, position: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            modifiers,
        }),
    ]);
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn open_auto_dimension_dialog(world: &mut ApplicationWorld) {
    if !world.shows("Auto Dimension") {
        world.click(super::super::super::ribbon_display::compact_panel_point(
            world,
            "Constrain",
        ));
    }
    world.click_text("Auto Dimension");
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(AUTO_DIM_WIN).is_some(),
        "expected {AUTO_DIM_WIN} dialog to open"
    );
}

pub(super) fn click_dialog_control(world: &mut ApplicationWorld, label: &str) {
    let run = world.run_in_window(AUTO_DIM_WIN, label).clone();
    let position = diagnostics::pointer_pixels(run.center());
    left_click(world, position);
    world.pump(Vec::new());
}

pub(super) fn status(world: &mut ApplicationWorld) -> GuiAutoDimensionStatus {
    world
        .state()
        .auto_dimension
        .expect("expected Auto Dimension dialog to be open")
}

pub(super) fn press_ctrl_z(world: &mut ApplicationWorld) {
    world.command_key(ViewportPhysicalKey::Z, ViewportKey::Undo);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn press_escape(world: &mut ApplicationWorld) {
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: true,
        }),
        ViewportEvent::Input(ViewportInput::Key {
            key: ViewportKey::Cancel,
            pressed: false,
        }),
    ]);
    world.pump(Vec::new());
}
