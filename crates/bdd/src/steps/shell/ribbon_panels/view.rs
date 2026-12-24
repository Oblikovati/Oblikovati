// SPDX-License-Identifier: GPL-2.0-only
//! The ribbon as a user sees it now: tabs, panels, lists, and the windows below them.

use super::claims::{Display, Dock, PANELS, TABS};
use crate::{a11y::A11yNode, world::BddWorld};

/// A place on the screen: left, top, width, height.
pub(super) type Place = [i16; 4];

/// The titles are 18 points high in the narrow strip, and the buttons 36 points.
const TITLE_HEIGHT: i16 = 26;
/// A docked ribbon starts at the edge of the window.
const EDGE: i16 = 12;

pub(super) struct RibbonView {
    pub(super) nodes: Vec<A11yNode>,
}

impl RibbonView {
    pub(super) fn read(world: &BddWorld) -> Result<Self, String> {
        let nodes = world.query_widgets()?;
        Ok(Self { nodes })
    }

    fn shown(&self) -> impl Iterator<Item = (&A11yNode, Place)> {
        let on_screen = |node| -> Option<(&A11yNode, Place)> { Some((node, node.bounds?)) };
        self.nodes.iter().filter_map(on_screen)
    }

    pub(super) fn named(&self, name: &str) -> Option<&A11yNode> {
        self.shown().map(|it| it.0).find(|it| it.name == name)
    }

    /// The panels in the order of the ribbon.
    pub(super) fn panels(&self) -> Vec<(&'static str, Place)> {
        let title = |node: &A11yNode| {
            let name = node.name.strip_suffix(" panel")?;
            PANELS.into_iter().find(|it| *it == name)
        };
        let mut found: Vec<_> = self
            .shown()
            .filter_map(|(node, place)| Some((title(node)?, place)))
            .collect();
        let is_side = is_column(&found);
        found.sort_by_key(|(_, [x, y, ..])| if is_side { (*y, *x) } else { (*x, *y) });
        found.dedup_by_key(|it| it.0);
        found
    }

    pub(super) fn panel(&self, name: &str) -> Option<Place> {
        let panels = self.panels();
        panels.iter().find(|it| it.0 == name).map(|it| it.1)
    }

    fn inside(&self, [x, y, width, height]: Place) -> Vec<&A11yNode> {
        let within = |[left, top, w, h]: Place| {
            let [px, py] = [left + w / 2, top + h / 2];
            px >= x && px <= x + width && py >= y && py <= y + height
        };
        let rows = self.shown().filter(|(_, place)| within(*place));
        rows.map(|it| it.0).collect()
    }

    /// The rows of each open menu. A menu that opens from a row is behind the first one.
    fn menus(&self) -> Vec<Vec<&A11yNode>> {
        let menus = self.shown().filter(|(node, _)| node.role == "menu");
        let is_row = |node: &&A11yNode| ["list item", "check box"].contains(&&*node.role);
        let rows = |(_, place)| self.inside(place).into_iter().filter(is_row).collect();
        menus.map(rows).collect()
    }

    /// The rows of the open panel list, from the selector or from Show Panels.
    pub(super) fn list(&self) -> Option<Vec<&A11yNode>> {
        let is_list =
            |rows: &Vec<&A11yNode>| !rows.is_empty() && rows.iter().all(|it| is_panel_row(it));
        self.menus().into_iter().rfind(is_list)
    }

    pub(super) fn row(&self, name: &str) -> Result<&A11yNode, String> {
        let rows = self.list().ok_or("panel list: expected it to be open")?;
        let names: Vec<_> = rows.iter().map(|it| &it.name).collect();
        let found = rows.iter().find(|it| it.name == name).copied();
        found.ok_or_else(|| format!("panel list: expected the row {name:?}, got {names:?}"))
    }

    pub(super) fn has_context_menu(&self) -> bool {
        let mut menus = self.menus().into_iter();
        menus.any(|rows| rows.iter().any(|it| it.name == "Show Panels"))
    }

    /// The window of the additional commands, or the strip that stays of it.
    pub(super) fn below(&self, panel: Option<&str>, what: &str) -> Option<&A11yNode> {
        let named = |node: &A11yNode| match panel {
            Some(panel) => node.name == format!("{panel} {what}"),
            None => node.name.ends_with(what),
        };
        let mut windows = self.shown().map(|it| it.0);
        windows.find(|node| node.role == "tool bar" && named(node))
    }

    pub(super) fn is_pinned(&self) -> Result<bool, String> {
        let pin = self.named("Pin");
        pin.map(|it| it.checked)
            .ok_or_else(|| "expected a pin below the additional commands".into())
    }

    pub(super) fn tab(&self) -> Option<&str> {
        let front = |it: &&A11yNode| it.role == "tab" && it.checked && TABS.contains(&&*it.name);
        let mut tabs = self.shown().map(|it| it.0);
        tabs.find(front).map(|it| &*it.name)
    }

    pub(super) fn display(&self) -> Display {
        let strip = self.panels();
        let title = |name: &str| {
            let name = format!("{name} panel");
            self.shown().find(|it| it.0.name == name)
        };
        let permanent = strip.iter().filter_map(|it| title(it.0));
        let in_window = |place: &Place| {
            let temporary = self.named("Temporary ribbon panel");
            temporary.is_some_and(|it| it.bounds.is_some_and(|window| holds(window, *place)))
        };
        let heights: Vec<_> = permanent
            .filter(|(_, place)| !in_window(place))
            .map(|(node, place)| (node.role == "button", place[3]))
            .collect();
        // A wide ribbon has titles below the commands; a narrow one has some buttons too.
        if heights.is_empty() {
            Display::Tabs
        } else if heights.iter().any(|it| !it.0) {
            Display::Full
        } else if heights.iter().all(|it| it.1 < TITLE_HEIGHT) {
            Display::Titles
        } else {
            Display::Buttons
        }
    }

    pub(super) fn dock(&self) -> Result<Dock, String> {
        let ribbon = self.named("Ribbon").and_then(|it| it.bounds);
        let [x, y, width, height] = ribbon.ok_or("expected the ribbon in the window")?;
        let window = self.shown().map(|(_, [x, _, w, _])| x + w).max();
        let right = window.unwrap_or_default();
        Ok(if width > height && x <= EDGE && y <= 3 * EDGE {
            Dock::Top
        } else if x <= EDGE {
            Dock::Left
        } else if x + width >= right - EDGE {
            Dock::Right
        } else {
            Dock::Floating
        })
    }
}

fn is_panel_row(node: &A11yNode) -> bool {
    PANELS.contains(&&*node.name)
}

fn holds([x, y, width, height]: Place, [left, top, ..]: Place) -> bool {
    left >= x && left <= x + width && top >= y && top <= y + height
}

/// A docked ribbon at a side shows its panels below each other.
fn is_column(panels: &[(&'static str, Place)]) -> bool {
    let spread = |axis: usize| {
        let places = panels.iter().map(|it| it.1[axis]);
        places.clone().max().unwrap_or(0) - places.min().unwrap_or(0)
    };
    spread(1) > spread(0)
}
