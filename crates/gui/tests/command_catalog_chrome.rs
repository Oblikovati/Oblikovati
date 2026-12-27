// SPDX-License-Identifier: GPL-2.0-only
//! Integration tests proving GuiFrameEngine top-bar `##command-search` and dynamic QAT
//! consume `CommandCatalog` and `KeyboardRouter` directly (#4449).

use oblikovati_api::{
    types::PART_RIBBON,
    wire::{CreateCommandArgs, SearchCommandsArgs},
};
use oblikovati_command_core::{
    BindableOperation, BindingScope, CommandCatalog, CommandRepl, KeyboardRouter, ShortcutChord,
    TriggerMode,
};
use oblikovati_gui::{
    DeclarativeFrameContext, DeclarativeGuiEvent, GuiAccessibleRole, GuiFrameEngine, GuiInputEvent,
    GuiPointerButton,
};

fn catalog_with_addin() -> (CommandCatalog, KeyboardRouter) {
    let mut catalog = CommandCatalog::with_canonical_defaults();
    let args = CreateCommandArgs {
        id: "Acme.BoltGen".into(),
        display_name: "Bolt Generator".into(),
        category: "Fasteners".into(),
        alias: "BOLT".into(),
        ..Default::default()
    };
    catalog.create_addin_command(&args).unwrap();
    let mut router = KeyboardRouter::with_canonical_defaults();
    router
        .register_operation(BindableOperation {
            operation_id: "Create.Extrude".into(),
            command_id: "Create.Extrude".into(),
            display_name: "Extrude".into(),
            scope: BindingScope::Global,
            trigger: TriggerMode::PressOnce,
            default_chord: Some(ShortcutChord::parse("Ctrl+Shift+E").unwrap()),
        })
        .unwrap();
    (catalog, router)
}

fn frame_ctx<'a>(
    catalog: &'a CommandCatalog,
    repl: &'a CommandRepl,
    router: &'a KeyboardRouter,
) -> DeclarativeFrameContext<'a> {
    DeclarativeFrameContext {
        document_title: "Part1.opd",
        ribbon_key: &PART_RIBBON,
        catalog,
        repl,
        router,
        browser_rows: &[],
    }
}

#[test]
fn top_bar_command_search_matches_catalog_search_with_aliases_shortcuts_and_addins() {
    let (catalog, router) = catalog_with_addin();
    let repl = CommandRepl::new(catalog.clone());
    let ctx = frame_ctx(&catalog, &repl, &router);
    let mut engine = GuiFrameEngine::new().unwrap();

    for query in ["extrude", "BOLT", "Revolve"] {
        engine.command_search_declarative_mut().set_query(query);
        let ui_hits = engine
            .command_search_declarative()
            .matches(&catalog, Some(&router));
        let catalog_hits = catalog
            .search(&SearchCommandsArgs {
                query: query.into(),
            })
            .commands
            .unwrap_or_default();
        let ui_ids: Vec<&str> = ui_hits.iter().map(|m| m.command_id.as_str()).collect();
        let cat_ids: Vec<&str> = catalog_hits.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ui_ids, cat_ids, "top-bar search must match ui.search 1:1");
    }

    // Verify live alias and KeyboardRouter shortcut badge on Extrude.
    engine.command_search_declarative_mut().set_query("extrude");
    let extrude = &engine
        .command_search_declarative()
        .matches(&catalog, Some(&router))[0];
    assert_eq!(extrude.alias, "E");
    assert_eq!(extrude.shortcut_hint, "Ctrl+Shift+E");

    // Settle initial workspace chrome before opening top-bar ##command-search popup.
    let _ = engine
        .frame_with_declarative([1280, 720], [1., 1.], 1. / 60., &[], None, &ctx)
        .unwrap();
    engine.command_search_declarative_mut().open();
    engine.command_search_declarative_mut().set_query("BOLT");
    let _ = engine
        .frame_with_declarative([1280, 720], [1., 1.], 1. / 60., &[], None, &ctx)
        .unwrap();
    let out = engine
        .frame_with_declarative([1280, 720], [1., 1.], 1. / 60., &[], None, &ctx)
        .unwrap();
    let addin_row = out
        .accessible_widgets
        .iter()
        .find(|w| w.role == GuiAccessibleRole::ListItem && w.label.contains("Bolt Generator"))
        .expect("top-bar search popup must render add-in command row");
    assert!(addin_row.label.contains("BOLT"));
    let b = addin_row.bounds;
    let center = [(b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5];
    let _ = engine
        .frame_with_declarative(
            [1280, 720],
            [1., 1.],
            1. / 60.,
            &[GuiInputEvent::PointerMoved(center)],
            None,
            &ctx,
        )
        .unwrap();
    let mut emitted = Vec::new();
    for pressed in [true, false] {
        let ev = [GuiInputEvent::PointerButton {
            button: GuiPointerButton::Left,
            pressed,
        }];
        let out = engine
            .frame_with_declarative([1280, 720], [1., 1.], 1. / 60., &ev, None, &ctx)
            .unwrap();
        emitted.extend(out.declarative_events);
    }
    assert!(
        emitted.contains(&DeclarativeGuiEvent::ExecuteCommand("Acme.BoltGen".into())),
        "clicking top-bar search row must emit ExecuteCommand: {emitted:?}"
    );
}

#[test]
fn pinning_arbitrary_ribbon_and_addin_commands_renders_active_qat_buttons() {
    let (catalog, router) = catalog_with_addin();
    let repl = CommandRepl::new(catalog.clone());
    let ctx = frame_ctx(&catalog, &repl, &router);
    let mut engine = GuiFrameEngine::new().unwrap();

    assert!(engine.pin_quick_access_command("Revolve"));
    assert!(engine.pin_quick_access_command("Create.Loft"));
    assert!(engine.pin_quick_access_command("Acme.BoltGen"));

    let entries = engine.quick_access_entries(&catalog);
    assert_eq!(entries.len(), 3);
    assert_eq!(entries[0].command_id, "Create.Revolve");
    assert_eq!(entries[1].command_id, "Create.Loft");
    assert_eq!(entries[2].command_id, "Acme.BoltGen");
    assert!(entries.iter().all(|e| e.enabled && !e.key_tip.is_empty()));

    let out = engine
        .frame_with_declarative([1280, 720], [1., 1.], 1. / 60., &[], None, &ctx)
        .unwrap();
    for expected in ["Revolve", "Loft", "Bolt Generator"] {
        let btn = out
            .accessible_widgets
            .iter()
            .find(|w| w.role == GuiAccessibleRole::Button && w.label == expected)
            .unwrap_or_else(|| panic!("expected active QAT button {expected:?}"));
        assert!(btn.enabled, "pinned QAT button {expected:?} must be active");
    }
}
