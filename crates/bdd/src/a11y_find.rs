// SPDX-License-Identifier: GPL-2.0-only
//! Search of the widget that a user means with a name (#4404).

use crate::a11y::A11yNode;

/// Find the widget that a user means with `query`.
///
/// A full name comes before the start of a word in a name, a menu and the front dialog come before
/// the window behind them, and a control comes before a caption. Thus "Open" is the button of the
/// Open dialog, not the title of the dialog or the button in the toolbar.
///
/// # Example
/// ```
/// use oblikovati_bdd::{A11yNode, find_widget_by_name};
/// let nodes = [A11yNode { name: "Apply".into(), role: "push button".into(), bounds: None, enabled: true, checked: false, value: String::new(), modal: false }];
/// assert_eq!(find_widget_by_name(&nodes, "apply").unwrap().name, "Apply");
/// ```
pub fn find_widget_by_name<'a>(nodes: &'a [A11yNode], query: &str) -> Option<&'a A11yNode> {
    let needle = plain(query);
    if needle.is_empty() {
        return None;
    }
    best(nodes, |name| name == needle).or_else(|| best(nodes, |name| starts_word(name, &needle)))
}

/// Lower case, without the ellipsis that says that a command opens a dialog.
fn plain(name: &str) -> String {
    let lower = name.trim().to_lowercase();
    lower.trim_end_matches(['.', '…']).trim_end().to_owned()
}

/// "ok" is not in "look", but "extrusion" is in "extrusion1".
fn starts_word(name: &str, needle: &str) -> bool {
    name.match_indices(needle)
        .any(|(at, _)| !name[..at].ends_with(char::is_alphanumeric))
}

fn best(nodes: &[A11yNode], matches: impl Fn(&str) -> bool) -> Option<&A11yNode> {
    let mut found: Option<(Rank, &A11yNode)> = None;
    let mut dialogs = Dialogs::default();
    for node in nodes {
        let layer = dialogs.enter(node);
        let rank = Rank::of(node, layer);
        if matches(&plain(&node.name)) && found.as_ref().is_none_or(|(best, _)| rank > *best) {
            found = Some((rank, node));
        }
    }
    found.map(|(_, node)| node)
}

/// The order of the fields is the order of importance.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Rank {
    on_screen: bool,
    menu: bool,
    layer: usize,
    control: bool,
}

impl Rank {
    fn of(node: &A11yNode, layer: usize) -> Self {
        let passive = ["label", "dialog", "frame", "application", "panel"];
        Self {
            on_screen: node.bounds.is_some(),
            menu: node.role.contains("menu item"),
            layer,
            control: !passive.contains(&node.role.as_str()),
        }
    }
}

/// More than the number of dialogs of a window, thus a modal dialog is in front of all others.
const FRONT: usize = 1_000_000;

/// The dialogs that the tree walk has found, with the number of the one that has a node.
#[derive(Default)]
struct Dialogs {
    count: usize,
    layer: usize,
    area: Option<[i16; 4]>,
}

impl Dialogs {
    /// The layer of `node`: 0 is the window, a higher number is a dialog nearer to the user.
    fn enter(&mut self, node: &A11yNode) -> usize {
        if node.role == "dialog" && node.bounds.is_some() {
            self.count += 1;
            self.area = node.bounds;
            self.layer = self.count + if node.modal { FRONT } else { 0 };
            return self.layer;
        }
        let inside = self
            .area
            .zip(node.center())
            .is_some_and(|(area, at)| contains(area, at));
        if inside { self.layer } else { 0 }
    }
}

fn contains(area: [i16; 4], at: [i16; 2]) -> bool {
    let [x, y, width, height] = area.map(i32::from);
    let [at_x, at_y] = at.map(i32::from);
    (x..x + width).contains(&at_x) && (y..y + height).contains(&at_y)
}

#[cfg(test)]
#[path = "a11y_find_tests.rs"]
mod a11y_find_tests;
