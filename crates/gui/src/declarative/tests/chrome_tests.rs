// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `CatalogCommandSearch`, `DeclarativeQuickAccess`, `DeclarativeRibbon`,
//! `DeclarativeMarkingMenu`, and `DeclarativeCustomize`.

use super::{sample_catalog_and_router, *};
use oblikovati_api::{
    types::{BASE_ENVIRONMENT, PART_RIBBON, QUADRANT_NORTH},
    wire::{MarkingMenuItem, MarkingMenuView, SubmitCommandLineArgs},
};
use oblikovati_command_core::{CommandDescriptor, CommandRepl, ShortcutChord};

#[test]
fn catalog_search_and_chrome_drive_qat_keytips_ribbon_marking_menu_and_customize() {
    let (catalog, router) = sample_catalog_and_router();

    let mut search = CatalogCommandSearch::default();
    search.set_query("extrude");
    let hits = search.matches(&catalog, Some(&router));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].command_id, "Create.Extrude");
    assert_eq!(hits[0].alias, "E");
    assert!(!hits[0].shortcut_hint.is_empty());
    assert_eq!(
        search.execute_first_enabled(&catalog, Some(&router)),
        Some(DeclarativeGuiEvent::ExecuteCommand("Create.Extrude".into()))
    );

    assert_eq!(qat_key_tip_for_index(0), "1");
    assert_eq!(qat_key_tip_for_index(8), "9");
    assert_eq!(qat_key_tip_for_index(9), "0A");
    assert_eq!(qat_key_tip_for_index(35), "01A");

    let mut qat = DeclarativeQuickAccess::with_commands(["Create.Extrude", "Custom.Widget"]);
    assert!(!qat.pin("Custom.Widget"));
    assert!(qat.pin("Modify.Fillet"));
    let entries = qat.entries(&catalog);
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[1].command_id, "Custom.Widget");
    assert_eq!(entries[1].icon_key, "cmd:Custom.Widget");
    assert_eq!(entries[1].key_tip, "2");
    assert!(qat.unpin("Modify.Fillet"));

    let tabs = DeclarativeRibbon::tabs_for_ribbon(&catalog, &PART_RIBBON);
    assert!(tabs.iter().any(|t| t.tab == "3D Model"));
    assert!(tabs.iter().any(|t| t.tab == "Tools"));

    let mm_view = MarkingMenuView {
        environment: BASE_ENVIRONMENT,
        quadrants: Some(vec![MarkingMenuItem {
            quadrant: QUADRANT_NORTH,
            command_id: "Create.Extrude".into(),
        }]),
        overflow: None,
    };
    let sectors = DeclarativeMarkingMenu::resolve_sectors(&catalog, &mm_view);
    assert_eq!(sectors.len(), 1);
    assert_eq!(sectors[0].command_id, "Create.Extrude");

    // Customize rebinding: valid chord, invalid chord error, and clear binding.
    let mut customize = DeclarativeCustomize::default();
    customize.set_filter("extrude");
    let rows = customize.rows(&router, &qat);
    assert_eq!(rows.len(), 1);
    assert!(rows[0].pinned_to_qat);

    let mut evs = Vec::new();
    assert!(customize.submit_rebind("Create.Extrude", "Ctrl+Shift+E", &mut evs));
    assert_eq!(
        evs,
        [DeclarativeGuiEvent::RebindOperation {
            operation_id: "Create.Extrude".into(),
            chord: Some(ShortcutChord::parse("Ctrl+Shift+E").unwrap()),
        }]
    );
    assert!(!customize.submit_rebind("Create.Extrude", "not-a-chord", &mut evs));
    assert!(customize.rebind_error().is_some());
    evs.clear();
    assert!(customize.submit_rebind("Create.Extrude", "", &mut evs));
    assert_eq!(
        evs,
        [DeclarativeGuiEvent::RebindOperation {
            operation_id: "Create.Extrude".into(),
            chord: None,
        }]
    );
}

#[test]
fn search_popup_ribbon_select_tab_marking_menu_customize_and_command_window_live_imgui() {
    let (mut catalog, router) = sample_catalog_and_router();
    let mut svg_cmd = CommandDescriptor::builtin("Addin.Tool", "Addin Tool");
    svg_cmd.ribbon = PART_RIBBON;
    svg_cmd.icon_svg = "<svg/>".into();
    catalog.register(svg_cmd).unwrap();

    let mut repl = CommandRepl::new(catalog.clone());
    let _ = repl.submit(&SubmitCommandLineArgs {
        line: "unknown_cmd".into(),
    });
    let _ = repl.submit(&SubmitCommandLineArgs {
        line: "Modify.Fillet".into(),
    });
    let _ = repl.escape();

    let mut search = CatalogCommandSearch::default();
    search.open();
    search.set_query("e");
    let mut cmd_win = DeclarativeCommandWindow::default();
    cmd_win.set_input("Create");
    let mut qat = DeclarativeQuickAccess::with_commands(["Create.Extrude", "Addin.Tool"]);
    qat.pin("Edit.DisabledOp");
    let mut customize = DeclarativeCustomize::default();
    let mut ribbon = DeclarativeRibbon::default();
    ribbon.select_tab("Tools");
    let mm_view = MarkingMenuView {
        environment: BASE_ENVIRONMENT,
        quadrants: Some(vec![MarkingMenuItem {
            quadrant: QUADRANT_NORTH,
            command_id: "Create.Extrude".into(),
        }]),
        overflow: None,
    };

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut events = Vec::new();
    for _ in 0..3 {
        {
            let ui = ctx.frame();
            ui.window("TestChrome").build(|| {
                qat.draw(ui, &catalog, true, &mut events);
                ribbon.draw(ui, &catalog, &PART_RIBBON, &mut events);
                search.draw(ui, &catalog, Some(&router), &mut events);
                customize.draw(ui, &router, &qat, &mut events);
                ui.open_popup("##test-mm");
                DeclarativeMarkingMenu::draw_popup(
                    ui,
                    "##test-mm",
                    &catalog,
                    &mm_view,
                    &mut events,
                );
            });
            cmd_win.draw(ui, &repl, &mut events);
        }
        let _ = ctx.render();
    }
    assert_eq!(
        ribbon.active_tab(),
        Some("Tools"),
        "programmatic select_tab must persist across ImGui frames via TabItemFlags::SET_SELECTED"
    );
    assert!(!cmd_win.had_keyboard());

    search.set_query("zzzz_no_such_command");
    assert!(
        search
            .execute_first_enabled(&catalog, Some(&router))
            .is_none()
    );
    {
        let ui = ctx.frame();
        ui.window("TestChrome").build(|| {
            search.draw(ui, &catalog, Some(&router), &mut events);
        });
    }
    let _ = ctx.render();
}
