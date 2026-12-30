// SPDX-License-Identifier: GPL-2.0-only
//! The windows for appearances, and the commands that open and close them.

use crate::a11y::A11yNode;
use crate::steps::shell::live_controls::{eventually, nodes};
use crate::world::BddWorld;

pub const BROWSER: &str = "Appearance Browser";

pub fn window(world: &BddWorld, title: &str) -> Option<A11yNode> {
    let nodes = nodes(world);
    let is_it = |node: &&A11yNode| node.role == "dialog" && node.name.starts_with(title);
    nodes.iter().rfind(is_it).cloned()
}

pub fn await_window(world: &BddWorld, title: &str) -> A11yNode {
    eventually("open window", || {
        window(world, title).ok_or_else(|| format!("window {title:?}: expected it open"))
    })
}

pub fn open_browser(world: &mut BddWorld) {
    super::asset_windows::open(world, BROWSER);
}
