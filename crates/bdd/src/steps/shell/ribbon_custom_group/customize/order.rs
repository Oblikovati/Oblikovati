// SPDX-License-Identifier: GPL-2.0-only
//! The order of the rows and the part of a list that is on the screen.

use super::{
    drive::press,
    view::{CustomizeView, check, same},
    wording::{SEPARATOR, commands_in},
};
use crate::world::BddWorld;
use cucumber::{gherkin::Step, given, then, when};

/// The separator stays at the top; the commands below it follow their names.
pub(super) fn expect_name_order(world: &BddWorld, descending: bool) {
    check(world, "order of the available commands", |view| {
        name_order(view, descending)
    });
}

fn name_order(view: &CustomizeView, descending: bool) -> Result<(), String> {
    let names = view.source_names();
    let (first, commands) = names
        .split_first()
        .ok_or("expected rows, got an empty list")?;
    same(*first, SEPARATOR)?;
    let mut sorted: Vec<&str> = commands.to_vec();
    // "3-Point Arc" stands among the names that start with "3P", as in a telephone book.
    sorted.sort_by_key(|name| name.to_lowercase().replace('-', ""));
    if descending {
        sorted.reverse();
    }
    same(commands, &sorted[..])
}

#[given(
    regex = r"^the available commands? (?:commands |list )?(?:are|is) in (?:its observed )?ascending (?:name )?order$"
)]
fn ascending(world: &mut BddWorld) {
    expect_name_order(world, false);
}

#[given("the available commands are sorted in descending name order")]
fn descending(world: &mut BddWorld) {
    expect_name_order(world, false);
    press(world, "Name");
    expect_name_order(world, true);
}

#[when(regex = r"^the user clicks the available[- ]command(?: list)? Name header(?: again)?$")]
#[when("the user restores ascending name order and closes customization")]
fn click_header(world: &mut BddWorld, step: &Step) {
    press(world, "Name");
    if step.value.contains("closes") {
        expect_name_order(world, false);
        super::drive::close(world);
    }
}

#[when("the user clicks the custom panel list Name header twice")]
fn click_target_header(world: &mut BddWorld) {
    let view = CustomizeView::read(world).expect("Customize dialog");
    let mut headers = view
        .nodes
        .iter()
        .filter(|it| it.role == "label" && it.name == "Name");
    let header = headers
        .next_back()
        .expect("the Name column of the custom panel")
        .clone();
    for _ in 0..2 {
        crate::steps::shell::live_controls::click_node(world, &header);
    }
}

#[then(regex = r"^.*commands (?:appear|remain) in descending name order$")]
#[then("the visible source list begins with the separator and descending Zoom commands")]
fn is_descending(world: &mut BddWorld) {
    expect_name_order(world, true);
}

#[then("the separator remains at the top of the visible list")]
fn separator_on_top(world: &mut BddWorld) {
    check(world, "first visible row", |view| {
        first_visible(view, SEPARATOR)
    });
}

fn first_visible(view: &CustomizeView, name: &str) -> Result<(), String> {
    let first = view.source_on_screen().first().map(|row| row.name.clone());
    same(first.as_deref(), Some(name))
}

#[then(regex = r#"^the visible command names begin in (?:ascending|descending) order with .*$"#)]
fn names_begin_with(world: &mut BddWorld, step: &Step) {
    let quoted = step.value.split('"').skip(1).step_by(2);
    let wanted: Vec<&str> = quoted.collect();
    check(world, "visible commands", |view| {
        let rows = view.source_on_screen();
        let names = rows
            .iter()
            .map(|row| &*row.name)
            .filter(|name| *name != SEPARATOR);
        same(names.take(wanted.len()).collect(), wanted.clone())
    });
}

#[then("\"Zoom Window\" appears immediately below the separator")]
fn zoom_window_is_second(world: &mut BddWorld) {
    check(world, "second row", |view| {
        same(view.source_names().get(1).copied(), Some("Zoom Window"))
    });
}

#[then(regex = r#"^"3D Annotations" appears above "2D Sketches"$"#)]
fn above(world: &mut BddWorld, step: &Step) {
    let rows = commands_in(&step.value);
    check(world, "custom panel", |view| {
        same(view.staged_names(), rows.clone())
    });
}

#[given(regex = r"^All Commands lists .* immediately before .*$")]
fn neighbors(world: &mut BddWorld, step: &Step) {
    let rows = commands_in(&step.value);
    check(world, "available commands", |view| {
        let names = view.source_names();
        let found = names.windows(rows.len()).any(|pair| pair == rows);
        found
            .then_some(())
            .ok_or_else(|| format!("expected {rows:?} together in {names:?}"))
    });
}

#[given(
    "the available command list shows the separator and an unlabeled row above commands in ascending name order"
)]
fn unlabeled_row(world: &mut BddWorld) {
    check(world, "first rows", |view| {
        same(view.source_names().get(..2), Some(&[SEPARATOR, ""][..]))
    });
}

#[given(regex = r"^the source list shows .*$")]
fn source_is(world: &mut BddWorld, step: &Step) {
    let rows = commands_in(&step.value);
    check(world, "available commands", |view| {
        same(view.source_names(), rows.clone())
    });
}

#[given("the available list is at the top in the observed dialog size")]
#[given(regex = r#"^its first page shows "2D Sketches" and the separator$"#)]
fn list_at_top(world: &mut BddWorld, step: &Step) {
    let rows = commands_in(&step.value);
    check(world, "first page", |view| {
        first_visible(view, SEPARATOR)?;
        let page = view.source_on_screen();
        let hidden = rows
            .iter()
            .find(|row| !page.iter().any(|it| it.name == **row));
        same(hidden, None)
    });
}

#[then("the separator at the top of the available list is highlighted")]
fn top_separator_highlighted(world: &mut BddWorld) {
    check(world, "separator", |view| {
        first_visible(view, SEPARATOR)?;
        same(view.source_row(SEPARATOR)?.node.checked, true)
    });
}

#[then(regex = r#"^".*" is highlighted at the bottom of the available list$"#)]
fn bottom_highlighted(world: &mut BddWorld, step: &Step) {
    let name = step.value.split('"').nth(1).expect("a command in the step");
    check(world, "last visible row", |view| {
        let rows = view.source_on_screen();
        let last = rows.last().map(|row| (&*row.name, row.node.checked));
        same(last, Some((name, true)))
    });
}

/// "The rows remain in their original order" compares with the rows of the setup.
pub(super) fn expect_original_order(world: &BddWorld, text: &str) {
    let staged: &[&str] = if text.starts_with("the three rows") {
        &["2-D Drawing", "2D Sketches", "3D Annotations"]
    } else if text.starts_with("the staged rows") {
        &["Cancel Sketch", SEPARATOR, "Finish Sketch"]
    } else if text.starts_with("both rows") || text.starts_with("both staged rows") {
        &["2D Sketches", "3D Annotations"]
    } else {
        return;
    };
    check(world, "order of the staged rows", |view| {
        same(view.staged_names(), staged.to_vec())
    });
}

#[then("the staged rows remain in their original order")]
fn staged_order(world: &mut BddWorld, step: &Step) {
    expect_original_order(world, &step.value);
}
