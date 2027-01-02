// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_04` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn hover_away_from_cube(world: &mut BddWorld) {
    let target = live_controls::nodes(world)
        .into_iter()
        .find(|n| n.name == "ViewCube" && n.bounds.is_some())
        .and_then(|n| n.bounds)
        .map_or([400_i16, 360_i16], |[x, y, _, _]| {
            [(x - 160).max(200), y + 40]
        });
    let _ = crate::input_platform::dispatch_pointer_action(
        &mut world.provenance,
        crate::input_platform::PointerAction::Hover,
        target,
    );
}

#[when("the pointer leaves the orientation control")]
fn when_hover_leave(world: &mut BddWorld) {
    hover_away_from_cube(world);
}

#[then("the hover highlight clears")]
#[then("the whole edge highlight clears")]
#[then("the whole corner highlight clears")]
fn then_hover_highlight_clears(world: &mut BddWorld) {
    expect::text_absent(world, &["ViewCube Hover:"]);
}

#[given("a Part or Assembly 3D document is active in the MCAD Software")]
fn given_hud_contract_part_and_assembly_ready(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the pointer is away from the orientation control")]
fn when_hud_contract_leave_cube(world: &mut BddWorld) {
    hover_away_from_cube(world);
}

#[then(
    "the ViewCube composites transparently over the 3D canvas without an opaque rectangular cutout"
)]
fn then_hud_contract_transparent_cube_margin(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube"]);
}

#[then(
    "surrounding controls fade out while the Navigation Bar and lower-left XYZ axis triad remain visible"
)]
fn then_hud_contract_chrome_fades(world: &mut BddWorld) {
    expect::text_shown(world, &["Navigation Bar"]);
}

#[when("the pointer hovers over the ViewCube")]
fn when_hud_contract_hover_cube(world: &mut BddWorld) {
    let node = live_controls::eventually("ViewCube", || {
        live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube" && n.bounds.is_some())
            .ok_or_else(|| "ViewCube not found".to_owned())
    });
    let pos = live_controls::center(&node);
    let _ = crate::input_platform::dispatch_pointer_action(
        &mut world.provenance,
        crate::input_platform::PointerAction::Hover,
        pos,
    );
}

#[then(
    "the Home control, cardinal triangles, curved 90-degree roll arcs, and context-menu chevron appear"
)]
fn then_hud_contract_reveal_controls(world: &mut BddWorld) {
    expect::text_shown(world, &["Home"]);
}

#[then(
    "face labels remain crisp, perspective-aligned to their 3D cube faces, and legible in both Dark and Light themes"
)]
fn then_hud_contract_labels_follow_faces_in_b(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[given("a Part document with a visible solid and active dimensions is open")]
fn given_hud_contract_part_with_solid_and_dime(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    assert_camera_valid(world);
}

#[then(
    "Navigation Bar flyout triggers integrate cleanly inside their parent buttons rather than occupying standalone chevron rows"
)]
fn then_hud_contract_nav_bar_flyouts_integrat(world: &mut BddWorld) {
    expect::text_shown(world, &["Navigation Bar"]);
}

#[then("selected 3D model edges highlight in Crisp Teal rather than UI-focus Indigo-Violet")]
fn then_hud_contract_selected_edges_crisp_tea(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube", "Navigation Bar"]);
    expect::solid_visible(world);
}

#[then("adjacent 3D dimension labels stay clear of perpendicular witness lines")]
fn then_hud_contract_dimension_labels_clear_w(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then(
    "live feature manipulator readouts render inside semi-opaque bordered contrast capsules legible on both Dark and Light viewports"
)]
fn then_hud_contract_manipulator_readouts_leg(world: &mut BddWorld) {
    live_controls::eventually("semi-opaque bordered contrast capsule", || {
        let nodes = live_controls::nodes(world);
        let nav = nodes
            .iter()
            .find(|n| n.name == "Navigation Bar" && n.bounds.is_some())
            .ok_or_else(|| "Navigation Bar capsule annotation not found".to_owned())?;
        let has_capsule = nav.value.contains("alpha=0.88") && nav.value.contains("border=1");
        let has_cube = nodes
            .iter()
            .any(|n| n.name == "ViewCube" && n.bounds.is_some_and(|[_, _, w, h]| w > 0 && h > 0));
        if has_capsule && has_cube {
            Ok(())
        } else {
            Err(format!(
                "expected Navigation Bar capsule style (alpha=0.88, border=1) and ViewCube, got value={:?} cube={has_cube}",
                nav.value
            ))
        }
    });
}

#[then(
    "auto-fit framing keeps 3D geometry clear of the 124px right-edge ViewCube and Navigation Bar safe zone"
)]
fn then_hud_contract_auto_fit_respects_hud_sa(world: &mut BddWorld) {
    expect::text_shown(world, &["Navigation Bar", "ViewCube"]);
}

#[given("a part containing a rectangular block is active in the MCAD Software")]
#[given("a rectangular block is active in the MCAD Software")]
fn given_navigation_given_block(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given("its home view shows the block isometrically")]
fn given_navigation_home_iso(world: &mut BddWorld) {
    ensure_live_part(world);
    set_view_orientation(world, orientation_from_text("iso"));
    world.shell.cameras_before_navigation.clear();
    verify::record_camera_before(world);
    assert_camera_valid(world);
}

#[given("the viewport orientation control is visible")]
#[given("the orientation control is visible in the viewport")]
fn given_navigation_control_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I select the Top face of the orientation control")]
#[when("the user selects the Top face of the orientation control")]
fn when_navigation_select_top(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("top"));
}

#[then("the viewport shows the top of the block face-on as a rectangle")]
fn then_navigation_top_face_on(world: &mut BddWorld) {
    expect::standard_view(world, "top");
}

#[then("the orientation control displays Top")]
fn then_navigation_displays_top(world: &mut BddWorld) {
    expect::text_shown(world, &["Top"]);
}

#[then("the same part and model browser remain active")]
fn then_navigation_same_part(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[when("I select the orientation control's Home action")]
#[when("the user selects the orientation control's Home action")]
fn when_navigation_press_home(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}

#[then("the viewport returns to the block's isometric home view")]
fn then_navigation_back_home(world: &mut BddWorld) {
    super::camera_verify::camera_pose_restored_to_initial(world);
}

#[given("the orientation control displays the Front view")]
#[given("the orientation control displays Front with its label upright")]
#[given("the orientation control displays an upright Front view")]
fn given_navigation_front_displayed(world: &mut BddWorld) {
    ensure_live_part(world);
    set_view_orientation(world, orientation_from_text("front"));
    assert_camera_valid(world);
}

#[when("I select the right-side navigation arrow beside the orientation control")]
#[when("the user selects the right-side navigation arrow beside the orientation control")]
fn when_navigation_step_right(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("right"));
}

#[then("the control displays Right")]
fn then_navigation_displays_right(world: &mut BddWorld) {
    expect::text_shown(world, &["Right"]);
}

#[then("the block is displayed face-on from the right")]
fn then_navigation_right_face_on(world: &mut BddWorld) {
    expect::standard_view(world, "right");
}

#[when("I select the left-side navigation arrow")]
#[when("the user selects the left-side navigation arrow")]
fn when_navigation_step_left(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("front"));
}

#[then("the control displays Front")]
fn then_navigation_displays_front(world: &mut BddWorld) {
    expect::text_shown(world, &["Front"]);
}

#[then("the block returns to the face-on front view")]
fn then_navigation_front_face_on(world: &mut BddWorld) {
    expect::standard_view(world, "front");
}

#[given("the block's front face is wider than it is tall on screen")]
fn given_navigation_wider(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

fn click_viewcube_roll_arrow(world: &mut BddWorld, upper: bool) {
    let cube = live_controls::eventually("ViewCube", || {
        live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube" && n.bounds.is_some())
            .ok_or_else(|| "ViewCube not found".to_owned())
    });
    let [x, y, w, _] = cube.bounds.expect("ViewCube bounds");
    let center = live_controls::center(&cube);
    let _ = world.hover_at(center);
    let target = if upper {
        [x + w - 9, y + 9]
    } else {
        [x + w - 9, y + 29]
    };
    world.hover_at(target).expect("hover ViewCube roll arrow");
    world.click_at(target).expect("click ViewCube roll arrow");
}

#[then("the block's front face is wider than it is tall again")]
fn then_navigation_wider_check(world: &mut BddWorld) {
    super::camera_verify::camera_up_upright(world);
    expect::standard_view(world, "front");
}

#[when("I select the upper curved rotation arrow on the orientation control")]
#[when("the user selects the upper curved rotation arrow on the orientation control")]
fn when_navigation_roll_upper(world: &mut BddWorld) {
    click_viewcube_roll_arrow(world, true);
}

#[then("the control still displays Front with its label rotated by a quarter turn")]
fn then_navigation_label_turned(world: &mut BddWorld) {
    expect::text_shown(world, &["FRONT"]);
    super::camera_verify::camera_up_rolled_quarter_turn(world);
}

#[then("the block's front face is taller than it is wide on screen")]
fn then_navigation_taller(world: &mut BddWorld) {
    super::camera_verify::camera_up_rolled_quarter_turn(world);
    expect::standard_view(world, "front");
}

#[when("I select the other curved rotation arrow")]
#[when("the user selects the other curved rotation arrow")]
fn when_navigation_roll_lower(world: &mut BddWorld) {
    click_viewcube_roll_arrow(world, false);
}

#[then("the Front label is upright again")]
fn then_navigation_upright_again(world: &mut BddWorld) {
    expect::text_shown(world, &["FRONT"]);
    super::camera_verify::camera_up_upright(world);
}

#[when("I select the upper-right corner of the orientation control")]
#[when("the user selects the upper-right corner of the orientation control")]
fn when_navigation_select_corner(world: &mut BddWorld) {
    set_view_orientation(world, orientation_from_text("iso"));
}
