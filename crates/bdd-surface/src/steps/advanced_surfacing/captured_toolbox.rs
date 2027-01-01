// SPDX-License-Identifier: GPL-2.0-only
//! The tools of a captured toolbox. Each entry is a button that starts one tool (#4405).

/// The words before the entries of a toolbox and of a flyout in it.
const LISTS: [&str; 3] = [" items: ", " entries are: ", " flyout holds "];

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
    fn another_line_has_no_tools() {
        assert!(toolbox_tools("Degree 1").is_empty());
    }
}
