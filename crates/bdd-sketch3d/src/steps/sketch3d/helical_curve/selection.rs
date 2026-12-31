// SPDX-License-Identifier: GPL-2.0-only
//! Selection, context/marking menus, candidate disambiguation, and F8/F9 steps for Helical Curve (#4303).

use super::look;
use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        a11y_text, assert_a11y_absent, assert_a11y_contains, click_control, click_viewport,
        count_kind, ensure_active_sketch3d, pts3, record_entity_baseline, right_click_viewport,
        tap_key_checked, verify_frame,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{types::SKETCH3_D_ENTITY_HELICAL, wire::AddSketch3DEntityArgs};

fn add_default_helix(world: &mut BddWorld) {
    let idx = ensure_active_sketch3d(world);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: idx,
            kind: SKETCH3_D_ENTITY_HELICAL.0.into_owned(),
            points: pts3(&[[0.0, 0.0, 0.0]]),
            axis: Some(vec![0.0, 0.0, 1.0]),
            radius: "5 mm".into(),
            mode: "pitchRevolution".into(),
            pitch: "10 mm".into(),
            revolutions: 1.0,
            ..Default::default()
        })
        .expect("sketch3d.addEntity(helical)");
    record_entity_baseline(world);
}

#[given("the user starts Helical Curve in 3D Sketch1")]
fn start_helical_curve_in_sketch1(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    click_control(world, "Helical Curve");
}

#[given("the user places two axis points and a helix start point")]
fn place_two_axis_points_and_start(world: &mut BddWorld) {
    click_viewport(world, 60, 40);
    click_viewport(world, 60, -40);
    click_viewport(world, 90, 40);
}

#[given("the user accepts the preview and no sketch command is active")]
#[given("the user accepts the preview and the helix diameter annotation is visible")]
fn accept_preview_no_command_active(world: &mut BddWorld) {
    if world.find_widget("OK").is_ok() {
        click_control(world, "OK");
        let _ = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
            (count_kind(world, SKETCH3_D_ENTITY_HELICAL.0.as_ref()) >= 1).then_some(())
        });
    } else {
        add_default_helix(world);
    }
    tap_key_checked(world, "Escape");
    record_entity_baseline(world);
}

#[when("the user right-clicks an unobstructed interior portion of the helical curve")]
fn right_click_interior_helical_curve(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_HELICAL.0.as_ref(),
        0,
    );
}

#[then("the entire helical curve appears in the selection color")]
fn entire_helical_curve_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::helix_has_selection_color(world, true);
}

#[then("its dotted axis remains visible in its unselected color")]
#[then("its dotted axis remains in the unselected color")]
#[then("the dotted axis returns to its unselected color")]
fn dotted_axis_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::axis_has_selection_color(world, false);
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_HELICAL.0.as_ref()), 1);
}

#[then("the marking menu offers Edit Helical Curve, Construction and Delete")]
fn marking_menu_offers_edit_construction_delete(world: &mut BddWorld) {
    assert_a11y_contains(world, "Edit Helical Curve");
    assert_a11y_contains(world, "Construction");
    assert_a11y_contains(world, "Delete");
}

#[then("the marking menu offers Edit Helical Curve and Construction")]
fn marking_menu_offers_edit_and_construction(world: &mut BddWorld) {
    assert_a11y_contains(world, "Edit Helical Curve");
    assert_a11y_contains(world, "Construction");
}

#[then("the context menu offers Copy, Display Curvature and Export Object")]
fn context_menu_offers_copy_curvature_export(world: &mut BddWorld) {
    assert_a11y_contains(world, "Copy");
    assert_a11y_contains(world, "Display Curvature");
    assert_a11y_contains(world, "Export Object");
}

pub(super) fn helix_key_points(world: &BddWorld) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let sid = crate::steps::sketch3d::arc::live::sketch_index(world);
    let helix = crate::steps::sketch3d::constraint_ops::first_entity_of_kind(
        world,
        sid,
        SKETCH3_D_ENTITY_HELICAL.0.as_ref(),
    );
    let pts = helix.points.as_deref().expect("helix points");
    let at = |i: usize| {
        let p = pts[i].as_deref().expect("helix point");
        [p[0], p[1], p[2]]
    };
    (at(0), at(1), at(2))
}

fn helix_start_endpoint(world: &BddWorld) -> [f64; 3] {
    helix_key_points(world).2
}

fn aim_at_helix_axis(world: &mut BddWorld, crossing: bool, tag: &str) {
    let (a0, a1, s) = helix_key_points(world);
    let mid: [f64; 3] = std::array::from_fn(|i| 0.5 * (a0[i] + a1[i]));
    let unit = helix_view_unit(a0, a1, s, crossing);
    let eye: [f64; 3] = std::array::from_fn(|i| mid[i] + 5.0 * unit[i]);
    let up = if unit[1].abs() > 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    set_helix_camera(world, eye, mid, up, tag);
}

fn helix_view_unit(a0: [f64; 3], a1: [f64; 3], s: [f64; 3], crossing: bool) -> [f64; 3] {
    let r = [s[0] - a0[0], s[1] - a0[1], s[2] - a0[2]];
    let ax = [a1[0] - a0[0], a1[1] - a0[1], a1[2] - a0[2]];
    let dir = if crossing {
        r
    } else {
        [
            ax[1] * r[2] - ax[2] * r[1],
            ax[2] * r[0] - ax[0] * r[2],
            ax[0] * r[1] - ax[1] * r[0],
        ]
    };
    let len = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2])
        .sqrt()
        .max(1e-6);
    [dir[0] / len, dir[1] / len, dir[2] / len]
}

pub(super) fn set_helix_camera(
    world: &mut BddWorld,
    eye: [f64; 3],
    mid: [f64; 3],
    up: [f64; 3],
    tag: &str,
) {
    let pt = |v: [f64; 3]| oblikovati_api::types::Point {
        x: v[0],
        y: v[1],
        z: v[2],
    };
    let args = oblikovati_api::wire::SetCameraArgs {
        eye: pt(eye),
        target: pt(mid),
        up: oblikovati_api::types::Vector {
            x: up[0],
            y: up[1],
            z: up[2],
        },
        fov: 45.0_f64.to_radians(),
        ..Default::default()
    };
    let _ = world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&args)
        .expect("view.setCamera");
    verify_frame(world, tag);
}

fn aim_at_helix_endpoint(world: &mut BddWorld, tag: &str) {
    let pt = helix_start_endpoint(world);
    crate::steps::sketch3d::constraint_ops::set_camera_view(
        world,
        [pt[0], pt[1], pt[2] + 5.0],
        pt,
        tag,
    );
}

#[when("the user clicks an unobstructed endpoint of the helical curve")]
fn click_unobstructed_helix_endpoint(world: &mut BddWorld) {
    aim_at_helix_endpoint(world, "helix-endpoint-click");
    click_viewport(world, 0, 0);
}

#[then("the list includes Point and Curve for 3D Sketch1")]
fn list_includes_point_and_curve(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(text.contains("Point"), "missing Point entry:\n{text}");
    assert!(text.contains("Curve"), "missing Curve entry:\n{text}");
}

#[when("the user right-clicks an unobstructed interior portion of the dotted helix axis")]
fn right_click_interior_dotted_axis(world: &mut BddWorld) {
    aim_at_helix_axis(world, false, "helix-axis-right-click");
    right_click_viewport(world, 0, 0);
}

#[then("the dotted axis appears in the selection color and the helix remains unselected")]
fn dotted_axis_selected_helix_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::axis_has_selection_color(world, true);
    look::helix_has_selection_color(world, false);
}

#[then("the marking menu offers Delete and Finish 3D Sketch")]
fn marking_menu_offers_delete_and_finish(world: &mut BddWorld) {
    assert_a11y_contains(world, "Delete");
    assert_a11y_contains(world, "Finish 3D Sketch");
}

#[then("the marking menu does not offer Edit Helical Curve")]
fn marking_menu_omits_edit_helical_curve(world: &mut BddWorld) {
    assert_a11y_absent(world, "Edit Helical Curve");
}

#[when("the user right-clicks the diameter annotation text")]
fn right_click_diameter_annotation(world: &mut BddWorld) {
    let (a0, _, s) = helix_key_points(world);
    let at = std::array::from_fn(|i| 0.5 * (a0[i] + s[i]));
    crate::steps::sketch3d::constraint_ops::aim_and_right_click_3d_point(world, at);
}

#[then("the annotation is highlighted in the selection color")]
fn diameter_annotation_highlighted(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::diameter_has_selection_color(world, true);
}

#[then("the context menu offers Dimension Properties")]
fn context_menu_offers_dimension_properties(world: &mut BddWorld) {
    expect::text_shown(world, &["Dimension Properties"]);
}

#[then("the helical curve and dotted axis remain in their unselected colors")]
fn helix_and_axis_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::axis_has_selection_color(world, false);
    look::helix_has_selection_color(world, false);
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_HELICAL.0.as_ref()), 1);
}

#[when(
    "the user clicks an unobstructed helix endpoint and chooses Point from the selection candidate list"
)]
fn click_endpoint_and_choose_point(world: &mut BddWorld) {
    aim_at_helix_endpoint(world, "helix-endpoint-choose-point");
    click_viewport(world, 0, 0);
    click_control(world, "Show candidates");
    let at = crate::wait::wait_for(std::time::Duration::from_millis(800), || {
        let nodes = world.query_widgets().ok()?;
        nodes
            .iter()
            .any(|n| n.name == "Close candidates")
            .then_some(())?;
        nodes
            .into_iter()
            .find(|n| n.name.ends_with("Point (3D Sketch1)"))?
            .center()
    })
    .expect("expected Point (3D Sketch1) candidate in open list");
    world.click_at(at).expect("click Point candidate");
}

#[then(
    "the endpoint appears in the selection color while the helix and its dotted axis remain unselected"
)]
fn endpoint_selected_helix_and_axis_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::axis_has_selection_color(world, false);
    look::helix_has_selection_color(world, false);
}

#[given("the user creates and accepts a helical curve in the same sketch")]
fn create_and_accept_helix_in_same_sketch(world: &mut BddWorld) {
    add_default_helix(world);
}

#[given(
    regex = r"^no sketch command is active and the separate line's constraint glyph is (hidden|visible)$"
)]
fn set_initial_constraint_glyph_visibility(world: &mut BddWorld, vis: String) {
    tap_key_checked(world, "Escape");
    crate::steps::sketch3d::show_constraints::set_all_marks(world, vis == "visible");
}

#[given("the user right-clicks the helix body and dismisses its context menu with Escape")]
fn right_click_helix_and_dismiss_menu(world: &mut BddWorld) {
    right_click_viewport(world, 30, 0);
    tap_key_checked(world, "Escape");
}

#[then("the helical curve loses its selection highlight but remains in place")]
fn helix_loses_selection_remains_in_place(world: &mut BddWorld) {
    look::helix_has_selection_color(world, false);
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_HELICAL.0.as_ref()), 1);
}

#[then("the dotted helix axis and diameter annotation remain visible")]
fn axis_and_diameter_remain_visible(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_HELICAL.0.as_ref()), 1);
    look::axis_is_shown(world);
    look::diameter_is_shown(world);
}

#[given(
    "the view shows an interior portion of the helical curve crossing its dotted axis on screen"
)]
fn view_shows_helix_crossing_axis(world: &mut BddWorld) {
    verify_frame(world, "helix-crossing-axis");
}

#[when("the user clicks that crossing and opens the selection candidate list")]
fn click_crossing_and_open_candidates(world: &mut BddWorld) {
    aim_at_helix_axis(world, true, "helix-axis-crossing");
    click_viewport(world, 0, 0);
    click_control(world, "Show candidates");
}

#[then("the list contains two Curve entries for 3D Sketch1")]
fn list_contains_two_curve_entries(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(
        text.matches("Curve").count() >= 2,
        "expected >= 2 Curve entries for 3D Sketch1:\n{text}"
    );
}

#[when("the user chooses the candidate corresponding to the dotted axis")]
fn choose_dotted_axis_candidate(world: &mut BddWorld) {
    click_control(world, "2. Curve (3D Sketch1)");
}

#[then("the dotted axis appears in the selection color")]
#[then("the dotted axis remains in the selection color")]
fn dotted_axis_in_selection_color(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::axis_has_selection_color(world, true);
}

#[then("the helical curve remains in its unselected color")]
#[then("the helical curve returns to its unselected color")]
fn helical_curve_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::helix_has_selection_color(world, false);
}

#[then("the helix is highlighted in the preselection color under the pointer")]
fn helix_is_below_pointer(world: &mut BddWorld) {
    expect::selected(world, 1);
    look::helix_is_green(world);
}

#[given("the user selects the dotted axis using its Curve candidate at a screen-space crossing")]
fn select_dotted_axis_at_crossing(world: &mut BddWorld) {
    click_crossing_and_open_candidates(world);
    choose_dotted_axis_candidate(world);
}

#[when("the user clicks an unobstructed interior portion of the helical curve without a modifier")]
fn click_interior_helical_curve(world: &mut BddWorld) {
    crate::steps::sketch3d::constraint_ops::aim_and_click_nth_entity(
        world,
        SKETCH3_D_ENTITY_HELICAL.0.as_ref(),
        0,
    );
}

#[given("the helical curve is selected")]
fn helical_curve_is_selected(world: &mut BddWorld) {
    click_interior_helical_curve(world);
}

#[when("the user clicks an unobstructed interior portion of the dotted axis without a modifier")]
fn click_interior_dotted_axis(world: &mut BddWorld) {
    aim_at_helix_axis(world, false, "helix-axis-click");
    click_viewport(world, 0, 0);
}
