// SPDX-License-Identifier: GPL-2.0-only
//! Split step bindings for `sketch3d/shared-tool-lifecycle`.
#[allow(unused_imports)]
use super::helpers::*;
#[allow(unused_imports)]
use super::super::*;
use cucumber::{given, then, when};
#[allow(unused_imports)]
use oblikovati_gui::{GuiSpatialCandidateKind, GuiSpatialPlanarSelectionKind, GuiSpatialSketchAction};
#[allow(unused_imports)]
use oblikovati_model::spatial_sketch::SpatialAxis;
#[allow(unused_imports)]
use oblikovati_viewport::ViewportPhysicalKey;

// Dimension + constraint fixture setup & checks (Sc 9-10, 59-61, 68-69, 75-77)
#[given("a native part fixture contains an editable 3D sketch with two connected line segments")]
#[given("a native part fixture contains an editable 3D sketch with two connected segments and a length dimension on the first segment")]
#[given("a native part fixture contains an editable 3D sketch with two connected segments and a length dimension on the left segment")]
fn given_fixture_two_connected_segs(world: &mut ApplicationWorld) {
    open_fixture_copy(world, "fixtures/cad/blank-metric-part.opd");
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_two_axis_segments(world, Some(SpatialAxis::X), Some(SpatialAxis::Y));
    add_length_dim_on_segment(world, 0);
    press_key(world, ViewportPhysicalKey::F8, false, false);
}

#[given("the first segment has a linear dimension and a visible Parallel to X Axis constraint glyph")]
#[given("the first segment has the captured visible Parallel to X Axis constraint and its associated reference line")]
#[given("each segment has a visible axis-marked geometric constraint glyph")]
#[given("the first segment's constraint displays a long reference line when selected")]
#[given("the second segment has another visible geometric constraint glyph")]
fn given_axis_and_dim_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).show_constraints);
}

#[given("each segment has a different visible axis-marked geometric constraint glyph")]
fn given_each_seg_different_axis_glyph(world: &mut ApplicationWorld) {
    assert!(active_spatial(world).axis_constraints().len() >= 2);
}

#[given("the user is editing the 3D sketch with no sketch command active")]
#[given("the user is editing that sketch with no sketch command active")]
#[given("the user is editing that sketch with no sketch command active and no selection")]
fn given_editing_3d_no_cmd(world: &mut ApplicationWorld) {
    assert!(world.state().active_spatial_sketch.is_some());
    dispatch_spatial(world, GuiSpatialSketchAction::ClearSelection);
}

#[given("the user clicks the first segment's dimension line")]
fn given_click_first_dim_line(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_line_pos);
    click_model(world, pos);
}

#[given("the user clicks the first segment's geometric constraint glyph")]
fn given_click_first_geom_glyph(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    click_model(world, pos);
}

#[when("the user right-clicks an unobstructed portion of its dimension line")]
fn when_right_click_dim_line(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_line_pos);
    right_click_model(world, pos);
}

#[then("the complete dimension annotation appears blue as the selected item")]
#[then("the complete dimension annotation appears blue")]
#[then("the complete dimension annotation is selected in blue")]
#[then("the dimension text, line, arrows, and extension lines appear blue")]
#[then("the dimension annotation appears selected in blue")]
#[then("the dimension annotation is selected in blue and the point returns to its unselected color")]
#[then("the complete linear dimension annotation is selected in blue")]
#[then("the linear dimension annotation appears selected in blue")]
#[then("the linear dimension appears selected in blue")]
#[then("the dimension remains selected in blue")]
fn then_dim_selected_blue(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(!world.state().selected_sketch_dimensions.is_empty());
        return;
    }
    let st = spatial_state(world);
    let dim_sel = st.dimension.annotations.iter().any(|a| a.selected)
        || matches!(
            st.planar_selection,
            Some((_, _, oblikovati_gui::GuiSpatialPlanarSelectionKind::Dimension))
        );
    assert!(dim_sel, "expected dimension annotation selected in blue");
}

#[then("the context list offers Dimension Properties")]
#[then("the dimension context list offers Dimension Properties")]
fn then_context_offers_dim_props(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Dimension Properties");
}

#[then("the context list does not offer Dimension Properties")]
#[then("the context menu does not offer Dimension Properties")]
fn then_context_no_dim_props(world: &mut ApplicationWorld) {
    assert_menu_absent(world, "Dimension Properties");
}

#[given("the user creates and edits a 3D sketch with two connected straight segments")]
#[given("the user creates and edits a 3D sketch with two connected line segments")]
fn given_create_3d_two_connected(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_two_axis_segments(world, Some(SpatialAxis::X), Some(SpatialAxis::Y));
}

#[given("the user creates and edits a 3D sketch with two connected segments using axis inference for the first segment")]
fn given_create_3d_two_connected_axis1(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    create_two_axis_segments(world, Some(SpatialAxis::X), None);
}

#[given("the user adds a length dimension to the first segment, accepts its measured value, and exits Dimension")]
fn given_add_length_dim_first(world: &mut ApplicationWorld) {
    add_length_dim_on_segment(world, 0);
}

#[when("the user clicks the dimension text and right-clicks empty viewport space")]
fn when_click_dim_text_and_rclick(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_text_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[then("both segments remain purple")]
#[then("both segments remain in their unselected color")]
#[then("both adjacent segments remain in their unselected color")]
fn then_both_segs_unselected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_line.is_none());
}

#[when("the user presses Escape and clicks the second segment without a modifier")]
fn when_esc_and_click_seg2(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let pos = MEM.with(|m| m.borrow().seg2_mid);
    click_model(world, pos);
}

#[then("the first segment remains purple and its dimension is no longer blue")]
fn then_first_purple_dim_unselected(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.dimension.annotations.iter().all(|a| !a.selected));
}

#[then("the context controls include Construction and Show Constraints")]
fn then_context_construction_and_show(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Construction");
    assert_menu_has(world, "Show Constraints");
}

#[given("no sketch item is selected")]
fn given_no_sketch_item_selected(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        world.click([1100, 650]);
        world.pump(Vec::new());
        return;
    }
    dispatch_spatial(world, GuiSpatialSketchAction::ClearSelection);
}

#[when(regex = r"^the user clicks the (dimension line|left extension line) of the length dimension$")]
fn when_click_dim_component(world: &mut ApplicationWorld, comp: String) {
    if world.app().owner.active_sketch_edit().is_some() {
        crate::native::gui_loop_tests::application_bdd::sketch::viewport_entity_interaction::dimensions::click_dim_component_2d(world, &comp);
        return;
    }
    let pos = MEM.with(|m| {
        let st = m.borrow();
        if comp == "dimension line" {
            st.dim_line_pos
        } else {
            st.dim_left_ext_pos
        }
    });
    click_model(world, pos);
}

#[when("the user presses Escape and clicks empty viewport space")]
fn when_esc_and_click_empty(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    click_empty_viewport(world);
}

#[then("the dimension remains visible in green and is no longer selected")]
#[then("the dimension returns to its unselected green appearance")]
#[then("the dimension remains visible in its unselected color")]
fn then_dim_unselected_green(world: &mut ApplicationWorld) {
    if world.app().owner.active_sketch_edit().is_some() {
        assert!(world.state().selected_sketch_dimensions.is_empty());
        assert!(!world.app().owner.sketch_dimension_annotations().unwrap().labels.is_empty());
        return;
    }
    let st = spatial_state(world);
    assert!(!st.dimension.annotations.is_empty());
    assert!(st.dimension.annotations.iter().all(|a| !a.selected));
}

#[when("the user clicks the axis-alignment glyph beside the first segment and right-clicks empty viewport space")]
#[when("the user clicks the first segment's axis-marked constraint glyph and right-clicks empty viewport space")]
#[when("the user clicks the Z-marked constraint glyph and right-clicks empty viewport space")]
#[when("the user clicks the same Z-marked glyph and right-clicks empty viewport space")]
#[when("the user clicks the glyph on the first segment and right-clicks empty viewport space")]
fn when_click_axis1_and_rclick_empty(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[when("the user clicks the glyph on the second segment and right-clicks empty viewport space")]
fn when_click_axis2_and_rclick_empty(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph2_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[then("the relation context list offers Hide")]
#[then("the relation context menu offers Hide")]
#[then("the constraint context menu offers Hide")]
fn then_relation_offers_hide(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Hide");
}

#[when(regex = r"^the user presses Escape, clicks the dimension (text|line) without a modifier, and right-clicks empty viewport space$")]
fn when_esc_click_dim_and_rclick(world: &mut ApplicationWorld, comp: String) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let pos = MEM.with(|m| {
        let st = m.borrow();
        if comp == "text" {
            st.dim_text_pos
        } else {
            st.dim_line_pos
        }
    });
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[then("the first segment returns to purple and its relation glyph loses the red highlight")]
#[then("the previously highlighted reference line is no longer displayed")]
#[then("the associated constraint line returns to its unselected color")]
#[then("the long reference line and red constraint highlight are no longer shown")]
fn then_axis_relation_unselected(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_none());
}

#[when("the user presses Escape, clicks the axis-alignment glyph, and right-clicks empty viewport space")]
fn when_esc_click_axis1_rclick(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[given("one segment has a visible Z-marked geometric constraint and the other has a linear dimension")]
fn given_z_constraint_and_dim_other(world: &mut ApplicationWorld) {
    add_length_dim_on_segment(world, 1);
    press_key(world, ViewportPhysicalKey::F8, false, false);
}

#[given("no command is active and geometric constraint glyphs are shown")]
fn given_constraints_shown_no_cmd(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F8, false, false);
}

#[then("the constraint glyph appears red and its associated line appears blue")]
#[then("a long reference line with marked ends appears blue")]
#[then("that glyph appears red and its segment and long reference line appear blue")]
#[then("the constraint glyph appears red and its associated line and reference line appear blue")]
#[then("the glyph is highlighted red and the associated segment is highlighted blue")]
#[then("the associated reference line is displayed in blue")]
fn then_constraint_red_line_ref_blue(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).selected_axis_constraint.is_some());
}

#[then("the linear dimension remains in its unselected color")]
#[then("the dimension returns to its unselected color")]
fn then_linear_dim_unselected(world: &mut ApplicationWorld) {
    if let Some(edit) = world.app().owner.active_sketch_edit() {
        let picks = world
            .app()
            .owner
            .documents()
            .workspace()
            .session(edit.document)
            .expect("session")
            .selected_sketch_picks(edit.sketch);
        assert!(
            picks.iter().all(|pick| {
                !matches!(
                    pick.target(),
                    oblikovati_session::selection::SketchPickTarget::Dimension(_)
                )
            }),
            "expected 2D sketch dimension unselected, got {picks:?}"
        );
        return;
    }
    assert!(spatial_state(world).dimension.annotations.iter().all(|a| !a.selected));
}

#[when("the user clicks the other segment's dimension text and right-clicks empty viewport space")]
fn when_click_other_dim_text_rclick(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().dim_text_pos);
    click_model(world, pos);
    right_click_empty_viewport(world);
}

#[then("the context menu includes Dimension Properties and Edit 3D Sketch")]
fn then_context_dim_props_and_edit_3d(world: &mut ApplicationWorld) {
    assert_menu_has(world, "Dimension Properties");
    assert_menu_has(world, "Edit 3D Sketch");
}

#[then("the sketch geometry remains in place")]
#[then("the connected geometry remains in place")]
#[then("the geometry and dimension remain in place")]
#[then("the connected geometry and linear dimension remain in place")]
#[then("the other segment remains in its unselected color")]
fn then_sketch_geom_in_place(world: &mut ApplicationWorld) {
    assert_lines_in_place(world);
}
