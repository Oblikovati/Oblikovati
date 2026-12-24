// SPDX-License-Identifier: GPL-2.0-only
//! Turn the mouse wheel over a list until it shows the wanted row, as a user does (#4404).

use crate::{a11y::A11yNode, world::BddWorld};

/// More rounds than the longest list needs, thus an endless search stops with a clear reason.
const ROUNDS: usize = 80;

impl BddWorld {
    /// The node with its place on the screen, after the wheel turns that show it.
    pub(crate) fn scroll_into_view(&mut self, wanted: A11yNode) -> Result<A11yNode, String> {
        let mut node = wanted;
        for _ in 0..ROUNDS {
            if node.bounds.is_some() {
                return Ok(node);
            }
            let nodes = self.query_widgets()?;
            let Some(turn) = wheel_turn(&nodes, &node) else {
                return Ok(node);
            };
            self.scroll_at(turn.at[0], turn.at[1], turn.notches)?;
            std::thread::sleep(std::time::Duration::from_millis(40));
            node = same_node(&self.query_widgets()?, &node).unwrap_or(node);
        }
        Err(format!(
            "row {:?}: expected it on the screen after {ROUNDS} turns of the wheel",
            node.name
        ))
    }
}

#[derive(Debug, PartialEq, Eq)]
struct WheelTurn {
    at: [i16; 2],
    notches: i16,
}

/// Rows of one list follow one another in the tree, thus the nearest row on the screen is in the
/// same list, and its side gives the direction.
fn wheel_turn(nodes: &[A11yNode], wanted: &A11yNode) -> Option<WheelTurn> {
    let position = nodes.iter().position(|node| is_same(node, wanted))?;
    let place = |index: usize| {
        nodes[index]
            .center()
            .filter(|_| nodes[index].role == wanted.role)
    };
    // A list stands between other controls, and a closed list above it has the same role.
    let in_list = |at: &usize| !["button", "dialog", "tab", "menu"].contains(&&*nodes[*at].role);
    let mut above = (0..position).rev().take_while(in_list);
    let mut below = (position + 1..nodes.len()).take_while(in_list);
    let before = above.find_map(|at| Some((position - at, place(at)?)));
    let after = below.find_map(|at| Some((at - position, place(at)?)));
    let above_is_near = match (before, after) {
        (Some((above, _)), Some((below, _))) => above <= below,
        (above, _) => above.is_some(),
    };
    let (_, at) = if above_is_near { before? } else { after? };
    let notches = if above_is_near { -1 } else { 1 };
    Some(WheelTurn { at, notches })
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
