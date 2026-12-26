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
/// let nodes = [A11yNode { name: "Apply".into(), role: "push button".into(), bounds: None, enabled: true, checked: false, focused: false, value: String::new(), modal: false }];
/// assert_eq!(find_widget_by_name(&nodes, "apply").unwrap().name, "Apply");
/// ```
pub fn find_widget_by_name<'a>(nodes: &'a [A11yNode], query: &str) -> Option<&'a A11yNode> {
    let needle = plain(query);
    if needle.is_empty() {
        return None;
    }
    best(nodes, |name| name == needle).or_else(|| best(nodes, |name| starts_word(name, &needle)))
}

/// The widget on the screen that the user means, when `matches` accepts its complete name.
pub(crate) fn find_shown_widget(
    nodes: &[A11yNode],
    matches: impl Fn(&str) -> bool,
) -> Option<&A11yNode> {
    best(nodes, matches).filter(|node| node.bounds.is_some())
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
    let mut layers = Layers::default();
    for node in nodes {
        let layer = layers.enter(node);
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
    layer: usize,
    control: bool,
}

impl Rank {
    fn of(node: &A11yNode, layer: usize) -> Self {
        let passive = ["label", "dialog", "frame", "application", "panel", "menu"];
        Self {
            on_screen: node.bounds.is_some(),
            layer,
            control: !passive.contains(&node.role.as_str()),
        }
    }
}

/// A modal dialog is in front of all other dialogs, also when one of them comes later.
const MODAL_LAYER: usize = 1_000;
/// A menu is above each dialog, because a dialog can open a menu.
const MENU_LAYER: usize = 1_000_000;

/// The areas of the dialogs and the open menus that the tree walk has found, in draw order.
#[derive(Default)]
struct Layers {
    /// The area of a dialog, and whether it stops the rest of the window.
    dialogs: Vec<([i16; 4], bool)>,
    menus: Vec<[i16; 4]>,
}

impl Layers {
    /// The layer of `node`: 0 is the window, a higher number is nearer to the user.
    fn enter(&mut self, node: &A11yNode) -> usize {
        match (&*node.role, node.bounds) {
            ("dialog", Some(area)) => self.dialogs.push((area, node.modal)),
            ("menu", Some(area)) => self.menus.push(area),
            _ => {}
        }
        let Some(at) = node.center() else { return 0 };
        let covers = |area: &[i16; 4]| contains(*area, at);
        if let Some(index) = self.menus.iter().rposition(covers) {
            return MENU_LAYER + index;
        }
        let owner = self.dialogs.iter().rposition(|(area, _)| covers(area));
        owner.map_or(0, |index| {
            index
                + 1
                + if self.dialogs[index].1 {
                    MODAL_LAYER
                } else {
                    0
                }
        })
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
