// SPDX-License-Identifier: GPL-2.0-only
//! Lines of a captured panel that list rows which only show a value (#4405).

use super::{
    captured_buttons::listed_names,
    captured_panel::{Captured, split_remark},
};

/// "Group (read-only): A and B", "Read-only statistics: A, B" and "Group: A, B (status rows)" have
/// one disabled field for each name. Other words give nothing.
///
/// # Example
/// `let rows = shown_rows("Read-only statistics: Num Triangles, Deviation");`
pub(super) fn shown_rows(line: &str) -> Option<Vec<Captured>> {
    let (head, list) = line.split_once(": ")?;
    let (names, remark) = split_remark(list);
    let head = head.to_lowercase();
    let is_shown = head.starts_with("read-only") || head.ends_with("(read-only)");
    // "(0 before alignment)" tells the first value of the rows.
    let is_list = remark.is_empty() || remark.starts_with("0 before");
    if !(is_shown && is_list || remark.starts_with("status rows")) || names.contains('/') {
        return None;
    }
    // "Number of triangles and vertices" has the two numbers.
    let shared = names.starts_with(NUMBER_OF).then_some(NUMBER_OF);
    let row = |name: String| Captured::Control {
        name: match shared {
            Some(start) if !name.starts_with(start) => format!("{start}{name}"),
            _ => name,
        },
        is_enabled: false,
    };
    let names = names.replace(" and ", ", ");
    Some(listed_names(&names).map(row).collect())
}

const NUMBER_OF: &str = "Number of ";

/// "Selection Options: Selection Mode A (default), B" has a list with the name "Selection Mode".
///
/// # Example
/// `let line = named_mode("Selection Options: Selection Mode A (default), B");`
pub(super) fn named_mode(part: &str) -> Option<String> {
    let (_, text) = part.split_once(": ")?;
    let (group, options) = text.split_once(" Mode ")?;
    let is_list = !group.contains(',') && options.contains("(default)");
    is_list.then(|| format!("{group} Mode: {options}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(line: &str) -> Vec<String> {
        let rows = shown_rows(line).expect("rows");
        let name = |row| match row {
            Captured::Control {
                name,
                is_enabled: false,
            } => name,
            other => panic!("expected a disabled field, got {other:?}"),
        };
        rows.into_iter().map(name).collect()
    }

    #[test]
    fn each_name_of_a_read_only_list_is_a_disabled_field() {
        let line = "Mesh Information (read-only): Number of triangles, edges and parts";
        let expected = ["Number of triangles", "Number of edges", "Number of parts"];
        assert_eq!(names(line), expected);
        let line = "Topology Checks: Oriented triangles, Manifold (status rows)";
        assert_eq!(names(line), ["Oriented triangles", "Manifold"]);
        let line = "Statistics (read-only): Average, Maximum (0 before alignment)";
        assert_eq!(names(line), ["Average", "Maximum"]);
        let line = "Read-only statistics: Num Triangles, Deviation";
        assert_eq!(names(line), ["Num Triangles", "Deviation"]);
    }

    #[test]
    fn a_list_with_other_words_is_no_row_list() {
        for line in [
            "Stats (read-only): Position x/y/z, Vector (mm)",
            "Mode: Fast, Exact",
            "Radius 5.0",
        ] {
            assert_eq!(shown_rows(line), None, "{line}");
        }
    }

    #[test]
    fn a_mode_after_the_name_of_its_group_has_its_own_name() {
        let read = named_mode("Options: Selection Mode Normal Angle (default), Brush or Lasso");
        let expected = "Selection Mode: Normal Angle (default), Brush or Lasso";
        assert_eq!(read.as_deref(), Some(expected));
        assert_eq!(named_mode("Selection mode: Angle (default), Brush"), None);
        assert_eq!(named_mode("Options: Fast Mode on"), None);
    }
}
