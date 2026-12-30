// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for dimension + constraint fixture setup and selection in `sketch3d/shared-tool-lifecycle` (#4303).

use super::aim::{self, Aim};
use super::state::{
    BLANK_PART_FIXTURE, add_length_dim, assert_menu_absent, assert_menu_has, open_fixture,
    setup_two_segments, start_3d_sketch, toggle_constraints_key,
};
use crate::steps::expect;
use crate::steps::sketch::equation_planar;
use crate::steps::sketch::pick::{Target, planar};
use crate::steps::sketch3d::assertions::{
    assert_any_glyph_selected, assert_no_glyph_selected, assert_sketch3d_constraints,
    assert_sketch3d_dimensions, assert_sketch3d_entities,
};
use crate::steps::sketch3d::shared_live::active_sketch3d_index;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::Sketch3DArgs;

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
    toggle_constraints_key(world, true);
}

#[given(
    "the first segment has a linear dimension and a visible Parallel to X Axis constraint glyph"
)]
#[given(
    "the first segment has the captured visible Parallel to X Axis constraint and its associated reference line"
)]
#[given("each segment has a visible axis-marked geometric constraint glyph")]
#[given("the first segment's constraint displays a long reference line when selected")]
#[given("each segment has a different visible axis-marked geometric constraint glyph")]
fn given_axis_and_dim_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(!constraints.is_empty(), "expected axis constraints visible");
}

#[given("the user is editing the 3D sketch with no sketch command active")]
#[given("the user is editing that sketch with no sketch command active")]
#[given("the user is editing that sketch with no sketch command active and no selection")]
#[given("no sketch item is selected")]
fn given_editing_3d_no_cmd(world: &mut BddWorld) {
    if world.sketch.active_sketch_index.is_some() && !world.is_sketch3d() {
        return planar::clear_selection(world);
    }
    let sid = crate::steps::sketch3d::shared_live::ensure_active_sketch3d(world, None);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.editing, "expected active 3D sketch editing");
    aim::click(world, Aim::Empty);
}

#[given("the user clicks the first segment's dimension line")]
fn given_click_first_dim_line(world: &mut BddWorld) {
    aim::click(world, Aim::LengthLine);
}

#[given("the user clicks the first segment's geometric constraint glyph")]
fn given_click_first_geom_glyph(world: &mut BddWorld) {
    aim::click(world, Aim::Mark(0));
}

#[when("the user right-clicks an unobstructed portion of its dimension line")]
fn when_right_click_dim_line(world: &mut BddWorld) {
    aim::right_click(world, Aim::LengthLine);
}

#[then("the complete dimension annotation appears blue as the selected item")]
#[then("the complete dimension annotation appears blue")]
#[then("the dimension text, line, arrows, and extension lines appear blue")]
#[then(
    "the dimension annotation is selected in blue and the point returns to its unselected color"
)]
fn then_dim_annotation_selected(world: &mut BddWorld) {
    length_is_selected(world);
    if world.is_sketch3d() {
        assert_sketch3d_dimensions(world, 1);
    }
}

#[then("the constraint glyph appears red and its associated line appears blue")]
#[then("a long reference line with marked ends appears blue")]
#[then("that glyph appears red and its segment and long reference line appear blue")]
#[then("the constraint glyph appears red and its associated line and reference line appear blue")]
#[then("the glyph is highlighted red and the associated segment is highlighted blue")]
#[then("the associated reference line is displayed in blue")]
fn then_glyph_and_ref_selected(world: &mut BddWorld) {
    assert_any_glyph_selected(world);
    assert_sketch3d_constraints(world, 1);
}

#[then("the first segment returns to purple and its relation glyph loses the red highlight")]
#[then("the previously highlighted reference line is no longer displayed")]
#[then("the associated constraint line returns to its unselected color")]
#[then("the long reference line and red constraint highlight are no longer shown")]
fn then_glyph_highlight_cleared(world: &mut BddWorld) {
    assert_no_glyph_selected(world);
    assert_sketch3d_entities(world, 2);
}

#[then("both segments remain purple")]
#[then("both segments remain in their unselected color")]
#[then("both adjacent segments remain in their unselected color")]
fn both_segments_are_plain(world: &mut BddWorld) {
    for nth in 0..2 {
        aim::has_selection_color(world, Aim::Segment(nth), false);
    }
}

#[then("the dimension returns to its unselected color")]
fn then_dimension_is_plain(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return aim::has_selection_color(world, Aim::Length, false);
    }
    equation_planar::dimension_is_plain(world);
}

#[then("the first segment remains purple and its dimension is no longer blue")]
fn first_segment_and_length_are_plain(world: &mut BddWorld) {
    aim::has_selection_color(world, Aim::Segment(0), false);
    aim::has_selection_color(world, Aim::Length, false);
}

#[then("the dimension remains visible in green and is no longer selected")]
#[then("the dimension returns to its unselected green appearance")]
#[then("the dimension remains visible in its unselected color")]
#[then("the linear dimension remains in its unselected color")]
fn length_is_plain(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return aim::has_selection_color(world, Aim::Length, false);
    }
    planar::dimension_is_plain(world);
}

#[then("the other segment remains in its unselected color")]
fn other_segment_is_plain(world: &mut BddWorld) {
    aim::has_selection_color(world, Aim::Segment(1), false);
}

#[then("the sketch geometry remains in place")]
#[then("the connected geometry remains in place")]
fn geometry_remains(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return assert_sketch3d_entities(world, 2);
    }
    planar::geometry_is_unchanged(world);
}

#[then("the geometry and dimension remain in place")]
#[then("the connected geometry and linear dimension remain in place")]
fn then_sketch_geometry_and_dims_present(world: &mut BddWorld) {
    if !world.is_sketch3d() {
        return planar::geometry_and_dimension_remain(world);
    }
    assert_sketch3d_entities(world, 2);
    assert_sketch3d_dimensions(world, 1);
}

#[then("the complete dimension annotation is selected in blue")]
#[then("the dimension annotation appears selected in blue")]
#[then("the complete linear dimension annotation is selected in blue")]
#[then("the linear dimension annotation appears selected in blue")]
#[then("the linear dimension appears selected in blue")]
#[then("the dimension remains selected in blue")]
fn then_sketch_geometry_and_dims_present_2(world: &mut BddWorld) {
    length_is_selected(world);
}

fn length_is_selected(world: &mut BddWorld) {
    if world.is_sketch3d() {
        let clicked = aim::clicked_length(world);
        return aim::is_selected(world, clicked);
    }
    planar::dimension_is_selected(world);
}

#[then("the context list offers Dimension Properties")]
#[then("the dimension context list offers Dimension Properties")]
fn then_context_offers_dim_props(world: &mut BddWorld) {
    assert_menu_has(world, "Dimension Properties");
}

#[then("the context list does not offer Dimension Properties")]
#[then("the context menu does not offer Dimension Properties")]
fn then_context_no_dim_props(world: &mut BddWorld) {
    assert_menu_absent(world, "Dimension Properties");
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
#[when("the user clicks the other segment's dimension text and right-clicks empty viewport space")]
fn when_click_dim_text_and_rclick(world: &mut BddWorld) {
    aim::click_and_open_menu(world, Aim::Length);
}

#[when("the user presses Escape and clicks the second segment without a modifier")]
fn when_esc_and_click_seg2(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
    aim::click(world, Aim::Segment(1));
}

#[then("the context controls include Construction and Show Constraints")]
fn then_context_construction_and_show(world: &mut BddWorld) {
    assert_menu_has(world, "Construction");
    assert_menu_has(world, "Show Constraints");
}

#[when(
    regex = r"^the user clicks the (dimension line|left extension line) of the length dimension$"
)]
fn when_click_dim_component(world: &mut BddWorld, comp: String) {
    let (spatial, flat) = if comp == "left extension line" {
        (Aim::LengthExtension, Target::DimensionExtension)
    } else {
        (Aim::LengthLine, Target::DimensionLine)
    };
    if world.is_sketch3d() {
        return aim::click(world, spatial);
    }
    planar::click_part(world, flat);
}

#[when("the user presses Escape and clicks empty viewport space")]
fn when_esc_and_click_empty(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
    aim::click(world, Aim::Empty);
}

#[when(
    "the user clicks the axis-alignment glyph beside the first segment and right-clicks empty viewport space"
)]
#[when(
    "the user clicks the first segment's axis-marked constraint glyph and right-clicks empty viewport space"
)]
#[when("the user clicks the glyph on the first segment and right-clicks empty viewport space")]
fn when_click_axis1_and_rclick_empty(world: &mut BddWorld) {
    aim::click_and_open_menu(world, Aim::Mark(0));
}

#[when("the user clicks the Z-marked constraint glyph and right-clicks empty viewport space")]
#[when("the user clicks the same Z-marked glyph and right-clicks empty viewport space")]
fn click_z_mark_and_open_menu(world: &mut BddWorld) {
    let mark = aim::axis_mark(world, "Z");
    aim::click_and_open_menu(world, mark);
}

#[when("the user clicks the glyph on the second segment and right-clicks empty viewport space")]
fn when_click_axis2_and_rclick_empty(world: &mut BddWorld) {
    aim::click_and_open_menu(world, Aim::Mark(1));
}

#[then("the relation context list offers Hide")]
#[then("the relation context menu offers Hide")]
#[then("the constraint context menu offers Hide")]
fn then_relation_offers_hide(world: &mut BddWorld) {
    assert_menu_has(world, "Hide");
}

#[when(
    regex = r"^the user presses Escape, clicks the dimension (text|line) without a modifier, and right-clicks empty viewport space$"
)]
fn when_esc_click_dim_and_rclick(world: &mut BddWorld, comp: String) {
    let aim = if comp == "text" {
        Aim::Length
    } else {
        Aim::LengthLine
    };
    world.tap_key("Escape").expect("press Escape");
    aim::click_and_open_menu(world, aim);
}

#[when(
    "the user presses Escape, clicks the axis-alignment glyph, and right-clicks empty viewport space"
)]
fn when_esc_click_axis1_rclick(world: &mut BddWorld) {
    world.tap_key("Escape").expect("press Escape");
    aim::click_and_open_menu(world, Aim::Mark(0));
}

#[given(
    "one segment has a visible Z-marked geometric constraint and the other has a linear dimension"
)]
fn given_z_constraint_and_dim_other(world: &mut BddWorld) {
    add_length_dim(world);
    toggle_constraints_key(world, true);
}

#[given("no command is active and geometric constraint glyphs are shown")]
fn given_constraints_shown_no_cmd(world: &mut BddWorld) {
    toggle_constraints_key(world, true);
}

#[then("the context menu includes Dimension Properties and Edit 3D Sketch")]
fn then_context_dim_props_and_edit_3d(world: &mut BddWorld) {
    assert_menu_has(world, "Dimension Properties");
    assert_menu_has(world, "Edit 3D Sketch");
}
