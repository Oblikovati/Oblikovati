// SPDX-License-Identifier: GPL-2.0-only
//! The tools of a captured toolbox. Each entry is a button that starts one tool (#4405).

use super::captured_panel::Captured;
use crate::world::BddWorld;
use oblikovati_bdd_core::steps::advanced_surfacing::surface_ribbon::offers_surface_tool;

/// The words before the entries of a toolbox and of a flyout in it.
const LISTS: [&str; 3] = [" items: ", " entries are: ", " flyout holds "];

/// The short names in a remark about the Keypoint Curve Toolbox, and the entries of the ribbon that
/// start the same tools. An arc of three points and another arc are two modes of one tool.
const SHORT_NAMES: [(&str, &str); 9] = [
    ("circ", "Circular Arc"),
    ("ellips", "Ellipse"),
    ("rect", "Rectangle"),
    ("arc3pt", "Arc"),
    ("line", "Lines"),
    ("ltan", "Line Tangent"),
    ("arc", "Arc"),
    ("break", "Break & Join"),
    ("drag", "Drag Keypoints"),
];

const OPENED_FROM: &str = "Opened from the Keypoint Curve Toolbox (";

/// A toolbox entry starts its tool at all times. Its name can have parentheses.
pub(super) fn enabled(name: &str) -> Captured {
    Captured::Control {
        name: name.into(),
        is_enabled: true,
    }
}

/// The ribbon starts each tool of the Keypoint Curve Toolbox that `text` names. Gives the other
/// lines, which are about the panel.
///
/// # Example
/// `let panel = check_keypoint_tools(world, "- Spans 1\n- Opened from the Keypoint Curve Toolbox (circ)");`
pub(super) fn check_keypoint_tools(world: &mut BddWorld, text: &str) -> String {
    for tool in text.lines().flat_map(short_named_tools) {
        assert!(
            offers_surface_tool(world, &tool),
            "ribbon entry {tool:?}: expected a button that is enabled"
        );
    }
    let others = text.lines().filter(|line| !line.contains(OPENED_FROM));
    others.collect::<Vec<_>>().join("\n")
}

/// The tools in "Opened from the Keypoint Curve Toolbox (circ, ellips)". A name without an entry
/// stays as it is, thus the ribbon does not have it.
fn short_named_tools(line: &str) -> Vec<String> {
    let list = line.split_once(OPENED_FROM);
    let list = list.and_then(|(_, rest)| rest.split_once(')'));
    let names = list.into_iter().flat_map(|(names, _)| names.split(", "));
    let full = |name: &str| {
        let entry = SHORT_NAMES.iter().find(|(short, _)| *short == name);
        entry.map_or(name, |(_, entry)| *entry).to_owned()
    };
    names.map(full).collect()
}

/// The names of the tools in a line about a toolbox; empty for a line about something else.
///
/// # Example
/// `assert_eq!(toolbox_tools("Toolbox flyout: Lines, with two items: Line, and Arc."), ["Line", "Arc"]);`
pub(super) fn toolbox_tools(line: &str) -> Vec<String> {
    if !line.to_lowercase().contains("toolbox") {
        return Vec::new();
    }
    let lists = LISTS.iter().filter_map(|words| line.split_once(words));
    let mut tools: Vec<String> = lists.flat_map(|(_, list)| names_in(list)).collect();
    // A flyout can have the name of its first tool.
    let mut known = std::collections::BTreeSet::new();
    tools.retain(|name| known.insert(name.clone()));
    tools
}

/// The list ends at the end of its sentence, or before a remark about all entries.
fn names_in(list: &str) -> Vec<String> {
    let sentence = list.split(". ").next().unwrap_or_default();
    let sentence = sentence.split(", each ").next().unwrap_or_default();
    let sentence = sentence.trim_end_matches('.').replace(" and ", ", ");
    let names = sentence.split(", ").map(str::trim);
    let names = names.map(|name| {
        name.trim_end_matches(',')
            .trim_end_matches(" flyout")
            .to_owned()
    });
    names.filter(|name| !name.is_empty()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_flyout_has_the_names_of_its_items() {
        let line = "Toolbox flyout: Line Tangent & Perp, with two items: Line Tangent to Curve, \
                    and Line Perpendicular. Only Line Perpendicular has an option window.";
        let tools = ["Line Tangent to Curve", "Line Perpendicular"];
        assert_eq!(toolbox_tools(line), tools);
    }

    #[test]
    fn a_window_has_its_entries_and_the_ones_of_a_flyout() {
        let line = "The Curve Toolbox is a window. Its entries are: Ellipse, Arc (three Point) \
                    flyout, and Drag Keypoints. The Arcs flyout holds Arc (three Point) and \
                    Concentric arc, each with an option window.";
        let tools = [
            "Ellipse",
            "Arc (three Point)",
            "Drag Keypoints",
            "Concentric arc",
        ];
        assert_eq!(toolbox_tools(line), tools);
    }

    #[test]
    fn short_names_become_the_entries_of_the_ribbon() {
        let line = "Opened from the Keypoint Curve Toolbox (circ, arc3pt, arc, new); circ and \
                    arc3pt carry option markers.";
        assert_eq!(
            short_named_tools(line),
            ["Circular Arc", "Arc", "Arc", "new"]
        );
    }

    #[test]
    fn another_line_has_no_tools() {
        assert!(toolbox_tools("Degree 1").is_empty());
    }
}
