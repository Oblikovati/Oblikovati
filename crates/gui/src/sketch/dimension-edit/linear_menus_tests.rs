// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for dimension context menus and duplicate/style-error modals.
use super::*;
use crate::{GuiBrowserKind, GuiDimensionTypeMenu, GuiModelBrowser};

#[test]
fn linear_menus_cover_modal_titles_style_error_and_menus() {
    assert_eq!(
        modal_title(DIM_CONSTRAINT_DIAMETER.0.as_ref()),
        DUPLICATE_DIAMETER_TITLE
    );
    assert_eq!(
        modal_title(DIM_CONSTRAINT_RADIUS.0.as_ref()),
        DUPLICATE_RADIAL_TITLE
    );
    assert_eq!(
        modal_title(DIM_CONSTRAINT_ANGLE.0.as_ref()),
        DUPLICATE_ANGULAR_TITLE
    );
    assert_eq!(
        modal_title(DIM_CONSTRAINT_ARC_LENGTH.0.as_ref()),
        DUPLICATE_ARC_LENGTH_TITLE
    );
    assert_eq!(modal_title("linear"), DUPLICATE_LINEAR_TITLE);

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();

    let state = GuiCommandState {
        document: Some(1),
        sketch_at_ready: true,
        sketch_selection_priority_menu: 1,
        driven_style_error: Some("Cannot change style of driven dimension".into()),
        dimension_orientation: Some("aligned".into()),
        dimension_type: Some(GuiDimensionTypeMenu {
            current: "diameter".into(),
            offers_arc_length: true,
        }),
        browser: Some(GuiModelBrowser {
            name: "Part1.opd".into(),
            kind: GuiBrowserKind::Part,
            ..Default::default()
        }),
        ..Default::default()
    };

    let mut open = false;
    let mut was_open = false;
    let mut seen_token = 0;
    let mut actions = Vec::new();
    for _ in 0..2 {
        let ui = ctx.frame();
        ui.window("Dim Menu Probe").build(|| {
            let _ = style_error_modal(ui, &state, &mut open, &mut was_open, &mut actions);
            ui.open_popup(ORIENTATION_MENU);
            orientation_menu(ui, &state, &mut actions);
            ui.open_popup(TYPE_MENU);
            dimension_type_menu(ui, &state, &mut actions);
            selection_priority_menu(ui, &state, &mut seen_token, &mut actions);
        });
        ctx.render();
    }
    let cleared = GuiCommandState::default();
    let ui = ctx.frame();
    ui.window("Dim Menu Clear").build(|| {
        let _ = style_error_modal(ui, &cleared, &mut open, &mut was_open, &mut actions);
    });
    ctx.render();
}
