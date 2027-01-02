// SPDX-License-Identifier: GPL-2.0-only
//! The user leaves an appearance and opens it again from the browser.

use super::{
    form, lists, numbers, pictures,
    windows::{self, BROWSER, EDITOR, TEXTURE},
};
use crate::{
    steps::shell::{live_controls::nodes, shared::double_click_control},
    world::BddWorld,
};
use cucumber::{given, then, when};

const SEARCH: &str = "Search Appearances";
const BLANK: &str = "Library Appearances: No results";

/// The name of the appearance that the user edited last.
pub(super) fn edited(world: &BddWorld) -> String {
    let name = world.shell.appearance.edited.clone();
    name.expect("a step before this one edits an appearance")
}

fn search(world: &mut BddWorld, text: &str) {
    let field = windows::control(world, BROWSER, "text", SEARCH);
    crate::steps::shell::live_controls::click_node(world, &field);
    world
        .key_combo(&[crate::KEYSYM_CONTROL_L], u32::from(b'a'))
        .expect("select the old search");
    world.type_text(text).expect("type the search");
}

#[when(expr = "I search the Appearance Browser for {string}")]
fn search_for(world: &mut BddWorld, text: String) {
    search(world, &text);
}

#[then(expr = "the document results show {string} with a blue preview")]
fn blue_row(world: &mut BddWorld, name: String) {
    let row = windows::browser_row(world, &name);
    let [x, y, _, height] = row.bounds.expect("a row on the screen");
    let thumbnail = [x, y, height, height];
    let picture = crate::steps::drawing::frame_probe::pictures_at(world, &[thumbnail], 48);
    let color = pictures::Picture::new(picture[0].clone()).color();
    assert!(
        pictures::is_blue(color),
        "thumbnail: expected blue, got {color:?}"
    );
}

#[then("its type is Generic and its category is Uncategorized")]
fn row_facts(world: &mut BddWorld) {
    let name = edited(world);
    let row = windows::browser_row(world, &name);
    assert_eq!(row.value, "Generic, Uncategorized");
}

#[then("the library results report no match")]
fn no_library_row(world: &mut BddWorld) {
    crate::steps::shell::live_controls::eventually("empty library search results", || {
        let part = form::part_of(&nodes(world), BROWSER);
        let has_empty_label = part.iter().any(|node| {
            node.role == "label"
                && (node.name == BLANK
                    || (node.name.starts_with('"') && node.name.ends_with("not found")))
        });
        if !has_empty_label {
            let labels: Vec<&str> = part
                .iter()
                .filter(|node| node.role == "label")
                .map(|node| node.name.as_str())
                .collect();
            return Err(format!(
                "expected empty Library Appearances status label in {BROWSER}, got {labels:?}"
            ));
        }
        let library_rows: Vec<&str> = part
            .iter()
            .skip_while(|node| node.name != "Library Appearances")
            // An appearance has a type and a category, "Generic, Uncategorized"; a filter has not.
            .filter(|node| node.role == "list item" && node.value.contains(", "))
            .map(|node| node.name.as_str())
            .collect();
        if !library_rows.is_empty() {
            return Err(format!(
                "expected no library rows under Library Appearances, got {library_rows:?}"
            ));
        }
        Ok(())
    });
}

/// The document rows are above the title of the library list.
fn other_row(world: &BddWorld, name: &str) -> Option<String> {
    let part = form::part_of(&nodes(world), BROWSER);
    let rows = part
        .iter()
        .take_while(|node| node.name != "Library Appearances");
    let mut rows = rows.filter(|node| node.role == "list item");
    let other = rows.find(|node| node.name != name)?;
    Some(other.name.clone())
}

#[when("I select another document appearance in the Appearance Browser")]
#[when("I select a different document appearance in the Appearance Browser")]
fn select_other(world: &mut BddWorld) {
    let name = edited(world);
    let other = other_row(world, &name).expect("a second appearance in the document");
    let row = windows::browser_row(world, &other);
    crate::steps::shell::live_controls::click_node(world, &row);
    windows::await_closed(world, EDITOR);
}

fn find_and_open(world: &mut BddWorld) {
    let name = edited(world);
    search(world, &name);
    windows::browser_row(world, &name);
    double_click_control(world, &name);
}

#[when("I find and reopen the edited Generic appearance")]
#[when("I find and reopen the wood appearance in the same document")]
fn reopen(world: &mut BddWorld) {
    find_and_open(world);
    windows::await_window(world, EDITOR);
}

#[when("I open the original Ceramic appearance again")]
fn open_original(world: &mut BddWorld) {
    find_and_open(world);
}

#[when("I find and reopen the edited appearance and open its Checker texture")]
fn reopen_with_texture(world: &mut BddWorld) {
    reopen(world);
    world.shell.appearance.section = None;
    lists::check(world, "Image", "Checker");
    form::press(world, "Image");
    windows::await_window(world, TEXTURE);
}

#[then("the Texture Editor displays width 6 inches, height 12 inches, and rotation 45 degrees")]
#[given(
    "a Generic document appearance has a Checker texture with unlinked sample width 6 inches, height 12 inches, and rotation 45 degrees"
)]
fn kept_transforms(world: &mut BddWorld) {
    numbers::check(world, "Sample Width", "6 inches");
    numbers::check(world, "Sample Height", "12 inches");
    numbers::check(world, "Rotation", "45 degrees");
    let link = form::switch(world, "Link Sample Size").expect("check box");
    assert!(!link.checked, "sample size: expected no link");
}
