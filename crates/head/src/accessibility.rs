// SPDX-License-Identifier: GPL-2.0-only
//! AccessKit accessibility tree projection from `GuiFrameEngine` and `GuiFrameSnapshot`.

use accesskit::{Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};
use oblikovati_gui::{GLOBAL_SEARCH_WIDGET_ID, GuiFrameEngine, GuiFrameSnapshot};

const ROOT_ID: NodeId = NodeId(1);
const SEARCH_ID: NodeId = NodeId(2);
const CMD_WINDOW_ID: NodeId = NodeId(3);
const BROWSER_ID: NodeId = NodeId(4);
const PANEL_ID: NodeId = NodeId(5);

/// Build a deterministic `accesskit::TreeUpdate` exposing the Global Command Search bar,
/// Docked Command Window, Model Browser rows, and active generic Property Panel.
pub fn build_accessibility_tree(gui: &GuiFrameEngine, frame: &GuiFrameSnapshot) -> TreeUpdate {
    let mut nodes = Vec::new();
    let mut root_children = vec![SEARCH_ID, CMD_WINDOW_ID, BROWSER_ID];

    let mut search = Node::new(Role::Search);
    search.set_label(GLOBAL_SEARCH_WIDGET_ID);
    search.set_value(gui.search.query.clone());
    nodes.push((SEARCH_ID, search));

    let mut cmd = Node::new(Role::TextInput);
    cmd.set_label("Command");
    cmd.set_value(gui.command_window.input_buffer.clone());
    nodes.push((CMD_WINDOW_ID, cmd));

    let mut browser = Node::new(Role::Tree);
    browser.set_label("Model Browser");
    let mut browser_children = Vec::new();
    for (idx, row) in gui.browser.rows.iter().enumerate() {
        let nid = NodeId(100 + idx as u64);
        let mut item = Node::new(Role::TreeItem);
        item.set_label(format!("{} ({})", row.name, row.kind_label));
        nodes.push((nid, item));
        browser_children.push(nid);
    }
    browser.set_children(browser_children);
    nodes.push((BROWSER_ID, browser));

    if let Some(panel) = &frame.property_panel {
        let mut pnode = Node::new(Role::Dialog);
        pnode.set_label(format!("{} [{}]", panel.title, panel.command_id));
        nodes.push((PANEL_ID, pnode));
        root_children.push(PANEL_ID);
    }

    let mut root = Node::new(Role::Window);
    root.set_label("Oblikovati");
    root.set_children(root_children);
    nodes.insert(0, (ROOT_ID, root));

    let focus = if gui.command_window.focused {
        CMD_WINDOW_ID
    } else if gui.search.open {
        SEARCH_ID
    } else {
        ROOT_ID
    };

    TreeUpdate {
        nodes,
        tree: Some(TreeInfo::new(ROOT_ID)),
        tree_id: TreeId::ROOT,
        focus,
    }
}
