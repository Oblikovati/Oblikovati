// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Error Log: an import makes its warnings, and the window lists them (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            shared::click_ui_widget,
            tool_windows::{fill_tool, open_tool, set_checked},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{SEVERITY_ERROR, SEVERITY_WARNING},
    wire::AddErrorMessageArgs,
};

const LOG: &str = "Error Log";
/// One triangle is an open surface, and the import tells this.
const OPEN_MESH: &str = "solid open\nfacet normal 0 0 1\nouter loop\nvertex 0 0 0\n\
    vertex 10 0 0\nvertex 0 10 0\nendloop\nendfacet\nendsolid open\n";

/// The number of rows with `severity` in the open window. A row is "Warning: text".
fn log_rows(world: &BddWorld, severity: &str) -> usize {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let start = format!("{severity}: ");
    let rows = nodes.iter().filter(|node| node.name.starts_with(&start));
    rows.count()
}

#[given("an import that produced warnings")]
fn given_import_produced_warnings(world: &mut BddWorld) {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let file = folder.join("open.stl");
    std::fs::write(&file, OPEN_MESH).unwrap_or_else(|e| panic!("write {file:?}: {e}"));
    let path = file.to_str().expect("a path of text").to_owned();
    fill_tool(world, "Import", &[("File", &path)]);
    expect::panel_open(world, &["Import"], false);
}

#[when("I open the error log")]
fn when_open_error_log(world: &mut BddWorld) {
    open_tool(world, LOG);
}

#[then("the warnings are listed")]
fn then_warnings_listed(world: &mut BddWorld) {
    expect::text_shown(world, &["open.stl", "the first body is open"]);
    assert_eq!(log_rows(world, "Warning"), 1, "warnings of the import");
    assert_eq!(log_rows(world, "Error"), 0, "errors of the import");
}

/// The messages come from an add-in, which sends them to the same log.
#[given(regex = r"^the log contains (\d+) errors and (\d+) warnings$")]
fn given_log_contains_errors_and_warnings(world: &mut BddWorld, n_err: usize, n_warn: usize) {
    let errors = (0..n_err).map(|index| (format!("lost face {index}"), SEVERITY_ERROR));
    let warnings = (0..n_warn).map(|index| (format!("open edge {index}"), SEVERITY_WARNING));
    let client = world.client().expect("wire client");
    for (text, severity) in errors.chain(warnings) {
        let args = AddErrorMessageArgs { text, severity };
        let added = client.messages().add_message(&args);
        added.unwrap_or_else(|e| panic!("errors.addMessage({args:?}): {e}"));
    }
    drop(client);
    open_tool(world, LOG);
    let rows = ["Error", "Warning"].map(|severity| log_rows(world, severity));
    assert_eq!(rows, [n_err, n_warn], "errors and warnings in the log");
}

#[when("I uncheck Warning")]
fn when_uncheck_warning(world: &mut BddWorld) {
    set_checked(world, "Warning", false);
    click_ui_widget(world, "Apply");
}

#[then(regex = r"^only the (\d+) errors are listed$")]
fn then_only_errors_listed(world: &mut BddWorld, expected_errors: usize) {
    let rows = ["Error", "Warning"].map(|severity| log_rows(world, severity));
    assert_eq!(rows, [expected_errors, 0], "errors and warnings in the log");
}
