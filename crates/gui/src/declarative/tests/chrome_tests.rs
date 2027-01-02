// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `CatalogCommandSearch`, QAT KeyTip generation, and `DeclarativeCommandWindow`.

use super::{sample_catalog_and_router, *};
use oblikovati_api::{types::PART_RIBBON, wire::SubmitCommandLineArgs};
use oblikovati_command_core::{CommandDescriptor, CommandRepl};

#[test]
fn catalog_search_and_qat_keytips_resolve_catalog_commands() {
    let (catalog, router) = sample_catalog_and_router();

    let mut search = CatalogCommandSearch::default();
    search.set_query("extrude");
    let hits = search.matches(&catalog, Some(&router));
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].command_id, "Create.Extrude");
    assert_eq!(hits[0].category, "3D Model > Create > Extrude");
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
}

#[test]
fn search_popup_and_command_window_live_imgui() {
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

    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [1024., 768.];
    ctx.fonts().build_rgba32_texture();
    let mut events = Vec::new();
    for _ in 0..3 {
        {
            let ui = ctx.frame();
            ui.window("TestChrome").build(|| {
                search.draw(ui, &catalog, Some(&router), &mut events);
            });
            cmd_win.draw(ui, &repl, &mut events);
        }
        let _ = ctx.render();
    }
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
