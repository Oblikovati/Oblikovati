// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for NavigationBar modes, menus, and rotate-at-angle dialog.
use super::*;

#[test]
fn navigation_bar_modes_prompts_and_menus_render() {
    for mode in [
        GuiNavigationMode::Pan,
        GuiNavigationMode::Zoom,
        GuiNavigationMode::Orbit,
        GuiNavigationMode::ConstrainedOrbit,
        GuiNavigationMode::ZoomWindow,
        GuiNavigationMode::ZoomSelected,
    ] {
        assert!(!mode.prompt().is_empty());
    }
    for zoom in ZoomAction::ALL {
        assert!(!zoom.label().is_empty());
    }

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 800.];
    ctx.fonts().build_rgba32_texture();

    let mut bar = NavigationBar {
        rotate_opening: true,
        rotate_document: Some(1),
        ..Default::default()
    };
    bar.rotate_dock.set_open(true);
    let state = GuiCommandState {
        document: Some(1),
        ..Default::default()
    };
    let req = GuiFrameRequest {
        extent: [1280, 800],
        events: Vec::new(),
        commands: state.clone(),
        status: None,
        delta_seconds: 1.0 / 60.0,
        framebuffer_scale: [1.0, 1.0],
    };
    let mut actions = Vec::new();
    let _ = bar.owns_viewport_input();
    for zoom in ZoomAction::ALL {
        bar.run_zoom_action(zoom, &state, req.extent, &mut actions);
    }
    for _ in 0..2 {
        let ui = ctx.frame();
        ui.window("NavBar Probe").build(|| {
            ui.open_popup(ZOOM_MENU);
            ui.open_popup(ORBIT_MENU);
            bar.rotate_dialog(ui, &state, &mut actions);
        });
        ctx.render();
    }
}
