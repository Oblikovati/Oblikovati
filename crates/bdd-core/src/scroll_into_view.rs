// SPDX-License-Identifier: GPL-2.0-only
//! Turn the mouse wheel over a list until it shows the wanted row, as a user does (#4404).

use crate::{a11y::A11yNode, world::BddWorld};

/// More rounds than the longest list needs, thus an endless search stops with a clear reason.
const ROUNDS: usize = 80;
const BUTTON: &str = "button";
/// The list of a collapsed ribbon panel has only buttons, and the wheel moves it (#4405).
const RIBBON_LIST: &str = "Temporary ribbon panel";
/// The roles of the windows that hold controls.
const WINDOWS: [&str; 3] = ["dialog", "tool bar", "frame"];
/// The roles of the rows of a list.
const ROWS: [&str; 2] = ["list item", "tree item"];

impl BddWorld {
    /// The node with its place on the screen, after the wheel turns that show it.
    pub fn scroll_into_view(&mut self, wanted: A11yNode) -> Result<A11yNode, String> {
        let mut node = wanted;
        let mut takes_farther = false;
        for _ in 0..ROUNDS {
            if node.bounds.is_some() {
                return Ok(node);
            }
            let nodes = self.query_widgets()?;
            let Some(turn) = wheel_turn(&nodes, &node, takes_farther) else {
                return Ok(node);
            };
            self.scroll_at(turn.at[0], turn.at[1], turn.notches)?;
            std::thread::sleep(std::time::Duration::from_millis(40));
            let turned = self.query_widgets()?;
            // The nearest control can stand beside the part of a panel that scrolls.
            takes_farther ^= places(&turned) == places(&nodes);
            node = same_node(&turned, &node).unwrap_or(node);
        }
        Err(format!(
            "{} {:?}: expected it on the screen after {ROUNDS} turns of the wheel",
            node.role, node.name
        ))
    }
}

fn places(nodes: &[A11yNode]) -> Vec<Option<[i16; 2]>> {
    nodes.iter().map(A11yNode::center).collect()
}

#[derive(Debug, PartialEq, Eq)]
struct WheelTurn {
    at: [i16; 2],
    notches: i16,
}

/// Rows of one list follow one another in the tree, thus the nearest row on the screen is in the
/// same list, and its side gives the direction. The controls of a panel have different roles.
/// `takes_farther` selects the other side, because a turn there had no effect.
fn wheel_turn(nodes: &[A11yNode], wanted: &A11yNode, takes_farther: bool) -> Option<WheelTurn> {
    let position = nodes.iter().position(|node| is_same(node, wanted))?;
    // A closed list of a panel has the role of a row too, but it shows its value.
    let is_row = ROWS.contains(&&*wanted.role) && wanted.value.is_empty();
    let is_in_ribbon = is_in_ribbon_list(&nodes[..position]);
    let is_near = |node: &A11yNode| match is_row {
        true => node.role == wanted.role,
        false if is_in_ribbon => node.role == BUTTON,
        // OK stands below the part of a panel that scrolls, thus only a field gives the place.
        false => node.role != BUTTON,
    };
    let place = |index: usize| nodes[index].center().filter(|_| is_near(&nodes[index]));
    // A list stands between other controls, and a closed list above it has the same role.
    let in_list = |at: &usize| match nodes[*at].role.as_str() {
        BUTTON => !is_row,
        role => !["dialog", "tab", "menu"].contains(&role),
    };
    let mut above = (0..position).rev().take_while(in_list);
    let mut below = (position + 1..nodes.len()).take_while(in_list);
    let before = above.find_map(|at| Some((position - at, place(at)?)));
    let after = below.find_map(|at| Some((at - position, place(at)?)));
    let above_is_near = match (before, after) {
        (Some((above, _)), Some((below, _))) => (above <= below) != takes_farther,
        (above, _) => above.is_some(),
    };
    let (_, at) = if above_is_near { before? } else { after? };
    let notches = if above_is_near { -1 } else { 1 };
    Some(WheelTurn { at, notches })
}

/// The last window before a control holds it.
fn is_in_ribbon_list(before: &[A11yNode]) -> bool {
    let mut windows = before.iter().rev();
    let window = windows.find(|node| WINDOWS.contains(&&*node.role));
    window.is_some_and(|node| node.name == RIBBON_LIST)
}

fn is_same(node: &A11yNode, wanted: &A11yNode) -> bool {
    node.name == wanted.name && node.role == wanted.role
}

fn same_node(nodes: &[A11yNode], wanted: &A11yNode) -> Option<A11yNode> {
    let mut same = nodes.iter().filter(|node| is_same(node, wanted));
    let first = same.clone().next();
    same.find(|node| node.bounds.is_some()).or(first).cloned()
}

#[cfg(test)]
#[path = "scroll_into_view_tests.rs"]
mod tests;
