// SPDX-License-Identifier: GPL-2.0-only
//! Headless coverage for Quick Access Toolbar standard commands and custom entries.
use super::*;
use crate::icons::GuiRibbonIcons;
use oblikovati_api::types::DOCUMENT_PART;

#[test]
fn quick_access_toolbar_renders_all_toggled_standard_and_added_commands() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 800.];
    ctx.fonts().build_rgba32_texture();

    let icons = GuiRibbonIcons::new().expect("icons");
    let mut toolbar = QuickAccessToolbar::default();
    let state = GuiCommandState {
        document: Some(1),
        document_type: Some(DOCUMENT_PART),
        authoring: crate::GuiAuthoringContext::Part,
        undo_label: Some("Extrude1".into()),
        redo_label: Some("Fillet1".into()),
        ..Default::default()
    };

    // Toggle every non-default standard command on, plus a custom command and separator.
    let sel = toolbar.selection(&state);
    for cmd in STANDARD {
        if !cmd.default_shown() {
            sel.toggle(cmd);
        }
    }
    sel.added.push(AddedEntry::Separator);
    sel.added.push(AddedEntry::Command("Extrude".into()));
    assert!(sel.has_command("Extrude"));

    let catalog = CommandCatalog::with_canonical_defaults();
    let mut actions = Vec::new();
    let tips = crate::ribbon_key_tips::RibbonKeyTips::default();
    for below in [false, true] {
        toolbar.below_ribbon = below;
        let ui = ctx.frame();
        ui.window("QAT Probe").build(|| {
            toolbar.row(ui, &icons, &catalog, &state, &mut actions, &tips);
        });
        ctx.render();
    }
    toolbar.selection(&state).remove_command("Extrude");
    assert!(!toolbar.selection(&state).has_command("Extrude"));
    let _ = toolbar.take_requests();
}

/// A narrow title bar cut a button, and the options control after it was outside (#4429).
#[test]
fn a_narrow_row_shows_complete_buttons_and_its_options() {
    let _lease = crate::test_context::acquire();
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1280., 800.];
    ctx.fonts().build_rgba32_texture();
    let icons = GuiRibbonIcons::new().expect("icons");
    let mut toolbar = QuickAccessToolbar::default();
    let state = GuiCommandState::default();
    let catalog = CommandCatalog::with_canonical_defaults();
    let tips = crate::ribbon_key_tips::RibbonKeyTips::default();
    let mut shown = [0; 2];
    for (frame, width) in [(0, 180.), (0, 180.), (1, 900.), (1, 900.)] {
        let guard = crate::accessibility::begin_frame_capture();
        let ui = ctx.frame();
        let panel = ui.window("row").position([0.; 2], imgui::Condition::Always);
        panel
            .size([width, 60.], imgui::Condition::Always)
            .build(|| {
                toolbar.row(ui, &icons, &catalog, &state, &mut Vec::new(), &tips);
            });
        ctx.render();
        let widgets = crate::accessibility::finish_frame_capture(guard, [1., 1.]);
        let options = widgets.iter().find(|it| it.label == "Quick Access options");
        let end = options.expect("the options control").bounds[2];
        assert!(
            end <= width,
            "expected the options before {width}, got {end}"
        );
        shown[frame] = widgets.len();
    }
    assert!(shown[0] > 1 && shown[0] < shown[1], "{shown:?}");
}
