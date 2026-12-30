// SPDX-License-Identifier: GPL-2.0-only
//! Keys that work on the rows of the two lists and on the open lists.

use super::{
    drive::{
        self, CATEGORY, Press, TARGET, open_list, open_rows, point_at_source, point_at_staged,
    },
    view::{CustomizeView, check, same},
    wording::{SEPARATOR, commands_in, targets_in},
};
use crate::{
    KEYSYM_CONTROL_L,
    steps::shell::{live_controls::eventually, shared as ops},
    world::BddWorld,
};
use cucumber::{gherkin::Step, then, when};

#[when("the user presses Shift+Down")]
fn extend_down(world: &mut BddWorld) {
    ops::press_live_combo(world, "Shift", "Down");
}

#[when(
    regex = r"^the user presses (?:Home|End|Page Down|Page Up|Up|Down again|Enter while the list has focus|Escape to close it)$"
)]
#[when(regex = r#"^the user presses "Z"$"#)]
#[when("the user presses the Z key while the available commands list has focus")]
fn press_key(world: &mut BddWorld, step: &Step) {
    ops::tap_live_key(world, key_in(&step.value));
}

fn key_in(text: &str) -> &'static str {
    let keys = [
        ("Page Down", "PageDown"),
        ("Page Up", "PageUp"),
        ("Home", "Home"),
        ("End", "End"),
        ("Up", "Up"),
        ("Down", "Down"),
        ("Enter", "Return"),
        ("Escape", "Escape"),
        ("Z", "z"),
    ];
    let found = keys.into_iter().find(|(word, _)| text.contains(word));
    found
        .unwrap_or_else(|| panic!("key in {text:?}: expected one of {keys:?}"))
        .1
}

#[when("the user presses Space")]
#[when("the user presses Space again")]
fn press_space(world: &mut BddWorld) {
    ops::tap_live_key(world, "Space");
}

#[when("the user presses Down")]
fn press_down(world: &mut BddWorld) {
    ops::tap_live_key(world, "Down");
}

#[when("the user presses Delete")]
fn press_delete(world: &mut BddWorld) {
    ops::tap_live_key(world, "Delete");
}

#[when("the user presses Tab and then Space")]
fn tab_space(world: &mut BddWorld) {
    ops::tap_live_key(world, "Tab");
    ops::tap_live_key(world, "Space");
}

#[when(regex = r"^the user presses Ctrl\+A while the .* list has focus$")]
fn select_all(world: &mut BddWorld) {
    world
        .key_combo(&[KEYSYM_CONTROL_L], u32::from(b'a'))
        .expect("Ctrl+A");
}

/// "Cancel Sketch" is in the custom panel in one scenario, and in the source in the other.
#[when(regex = r"^the user selects .* and presses (?:Shift\+Down|Page Down|Home)$")]
fn click_then_key(world: &mut BddWorld, step: &Step) {
    let row = commands_in(&step.value)[0];
    let view = CustomizeView::read(world).expect("Customize dialog");
    if view.staged_row(row).is_ok() {
        point_at_staged(world, row, Press::Click);
    } else {
        point_at_source(world, row, Press::Click);
    }
    if step.value.ends_with("Shift+Down") {
        return extend_down(world);
    }
    ops::tap_live_key(world, key_in(&step.value));
}

#[when(regex = r"^the user selects .* and extends the selection down to .*$")]
fn extend_to(world: &mut BddWorld, step: &Step) {
    point_at_staged(world, commands_in(&step.value)[0], Press::Click);
    extend_down(world);
}

#[when(regex = r"^the user presses End and then Home while the pointer remains over that row$")]
fn end_then_home(world: &mut BddWorld) {
    ops::tap_live_key(world, "End");
    ops::tap_live_key(world, "Home");
    point_at_source(world, "2D Sketches", Press::Hover);
}

#[when(
    regex = r"^the user (?:opens|clicks) the (?:command category|command-source) (?:list|selector)(?: again)?$"
)]
#[when("the user opens the command category list and presses Down")]
fn open_categories(world: &mut BddWorld, step: &Step) {
    open_list(world, CATEGORY);
    if step.value.ends_with("Down") {
        ops::tap_live_key(world, "Down");
    }
}

#[when(
    regex = r"^the user (?:opens|clicks) the (?:custom panel target|target|target tab) selector(?: again)?$"
)]
fn open_targets(world: &mut BddWorld) {
    open_list(world, TARGET);
}

#[when(regex = r"^the user presses (?:Up|Down) (?:and Enter )?to (?:highlight|select) Part \w+$")]
fn choose_target_by_key(world: &mut BddWorld, step: &Step) {
    let target = targets_in(&step.value)[0];
    ops::tap_live_key(world, key_in(&step.value));
    if step.value.contains("Enter") {
        ops::tap_live_key(world, "Return");
        return check(world, "custom panel", |view| same(&*view.target, target));
    }
    eventually("highlighted panel", || {
        highlighted_row(world, TARGET, target)
    });
}

#[when("the user closes the selector with Escape")]
fn escape_selector(world: &mut BddWorld) {
    ops::tap_live_key(world, "Escape");
}

fn highlighted_row(world: &BddWorld, list: &str, name: &str) -> Result<(), String> {
    let rows = open_rows(&CustomizeView::read(world)?, list);
    let marked = rows
        .iter()
        .find(|row| row.checked)
        .map(|row| row.name.clone());
    same(marked.as_deref(), Some(name))
}

fn expect_list_open(world: &BddWorld, list: &str, open: bool) {
    check(world, "open list", |view| {
        let rows = open_rows(view, list).len();
        same(rows > 0, open).map_err(|cause| format!("rows of {list:?}, {rows} shown: {cause}"))
    });
}

#[then(regex = r"^the (?:command-source|target) list (?:closes|is not open)$")]
#[then("the selector closes without changing the target or custom panel list")]
fn list_is_closed(world: &mut BddWorld, step: &Step) {
    let list = if step.value.contains("source") {
        CATEGORY
    } else {
        TARGET
    };
    expect_list_open(world, list, false);
    if step.value.contains("without changing") {
        check(world, "custom panel", |view| {
            same(&*view.target, "Part | Tools")
        });
        super::checks::expect_empty(world);
    }
}

#[then(regex = r"^the (?:target|command-source) list opens with .* selected$")]
#[then(regex = r"^Macros has (?:the )?keyboard focus in the open (?:category )?list$")]
fn list_is_open(world: &mut BddWorld, step: &Step) {
    let (list, row) = if step.value.contains("the target") {
        (TARGET, "Part | Tools")
    } else if step.value.contains("Macros") {
        (CATEGORY, "Macros")
    } else {
        (CATEGORY, "All Commands")
    };
    eventually("open list", || highlighted_row(world, list, row));
}

#[then("All Commands and other categories are visible in the list")]
fn categories_shown(world: &mut BddWorld) {
    check(world, "categories", |view| {
        let rows = open_rows(view, CATEGORY);
        let first = rows.first().map(|row| &*row.name);
        same((first, rows.len() > 1), (Some("All Commands"), true))
    });
}

#[then("2D Sketches is added after 2-D Drawing")]
#[then("3D Annotations is added after 2D Sketches")]
fn row_is_after(world: &mut BddWorld, step: &Step) {
    let [new, before] = commands_in(&step.value)[..] else {
        panic!("step {:?}: expected two commands", step.value);
    };
    check(world, "custom panel", |view| {
        let names = view.staged_names();
        same(names.windows(2).last(), Some(&[before, new][..]))
    });
}

#[then(
    regex = r"^the (?:customization dialog and category list|category list and customization dialog) close$"
)]
fn both_closed(world: &mut BddWorld) {
    drive::wait_closed(world);
}

/// The part and assembly panels of the reference; a panel without commands is gray here.
#[then(regex = r"^(?:the visible|they also) .*(?:part targets|assembly targets)? ?include .*$")]
fn targets_offered(world: &mut BddWorld, step: &Step) {
    let (_, names) = step
        .value
        .split_once(" include ")
        .expect("names after 'include'");
    let kind = if step.value.contains("assembly") {
        "Assembly"
    } else {
        "Part"
    };
    let names = names.replace(" and ", ", ");
    let named = names.split(", ").filter(|name| !name.starts_with("the "));
    let wanted: Vec<String> = named.map(|name| format!("{kind} | {name}")).collect();
    check(world, "custom panels", |view| {
        let rows = open_rows(view, TARGET);
        let missing = wanted
            .iter()
            .find(|name| !rows.iter().any(|row| row.name == **name));
        same(missing, None)
    });
}

#[when("the user clicks an empty area of the target list")]
fn click_empty_target(world: &mut BddWorld) {
    let view = CustomizeView::read(world).expect("Customize dialog");
    let label = |name: &str| {
        view.nodes
            .iter()
            .rfind(|it| it.role == "label" && it.name == name)
    };
    let [x, y, _, height] = label("Name")
        .and_then(|it| it.bounds)
        .expect("column title");
    // Two rows below the titles there is no staged command in this scenario.
    world
        .click_at([x + 20, y + 4 * height])
        .expect("click the empty list");
    assert_ne!(
        view.source_names().first(),
        None,
        "rows, separator {SEPARATOR}"
    );
}
