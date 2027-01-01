// SPDX-License-Identifier: GPL-2.0-only
//! Checks of the visible widgets and of the status bar.

use super::{
    SETTLE_TIME,
    text::{has_words, missing, named, named_control, normalized, on_screen, shown_text},
};
use crate::{
    a11y::A11yNode,
    steps::{drawing::frame_probe::red_pixels_of_widget, part::panel_scroll::reveal},
    wait::wait_for,
    world::BddWorld,
};

/// Wait until `failure` gives no message for the live widgets; then fail with its last message.
fn settle(world: &BddWorld, failure: impl Fn(&[A11yNode]) -> Option<String>) {
    let mut last = None;
    let settled = wait_for(SETTLE_TIME, || {
        last = failure(&world.query_widgets().expect("query AccessKit widgets"));
        last.is_none().then_some(())
    });
    if settled.is_none() {
        panic!("{}", last.unwrap_or_default());
    }
}

/// Each entry of `wanted` is in the text of a visible widget.
///
/// # Example
/// `expect::text_shown(world, &["Radius", "5.000 mm"])`
pub fn text_shown(world: &BddWorld, wanted: &[&str]) {
    settle(world, |nodes| {
        let absent = missing(nodes, wanted);
        let message = || format!("visible text: expected {wanted:?}, but {absent:?} is not shown");
        (!absent.is_empty()).then(message)
    });
}

/// Each entry of `wanted` is in the open panel, which can be longer than its window: the wheel turns
/// to the entries that are not visible at first.
///
/// # Example
/// `expect::text_in_panel(world, &["Arc Mode", "Spans"])`
pub fn text_in_panel(world: &mut BddWorld, wanted: &[&str]) {
    const PANEL_OPENS: std::time::Duration = std::time::Duration::from_secs(2);
    let mut below = Vec::new();
    let all_shown = wait_for(PANEL_OPENS, || {
        let nodes = world.query_widgets().expect("query AccessKit widgets");
        below = missing(&nodes, wanted);
        below.is_empty().then_some(())
    });
    for name in below.into_iter().filter(|_| all_shown.is_none()) {
        reveal(world, name);
        text_shown(world, &[name]);
    }
}

/// No visible widget has an entry of `unwanted` in its text.
///
/// # Example
/// `expect::text_absent(world, &["Reset Handle"])`
pub fn text_absent(world: &BddWorld, unwanted: &[&str]) {
    settle(world, |nodes| {
        let found =
            on_screen(nodes).find(|n| unwanted.iter().any(|name| has_words(&shown_text(n), name)));
        found.map(|n| {
            format!(
                "visible text: expected none of {unwanted:?}, got {:?}",
                n.name
            )
        })
    });
}

/// The text in the field `name` is red, as the application shows a value that it cannot use.
///
/// # Example
/// `expect::red_text(world, "Value")`
pub fn red_text(world: &mut BddWorld, name: &str) {
    let red = red_pixels_of_widget(world, name);
    assert!(
        red > 0,
        "field {name:?}: expected red text, got no red pixel"
    );
}

/// The text in the field `name` is not red: the application can use the value.
///
/// # Example
/// `expect::normal_text(world, "Value")`
pub fn normal_text(world: &mut BddWorld, name: &str) {
    let red = red_pixels_of_widget(world, name);
    assert_eq!(red, 0, "field {name:?}: expected no red text");
}

/// A visible widget, such as the text of a dimension, has exactly the name `label`.
///
/// # Example
/// `expect::label_shown(world, "(18.5)")`
pub fn label_shown(world: &BddWorld, label: &str) {
    settle(world, |nodes| {
        let exact = on_screen(nodes).any(|n| normalized(&n.name) == normalized(label));
        (!exact).then(|| format!("visible label {label:?}: expected on the canvas, found none"))
    });
}

/// The field or the list `label` holds `value`; the end zeros of a number have no effect.
///
/// # Example
/// `expect::field_value(world, "Distance A", "8 mm")`
pub fn field_value(world: &BddWorld, label: &str, value: &str) {
    settle(world, |nodes| match named_control(nodes, label) {
        None => Some(format!(
            "field {label:?}: expected on the screen, found none"
        )),
        Some(node) if !holds(&node.value, value) => Some(format!(
            "field {label:?}: expected {value:?}, got {:?}",
            node.value
        )),
        Some(_) => None,
    });
}

/// The number in the field `label`, without its unit.
///
/// # Example
/// `expect::number_in_field(world, "Height") > 0.0`
pub fn number_in_field(world: &BddWorld, label: &str) -> f64 {
    let nodes = world.query_widgets().expect("query widgets");
    let node = named_control(&nodes, label);
    let shown = node
        .unwrap_or_else(|| panic!("field {label:?}: expected on the screen"))
        .value
        .clone();
    let number = shown.split_whitespace().next().unwrap_or_default();
    number
        .parse()
        .unwrap_or_else(|_| panic!("field {label:?}: expected a number, got {shown:?}"))
}

/// An empty value has no words, thus only an empty field holds it.
fn holds(shown: &str, value: &str) -> bool {
    if value.is_empty() {
        return shown.is_empty();
    }
    has_words(shown, value)
}

/// Each widget of `labels` has the check state `checked`.
///
/// # Example
/// `expect::widget_checked(world, &["Loop Select"], true)`
pub fn widget_checked(world: &BddWorld, labels: &[&str], checked: bool) {
    each_widget(world, labels, "checked", checked, |node| node.checked);
}

/// The radio button `name` is on. A tab or a panel of the ribbon can have the same name.
///
/// # Example
/// `expect::radio_chosen(world, "Surface")`
pub fn radio_chosen(world: &BddWorld, name: &str) {
    settle(world, |nodes| {
        let is_it = |node: &&A11yNode| node.role == "radio button" && node.name == name;
        let on = nodes.iter().any(|node| is_it(&node) && node.checked);
        (!on).then(|| format!("radio button {name:?}: expected on"))
    });
}

/// Each widget of `labels` has the enabled state `enabled`.
///
/// # Example
/// `expect::widget_enabled(world, &["Apply"], false)`
pub fn widget_enabled(world: &BddWorld, labels: &[&str], enabled: bool) {
    each_widget(world, labels, "enabled", enabled, |node| node.enabled);
}

/// The field `label` has the enabled state `enabled`; a button with the same name has no effect.
///
/// # Example
/// `expect::field_enabled(world, "File", false)`
pub fn field_enabled(world: &BddWorld, label: &str, enabled: bool) {
    settle(world, |nodes| match named_control(nodes, label) {
        None => Some(format!(
            "field {label:?}: expected on the screen, found none"
        )),
        Some(node) => (node.enabled != enabled)
            .then(|| format!("field {label:?}: expected enabled = {enabled}")),
    });
}

fn each_widget(
    world: &BddWorld,
    labels: &[&str],
    state: &str,
    expected: bool,
    read: impl Fn(&A11yNode) -> bool,
) {
    settle(world, |nodes| {
        labels.iter().find_map(|label| match named(nodes, label) {
            None => Some(format!(
                "widget {label:?}: expected on the screen, found none"
            )),
            Some(node) if read(node) != expected => {
                Some(format!("widget {label:?}: expected {state} = {expected}"))
            }
            Some(_) => None,
        })
    });
}

/// The status bar has each entry of `wanted`.
///
/// # Example
/// `expect::status(world, &["Select first point"])`
pub fn status(world: &BddWorld, wanted: &[&str]) {
    let client = world.client().expect("wire client");
    let mut text = String::new();
    let shown = wait_for(SETTLE_TIME, || {
        text = client.status().text().expect("status.getText").text;
        wanted.iter().all(|w| has_words(&text, w)).then_some(())
    });
    assert!(
        shown.is_some(),
        "status bar: expected {wanted:?}, got {text:?}"
    );
}

/// A dialog or a tool panel with the title of each entry is open, or none of them is open.
///
/// # Example
/// `expect::panel_open(world, &["Measure"], false)`
pub fn panel_open(world: &BddWorld, titles: &[&str], open: bool) {
    rows_of(world, is_dialog, "dialog or panel", titles, open);
}

/// The model browser has a row for each entry of `names`, or for none of them.
///
/// # Example
/// `expect::browser_rows(world, &["Extrusion1"], true)`
pub fn browser_rows(world: &BddWorld, names: &[&str], shown: bool) {
    rows_of(
        world,
        |n| n.role == "tree item",
        "browser row",
        names,
        shown,
    );
}

fn rows_of(
    world: &BddWorld,
    of_kind: impl Fn(&A11yNode) -> bool,
    kind: &str,
    names: &[&str],
    shown: bool,
) {
    settle(world, |nodes| {
        // The application has a space before a count, "Solid Bodies (1)", and a step has none.
        let close = |text: &str| text.replace(" (", "(");
        let is_row =
            |n: &A11yNode, name: &str| of_kind(n) && has_words(&close(&n.name), &close(name));
        let has = |name: &&&str| on_screen(nodes).any(|n| is_row(n, name));
        let wrong = names.iter().find(|name| has(name) != shown);
        wrong.map(|name| {
            let rows = on_screen(nodes).filter(|n| of_kind(n));
            let rows: Vec<_> = rows.map(|n| &n.name).collect();
            format!("{kind} {name:?}: expected shown = {shown}, got {rows:?}")
        })
    });
}

/// The dialog or panel `title` closes, but a different one, such as the browser, can stay open.
///
/// # Example
/// `expect::dialog_absent(world, "Save As")`
pub fn dialog_absent(world: &BddWorld, title: &str) {
    settle(world, |nodes| {
        let mut dialogs = nodes.iter().filter(|node| is_dialog(node));
        let found = dialogs.find(|node| normalized(&node.name) == normalized(title));
        found.map(|_| format!("dialog {title:?}: expected it to be closed"))
    });
}

/// A dialog is open, or no dialog is open.
///
/// # Example
/// `expect::dialog_open(world, false)`
pub fn dialog_open(world: &BddWorld, open: bool) {
    any_of_kind(world, is_dialog, "dialog", open);
}

/// A menu is open, or no menu is open.
///
/// # Example
/// `expect::menu_open(world, false)`
pub fn menu_open(world: &BddWorld, open: bool) {
    any_of_kind(world, |n| n.role == "menu", "menu", open);
}

/// No dialog is open, apart from the panels with a title in `panels`, such as the panel of the
/// tool in use.
///
/// # Example
/// `expect::no_dialog_except(world, &["Extend"])`
pub fn no_dialog_except(world: &BddWorld, panels: &[&str]) {
    let is_panel = |node: &A11yNode| panels.iter().any(|title| node.name == *title);
    any_of_kind(
        world,
        |node| is_dialog(node) && !is_panel(node),
        "dialog",
        false,
    );
}

fn any_of_kind(world: &BddWorld, of_kind: impl Fn(&A11yNode) -> bool, kind: &str, open: bool) {
    settle(world, |nodes| {
        let found = on_screen(nodes).find(|n| of_kind(n)).map(|n| &n.name);
        let message = || format!("{kind}: expected open = {open}, found {found:?}");
        (found.is_some() != open).then(message)
    });
}

fn is_dialog(node: &A11yNode) -> bool {
    node.role == "dialog"
}
