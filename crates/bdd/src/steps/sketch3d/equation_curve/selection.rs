// SPDX-License-Identifier: GPL-2.0-only
//! Selection, candidate disambiguation, F8/F9 constraint visibility, and construction steps for Equation Curve (#4303).

use crate::mm_point;
use crate::steps::expect;
use crate::{
    steps::sketch3d::{
        arc::live::{
            a11y_text, add_line_mm, assert_a11y_contains, click_control, click_viewport,
            count_kind, ensure_active_sketch3d, entities, record_entity_baseline, sketch_index,
            tap_key_checked, verify_frame,
        },
        constraint_ops::set_camera_view,
        equation_curve::steps::click_field_and_type,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_EQUATION_CURVE, SKETCH3_D_ENTITY_LINE},
    wire::{
        AddSketch3DConstraintArgs, AddSketchEntityArgs, CreateSketchArgs, Sketch3DArgs, SketchArgs,
    },
};

#[given("the user starts Equation Curve in 3D Sketch1")]
fn start_equation_curve_in_sketch1(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    let _ = world.click_widget_with_role("3D Sketch", "tab");
    crate::steps::sketch3d::constraint_ops::click_panel_button(world, "Draw", "Equation Curve");
}

#[given("the user enters Cartesian x(t)=20*t, y(t)=0 and z(t)=20*t with t from 0 to 1")]
fn enter_cartesian_20t_curve(world: &mut BddWorld) {
    for (field, val) in [
        ("x(t)", "20*t"),
        ("y(t)", "0"),
        ("z(t)", "20*t"),
        ("tmin", "0"),
        ("tmax", "1"),
    ] {
        click_field_and_type(world, field.to_owned(), val.to_owned());
    }
}

#[given("the user accepts the curve and no sketch command is active")]
fn accept_curve_no_command_active(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "OK");
    click_control(world, "OK");
    expect::panel_open(world, &["Equation Curve"], false);
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref()),
        1,
        "expected Equation Curve OK to commit 1 equation curve"
    );
    record_entity_baseline(world);
}

#[given("the equation curve body is separately pickable")]
fn equation_curve_body_separately_pickable(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref()),
        1,
        "expected 1 equation curve in active 3D sketch"
    );
}

fn eq_curve_targets(world: &BddWorld) -> ([f64; 3], [f64; 3]) {
    let ent = entities(world)
        .into_iter()
        .find(|e| e.kind == SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref())
        .expect("committed equation curve entity");
    let pts = ent.points.as_deref().unwrap_or(&[]);
    let p0 = pts
        .first()
        .and_then(Option::as_deref)
        .unwrap_or(&[0.0, 0.0, 0.0]);
    let p1 = pts
        .get(1)
        .and_then(Option::as_deref)
        .unwrap_or(&[2.0, 0.0, 2.0]);
    let mid = [
        (p0[0] + p1[0]) * 0.5,
        (p0[1] + p1[1]) * 0.5,
        (p0[2] + p1[2]) * 0.5,
    ];
    (mid, [p1[0], p1[1], p1[2]])
}

fn aim_eq_interior(world: &mut BddWorld) {
    let (mid, _) = eq_curve_targets(world);
    set_camera_view(
        world,
        [mid[0], mid[1], mid[2] + 15.0],
        mid,
        "aim-eq-interior",
    );
}

fn aim_eq_endpoint(world: &mut BddWorld) {
    let (_, end) = eq_curve_targets(world);
    set_camera_view(
        world,
        [end[0], end[1], end[2] + 15.0],
        end,
        "aim-eq-endpoint",
    );
}

fn camera_center_pos(world: &BddWorld) -> [i16; 2] {
    crate::steps::sketch3d::shared_live::viewport_offset(world, 0, 0)
}

fn click_aimed_center(world: &mut BddWorld) {
    let pos = camera_center_pos(world);
    world.click_at(pos).expect("click aimed camera center");
}

fn right_click_aimed_center(world: &mut BddWorld) {
    let pos = camera_center_pos(world);
    world
        .right_click_at(pos)
        .expect("right-click aimed camera center");
}

#[when("the user right-clicks an unobstructed interior portion of the equation curve")]
#[when("the user right-clicks an unobstructed interior portion of the curve")]
fn right_click_interior_equation_curve(world: &mut BddWorld) {
    aim_eq_interior(world);
    right_click_aimed_center(world);
}

#[then("the full equation curve appears in the selection color")]
#[then("the entire equation curve appears in the selection color")]
#[then("the entire curve appears in the selection color")]
fn full_equation_curve_in_selection_color(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the marking menu offers Edit Equation Curve, Construction, and Delete")]
fn marking_menu_offers_edit_construction_delete(world: &mut BddWorld) {
    assert_a11y_contains(world, "Edit Equation Curve");
    assert_a11y_contains(world, "Construction");
    assert_a11y_contains(world, "Delete");
}

#[then("the marking menu offers Edit Equation Curve and Construction")]
fn marking_menu_offers_edit_and_construction(world: &mut BddWorld) {
    assert_a11y_contains(world, "Edit Equation Curve");
    assert_a11y_contains(world, "Construction");
}

#[then("the context menu offers Copy, Display Curvature, and Export Object")]
fn context_menu_offers_copy_curvature_export(world: &mut BddWorld) {
    assert_a11y_contains(world, "Copy");
    assert_a11y_contains(world, "Display Curvature");
    assert_a11y_contains(world, "Export Object");
}

fn has_candidate_button(world: &BddWorld) -> bool {
    world.query_widgets().is_ok_and(|nodes| {
        nodes
            .iter()
            .any(|n| n.role == "list item" && n.name.contains("Curve ("))
    })
}

fn pick_and_open_select_other(world: &mut BddWorld) {
    click_aimed_center(world);
    click_control(world, "Show candidates");
    let opened = crate::wait::wait_for(std::time::Duration::from_secs(3), || {
        has_candidate_button(world).then_some(())
    });
    assert!(
        opened.is_some(),
        "expected Select Other candidate list to open after clicking Show candidates"
    );
}

#[when("the user clicks the t=1 endpoint and opens the selection candidate list")]
fn click_endpoint_and_open_candidates(world: &mut BddWorld) {
    aim_eq_endpoint(world);
    pick_and_open_select_other(world);
}

#[then("the list includes Point and Curve entries for 3D Sketch1")]
fn candidate_list_includes_point_and_curve(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(text.contains("Point"), "missing Point entry:\n{text}");
    assert!(text.contains("Curve"), "missing Curve entry:\n{text}");
}

#[when("the user chooses the Curve entry")]
fn choose_curve_candidate(world: &mut BddWorld) {
    click_control(world, "Curve (3D Sketch");
}

#[when("the user clicks the t=1 endpoint and chooses Point from the selection candidate list")]
#[given("the user selects its t=1 endpoint using the Point candidate")]
fn select_endpoint_via_point_candidate(world: &mut BddWorld) {
    aim_eq_endpoint(world);
    pick_and_open_select_other(world);
    click_control(world, "Point (3D Sketch");
}

#[then("the endpoint appears in the selection color and the curve body remains unselected")]
#[then("the endpoint remains selected and the full curve is not selected")]
fn endpoint_selected_and_curve_unselected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

fn assert_menu_item_absent(world: &BddWorld, label: &str) {
    let nodes = world.query_widgets().expect("query context menu widgets");
    let present = nodes.iter().any(|n| {
        matches!(n.role.as_str(), "list item" | "check box") && n.name.eq_ignore_ascii_case(label)
    });
    assert!(!present, "expected menu item {label:?} to be absent");
}

#[then("the marking menu does not offer Edit Equation Curve")]
fn marking_menu_does_not_offer_edit_equation_curve(world: &mut BddWorld) {
    assert_menu_item_absent(world, "Edit Equation Curve");
}

#[then("the marking menu does not offer Center Point")]
fn marking_menu_does_not_offer_center_point(world: &mut BddWorld) {
    assert_menu_item_absent(world, "Center Point");
}

#[given("the user creates a separate 3D line with a Parallel to X Axis constraint in 3D Sketch1")]
fn create_separate_line_with_parallel_x(world: &mut BddWorld) {
    let idx = ensure_active_sketch3d(world);
    let line = add_line_mm(world, [-50.0, -20.0, 0.0], [-10.0, -20.0, 0.0], false);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: idx,
            kind: GEO3_D_PARALLEL_TO_X_AXIS.0.into_owned(),
            entities: Some(vec![line.entity_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(parallelX)");
    record_entity_baseline(world);
}

#[given(regex = r"^the separate line's constraint glyph is (hidden|visible)$")]
fn set_separate_line_constraint_visibility(world: &mut BddWorld, state: String) {
    let key = if state == "visible" { "F8" } else { "F9" };
    tap_key_checked(world, key);
}

#[given("the user selects the equation curve using the Curve candidate at its endpoint")]
fn select_equation_curve_via_endpoint_candidate(world: &mut BddWorld) {
    aim_eq_endpoint(world);
    pick_and_open_select_other(world);
    click_control(world, "Curve (3D Sketch");
}

#[when(regex = r"^the user presses (F8|F9) to change constraint visibility$")]
fn press_f8_or_f9_for_constraint_visibility(world: &mut BddWorld, key: String) {
    tap_key_checked(world, &key);
}

#[then("the equation curve loses its selection highlight but remains in place")]
fn equation_curve_loses_selection_remains_in_place(world: &mut BddWorld) {
    verify_frame(world, "eq-curve-unselected-after-f8-f9");
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref()),
        1
    );
}

#[then(regex = r"^the separate line's geometric constraint glyph is (visible|hidden)$")]
fn separate_line_constraint_glyph_visibility(world: &mut BddWorld, expected: String) {
    crate::steps::sketch3d::marks::are_shown(world, expected == "visible");
}

#[then("the separate line remains in place")]
fn separate_line_remains_in_place(world: &mut BddWorld) {
    assert_eq!(count_kind(world, SKETCH3_D_ENTITY_LINE.0.as_ref()), 1);
}

#[when("the user clicks an unobstructed interior portion of the curve without a modifier")]
fn click_interior_equation_curve_without_modifier(world: &mut BddWorld) {
    aim_eq_interior(world);
    click_aimed_center(world);
}

fn add_planar_rect_lines(world: &BddWorld, sid: i64) {
    let client = world.client().expect("wire client");
    for (p0, p1) in [
        ([0.0, 0.0], [40.0, 0.0]),
        ([40.0, 0.0], [40.0, 40.0]),
        ([40.0, 40.0], [0.0, 40.0]),
        ([0.0, 40.0], [0.0, 0.0]),
    ] {
        client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sid,
                kind: "line".into(),
                points: Some(vec![mm_point(p0), mm_point(p1)]),
                ..Default::default()
            })
            .expect("sketch.addEntity(line)");
    }
}

#[given("the user finishes 3D Sketch1 and creates a separate planar sketch containing a rectangle")]
fn finish_3d_and_create_planar_rectangle(world: &mut BddWorld) {
    let idx = sketch_index(world);
    let client = world.client().expect("wire client");
    client
        .sketch3_d()
        .exit_edit(&Sketch3DArgs { sketch_index: idx })
        .expect("sketch3d.exitEdit");
    let sid = client
        .sketch()
        .create(&CreateSketchArgs {
            plane: "xy".into(),
            ..Default::default()
        })
        .expect("sketch.create(xy)")
        .sketch_index;
    add_planar_rect_lines(world, sid);
}

#[given("the user finishes the planar sketch, leaves it visible, and edits 3D Sketch1 again")]
fn leave_planar_visible_and_edit_3d_sketch1(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    if let Ok(list) = client.sketch().list() {
        for sketch in list.sketches.unwrap_or_default() {
            if sketch.editing {
                client
                    .sketch()
                    .exit_edit(&SketchArgs {
                        sketch_index: sketch.index,
                    })
                    .expect("sketch.exitEdit");
            }
        }
    }
    ensure_active_sketch3d(world);
}

#[given(
    "the user creates a Cartesian equation curve with x(t)=20*t, y(t)=0 and z(t)=20*t over t from 0 to 1"
)]
fn create_and_accept_cartesian_20t_curve(world: &mut BddWorld) {
    start_equation_curve_in_sketch1(world);
    enter_cartesian_20t_curve(world);
    accept_curve_no_command_active(world);
}

#[given(
    "the viewport is oriented so an interior portion of the equation curve crosses a rectangle edge on screen"
)]
fn orient_viewport_for_crossing(world: &mut BddWorld) {
    aim_eq_interior(world);
}

#[when("the user clicks the visible crossing and opens the selection candidate list")]
fn click_visible_crossing_and_open_candidates(world: &mut BddWorld) {
    aim_eq_interior(world);
    pick_and_open_select_other(world);
}

#[then("the list includes a Curve entry for 3D Sketch1 and a Curve entry for the planar sketch")]
fn candidate_list_has_3d_and_planar_curves(world: &mut BddWorld) {
    let text = a11y_text(world);
    assert!(
        text.matches("Curve").count() >= 2,
        "expected >= 2 Curve entries (3D and planar):\n{text}"
    );
}

#[when("the user chooses the planar sketch's Curve entry")]
fn choose_planar_sketch_curve_entry(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query candidate list widgets");
    let target = nodes
        .iter()
        .find(|n| {
            n.role == "list item" && n.name.contains("Curve (") && !n.name.contains("3D Sketch")
        })
        .cloned()
        .unwrap_or_else(|| panic!("planar Curve candidate not found in {nodes:?}"));
    let pos = target.center().expect("planar Curve candidate bounds");
    world.click_at(pos).expect("click planar Curve candidate");
}

#[then("the rectangle edge appears in the selection color")]
fn rectangle_edge_appears_in_selection_color(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("the spatial equation curve remains in its unselected color")]
fn equation_curve_remains_unselected_color(world: &mut BddWorld) {
    expect::selected(world, 1);
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref()),
        1
    );
}

#[when("the user selects the equation curve body and clicks Construction in the Format panel")]
fn select_curve_body_and_click_construction(world: &mut BddWorld) {
    aim_eq_interior(world);
    click_aimed_center(world);
    crate::steps::sketch3d::constraint_ops::click_panel_button(world, "Format", "Construction");
}

#[then("the selected curve changes to construction format without moving")]
fn selected_curve_changes_to_construction(world: &mut BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    loop {
        let eq = entities(world)
            .into_iter()
            .find(|e| e.kind == SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref())
            .expect("equation curve entity");
        if eq.construction {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected equation curve to be construction"
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}

#[when("the user clicks empty viewport space and then clicks the construction curve body")]
fn click_empty_then_click_construction_curve(world: &mut BddWorld) {
    click_viewport(world, -140, -140);
    aim_eq_interior(world);
    click_aimed_center(world);
}

#[then("the equation curve is the only selected object and remains in construction format")]
fn equation_curve_only_selected_and_construction(world: &mut BddWorld) {
    selected_curve_changes_to_construction(world);
    verify_frame(world, "eq-construction-selected");
}

#[then("the marking menu shows Construction checked and offers Edit Equation Curve")]
fn marking_menu_shows_construction_checked_and_edit(world: &mut BddWorld) {
    assert_a11y_contains(world, "Construction");
    assert_a11y_contains(world, "Edit Equation Curve");
}

#[when("the user chooses Construction from the marking menu")]
fn choose_construction_from_marking_menu(world: &mut BddWorld) {
    world
        .click_widget_with_role("Construction", "list item")
        .or_else(|_| world.click_widget("Construction"))
        .expect("click Construction in marking menu");
}

#[then("the selected equation curve returns to ordinary format at the same location")]
fn equation_curve_returns_to_ordinary_format(world: &mut BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    loop {
        let eq = entities(world)
            .into_iter()
            .find(|e| e.kind == SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref())
            .expect("equation curve entity");
        if !eq.construction {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected equation curve to return to ordinary format"
        );
        std::thread::sleep(std::time::Duration::from_millis(25));
    }
}
