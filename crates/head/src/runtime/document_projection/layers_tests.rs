// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the layers without the unused ones.

use super::*;

fn row(name: &str, depth: usize, member_count: usize) -> GuiBrowserLayer {
    GuiBrowserLayer {
        name: name.into(),
        depth,
        member_count,
        is_folder: name.starts_with('F'),
        ..Default::default()
    }
}

#[test]
fn a_folder_with_only_empty_layers_is_unused() {
    let rows = vec![
        row("F1", 0, 1),
        row("empty", 1, 0),
        row("F2", 0, 1),
        row("F3", 1, 1),
        row("used", 2, 4),
        row("loose", 0, 0),
    ];
    let kept = without_unused(rows).into_iter();
    let names: Vec<String> = kept.map(|row| row.name).collect();
    assert_eq!(names, ["F2", "F3", "used"]);
}
