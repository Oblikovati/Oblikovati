// SPDX-License-Identifier: GPL-2.0-only
//! The names of commands and custom panels in the text of a step.

/// The text of the separator row in both lists.
pub(super) const SEPARATOR: &str = "<Separator>";

/// How a step writes a row, and the text of that row.
const COMMANDS: [(&str, &str); 14] = [
    ("2D Sketches", "2D Sketches"),
    ("3D Annotations", "3D Annotations"),
    ("2-D Drawing", "2-D Drawing"),
    ("next visible 3D PDF export entry", "3D PDF Export"),
    ("3D PDF", "3D PDF"),
    ("Cancel Sketch", "Cancel Sketch"),
    ("Finish Sketch", "Finish Sketch"),
    ("Circle (Center Point)", "Circle (Center Point)"),
    ("circle command", "Circle (Center Point)"),
    ("Zoom Window", "Zoom Window"),
    ("Z Parallel", "Z Parallel"),
    ("Measure", "Measure"),
    ("Separator", SEPARATOR),
    ("separator", SEPARATOR),
];

const TARGETS: [(&str, &str); 7] = [
    ("3D Model", "Part | 3D Model"),
    ("Annotate", "Part | Annotate"),
    ("Sketch", "Part | Sketch"),
    ("Tools", "Part | Tools"),
    ("Manage", "Part | Manage"),
    ("View", "Part | View"),
    ("Design", "Assembly | Design"),
];

const CATEGORIES: [&str; 5] = [
    "All Commands",
    "Exit 2D Sketch Tab",
    "Sketch Tab",
    "View Tab",
    "Macros",
];

/// The rows that a step names, in the order of the text.
pub(super) fn commands_in(text: &str) -> Vec<&'static str> {
    let (mut found, mut at) = (Vec::new(), 0);
    while at < text.len() {
        let rest = &text[at..];
        let hit = COMMANDS.iter().find(|(word, _)| rest.starts_with(word));
        if let Some((word, row)) = hit {
            found.push(*row);
            at += word.len();
        } else {
            at += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    found
}

/// The custom panels that a step names: "Part Tools", "Part | Tools", and "Assembly | Design".
pub(super) fn targets_in(text: &str) -> Vec<&'static str> {
    let mut found = Vec::new();
    for (at, _) in text
        .match_indices("Part ")
        .chain(text.match_indices("Assembly "))
    {
        let (_, after) = text[at..].split_once(' ').unwrap_or_default();
        let name = after.trim_start_matches(['|', ' ']);
        let target = TARGETS.iter().find(|(word, _)| name.starts_with(word));
        found.extend(target.map(|(_, target)| (at, *target)));
    }
    found.sort_unstable();
    found.into_iter().map(|(_, target)| target).collect()
}

pub(super) fn category_in(text: &str) -> Option<&'static str> {
    CATEGORIES.into_iter().find(|name| text.contains(name))
}

#[cfg(test)]
#[path = "wording_tests.rs"]
mod tests;
