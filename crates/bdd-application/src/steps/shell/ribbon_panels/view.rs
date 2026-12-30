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
/// The title bar and the tabs are above the ribbon at the top.
const HEAD: i16 = 100;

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
        // The rows come directly behind their menu; a different window can have rows at its place.
        let rows = |(menu, place): (&A11yNode, Place)| {
            let within = self.inside(place);
            let behind = self.nodes.iter().skip_while(|it| !std::ptr::eq(*it, menu));
            let is_own =
                |it: &&A11yNode| is_row(it) && within.iter().any(|row| std::ptr::eq(*row, *it));
            behind.skip(1).take_while(is_own).collect()
        };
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

    /// The names of the rows of each open menu, for a failure text.
    pub(super) fn menu_rows(&self) -> Vec<Vec<&str>> {
        let menus = self.menus().into_iter();
        let names = menus.map(|rows| rows.into_iter().map(|it| &*it.name).collect());
        names.collect()
    }

    pub(super) fn has_context_menu(&self) -> bool {
        let mut menus = self.menus().into_iter();
        // A command that has no other choice has only the rows of its place.
        let own = [
            "Show Panels",
            "Move to Main Panel",
            "Move to Expanded Panel",
        ];
        menus.any(|rows| rows.iter().any(|it| own.contains(&&*it.name)))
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

    /// The pin of the area of this panel; without a name, the pin of the first open area.
    pub(super) fn pin(&self, panel: Option<&str>) -> Result<&A11yNode, String> {
        let window = self
            .below(panel, "additional commands")
            .or_else(|| self.below(panel, "title strip"));
        let place = window.and_then(|it| it.bounds);
        let within = place.map_or_else(Vec::new, |it| self.inside(it));
        let pin = within.into_iter().find(|it| it.name == "Pin");
        pin.ok_or_else(|| format!("expected a pin below the additional commands of {panel:?}"))
    }

    pub(super) fn is_pinned(&self) -> Result<bool, String> {
        self.pin(None).map(|it| it.checked)
    }

    pub(super) fn tab(&self) -> Option<&str> {
        let front = |it: &&A11yNode| it.role == "tab" && it.checked && TABS.contains(&&*it.name);
        let mut tabs = self.shown().map(|it| it.0);
        tabs.find(front).map(|it| &*it.name)
    }

    /// The buttons in the window of the additional commands.
    pub(super) fn area_buttons(&self) -> Vec<&A11yNode> {
        let window = self.below(None, "additional commands");
        let place = window.and_then(|it| it.bounds);
        let mut found = place.map_or_else(Vec::new, |it| self.inside(it));
        found.retain(|it| it.role == "button");
        found
    }

    /// The buttons of the ribbon that are not in the window below it.
    pub(super) fn ribbon_buttons(&self) -> Vec<&A11yNode> {
        let place = self.named("Ribbon").and_then(|it| it.bounds);
        let mut found = place.map_or_else(Vec::new, |it| self.inside(it));
        found.retain(|it| it.role == "button");
        found
    }

    /// The enabled commands in the window that a minimized ribbon opens for a short time.
    pub(super) fn temporary_commands(&self) -> Vec<&A11yNode> {
        let window = self.named("Temporary ribbon panel");
        let place = window.and_then(|it| it.bounds);
        let mut found = place.map_or_else(Vec::new, |it| self.inside(it));
        found.retain(|it| it.role == "button" && it.enabled);
        found
    }

    /// Whether the open window of a compact or width-collapsed panel has this panel.
    pub(super) fn temporary_shows(&self, panel: &str) -> Option<bool> {
        let window = self.named("Temporary ribbon panel");
        let title = format!("{panel} panel");
        let is_compact_button = self.ribbon_buttons().iter().any(|it| it.name == title);
        if window.is_none()
            && !is_compact_button
            && !matches!(self.display(), Display::Buttons | Display::Titles)
        {
            return None;
        }
        let place = window.and_then(|it| it.bounds);
        let within = place.map_or_else(Vec::new, |it| self.inside(it));
        Some(within.iter().any(|it| it.name == title))
    }

    /// All that the user sees in the window of a small ribbon panel.
    pub(super) fn in_open_panel(&self) -> Vec<&A11yNode> {
        let window = self.named("Temporary ribbon panel");
        let place = window.and_then(|it| it.bounds);
        place.map_or_else(Vec::new, |it| self.inside(it))
    }

    fn in_temporary(&self, place: Place) -> bool {
        let temporary = self.named("Temporary ribbon panel");
        temporary.is_some_and(|it| it.bounds.is_some_and(|window| holds(window, place)))
    }

    /// The place of the button or title in the ribbon itself, not in the open window.
    pub(super) fn strip_place(&self, panel: &str) -> Option<Place> {
        let name = format!("{panel} panel");
        let mut own = self.shown().filter(|it| it.0.name == name);
        own.find(|it| !self.in_temporary(it.1)).map(|it| it.1)
    }

    /// The title or the button of each panel on the ribbon itself, also of a panel that has no
    /// name in `PANELS`.
    pub(super) fn panel_titles(&self) -> Vec<(&A11yNode, Place)> {
        let is_title = |node: &A11yNode| {
            node.name
                .strip_suffix(" panel")
                .is_some_and(|it| !it.is_empty() && it != "Temporary ribbon")
        };
        let titles = self.shown().filter(|it| is_title(it.0));
        titles
            .filter(|(_, place)| !self.in_temporary(*place))
            .collect()
    }

    pub(super) fn display(&self) -> Display {
        let titles = self.panel_titles().into_iter();
        let heights: Vec<_> = titles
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
        // The widgets have places on the screen, and the window can be anywhere on it.
        let is_frame = |node: &A11yNode| node.role == "frame";
        let [left, top, ..] = (self.shown())
            .find_map(|(node, place)| is_frame(node).then_some(place))
            .ok_or("expected the main window")?;
        let inside = self.shown().filter(|it| !is_frame(it.0));
        let right = inside.map(|(_, [x, _, w, _])| x + w).max();
        let right = right.unwrap_or_default() - left;
        let [x, y] = [x - left, y - top];
        Ok(if width > height && x <= EDGE && y <= HEAD {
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
