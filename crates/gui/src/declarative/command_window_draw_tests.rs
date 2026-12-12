// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `DeclarativeCommandWindow` keyboard navigation and scrollback severity colors.

use super::*;
use oblikovati_api::wire::SubmitCommandLineArgs;
use oblikovati_command_core::{CommandAvailability, CommandCatalog, CommandDescriptor};

fn sample_repl() -> CommandRepl {
    let mut catalog = CommandCatalog::new();
    for (id, name, alias) in [
        ("Create.Extrude", "Extrude", "E"),
        ("Modify.Fillet", "Fillet", "F"),
    ] {
        let mut desc = CommandDescriptor::builtin(id, name);
        desc.alias = alias.into();
        desc.enabled = true;
        desc.availability = CommandAvailability::Always;
        catalog.register(desc).unwrap();
    }
    CommandRepl::new(catalog)
}

#[test]
fn autocomplete_selection_steps_wrap_around_and_accept_populates_input() {
    let mut repl = sample_repl();
    let _ = repl.submit(&SubmitCommandLineArgs {
        line: "EXTRUDE".into(),
    });
    let mut cmd = DeclarativeCommandWindow::default();
    // Empty autocomplete delegates up/down to command history.
    accept_autocomplete_selection(&mut cmd);
    assert!(cmd.input().is_empty());
    step_selection_up(&mut cmd, &repl);
    assert_eq!(cmd.input(), "Create.Extrude");
    step_selection_down(&mut cmd, &repl);
    assert!(cmd.input().is_empty());

    // Populated autocomplete wraps on up/down and accepts selected entry.
    cmd.autocomplete = vec!["Create.Extrude".into(), "Modify.Fillet".into()];
    cmd.autocomplete_index = 0;
    step_selection_up(&mut cmd, &repl);
    assert_eq!(cmd.autocomplete_index, 1);
    step_selection_down(&mut cmd, &repl);
    assert_eq!(cmd.autocomplete_index, 0);
    step_selection_down(&mut cmd, &repl);
    assert_eq!(cmd.autocomplete_index, 1);
    accept_autocomplete_selection(&mut cmd);
    assert_eq!(cmd.input(), "Modify.Fillet");
    assert!(cmd.focus_requested());
}

#[test]
fn severity_rgba_maps_every_command_severity_variant() {
    let mut ctx = crate::test_context::create();
    ctx.set_ini_filename(None);
    ctx.io_mut().display_size = [640.0, 480.0];
    ctx.fonts().build_rgba32_texture();
    let ui = ctx.frame();
    assert!(severity_rgba(ui, CommandSeverity::Info).is_none());
    assert!(severity_rgba(ui, CommandSeverity::Echo).is_some());
    assert!(severity_rgba(ui, CommandSeverity::Prompt).is_some());
    assert!(severity_rgba(ui, CommandSeverity::Warning).is_some());
    assert!(severity_rgba(ui, CommandSeverity::Error).is_some());
    let _ = ctx.render();
}
