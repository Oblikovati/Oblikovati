// SPDX-License-Identifier: GPL-2.0-only
//! The rows, panels, and categories that the text of a step names.

use super::*;

#[test]
fn the_rows_of_a_step_keep_their_order() {
    let step =
        "the target contains \"Cancel Sketch\", a separator, and \"Finish Sketch\" in that order";
    assert_eq!(
        commands_in(step),
        ["Cancel Sketch", SEPARATOR, "Finish Sketch"]
    );
    let step = "the target list contains 2D Sketches, 3D Annotations and 3D PDF in that order";
    assert_eq!(
        commands_in(step),
        ["2D Sketches", "3D Annotations", "3D PDF"]
    );
    assert!(commands_in("the target list is empty").is_empty());
}

#[test]
fn a_custom_panel_has_one_name_for_each_way_to_write_it() {
    let step = "the Part Tools and Part | Manage custom panel lists are empty";
    assert_eq!(targets_in(step), ["Part | Tools", "Part | Manage"]);
    let step = "the user selects the Assembly | Design target";
    assert_eq!(targets_in(step), ["Assembly | Design"]);
    assert!(targets_in("a part is active").is_empty());
}

#[test]
fn the_category_of_the_open_sketch_is_not_the_sketch_tab() {
    assert_eq!(
        category_in("is Exit 2D Sketch Tab"),
        Some("Exit 2D Sketch Tab")
    );
    assert_eq!(category_in("the Sketch Tab category"), Some("Sketch Tab"));
    assert_eq!(category_in("the dialog closes"), None);
}
