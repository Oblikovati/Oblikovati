// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for document tab menus, switchers, and Select Window dialog.
use super::*;

fn sample_state() -> GuiCommandState {
    GuiCommandState {
        document: Some(1),
        documents: vec![
            DocumentInfo {
                id: 1,
                name: "Part1.opd".into(),
                type_: "part".into(),
                sub_type: String::new(),
                dirty: true,
                active: true,
                visible: true,
                express: false,
            },
            DocumentInfo {
                id: 2,
                name: "Asm1.oad".into(),
                type_: "assembly".into(),
                sub_type: String::new(),
                dirty: false,
                active: false,
                visible: true,
                express: false,
            },
        ],
        ..Default::default()
    }
}

#[test]
fn document_tabs_menus_and_switch_windows_render() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 800.];
    ctx.fonts().build_rgba32_texture();

    let state = sample_state();
    let mut actions = Vec::new();
    let mut switcher = WindowSwitcher::default();
    let mut tab_menu = TabMenu::default();
    switcher.opening = true;
    switcher.selected = Some(2);
    assert!(switcher.needs_frame());
    assert_eq!(tab_closes(&state, Some(1)).len(), 1);
    assert_eq!(tab_closes(&state, None).len(), 2);
    for _ in 0..2 {
        let ui = ctx.frame();
        ui.window("Tabs Probe").build(|| {
            document_rows(ui, &state, &mut actions);
            arrangement_rows(ui, &state, &mut actions);
            document_list_control(ui, [1100., 160.], 92., &state, &mut actions);
            ui.open_popup(DOCUMENT_LIST_MENU);
            ui.open_popup(SWITCH_MENU);
            switcher.menu(ui, [80., 24.], &state, &mut actions, None);
            switcher.panel(ui, &state, &mut actions);
            ui.open_popup("##tab-menu-1");
            tab_menu.popup(ui, &state, &state.documents[0], &mut actions);
            tab_menu.items(ui, &state, &state.documents[0], &mut actions);
            ui.open_popup("##home-tab-menu");
            tab_menu.home_popup(ui, &state, &mut actions);
        });
        ctx.render();
    }
}
