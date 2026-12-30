// SPDX-License-Identifier: GPL-2.0-only
//! The masses and the files that a Shape Generator study makes, and controls that its panels share
//! (#4432).

use crate::{
    a11y::A11yNode,
    steps::{expect, part::shared::wait_for_widgets},
    wait::wait_for,
    world::BddWorld,
};
use std::{
    path::{Path, PathBuf},
    time::Duration,
};

/// A report or an export writes its file after the dialog closes.
const FILE_TIME: Duration = Duration::from_secs(10);
const STL_HEADER: usize = 84;
const STL_FACET: usize = 50;

/// The browser has no row of a study: the part is in the 3D Model environment.
pub(super) fn no_study_rows(world: &BddWorld) {
    expect::browser_rows(world, &["Constraints", "Loads"], false);
}

/// The panel has an enabled field for each of the three components of a vector.
pub(super) fn component_fields_available(world: &BddWorld) {
    wait_for_widgets(world, "enabled fields for X, Y and Z", |nodes| {
        let has = |axis: char| nodes.iter().any(|node| is_component(node, axis));
        ['x', 'y', 'z'].into_iter().all(has).then_some(())
    });
}

/// A field with a name such as "X", "Fx" or "X Component".
fn is_component(node: &A11yNode, axis: char) -> bool {
    let name = node.name.to_lowercase();
    let name = name.trim_end_matches("component").trim_end();
    node.role == "text" && node.enabled && name.len() <= 2 && name.ends_with(axis)
}

/// Click the second button, from the left, of a row of buttons whose names start with `row`.
pub(super) fn press_second(world: &mut BddWorld, row: &str) {
    let at = wait_for_widgets(world, &format!("two buttons {row:?}"), |nodes| {
        let own = nodes
            .iter()
            .filter(|node| node.role == "button" && node.name.starts_with(row));
        let mut places: Vec<_> = own.filter_map(A11yNode::center).collect();
        places.sort_unstable();
        places.get(1).copied()
    });
    world.click_at(at).expect("click the second button");
}

/// The directory for the files of the scenario.
pub(super) fn output_directory(world: &mut BddWorld) -> PathBuf {
    let scratch = world.ensure_scratch_dir().expect("scenario directory");
    scratch.join("shape-generator-output")
}

/// The files with the extension `extension` in the output directory.
pub(super) fn output_files(world: &mut BddWorld, extension: &str) -> Vec<PathBuf> {
    files_in(&output_directory(world), extension)
}

fn files_in(directory: &Path, extension: &str) -> Vec<PathBuf> {
    let entries = std::fs::read_dir(directory).into_iter().flatten();
    let paths = entries.map(|entry| entry.expect("read the output directory").path());
    let has_extension = |path: &PathBuf| {
        let own = path.extension().unwrap_or_default();
        own.eq_ignore_ascii_case(extension)
    };
    paths.filter(has_extension).collect()
}

/// The content of the only new file with this extension.
pub(super) fn new_output(world: &mut BddWorld, extension: &str) -> Vec<u8> {
    let directory = output_directory(world);
    let made = wait_for(FILE_TIME, || {
        let content = std::fs::read(files_in(&directory, extension).first()?).ok()?;
        (!content.is_empty()).then_some(content)
    });
    made.unwrap_or_else(|| panic!("{directory:?}: expected a .{extension} file with content"))
}

/// True for a text STL with a facet, or for a binary STL with the length that its count gives.
pub(super) fn has_facets(stl: &[u8]) -> bool {
    if stl.starts_with(b"solid") && String::from_utf8_lossy(stl).contains("facet normal") {
        return true;
    }
    let count = stl.get(STL_HEADER - 4..STL_HEADER);
    let count = count.and_then(|bytes| bytes.try_into().ok());
    let count = count.map_or(0, u32::from_le_bytes) as usize;
    count > 0 && stl.len() == STL_HEADER + count * STL_FACET
}

/// The original mass, the new mass and the reduction in a text about masses.
pub(super) fn mass_values(text: &str) -> Option<[f64; 3]> {
    if !text.to_lowercase().contains("mass") {
        return None;
    }
    let part = |c: char| c.is_ascii_digit() || c == '.';
    let numbers = text
        .split(|c| !part(c))
        .filter_map(|word| word.parse().ok());
    numbers.collect::<Vec<f64>>().try_into().ok()
}

#[cfg(test)]
mod tests {
    use super::{has_facets, is_component, mass_values};
    use crate::a11y::A11yNode;

    #[test]
    fn only_an_enabled_field_of_one_axis_is_a_component() {
        let field = |name: &str, role: &str, enabled| A11yNode {
            name: name.into(),
            role: role.into(),
            bounds: None,
            enabled,
            checked: false,
            focused: false,
            value: String::new(),
            modal: false,
        };
        for name in ["X", "Fx", "X Component"] {
            assert!(is_component(&field(name, "text", true), 'x'), "{name}");
        }
        assert!(!is_component(&field("Fy", "text", true), 'x'));
        assert!(!is_component(
            &field("Use Vector Components", "text", true),
            's'
        ));
        assert!(!is_component(&field("Fx", "text", false), 'x'));
        assert!(!is_component(&field("Fx", "label", true), 'x'));
    }

    #[test]
    fn three_masses_come_from_a_text_about_masses() {
        let shown = "Mass: 1.250 kg -> 0.500 kg (-60%)";
        assert_eq!(mass_values(shown), Some([1.25, 0.5, 60.0]));
        assert_eq!(mass_values("Mass: 1.250 kg"), None);
        assert_eq!(mass_values("Size: 1 2 3"), None);
    }

    #[test]
    fn an_stl_file_needs_a_facet() {
        let mut binary = vec![0; 84];
        assert!(!has_facets(&binary));
        binary[80] = 1;
        assert!(!has_facets(&binary));
        binary.resize(134, 0);
        assert!(has_facets(&binary));
        assert!(!has_facets(b"solid empty\nendsolid"));
        assert!(has_facets(b"solid a\nfacet normal 0 0 1\nendsolid"));
    }
}
