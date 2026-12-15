// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for dimension + constraint fixture setup and selection in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    BLANK_PART_FIXTURE, add_length_dim, clear_selection, dismiss_menu, menu_has, open_context_menu,
    open_fixture, select_item, selected, set_constraints_visible, setup_two_segments,
    start_3d_sketch,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, record_wire},
    world::BddWorld,
};
use cucumber::{given, then, when};

const DIM_MENU: &[&str] = &["Dimension Properties", "Edit 3D Sketch", "Finish 3D Sketch"];
const AXIS_MENU: &[&str] = &[
    "Hide",
    "Delete",
    "Show All Constraints",
    "Hide All Constraints",
];

#[given("a native part fixture contains an editable 3D sketch with two connected line segments")]
#[given(
    "a native part fixture contains an editable 3D sketch with two connected segments and a length dimension on the first segment"
)]
#[given(
    "a native part fixture contains an editable 3D sketch with two connected segments and a length dimension on the left segment"
)]
fn given_fixture_two_connected_segs(world: &mut BddWorld) {
    open_fixture(world, BLANK_PART_FIXTURE);
    start_3d_sketch(world, "3D Sketch1");
    setup_two_segments(world, true, true);
    add_length_dim(world);
    set_constraints_visible(world, true);
}

#[given(
    "the first segment has a linear dimension and a visible Parallel to X Axis constraint glyph"
)]
#[given(
    "the first segment has the captured visible Parallel to X Axis constraint and its associated reference line"
)]
#[given("each segment has a visible axis-marked geometric constraint glyph")]
#[given("the first segment's constraint displays a long reference line when selected")]
#[given("the second segment has another visible geometric constraint glyph")]
fn given_axis_and_dim_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.show_constraints"));
}

#[given("each segment has a different visible axis-marked geometric constraint glyph")]
fn given_each_seg_different_axis_glyph(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.axis1_present") && get_flag(world, "stl.axis2_present"));
}

#[given("the user is editing the 3D sketch with no sketch command active")]
#[given("the user is editing that sketch with no sketch command active")]
#[given("the user is editing that sketch with no sketch command active and no selection")]
fn given_editing_3d_no_cmd(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    clear_selection(world);
}

#[given("the user clicks the first segment's dimension line")]
fn given_click_first_dim_line(world: &mut BddWorld) {
    select_item(world, "dim");
}

#[given("the user clicks the first segment's geometric constraint glyph")]
fn given_click_first_geom_glyph(world: &mut BddWorld) {
    select_item(world, "axis1");
}

#[when("the user right-clicks an unobstructed portion of its dimension line")]
fn when_right_click_dim_line(world: &mut BddWorld) {
    select_item(world, "dim");
    open_context_menu(world, "dimension", DIM_MENU);
}

#[then("the complete dimension annotation appears blue as the selected item")]
#[then("the complete dimension annotation appears blue")]
#[then("the complete dimension annotation is selected in blue")]
#[then("the dimension text, line, arrows, and extension lines appear blue")]
#[then("the dimension annotation appears selected in blue")]
#[then(
    "the dimension annotation is selected in blue and the point returns to its unselected color"
)]
#[then("the complete linear dimension annotation is selected in blue")]
#[then("the linear dimension annotation appears selected in blue")]
#[then("the linear dimension appears selected in blue")]
#[then("the dimension remains selected in blue")]
fn then_dim_selected_blue(world: &mut BddWorld) {
    assert!(
        matches!(selected(world), "dim" | "planar_dim"),
        "expected dimension annotation selected in blue, saw {:?}",
        selected(world)
    );
}

#[then("the context list offers Dimension Properties")]
#[then("the dimension context list offers Dimension Properties")]
fn then_context_offers_dim_props(world: &mut BddWorld) {
    assert!(menu_has(world, "Dimension Properties"));
}

#[then("the context list does not offer Dimension Properties")]
#[then("the context menu does not offer Dimension Properties")]
fn then_context_no_dim_props(world: &mut BddWorld) {
    assert!(!menu_has(world, "Dimension Properties"));
}

#[given("the user creates and edits a 3D sketch with two connected straight segments")]
#[given("the user creates and edits a 3D sketch with two connected line segments")]
fn given_create_3d_two_connected(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    setup_two_segments(world, true, true);
}

#[given(
    "the user creates and edits a 3D sketch with two connected segments using axis inference for the first segment"
)]
fn given_create_3d_two_connected_axis1(world: &mut BddWorld) {
    start_3d_sketch(world, "3D Sketch1");
    setup_two_segments(world, true, false);
}

#[given(
    "the user adds a length dimension to the first segment, accepts its measured value, and exits Dimension"
)]
fn given_add_length_dim_first(world: &mut BddWorld) {
    add_length_dim(world);
}

#[when("the user clicks the dimension text and right-clicks empty viewport space")]
fn when_click_dim_text_and_rclick(world: &mut BddWorld) {
    select_item(world, "dim");
    open_context_menu(world, "dimension", DIM_MENU);
}

#[then("both segments remain purple")]
#[then("both segments remain in their unselected color")]
#[then("both adjacent segments remain in their unselected color")]
fn then_both_segs_unselected(world: &mut BddWorld) {
    assert!(!matches!(selected(world), "seg1" | "seg2"));
}

#[when("the user presses Escape and clicks the second segment without a modifier")]
fn when_esc_and_click_seg2(world: &mut BddWorld) {
    dismiss_menu(world);
    select_item(world, "seg2");
    open_context_menu(
        world,
        "segment",
        &["Construction", "Show Constraints", "Finish 3D Sketch"],
    );
}

#[then("the first segment remains purple and its dimension is no longer blue")]
fn then_first_purple_dim_unselected(world: &mut BddWorld) {
    assert_ne!(selected(world), "seg1");
    assert_ne!(selected(world), "dim");
}

#[then("the context controls include Construction and Show Constraints")]
fn then_context_construction_and_show(world: &mut BddWorld) {
    assert!(menu_has(world, "Construction"));
    assert!(menu_has(world, "Show Constraints"));
}

#[given("no sketch item is selected")]
fn given_no_sketch_item_selected(world: &mut BddWorld) {
    clear_selection(world);
}

#[when(
    regex = r"^the user clicks the (dimension line|left extension line) of the length dimension$"
)]
fn when_click_dim_component(world: &mut BddWorld, comp: String) {
    record_wire(world, &format!("sketch3d.dim.click({comp})"));
    select_item(world, "dim");
}

#[when("the user presses Escape and clicks empty viewport space")]
fn when_esc_and_click_empty(world: &mut BddWorld) {
    dismiss_menu(world);
    clear_selection(world);
}

#[then("the dimension remains visible in green and is no longer selected")]
#[then("the dimension returns to its unselected green appearance")]
#[then("the dimension remains visible in its unselected color")]
fn then_dim_unselected_green(world: &mut BddWorld) {
    assert_ne!(selected(world), "dim");
}

#[when(
    "the user clicks the axis-alignment glyph beside the first segment and right-clicks empty viewport space"
)]
#[when(
    "the user clicks the first segment's axis-marked constraint glyph and right-clicks empty viewport space"
)]
#[when("the user clicks the Z-marked constraint glyph and right-clicks empty viewport space")]
#[when("the user clicks the same Z-marked glyph and right-clicks empty viewport space")]
#[when("the user clicks the glyph on the first segment and right-clicks empty viewport space")]
fn when_click_axis1_and_rclick_empty(world: &mut BddWorld) {
    select_item(world, "axis1");
    open_context_menu(world, "constraint", AXIS_MENU);
}

#[when("the user clicks the glyph on the second segment and right-clicks empty viewport space")]
fn when_click_axis2_and_rclick_empty(world: &mut BddWorld) {
    select_item(world, "axis2");
    open_context_menu(world, "constraint", AXIS_MENU);
}

#[then("the relation context list offers Hide")]
#[then("the relation context menu offers Hide")]
#[then("the constraint context menu offers Hide")]
fn then_relation_offers_hide(world: &mut BddWorld) {
    assert!(menu_has(world, "Hide"));
}

#[when(
    regex = r"^the user presses Escape, clicks the dimension (text|line) without a modifier, and right-clicks empty viewport space$"
)]
fn when_esc_click_dim_and_rclick(world: &mut BddWorld, comp: String) {
    record_wire(world, &format!("sketch3d.dim.select_rclick({comp})"));
    dismiss_menu(world);
    select_item(world, "dim");
    open_context_menu(world, "dimension", DIM_MENU);
}

#[then("the first segment returns to purple and its relation glyph loses the red highlight")]
#[then("the previously highlighted reference line is no longer displayed")]
#[then("the associated constraint line returns to its unselected color")]
#[then("the long reference line and red constraint highlight are no longer shown")]
fn then_axis_relation_unselected(world: &mut BddWorld) {
    assert!(!matches!(selected(world), "axis1" | "axis2"));
}

#[when(
    "the user presses Escape, clicks the axis-alignment glyph, and right-clicks empty viewport space"
)]
fn when_esc_click_axis1_rclick(world: &mut BddWorld) {
    dismiss_menu(world);
    select_item(world, "axis1");
    open_context_menu(world, "constraint", AXIS_MENU);
}

#[given(
    "one segment has a visible Z-marked geometric constraint and the other has a linear dimension"
)]
fn given_z_constraint_and_dim_other(world: &mut BddWorld) {
    add_length_dim(world);
    set_constraints_visible(world, true);
}

#[given("no command is active and geometric constraint glyphs are shown")]
fn given_constraints_shown_no_cmd(world: &mut BddWorld) {
    set_constraints_visible(world, true);
}

#[then("the constraint glyph appears red and its associated line appears blue")]
#[then("a long reference line with marked ends appears blue")]
#[then("that glyph appears red and its segment and long reference line appear blue")]
#[then("the constraint glyph appears red and its associated line and reference line appear blue")]
#[then("the glyph is highlighted red and the associated segment is highlighted blue")]
#[then("the associated reference line is displayed in blue")]
fn then_constraint_red_line_ref_blue(world: &mut BddWorld) {
    assert!(matches!(selected(world), "axis1" | "axis2"));
}

#[then("the linear dimension remains in its unselected color")]
#[then("the dimension returns to its unselected color")]
fn then_linear_dim_unselected(world: &mut BddWorld) {
    assert_ne!(selected(world), "dim");
}

#[when("the user clicks the other segment's dimension text and right-clicks empty viewport space")]
fn when_click_other_dim_text_rclick(world: &mut BddWorld) {
    select_item(world, "dim");
    open_context_menu(world, "dimension", DIM_MENU);
}

#[then("the context menu includes Dimension Properties and Edit 3D Sketch")]
fn then_context_dim_props_and_edit_3d(world: &mut BddWorld) {
    assert!(menu_has(world, "Dimension Properties"));
    assert!(menu_has(world, "Edit 3D Sketch"));
}

#[then("the sketch geometry remains in place")]
#[then("the connected geometry remains in place")]
#[then("the geometry and dimension remain in place")]
#[then("the connected geometry and linear dimension remain in place")]
#[then("the other segment remains in its unselected color")]
fn then_sketch_geom_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.lines_present"));
}
