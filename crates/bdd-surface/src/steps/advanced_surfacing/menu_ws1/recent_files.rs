// SPDX-License-Identifier: GPL-2.0-only
//! Clear History below the recent files in the File menu (#4405).

use crate::a11y::A11yNode;
use crate::steps::{expect, shell::live_controls};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::SaveDocumentAsArgs;

const FILES: [&str; 3] = ["recent-a.opd", "recent-b.opd", "recent-c.opd"];
/// The file that was saved last is the first row, thus the first Pin button is its button.
const PINNED: &str = FILES[2];
const CLEAR: &str = "Clear History";

fn save_open_part(world: &mut BddWorld, filename: &str) {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join(filename).to_string_lossy().into_owned();
    let document = world.shell.active_document_id.expect("an open part");
    let args = SaveDocumentAsArgs {
        document,
        new_full_document_name: path,
    };
    let saved = world
        .client()
        .expect("wire client")
        .documents()
        .save_as(&args);
    saved.unwrap_or_else(|e| panic!("documents.saveAs({args:?}): {e}"));
}

/// Save the open part three times, and see its files in the File menu.
#[given("the recent-files list contains three entries")]
fn three_recent_files(world: &mut BddWorld) {
    for name in FILES {
        save_open_part(world, name);
    }
    show_recent(world, true);
    for name in FILES {
        row_is_shown(world, name, true);
    }
}

#[given("the recent list has a pinned file and two unpinned files")]
fn one_pinned_file(world: &mut BddWorld) {
    three_recent_files(world);
    world.click_widget("Pin").expect("pin the first file");
    live_controls::eventually("Unpin", || {
        let nodes = live_controls::nodes(world);
        // The pointer is on the button, thus a tooltip has the same name.
        let is_pin = |node: &&A11yNode| node.name == "Unpin" && node.role == "button";
        let count = nodes.iter().filter(is_pin).count();
        let message = || format!("expected 1 pinned file, got {count}");
        (count == 1).then_some(()).ok_or_else(message)
    });
}

#[when(regex = r#"^I clear (?:the history|recent files)$"#)]
fn clear_recent_files(world: &mut BddWorld) {
    world.click_widget(CLEAR).expect("click Clear History");
}

/// Close the menu and open it again: the list comes from the stored files.
#[then("the recent-files list is empty")]
fn no_recent_files(world: &mut BddWorld) {
    reopen(world);
    for name in FILES {
        row_is_shown(world, name, false);
    }
    expect::text_shown(world, &["No recent documents"]);
    expect::widget_enabled(world, &[CLEAR], false);
}

#[then("only the pinned file remains")]
fn only_the_pinned_file(world: &mut BddWorld) {
    reopen(world);
    for name in FILES {
        row_is_shown(world, name, name == PINNED);
    }
    expect::widget_enabled(world, &[CLEAR], false);
}

fn reopen(world: &mut BddWorld) {
    live_controls::eventually("an empty history", || {
        let nodes = live_controls::nodes(world);
        let clear = nodes.iter().find(|node| node.name == CLEAR);
        let is_done = clear.is_some_and(|node| !node.enabled);
        is_done.then_some(()).ok_or_else(|| format!("{clear:?}"))
    });
    world.tap_key("Escape").expect("close the menu");
    show_recent(world, false);
    world.click_widget("File").expect("open the File menu");
    show_recent(world, true);
}

/// Open the menu when it is necessary, and wait for its state.
fn show_recent(world: &mut BddWorld, shown: bool) {
    let is_open = |world: &BddWorld| {
        let nodes = live_controls::nodes(world);
        nodes.iter().any(|node| node.name == CLEAR)
    };
    if shown && !is_open(world) {
        world.click_widget("File").expect("open the File menu");
    }
    live_controls::eventually("the File menu", || {
        let message = || format!("expected shown = {shown}");
        (is_open(world) == shown).then_some(()).ok_or_else(message)
    });
}

/// Only a row of the list is a button with the name of the file.
fn row_is_shown(world: &BddWorld, name: &str, shown: bool) {
    live_controls::eventually(name, || {
        let nodes = live_controls::nodes(world);
        let mut rows = nodes.iter().filter(|node| node.role == "button");
        let is_shown = rows.any(|node| node.name == name);
        let message = || format!("expected a row = {shown}");
        (is_shown == shown).then_some(()).ok_or_else(message)
    });
}
