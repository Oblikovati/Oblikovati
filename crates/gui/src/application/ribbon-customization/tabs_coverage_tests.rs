// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for Keyboard, Marking Menu, and Settings Import/Export tabs in Customize.
use super::super::RibbonCustomization;
use super::super::settings_dialog::Mode;
use crate::{GuiAuthoringContext, GuiCommandState};
use oblikovati_command_core::{Keymap, MarkingMenus};

fn headless_context() -> crate::test_context::TestContext {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 800.];
    ctx.fonts().build_rgba32_texture();
    ctx
}

#[test]
fn customize_keyboard_marking_menu_and_settings_dialogs_render() {
    let mut ctx = headless_context();
    let mut custom = RibbonCustomization::default();
    custom.open(crate::ribbon::RibbonTab::Model);
    let mut state = GuiCommandState {
        document: Some(1),
        authoring: GuiAuthoringContext::Part,
        keymap: Some(Keymap::desktop_defaults().unwrap().into()),
        marking_menus: Some(MarkingMenus::default().into()),
        ..Default::default()
    };
    custom.sync_keyboard(&state);
    custom.sync_marking(&state);

    let mut actions = Vec::new();
    let _ = custom.submit_keyboard(&mut actions);
    let _ = custom.submit_marking(&mut actions);
    assert!(!custom.keyboard_changed());
    assert!(!custom.marking_changed());

    for _ in 0..2 {
        let ui = ctx.frame();
        ui.window("Customize Probe").build(|| {
            custom.keyboard_catalog(ui);
            custom.marking_editor(ui);
        });
        ctx.render();
    }

    // Exercise Keyboard search filter & conflict sync.
    custom.keyboard_search = "Line".into();
    custom.keyboard_category = 1;
    custom.keyboard_kind = 1;
    custom.marking_search = "Line".into();
    state.sketch_classic_menu = true;
    custom.sync_marking(&state);
    let ui = ctx.frame();
    ui.window("Customize Filtered").build(|| {
        custom.keyboard_catalog(ui);
        custom.marking_editor(ui);
    });
    ctx.render();

    // Exercise Settings Import & Export dialogs.
    for mode in [Mode::Export, Mode::Import] {
        custom.settings.request(mode);
        for _ in 0..2 {
            let ui = ctx.frame();
            ui.window("Settings Host").build(|| {
                custom.settings_file_picker(ui, Default::default);
            });
            ctx.render();
        }
    }
    custom.finish_apply();
}
