// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the Model Browser with their parents and their selection. The accessibility tree
//! gives no level of a row, thus the indent of the drawn row tells which row is its parent (#4405).

use crate::{
    a11y::A11yNode,
    steps::shell::live_controls::{eventually, nodes},
    world::BddWorld,
};

const ROLE: &str = "tree item";
/// A row starts at least this many pixels to the right of its parent.
const INDENT: i16 = 8;

/// A row of the Model Browser that is on the screen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct TreeRow {
    pub(super) name: String,
    pub(super) is_chosen: bool,
    /// Place of the parent in the list of rows.
    parent: Option<usize>,
}

/// The rows of the Model Browser from the top to the bottom.
///
/// # Example
/// `let rows = shown_rows(world);`
pub(super) fn shown_rows(world: &BddWorld) -> Vec<TreeRow> {
    rows_from(&nodes(world))
}

fn rows_from(nodes: &[A11yNode]) -> Vec<TreeRow> {
    let items = nodes.iter().filter(|node| node.role == ROLE);
    let mut placed: Vec<([i16; 2], &A11yNode)> = items
        .filter_map(|node| node.bounds.map(|[left, top, ..]| ([top, left], node)))
        .collect();
    placed.sort_by_key(|(place, _)| *place);
    let lefts: Vec<i16> = placed.iter().map(|([_, left], _)| *left).collect();
    let rows = placed.iter().enumerate();
    rows.map(|(at, (_, node))| TreeRow {
        name: without_count(&node.name).to_owned(),
        is_chosen: node.checked,
        parent: (0..at).rfind(|above| lefts[*above] + INDENT <= lefts[at]),
    })
    .collect()
}

/// "Surface Bodies (1)" is the row "Surface Bodies".
fn without_count(name: &str) -> &str {
    let has_count = |rest: &str| {
        let digits = rest.strip_suffix(')').unwrap_or_default();
        !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
    };
    let split = name.rsplit_once(" (");
    split.map_or(
        name,
        |(start, rest)| if has_count(rest) { start } else { name },
    )
}

/// Names of the direct children of the row at `parent`, from the top to the bottom.
fn children(rows: &[TreeRow], parent: usize) -> Vec<&str> {
    let below = rows.iter().filter(|row| row.parent == Some(parent));
    below.map(|row| row.name.as_str()).collect()
}

/// A folder is a row whose direct children have each name of `inside` and no name of `outside`.
/// The names of `outside` must have a row at a different place.
fn has_folder(rows: &[TreeRow], inside: &[&str], outside: &[&str]) -> bool {
    let is_folder = |at: usize| {
        let names = children(rows, at);
        inside.iter().all(|name| names.contains(name))
            && !outside.iter().any(|name| names.contains(name))
    };
    let is_shown = |name: &&str| rows.iter().any(|row| row.name == *name);
    outside.iter().all(is_shown) && (0..rows.len()).any(is_folder)
}

/// One row of the Model Browser is the direct parent of the rows `inside`, and not of `outside`.
///
/// # Example
/// `assert_in_one_folder(world, &["A", "B"], &["C"]);`
pub(super) fn assert_in_one_folder(world: &BddWorld, inside: &[&str], outside: &[&str]) {
    eventually("a folder in the Model Browser", || {
        let rows = shown_rows(world);
        let message = || {
            let shown = described(&rows);
            format!(
                "expected one row with the children {inside:?} and not {outside:?}, got {shown:?}"
            )
        };
        has_folder(&rows, inside, outside)
            .then_some(())
            .ok_or_else(message)
    });
}

/// The row `parent` of the Model Browser has `count` direct children.
///
/// # Example
/// `assert_child_count(world, "painted", 3);`
pub(super) fn assert_child_count(world: &BddWorld, parent: &str, count: usize) {
    eventually("children of a row", || {
        let rows = shown_rows(world);
        let at = rows.iter().position(|row| row.name == parent);
        let read = at.map(|at| children(&rows, at).len());
        let message = || {
            let shown = described(&rows);
            format!("expected {count} rows below {parent:?}, got {read:?} in {shown:?}")
        };
        (read == Some(count)).then_some(()).ok_or_else(message)
    });
}

/// The direct children of the row `parent` are `wanted` in this order, and no other.
///
/// # Example
/// `assert_children(world, "grp2", &["k1", "k2"]);`
pub(super) fn assert_children(world: &BddWorld, parent: &str, wanted: &[&str]) {
    eventually("children of a row", || {
        let rows = shown_rows(world);
        let at = rows.iter().position(|row| row.name == parent);
        let read = at.map(|at| children(&rows, at));
        let message = || {
            let shown = described(&rows);
            format!("expected {wanted:?} below {parent:?}, got {read:?} in {shown:?}")
        };
        (read.as_deref() == Some(wanted))
            .then_some(())
            .ok_or_else(message)
    });
}

/// The row `name` is on the same level as the folders of the document.
///
/// # Example
/// `assert_top_level(world, "grp2");`
pub(super) fn assert_top_level(world: &BddWorld, name: &str) {
    eventually("a row of the top level", || {
        let rows = shown_rows(world);
        let level = |name: &str| rows.iter().find(|row| row.name == name).map(|it| it.parent);
        let [row, folder] = [name, "Features"].map(level);
        let message = || {
            let shown = described(&rows);
            format!("expected {name:?} beside the row \"Features\", got {shown:?}")
        };
        (row.is_some() && row == folder)
            .then_some(())
            .ok_or_else(message)
    });
}

/// The Model Browser has no row `name`.
///
/// # Example
/// `assert_no_row(world, "Group1");`
pub(super) fn assert_no_row(world: &BddWorld, name: &str) {
    eventually("rows of the Model Browser", || {
        let rows = shown_rows(world);
        let is_away = !rows.is_empty() && rows.iter().all(|row| row.name != name);
        let message = || format!("expected no row {name:?}, got {:?}", described(&rows));
        is_away.then_some(()).ok_or_else(message)
    });
}

/// The rows `names` have one parent and come in this order.
///
/// # Example
/// `assert_order(world, &["k1", "k2"]);`
pub(super) fn assert_order(world: &BddWorld, names: &[&str]) {
    eventually("order of the rows", || {
        let rows = shown_rows(world);
        let mut parents = rows.iter().filter(|row| row.name == names[0]);
        let siblings = parents.any(|row| {
            let all = row.parent.map_or_else(Vec::new, |at| children(&rows, at));
            let own: Vec<_> = all.into_iter().filter(|it| names.contains(it)).collect();
            own == names
        });
        let message = || format!("expected {names:?} in order, got {:?}", described(&rows));
        siblings.then_some(()).ok_or_else(message)
    });
}

/// The row `top` has a direct child, which has the direct children `members`.
fn has_group_below(rows: &[TreeRow], top: &str, members: &[&str]) -> bool {
    let is_top = |at: usize| rows[at].name == top;
    let has_members = |at: usize| {
        let names = children(rows, at);
        members.iter().all(|name| names.contains(name))
    };
    (0..rows.len()).any(|at| rows[at].parent.is_some_and(is_top) && has_members(at))
}

/// A group with the rows `members` is directly below the row `top` of the Model Browser.
///
/// # Example
/// `assert_group_below(world, "B", &["Surface1", "Surface2"]);`
pub(super) fn assert_group_below(world: &BddWorld, top: &str, members: &[&str]) {
    eventually("a group in the Model Browser", || {
        let rows = shown_rows(world);
        let message = || {
            let shown = described(&rows);
            format!("expected a group with {members:?} below the row {top:?}, got {shown:?}")
        };
        has_group_below(&rows, top, members)
            .then_some(())
            .ok_or_else(message)
    });
}

/// From the rows with a name of `candidates`, the selected rows are `wanted` and no other.
///
/// # Example
/// `assert_only_chosen(world, &["L1", "L2", "L3"], &["L2"]);`
pub(super) fn assert_only_chosen(world: &BddWorld, candidates: &[String], wanted: &[&str]) {
    eventually("selected rows of the Model Browser", || {
        let rows = shown_rows(world);
        let listed = rows.iter().filter(|row| candidates.contains(&row.name));
        let mut read: Vec<&str> = listed
            .filter(|row| row.is_chosen)
            .map(|row| row.name.as_str())
            .collect();
        read.sort_unstable();
        let mut wanted = wanted.to_vec();
        wanted.sort_unstable();
        let message = || {
            let shown = described(&rows);
            format!("expected the selected rows {wanted:?}, got {read:?} in {shown:?}")
        };
        (read == wanted).then_some(()).ok_or_else(message)
    });
}

/// Each row as "parent > name", for a failure text.
fn described(rows: &[TreeRow]) -> Vec<String> {
    let parent = |row: &TreeRow| row.parent.map_or("", |at| rows[at].name.as_str());
    let text = |row: &TreeRow| format!("{} > {}", parent(row), row.name);
    rows.iter().map(text).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree(rows: &[(&str, i16)]) -> Vec<TreeRow> {
        let node = |(line, (name, left)): (usize, &(&str, i16))| A11yNode {
            name: (*name).to_owned(),
            role: ROLE.to_owned(),
            bounds: Some([*left, 20 * line as i16, 100, 18]),
            enabled: true,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        };
        rows_from(&rows.iter().enumerate().map(node).collect::<Vec<_>>())
    }

    #[test]
    fn a_flat_list_of_layers_is_no_folder() {
        let flat = tree(&[("Layers (3)", 0), ("A", 20), ("B", 20), ("C", 20)]);
        assert!(!has_folder(&flat, &["A", "B"], &["C"]));
        assert!(has_folder(&flat, &["A", "B", "C"], &[]));
    }

    #[test]
    fn a_folder_has_its_layers_and_not_the_others() {
        let rows = tree(&[("Layers", 0), ("F1", 20), ("A", 40), ("B", 40), ("C", 20)]);
        assert!(has_folder(&rows, &["A", "B"], &["C"]));
        assert!(!has_folder(&rows, &["A", "B"], &["D"]), "D has no row");
        assert!(!has_folder(&rows, &["A", "C"], &[]));
    }

    #[test]
    fn a_group_is_between_the_layer_and_its_surfaces() {
        let grouped = tree(&[("B", 0), ("Group1", 20), ("S1", 40), ("S2", 40)]);
        assert!(has_group_below(&grouped, "B", &["S1", "S2"]));
        let loose = tree(&[("B", 0), ("S1", 20), ("S2", 20)]);
        assert!(!has_group_below(&loose, "B", &["S1", "S2"]));
    }

    #[test]
    fn only_a_count_is_removed_from_a_name() {
        assert_eq!(without_count("Surface Bodies (1)"), "Surface Bodies");
        assert_eq!(without_count("Panel (left)"), "Panel (left)");
    }
}
