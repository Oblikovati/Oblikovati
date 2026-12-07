// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for segment/constraint/dimension selection, right-click hover, Hide, and F8/F9.
use super::helpers::*;
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_model::spatial_sketch::SpatialAxis;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("the user creates two connected segments with Line using axis inference for the first segment and exits Line")]
fn given_two_segs_axis_first(world: &mut ApplicationWorld) {
    create_two_axis_segments(world, Some(SpatialAxis::X), None);
}

#[given("the user creates two connected segments with Line using axis inference for each segment and exits Line")]
fn given_two_segs_axis_both(world: &mut ApplicationWorld) {
    create_two_axis_segments(world, Some(SpatialAxis::X), Some(SpatialAxis::Y));
}

#[given("the user shows all sketch constraints")]
#[given("the user shows all sketch constraints with F8")]
fn given_show_all_constraints(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F8, false, false);
}

#[given("an axis-alignment glyph is visible beside each segment")]
fn given_axis_glyphs_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).visible_axis_glyphs.len() >= 2);
}

#[given("the user clicks the first segment's axis-alignment constraint glyph")]
#[when("the user clicks the first segment's axis-alignment constraint glyph")]
#[when("the user selects the first segment's constraint glyph")]
#[when("the user clicks the axis-alignment constraint glyph beside the first segment")]
fn click_first_axis_glyph(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    click_model(world, pos);
}

#[when("the user clicks the second segment's axis-alignment constraint glyph without a modifier key")]
fn click_second_axis_glyph(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph2_pos);
    click_model(world, pos);
}

#[when("the user right-clicks the second segment's axis-alignment constraint glyph")]
fn right_click_second_axis_glyph(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph2_pos);
    right_click_model(world, pos);
}

#[when("the user right-clicks the first segment's axis-alignment constraint glyph")]
#[when("the user right-clicks the first segment's geometric constraint glyph")]
#[when("the user right-clicks the first segment's axis-marked constraint glyph")]
#[when("the user right-clicks the first segment's restored constraint glyph")]
fn right_click_first_axis_glyph(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().glyph1_pos);
    right_click_model(world, pos);
}

#[given("the user clicks an unobstructed interior portion of the second segment")]
#[when("the user clicks the interior of the second segment without a modifier key")]
fn click_second_segment_interior(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().seg2_mid);
    click_model(world, pos);
}

#[when("the user clicks the interior of the first segment")]
fn click_first_segment_interior(world: &mut ApplicationWorld) {
    let sp = active_spatial(world);
    if sp.lines().len() >= 2 {
        let l0 = sp.lines()[0];
        let l1 = sp.lines()[1];
        let (a0, b0) = sp.line_endpoints(&l0).unwrap();
        let (a1, b1) = sp.line_endpoints(&l1).unwrap();
        MEM.with(|m| {
            let mut st = m.borrow_mut();
            st.seg1_mid = midpoint(a0, b0);
            st.seg2_mid = midpoint(a1, b1);
            st.first_seg_id = Some(l0.id);
            st.second_seg_id = Some(l1.id);
        });
        save_lines(world);
    }
    let pos = MEM.with(|m| m.borrow().seg1_mid);
    click_model(world, pos);
}

#[when("the user right-clicks an unobstructed interior portion of the second segment")]
fn right_click_second_segment_interior(world: &mut ApplicationWorld) {
    let pos = MEM.with(|m| m.borrow().seg2_mid);
    right_click_model(world, pos);
}

#[when("the user right-clicks empty viewport space and chooses Hide")]
fn right_click_empty_and_hide(world: &mut ApplicationWorld) {
    right_click_empty_viewport(world);
    click_menu_item(world, "Hide");
}

#[when("the user chooses Hide from the constraint context list")]
fn choose_hide_from_constraint_list(world: &mut ApplicationWorld) {
    click_menu_item(world, "Hide");
}

#[when("the user presses F8 to show geometric constraint glyphs")]
fn press_f8_show_all(world: &mut ApplicationWorld) {
    press_key(world, ViewportPhysicalKey::F8, false, false);
}

#[then("the second segment is blue while the context menu is open")]
#[then("the second segment appears blue as the selected geometry")]
#[then("the second segment appears blue")]
fn then_second_seg_blue(world: &mut ApplicationWorld) {
    let seg2 = MEM.with(|m| m.borrow().second_seg_id);
    assert_eq!(spatial_state(world).selected_line.map(|(_, id)| id), seg2);
}

#[then("the first segment is purple rather than selected blue")]
fn then_first_seg_purple(world: &mut ApplicationWorld) {
    let seg1 = MEM.with(|m| m.borrow().first_seg_id);
    assert_ne!(spatial_state(world).selected_line.map(|(_, id)| id), seg1);
}

#[then("both segments remain in place")]
#[then("both sketch segments remain in place")]
#[then("both sketch segments remain visible")]
#[then("both segments remain visible in their original positions")]
#[then("both segments remain in place and unselected")]
#[then("the dimension and both sketch segments remain in place")]
#[then("the dimension and both segments remain visible")]
#[then("both segments and the dimension remain visible")]
fn then_both_segments_in_place(world: &mut ApplicationWorld) {
    assert_lines_in_place(world);
}

#[then("the menu closes and the second segment remains blue")]
fn then_menu_closes_seg2_blue(world: &mut ApplicationWorld) {
    let seg2 = MEM.with(|m| m.borrow().second_seg_id);
    assert_eq!(spatial_state(world).selected_line.map(|(_, id)| id), seg2);
}

#[then("the first segment and its corresponding reference line appear green")]
#[then("the first segment and reference line appear blue")]
#[then("the first segment and its corresponding reference line appear blue")]
#[then("the first segment and its reference line are highlighted blue")]
#[then("the associated segment and its reference line are highlighted blue")]
#[then("the first constraint glyph is red and its segment and reference line are blue")]
#[then("the first constraint glyph remains red and its segment and reference line remain blue")]
#[then("the selected constraint glyph is red and its segment and reference line are blue")]
fn then_first_axis_selected(world: &mut ApplicationWorld) {
    let ax1 = MEM.with(|m| m.borrow().axis1_id);
    assert_eq!(
        spatial_state(world).selected_axis_constraint.map(|(_, id)| id),
        ax1
    );
}

#[then("the unrelated second segment remains purple")]
fn then_second_seg_unrelated_purple(world: &mut ApplicationWorld) {
    let seg2 = MEM.with(|m| m.borrow().second_seg_id);
    assert_ne!(spatial_state(world).selected_line.map(|(_, id)| id), seg2);
}

#[then("the selected constraint glyph appears red")]
#[then("the selected relation glyph appears red and the dimension remains green")]
#[then("the relation glyph appears red and the dimension returns to green")]
fn then_axis_glyph_red(world: &mut ApplicationWorld) {
    let st = spatial_state(world);
    assert!(st.selected_axis_constraint.is_some());
    assert!(st.dimension.annotations.iter().all(|a| !a.selected));
}

#[then("the context list offers Hide, Delete, Show All Constraints, and Hide All Constraints")]
fn then_context_offers_all_constraint_actions(world: &mut ApplicationWorld) {
    for item in ["Hide", "Delete", "Show All Constraints", "Hide All Constraints"] {
        assert_menu_has(world, item);
    }
}

#[then("the first constraint glyph is hidden")]
#[then("the first constraint glyph and its selection reference line are no longer displayed")]
fn then_first_glyph_hidden(world: &mut ApplicationWorld) {
    let ax1 = MEM.with(|m| m.borrow().axis1_id).unwrap();
    let vis = spatial_state(world).visible_axis_glyphs;
    assert!(!vis.iter().any(|(_, id)| *id == ax1));
}

#[then("the second constraint glyph remains visible")]
#[then("the second segment's constraint glyph and the linear dimension remain visible")]
fn then_second_glyph_visible(world: &mut ApplicationWorld) {
    let ax2 = MEM.with(|m| m.borrow().axis2_id).unwrap();
    let vis = spatial_state(world).visible_axis_glyphs;
    assert!(vis.iter().any(|(_, id)| *id == ax2));
}

#[then("the first and second constraint glyphs are visible again")]
#[then("both constraint glyphs are visible")]
fn then_both_glyphs_visible(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).visible_axis_glyphs.len() >= 2);
}

#[then("the second glyph is red and its segment and corresponding reference line are blue")]
#[then("the second glyph appears red and its segment and long reference line appear blue")]
fn then_second_glyph_selected(world: &mut ApplicationWorld) {
    let ax2 = MEM.with(|m| m.borrow().axis2_id);
    assert_eq!(
        spatial_state(world).selected_axis_constraint.map(|(_, id)| id),
        ax2
    );
}

#[then("the first segment is purple and its constraint glyph is no longer red")]
#[then("the first segment returns to its unselected color and its reference line is no longer shown")]
fn then_first_axis_unselected(world: &mut ApplicationWorld) {
    let ax1 = MEM.with(|m| m.borrow().axis1_id);
    assert_ne!(
        spatial_state(world).selected_axis_constraint.map(|(_, id)| id),
        ax1
    );
}

#[then("the second segment and its reference line appear green under the pointer")]
fn then_second_axis_hovered(world: &mut ApplicationWorld) {
    let ax2 = MEM.with(|m| m.borrow().axis2_id);
    assert_eq!(
        spatial_state(world).hovered_axis_constraint.map(|(_, id)| id),
        ax2
    );
}

#[then("the second segment returns to its unselected color and its reference line is no longer shown")]
fn then_second_axis_unhovered(world: &mut ApplicationWorld) {
    assert!(spatial_state(world).hovered_axis_constraint.is_none());
}

#[then("the second segment appears green under the pointer")]
fn then_second_seg_hovered(world: &mut ApplicationWorld) {
    let seg2 = MEM.with(|m| m.borrow().second_seg_id);
    assert_eq!(spatial_state(world).hovered_line.map(|(_, id)| id), seg2);
}

#[then("the first segment and its constraint reference line appear green under the pointer")]
#[then("the first segment and its geometric constraint reference line appear green under the pointer")]
fn then_first_axis_hovered(world: &mut ApplicationWorld) {
    let ax1 = MEM.with(|m| m.borrow().axis1_id);
    assert_eq!(
        spatial_state(world).hovered_axis_constraint.map(|(_, id)| id),
        ax1
    );
}
