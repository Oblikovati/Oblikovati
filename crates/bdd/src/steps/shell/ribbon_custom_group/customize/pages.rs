// SPDX-License-Identifier: GPL-2.0-only
//! The Keyboard page and the Marking Menu page of the dialog.

use super::{drive, setup::ensure_open, view::CustomizeView};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::{
            live_controls::{click, click_node, control, eventually},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{gherkin::Step, given, then, when};

const SEARCH: &str = "Search commands";
const ALIASES: &str = "Use default multi-character command aliases";
const CLASSIC: &str = "Use Classic Context Menu";
const LISTS: [&str; 6] = [
    "Sub-Environment",
    "Environment",
    "Marking Menu Style",
    "Overflow Menu",
    "Categories",
    "Command type",
];
/// The names that the reference gives to commands which have a different name here.
const LOCATION_NAMES: [(&str, &str); 2] = [("Work Plane", "Offset"), ("New Sketch", "Sketch")];

#[when(
    regex = r#"^the user (?:selects|returns to) the "?(?:Ribbon|Keyboard|Marking Menu)"?(?: customization)? tab$"#
)]
fn select_page(world: &mut BddWorld, step: &Step) {
    let pages = ["Ribbon", "Keyboard", "Marking Menu"];
    let page = pages
        .into_iter()
        .find(|page| step.value.contains(page))
        .expect("a page");
    show_page(world, page);
}

fn show_page(world: &mut BddWorld, page: &str) {
    click(world, "tab", page);
    eventually("page of the dialog", || {
        let front = control(world, "tab", page)?.checked.then_some(());
        front.ok_or_else(|| format!("page {page:?}: expected it in front"))
    });
}

#[given("this is the same application session in which Marking Menu was previously selected")]
fn marking_page_was_open(world: &mut BddWorld) {
    show_page(world, "Marking Menu");
}

#[then("Ribbon, Keyboard and Marking Menu tabs are available")]
fn pages_available(world: &mut BddWorld) {
    for page in ["Ribbon", "Keyboard", "Marking Menu"] {
        let _ = eventually("page of the dialog", || control(world, "tab", page));
    }
}

/// The list control that a step names, and the text that it must show.
fn list_of(text: &str) -> &'static str {
    let plain = text.replace("command-type", "Command type").to_lowercase();
    let plain = plain.replace("sub-environment selector", "sub-environment");
    let found = LISTS
        .into_iter()
        .find(|name| plain.contains(&name.to_lowercase()));
    found.unwrap_or_else(|| panic!("step {text:?}: expected one of {LISTS:?}"))
}

/// The page starts with the environment of the open document; a user can show a different one.
#[given(regex = r#"^(?:Environment|Sub-Environment|Marking Menu Style|Overflow Menu) is ".*"$"#)]
fn show_in_list(world: &mut BddWorld, step: &Step) {
    let value = step.value.split('"').nth(1).expect("a quoted value");
    let list = list_of(&step.value);
    let node = eventually("list of the page", || list_node(world, list));
    if node.value != value {
        click_node(world, &node);
        click(world, "list item", value);
    }
    expect::field_value(world, list, value);
}

#[then(
    regex = r#"^(?:the )?(?:Environment|environment selector|Sub-Environment|sub-environment selector|Marking Menu Style|Overflow Menu|Categories selector|command-type selector) (?:is|shows|remains) ".*"$"#
)]
fn list_shows(world: &mut BddWorld, step: &Step) {
    let value = step.value.split('"').nth(1).expect("a quoted value");
    expect::field_value(world, list_of(&step.value), value);
}

#[given("the Categories and command-type selectors both show \"All\"")]
#[then("the Categories and command-type selectors remain set to \"All\"")]
fn filters_show_all(world: &mut BddWorld) {
    expect::field_value(world, "Categories", "All");
    expect::field_value(world, "Command type", "All");
}

#[given("the keyboard command search field is empty")]
#[then("the keyword search field is empty")]
fn search_is_empty(world: &mut BddWorld) {
    expect::field_value(world, SEARCH, "");
}

#[then("the command search field is empty with \"All Commands\" selected")]
fn marking_search_is_empty(world: &mut BddWorld) {
    expect::field_value(world, SEARCH, "");
    expect::text_shown(world, &["All Commands"]);
}

#[then("the command list has Keys, Command Name, Type and Category columns")]
fn keyboard_columns(world: &mut BddWorld) {
    expect::text_shown(world, &["Keys", "Command Name", "Type", "Category"]);
}

/// One row of the keyboard list: the name, and its category as the last text of the row.
struct KeyboardRow {
    name: String,
    category: String,
}

fn keyboard_rows(world: &BddWorld) -> Result<Vec<KeyboardRow>, String> {
    let nodes = world.query_widgets()?;
    let start = nodes
        .iter()
        .rposition(|it| it.role == "label" && it.name == "Category");
    let start = start.ok_or("expected the Category column on the Keyboard page")? + 1;
    let end = nodes
        .iter()
        .position(|it| it.name == ALIASES)
        .unwrap_or(nodes.len());
    let (mut rows, mut labels) = (Vec::new(), 0);
    let mut name = String::new();
    for node in &nodes[start..end] {
        if node.role == "list item" {
            (name, labels) = (node.name.clone(), 0);
            continue;
        }
        labels += 1;
        if labels == 2 {
            rows.push(KeyboardRow {
                name: name.clone(),
                category: node.name.clone(),
            });
        }
    }
    Ok(rows)
}

fn check_rows(world: &BddWorld, probe: impl Fn(&[KeyboardRow]) -> bool) {
    eventually("rows of the Keyboard page", || {
        let rows = keyboard_rows(world)?;
        let names: Vec<_> = rows.iter().map(|row| (&row.name, &row.category)).collect();
        probe(&rows)
            .then_some(())
            .ok_or_else(|| format!("unexpected rows {names:?}"))
    });
}

#[then("the command list is populated")]
#[then("the keyboard command list is displayed")]
#[then("the unfiltered command list is restored")]
fn keyboard_list_is_full(world: &mut BddWorld) {
    check_rows(world, |rows| rows.len() > 10);
}

#[when(regex = r#"^the user types "pattern" in the search field$"#)]
fn search_pattern(world: &mut BddWorld) {
    ops::click_control(world, SEARCH);
    ops::type_live_text(world, "pattern");
    expect::field_value(world, SEARCH, "pattern");
}

#[then("the visible command rows have names containing \"Pattern\" regardless of case")]
fn rows_match_pattern(world: &mut BddWorld) {
    check_rows(world, |rows| {
        let matches = |row: &KeyboardRow| row.name.to_lowercase().contains("pattern");
        !rows.is_empty() && rows.iter().all(matches)
    });
}

#[then("matching commands remain visible from more than one category")]
fn rows_of_two_categories(world: &mut BddWorld) {
    check_rows(world, |rows| {
        rows.iter().any(|row| row.category != rows[0].category)
    });
}

#[when("the user selects the clear-search control")]
fn clear_search(world: &mut BddWorld) {
    click(world, "button", "Clear");
}

#[then("no keyboard mapping has changed")]
fn no_mapping_changed(world: &mut BddWorld) {
    if CustomizeView::read(world).is_err() {
        // The application keeps the page, thus the new dialog shows what the closed one left.
        drive::open_from(world, "Tools");
        keyboard_list_is_full(world);
    }
    expect::field_value(world, SEARCH, "");
    expect::widget_enabled(world, &["OK", "Apply"], false);
}

#[then(
    regex = r#"^"(?:Use default multi-character command aliases|Use Classic Context Menu)" is unchecked$"#
)]
#[given("\"Use Classic Context Menu\" is unchecked")]
fn box_is_clear(world: &mut BddWorld, step: &Step) {
    let name = if step.value.contains(CLASSIC) {
        CLASSIC
    } else {
        ALIASES
    };
    expect::widget_checked(world, &[name], false);
}

#[when("the user checks \"Use Classic Context Menu\"")]
fn check_classic(world: &mut BddWorld) {
    click(world, "check box", CLASSIC);
}

#[then("the option is checked")]
fn classic_is_checked(world: &mut BddWorld) {
    expect::widget_checked(world, &[CLASSIC], true);
}

#[then("the Reset All Keys and Copy to Clipboard controls are visible")]
#[then(regex = r"^(?:the )?Restore Default (?:control )?is visible$")]
fn page_buttons(world: &mut BddWorld, step: &Step) {
    let names = ["Reset All Keys", "Copy to Clipboard", "Restore Default"];
    let named: Vec<&str> = names
        .into_iter()
        .filter(|it| step.value.contains(it))
        .collect();
    expect::widget_enabled(world, &named, true);
}

#[then("the marking menu customization controls are displayed")]
fn marking_controls(world: &mut BddWorld) {
    expect::text_shown(
        world,
        &[
            "Environment",
            "Marking Menu Style",
            "Overflow Menu",
            "North",
        ],
    );
}

/// The commands at the eight places around the pointer, as the page shows them.
fn locations(world: &BddWorld) -> Result<Vec<(String, String)>, String> {
    const SIDES: [&str; 8] = [
        "North",
        "North East",
        "East",
        "South East",
        "South",
        "South West",
        "West",
        "North West",
    ];
    let nodes = world.query_widgets()?;
    let value = |side: &&str| {
        let list = nodes
            .iter()
            .find(|it| it.name == **side && !it.value.is_empty());
        list.map(|it| ((**side).to_owned(), it.value.clone()))
    };
    let found: Vec<_> = SIDES.iter().filter_map(value).collect();
    let complete = found.len() == SIDES.len();
    complete
        .then_some(found.clone())
        .ok_or_else(|| format!("expected 8 places, got {found:?}"))
}

fn expect_locations(world: &BddWorld, wanted: &[(&str, &str)]) {
    eventually("places of the marking menu", || {
        let shown = locations(world)?;
        for (side, command) in wanted {
            let same = |name: &str| {
                LOCATION_NAMES
                    .iter()
                    .any(|it| it.0 == *command && name.contains(it.1))
            };
            let fits =
                |it: &&(String, String)| it.0 == *side && (it.1.contains(command) || same(&it.1));
            if !shown.iter().any(|it| fits(&it)) {
                return Err(format!("{side}: expected {command:?}, got {shown:?}"));
            }
        }
        Ok(())
    });
}

#[then("the menu-location area shows the configured sketch command positions")]
fn sketch_locations(world: &mut BddWorld) {
    expect_locations(world, &[]);
    let shown = locations(world).expect("places of the marking menu");
    let empty = shown
        .iter()
        .filter(|(_, command)| command == "None")
        .count();
    assert!(
        empty < shown.len(),
        "expected commands at the places, got {shown:?}"
    );
}

#[then(regex = r"^the menu-location area shows Fillet above the center, .*$")]
fn part_locations(world: &mut BddWorld) {
    expect_locations(
        world,
        &[
            ("North", "Fillet"),
            ("North West", "Measure"),
            ("West", "Undo"),
            ("North East", "Extrude"),
            ("East", "Revolve"),
            ("South West", "Work Plane"),
            ("South East", "Hole"),
            ("South", "New Sketch"),
        ],
    );
}

#[then(regex = r#"^the menu-location layout shows "Bend", .*$"#)]
fn space_sketch_locations(world: &mut BddWorld, step: &Step) {
    let wanted: Vec<&str> = step.value.split('"').skip(1).step_by(2).collect();
    eventually("places of the marking menu", || {
        let shown = locations(world)?;
        let missing = wanted
            .iter()
            .find(|name| !shown.iter().any(|it| it.1 == **name));
        missing.map_or(Ok(()), |name| {
            Err(format!("expected {name:?} in {shown:?}"))
        })
    });
}

fn list_node(world: &BddWorld, list: &str) -> Result<A11yNode, String> {
    let nodes = world.query_widgets()?;
    let found = nodes
        .iter()
        .find(|it| it.name == list && !it.value.is_empty());
    found
        .cloned()
        .ok_or_else(|| format!("list {list:?}: expected it on the page"))
}

#[when(
    regex = r"^the user opens the (?:Environment|Sub-Environment|Marking Menu Style|Overflow Menu) selector$"
)]
fn open_selector(world: &mut BddWorld, step: &Step) {
    let list = list_of(&step.value);
    let node = eventually("list of the page", || list_node(world, list));
    click_node(world, &node);
    eventually("open list", || {
        let open = !drive_rows(world)?.is_empty();
        open.then_some(())
            .ok_or_else(|| format!("list {list:?}: expected its rows"))
    });
}

/// The rows of the open list directly follow the node of that list.
fn drive_rows(world: &BddWorld) -> Result<Vec<A11yNode>, String> {
    let nodes = super::view::dialog_nodes(world)?;
    let is_list = |it: &A11yNode| LISTS.contains(&&*it.name) && !it.value.is_empty();
    let row = |it: &&A11yNode| it.role == "list item" && it.value.is_empty();
    let rows = |at: usize| nodes[at + 1..].iter().take_while(row).cloned().collect();
    let lists = (0..nodes.len()).filter(|at| is_list(&nodes[*at]));
    let open = lists
        .map(rows)
        .find(|rows: &Vec<A11yNode>| !rows.is_empty());
    Ok(open.unwrap_or_default())
}

#[when("the user selects \"3D Sketch\" in the Environment selector")]
fn select_space_sketch(world: &mut BddWorld) {
    let node = eventually("Environment list", || list_node(world, "Environment"));
    click_node(world, &node);
    click(world, "list item", "3D Sketch");
    expect::field_value(world, "Environment", "3D Sketch");
}

#[then(regex = r#"^the available (?:overflow )?(?:choices|styles) include .*$"#)]
fn choices_offered(world: &mut BddWorld, step: &Step) {
    let wanted: Vec<&str> = step.value.split('"').skip(1).step_by(2).collect();
    eventually("choices of the open list", || {
        let rows = drive_rows(world)?;
        let missing = wanted
            .iter()
            .find(|name| !rows.iter().any(|row| row.name == **name));
        missing.map_or(Ok(()), |name| {
            Err(format!("expected {name:?} in the open list"))
        })
    });
}

#[then(
    regex = r#"^"(?:None Selected|2D Sketch|Show Icon and Text|Full Menu)" remains (?:highlighted|selected)$"#
)]
fn choice_is_marked(world: &mut BddWorld, step: &Step) {
    let wanted = step.value.split('"').nth(1).expect("a quoted choice");
    eventually("marked choice", || {
        let rows = drive_rows(world)?;
        let marked = rows.iter().find(|row| row.checked).map(|row| &*row.name);
        let good = (marked == Some(wanted)).then_some(());
        good.ok_or_else(|| format!("expected {wanted:?} to be marked, got {marked:?}"))
    });
}

#[when("the user dismisses the selector without choosing an option")]
fn dismiss_selector(world: &mut BddWorld) {
    ops::tap_live_key(world, "Escape");
    eventually("closed list", || {
        let rows = drive_rows(world)?;
        rows.is_empty()
            .then_some(())
            .ok_or_else(|| format!("expected no rows, got {rows:?}"))
    });
}

#[given("ribbon customization is open on the \"Keyboard\" tab")]
fn keyboard_page_is_open(world: &mut BddWorld) {
    ensure_open(world);
    drive::wait_open(world);
    show_page(world, "Keyboard");
}
