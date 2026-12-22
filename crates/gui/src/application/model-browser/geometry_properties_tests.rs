// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for GeometryProperties dialog and line-style controls.
use super::*;

#[test]
fn geometry_properties_panel_and_popups_render() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();

    let mut props = GeometryProperties::default();
    let state = GuiCommandState {
        document: Some(1),
        ..Default::default()
    };
    let style = GuiSketchLineStyle {
        color: Some([220, 80, 40]),
        line_type: Some("Dashed".into()),
        weight: Some(0.35),
        scale: Some(1.5),
    };
    props.request(DocumentSketchId(1), style);
    assert!(props.needs_frame());
    props.sync_before_docking(&state, false);

    let mut actions = Vec::new();
    for frame in 0..3 {
        if frame == 1 {
            props.color_opening = true;
            props.scale_warning_opening = true;
        }
        let ui = ctx.frame();
        props.panel(ui, &state, &mut actions);
        ctx.render();
    }
    // Switching document clears the panel cleanly.
    let other = GuiCommandState {
        document: Some(2),
        ..Default::default()
    };
    let ui = ctx.frame();
    props.panel(ui, &other, &mut actions);
    ctx.render();
}
