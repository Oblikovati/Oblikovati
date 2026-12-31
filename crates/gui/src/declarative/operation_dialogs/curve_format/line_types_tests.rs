// SPDX-License-Identifier: GPL-2.0-only
//! The names of definition files (#4430).

use super::{file_name, folder_of};

#[test]
fn the_next_look_starts_beside_the_accepted_file() {
    let own = std::path::Path::new("/own").join("types.lin");
    let folder = std::path::Path::new("/own").display().to_string();
    assert_eq!(folder_of(&own.display().to_string()), Some(folder));
}

#[test]
fn a_name_without_an_end_is_a_definition_file() {
    assert_eq!(file_name("acadiso"), "acadiso.lin");
    assert_eq!(file_name("/a/scenario-lines.lin"), "/a/scenario-lines.lin");
}
