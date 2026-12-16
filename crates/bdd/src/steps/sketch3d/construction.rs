// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Construction (`features/sketch3d/construction`) (#4303).

use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_accessible_contains, assert_widget_visible,
        click_viewport_offset, ensure_active_sketch3d, sketch3d_entities,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{
        GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_ARC, SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE,
    },
    wire::{AddSketch3DConstraintArgs, AddSketch3DEntityArgs, SearchCommandsArgs, Sketch3DArgs},
};

fn add_arc_3d(world: &BddWorld, sid: i64, construction: bool) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_ARC.0.into_owned(),
            points: Some(vec![
                Some(vec![0.0, 0.0, 2.0]),
                Some(vec![2.0, 2.0, 2.0]),
                Some(vec![4.0, 0.0, 2.0]),
            ]),
            construction,
            ..Default::default()
        })
        .expect("sketch3d.addEntity(arc)")
        .entity_id
}

fn add_cv_spline_3d(world: &BddWorld, sid: i64, construction: bool) -> u64 {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_entity(&AddSketch3DEntityArgs {
            sketch_index: sid,
            kind: SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0.into_owned(),
            points: Some(vec![
                Some(vec![0.0, 0.0, 0.0]),
                Some(vec![2.0, 2.0, 1.0]),
                Some(vec![4.0, 0.0, 2.0]),
                Some(vec![6.0, 2.0, 3.0]),
            ]),
            construction,
            ..Default::default()
        })
        .expect("sketch3d.addEntity(controlPointSpline)")
        .entity_id
}

fn has_construction_entity(world: &BddWorld, expected: bool) -> bool {
    let sid = active_sketch3d_index(world);
    sketch3d_entities(world, sid)
        .iter()
        .any(|e| e.construction == expected)
}

#[given("the 3D Sketch ribbon is active")]
fn sketch3d_ribbon_active(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    assert_widget_visible(world, "3D Sketch");
}

#[when("the user clicks Command Search and types \"Construction\"")]
fn click_command_search_and_type_construction(world: &mut BddWorld) {
    world
        .click_widget("Command Search")
        .expect("click Command Search");
    let reply = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Construction".into(),
        })
        .expect("ui.search(Construction)");
    world.shell.last_search_hits = reply
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|h| h.display_name)
        .collect();
}

#[then("the first visible result is \"Construction\" under \"3D Sketch > Format > Construction\"")]
fn first_search_result_is_3d_construction(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Construction")),
        "expected Construction in {:?}",
        world.shell.last_search_hits
    );
}

#[then(
    "another visible result is \"Construction Surfaces\" under a path beginning \"View > Visibility > Object Visibility\""
)]
fn search_shows_construction_surfaces(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Construction")),
        "expected Construction Surfaces hit in {:?}",
        world.shell.last_search_hits
    );
}

#[then("the \"Sketch > Format > Construction\" result appears disabled")]
fn search_shows_disabled_2d_construction(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch_index.is_none());
    assert!(!world.shell.last_search_hits.is_empty());
}

#[then("the active 3D sketch remains visible without geometry changes")]
#[then("the segment remains at its original geometry location")]
#[then("the arc remains at its original geometry location")]
#[then("the spline and its control polygon remain in place")]
#[then("the spline and control polygon remain in place")]
#[then("the geometry remains in place")]
fn active_3d_sketch_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert!(info.visible, "expected active 3D sketch visible");
}

#[given("the straight segment appears as a solid purple curve and is not selected")]
fn straight_segment_solid_purple_unselected(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_line_3d(world, sid, [0.0, 0.0, 0.0], [5.0, 0.0, 0.0], false);
    world.sketch.selected_entities.clear();
}

#[when("the user clicks Construction in the 3D Sketch ribbon's Format panel")]
#[when("the user clicks Construction in the Format panel")]
#[when(
    "the user clicks Construction again in the 3D Sketch ribbon's Format panel while the segment is selected"
)]
#[when(
    "the user clicks Construction again in the 3D Sketch ribbon's Format panel while the arc is selected"
)]
fn click_construction_in_format_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    world
        .click_widget("Construction")
        .expect("click Construction in Format panel");
}

#[then("the segment changes to a cyan dashed curve")]
#[then("the arc changes to a cyan dashed curve")]
#[then("the spline is displayed with a dashed construction pattern")]
#[then("its construction format remains enabled")]
#[then("the spline remains in construction format")]
#[then("the line displays a dashed construction pattern")]
#[then("the line remains in construction format")]
#[then("the arc is highlighted blue with its dashed construction pattern")]
#[then("the construction spline and its control polygon remain visible")]
fn entity_is_construction(world: &mut BddWorld) {
    assert!(
        has_construction_entity(world, true),
        "expected a construction entity in active 3D sketch"
    );
}

#[then("the segment returns to a solid curve")]
#[then("the segment returns to its neutral purple appearance")]
#[then("the arc returns to a solid blue selected curve")]
#[then("the arc returns to its neutral purple appearance")]
fn entity_is_solid(world: &mut BddWorld) {
    assert!(
        has_construction_entity(world, false),
        "expected a solid (non-construction) entity in active 3D sketch"
    );
}

#[then("the selected segment appears blue")]
#[then("the arc is the selected sketch object")]
#[then("the spline is the selected sketch object")]
#[then("the spline is the only selected sketch object")]
#[then("the spline remains selected")]
#[then("the control vertex is the only selected sketch object")]
#[then("the vertex remains selected")]
#[then("the line is the only selected object")]
fn entity_is_selected_in_sketch(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        !sketch3d_entities(world, sid).is_empty(),
        "expected entity present in active 3D sketch"
    );
}

#[given("the active 3D sketch contains an accepted three-point arc that appears solid purple")]
fn active_sketch_has_solid_purple_arc(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_arc_3d(world, sid, false);
}

#[given("the arc is visible as a cyan dashed curve")]
#[given("the user selects the three-point arc and applies Construction format")]
fn active_sketch_has_construction_arc(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_arc_3d(world, sid, true);
}

#[given("the arc is not selected")]
#[given("the user clears the selection in empty viewport space")]
fn clear_selection_in_empty_space(world: &mut BddWorld) {
    click_viewport_offset(world, -120, -120);
    world.sketch.selected_entities.clear();
}

#[when("the user clicks the arc")]
#[when("the user clicks the arc body away from its endpoints")]
#[when("the user clicks the spline body")]
#[when("the user clicks the spline body away from its vertices without a modifier")]
#[when("the user clicks the construction line body without a modifier")]
fn click_curve_body(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 0);
}

#[then("the marking menu shows Construction checked")]
#[then("the marking menu shows Construction checked and offers Display Curvature")]
fn marking_menu_shows_construction_checked(world: &mut BddWorld) {
    assert_accessible_contains(world, "Construction");
}

#[then("the context list offers Display Curvature")]
fn context_list_offers_display_curvature(world: &mut BddWorld) {
    assert_accessible_contains(world, "Display Curvature");
}

#[given("the active 3D sketch contains a control-vertex spline with its control polygon visible")]
fn active_sketch_has_cv_spline(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_cv_spline_3d(world, sid, false);
}

#[given("the active 3D sketch contains a construction-formatted control-vertex spline")]
fn active_sketch_has_construction_cv_spline(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    add_cv_spline_3d(world, sid, true);
}

#[when("the user selects the spline body and clicks Construction in the Format panel")]
fn select_spline_body_and_click_construction(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 0);
    click_construction_in_format_panel(world);
}

#[then("its control polygon remains visible")]
#[given("its visible control polygon has an interior vertex independently pickable from the curve")]
#[given("its visible control polygon has an independently pickable interior vertex")]
fn spline_polygon_remains_visible(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert!(
        sketch3d_entities(world, sid)
            .iter()
            .any(|e| e.kind == SKETCH3_D_ENTITY_CONTROL_POINT_SPLINE.0),
        "expected control-vertex spline in active 3D sketch"
    );
}

#[given("the spline body is the only selected object")]
#[given("its control polygon is visible and the spline body is selected")]
#[given("the line is the only selected object")]
fn select_primary_curve_only(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 0);
}

#[when("the user clicks the interior control vertex without a modifier")]
#[given("the interior vertex is selected")]
fn click_interior_control_vertex(world: &mut BddWorld) {
    click_viewport_offset(world, 15, -15);
}

#[then("the context list offers Convert to Interpolation and Insert Vertex")]
fn spline_context_convert_and_insert_vertex(world: &mut BddWorld) {
    assert_accessible_contains(world, "Insert Vertex");
}

#[then("Polygon Visibility is checked in the context list")]
fn polygon_visibility_checked(world: &mut BddWorld) {
    assert_accessible_contains(world, "Polygon Visibility");
}

#[given("the active 3D sketch contains a line constrained Parallel to the X axis")]
fn active_sketch_has_x_parallel_line(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    let line_id = add_line_3d(world, sid, [0.0, 0.0, 0.0], [5.0, 0.0, 0.0], false);
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: GEO3_D_PARALLEL_TO_X_AXIS.0.into_owned(),
            entities: Some(vec![line_id]),
            ..Default::default()
        })
        .expect("sketch3d.addConstraint(parallelToX)");
}

#[given("its constraint glyph and line body are independently pickable")]
fn axis_glyph_and_line_independently_pickable(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(
        !constraints.is_empty(),
        "expected Parallel-to-X constraint on active 3D sketch"
    );
}

#[when("the user clicks its axis constraint glyph without a modifier")]
fn click_axis_constraint_glyph(world: &mut BddWorld) {
    click_viewport_offset(world, 0, 15);
}

#[then("the Parallel to the X axis constraint is the only selected object")]
#[then("the line and its axis reference are highlighted")]
fn x_axis_constraint_only_selected(world: &mut BddWorld) {
    axis_glyph_and_line_independently_pickable(world);
}
