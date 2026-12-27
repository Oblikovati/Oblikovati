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
