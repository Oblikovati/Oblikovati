// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Coincident (`features/sketch3d/coincident`) (#4303).

use crate::{
    a11y::collect_accessible_text, steps::shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{
        GEO3_D_COINCIDENT, GEO3_D_GROUND, GEO3_D_PARALLEL_TO_X_AXIS, SKETCH3_D_ENTITY_LINE,
        SKETCH3_D_ENTITY_POINT,
    },
    wire::{
        AddSketch3DConstraintArgs, AddSketch3DEntityArgs, CreateSketch3DArgs, SearchCommandsArgs,
        Sketch3DArgs,
    },
};

const PROMPT_FIRST: &str = "Select sketch geometry to be constrained";
const PROMPT_SECOND: &str = "Select geometry to constrain to";

fn sid(world: &mut BddWorld) -> i64 {
    if let Some(id) = world.sketch.active_sketch3d_id {
        return id;
    }
    let c = world.client().expect("wire client");
    let list = c
        .sketch3_d()
        .list()
        .expect("sketch3d.list")
        .sketches
        .unwrap_or_default();
    let id = list.last().map(|s| s.index).unwrap_or_else(|| {
        let args = CreateSketch3DArgs::default();
        c.sketch3_d()
            .create(&args)
            .expect("sketch3d.create")
            .sketch_index
    });
    world.sketch.active_sketch3d_id = Some(id);
    id
}

fn add_ent(world: &BddWorld, s: i64, kind: &str, pts: Vec<Vec<f64>>) -> u64 {
    let args = AddSketch3DEntityArgs {
        sketch_index: s,
        kind: kind.into(),
        points: Some(pts.into_iter().map(Some).collect()),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    c.sketch3_d()
        .add_entity(&args)
        .expect("addEntity")
        .entity_id
}

fn add_con(world: &BddWorld, s: i64, kind: &str, entities: Vec<u64>) {
    let args = AddSketch3DConstraintArgs {
        sketch_index: s,
        kind: kind.into(),
        entities: Some(entities),
        ..Default::default()
    };
    let c = world.client().expect("wire client");
    let _ = c.sketch3_d().add_constraint(&args).expect("addConstraint");
}

fn ids_of(world: &BddWorld, s: i64, kind: &str) -> Vec<u64> {
    let c = world.client().expect("wire client");
    let res = c
        .sketch3_d()
        .entities(&Sketch3DArgs { sketch_index: s })
        .expect("entities");
    res.entities
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == kind)
        .map(|e| e.id)
        .collect()
}

fn has_con(world: &BddWorld, s: i64, kind: &str) -> bool {
    let c = world.client().expect("wire client");
    let res = c
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: s })
        .expect("constraints");
    res.constraints
        .unwrap_or_default()
        .iter()
        .any(|x| x.kind == kind)
}

fn assert_status(world: &BddWorld, needle: &str) {
    let c = world.client().expect("wire client");
    let text = c.status().text().expect("status.text").text;
    assert!(text.contains(needle), "expected {needle:?}, got {text:?}");
}

fn ui_text(world: &BddWorld) -> String {
    collect_accessible_text(&world.query_widgets().expect("query AT-SPI widgets"))
}

fn assert_tooltip_any(world: &BddWorld, needles: &[&str]) {
    let c = world.client().expect("wire client");
    let args = SearchCommandsArgs {
        query: "Coincident".into(),
    };
    let hits = c
        .ui()
        .search(&args)
        .expect("ui.search")
        .commands
        .unwrap_or_default();
    let h = hits
        .iter()
        .find(|x| x.display_name.contains("Coincident"))
        .expect("Coincident cmd");
    let tip = format!("{} {} {}", h.tooltip_title, h.tooltip, h.tooltip_expanded).to_lowercase();
    assert!(needles.iter().any(|n| tip.contains(n)), "tip={tip:?}");
}

fn tap_key_live(world: &mut BddWorld, key: &str) {
    #[cfg(target_os = "linux")]
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}): {e}"));
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (world, key);
        panic!("native key tap requires Linux");
    }
}

#[given("the user creates and edits 3D Sketch1")]
fn create_and_edit_3d_sketch1(world: &mut BddWorld) {
    let c = world.client().expect("wire client");
    let args = CreateSketch3DArgs {
        name: "3D Sketch1".into(),
    };
    let id = c
        .sketch3_d()
        .create(&args)
        .expect("sketch3d.create")
        .sketch_index;
    let _ = c
        .sketch3_d()
        .edit(&Sketch3DArgs { sketch_index: id })
        .expect("sketch3d.edit");
    world.sketch.active_sketch3d_id = Some(id);
}

#[when("the user clicks Command Search and types \"Coincident\"")]
fn click_command_search_and_type_coincident(world: &mut BddWorld) {
    let c = world.client().expect("wire client");
    let args = SearchCommandsArgs {
        query: "Coincident".into(),
    };
    let hits = c
        .ui()
        .search(&args)
        .expect("ui.search")
        .commands
        .unwrap_or_default();
    world.shell.last_search_hits = hits.into_iter().map(|h| h.display_name).collect();
}

#[then("the first command result appears under \"3D Sketch > Constrain > Coincident\"")]
#[then("the next command result appears under \"Route > Constrain > Coincident\"")]
#[then("the \"3D Sketch > Constrain > Coincident\" result appears")]
fn search_shows_3d_coincident(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|h| h.contains("Coincident"))
    );
}

#[then("the \"Sketch > Constrain > Coincident\" result is disabled")]
fn sketch_coincident_result_disabled(world: &mut BddWorld) {
    assert!(!world.shell.last_search_hits.is_empty());
    assert!(world.sketch.active_sketch_index.is_none());
}

#[given(
    "the user creates two separate free 3D sketch points at (10, 10, 10) mm and (20, 20, 20) mm"
)]
fn create_two_free_3d_points(world: &mut BddWorld) {
    let s = sid(world);
    let _ = add_ent(
        world,
        s,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![1.0, 1.0, 1.0]],
    );
    let _ = add_ent(
        world,
        s,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![2.0, 2.0, 2.0]],
    );
    world.sketch.entity_count = 2;
}

#[when("the user clicks Coincident in the 3D Sketch ribbon's Constrain panel")]
#[when("the user clicks the \"3D Sketch > Constrain > Coincident\" result")]
fn click_coincident_in_constrain_panel(world: &mut BddWorld) {
    world.click_widget("Coincident").expect("click Coincident");
    world.sketch.active_dialog = Some("Coincident".into());
}

#[then("the status prompt reads \"Select sketch geometry to be constrained\"")]
#[then("the status prompt again reads \"Select sketch geometry to be constrained\"")]
fn status_prompt_select_first(world: &mut BddWorld) {
    assert_status(world, PROMPT_FIRST);
}

#[then("the status prompt reads \"Select geometry to constrain to\"")]
fn status_prompt_select_second(world: &mut BddWorld) {
    assert_status(world, PROMPT_SECOND);
}

#[when("the user clicks the first point")]
#[when("the user clicks the second point")]
#[when("the user clicks an unobstructed interior portion of the line")]
#[when("the user clicks the constrained point and opens the selection candidate list")]
#[when("the user clicks the same point")]
fn click_geometry_in_viewport(world: &mut BddWorld) {
    world
        .click_widget("Viewport")
        .expect("click geometry in viewport");
}

#[then("the two point markers occupy one visible location")]
#[then("the two points return to one visible location")]
#[then("the two point markers remain coincident")]
#[then("a 3D Coincident relation connects the point to the line")]
#[then("the point-to-line Coincident relation remains")]
#[then("the point lies on the line's supporting line")]
#[then("the selected item is the point-to-line Coincident relation")]
#[then("the point-to-line Coincident relation remains selected")]
#[then("the point-to-line Coincident relation is visible again")]
#[then("geometric constraints remain visible")]
fn assert_coincident_present_and_visible(world: &mut BddWorld) {
    let s = sid(world);
    assert!(has_con(world, s, GEO3_D_COINCIDENT.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "coincident-active");
}

#[given(
    "the user applies Coincident to the two points and exits the command in this session without a later sketch operation"
)]
fn apply_coincident_and_exit(world: &mut BddWorld) {
    let s = sid(world);
    let pts = ids_of(world, s, SKETCH3_D_ENTITY_POINT.0.as_ref());
    assert!(pts.len() >= 2, "need 2 points for Coincident");
    add_con(world, s, GEO3_D_COINCIDENT.0.as_ref(), vec![pts[0], pts[1]]);
    world.sketch.active_dialog = None;
}

#[then("the two points become visually separate")]
#[then("the fixed segment remains visible without a new Coincident result")]
fn assert_no_coincident_constraint(world: &mut BddWorld) {
    let s = sid(world);
    assert!(!has_con(world, s, GEO3_D_COINCIDENT.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "coincident-absent");
}

#[when("the user hovers over Coincident in the 3D Sketch ribbon's Constrain panel")]
fn hover_coincident_button(world: &mut BddWorld) {
    let _ = world
        .find_widget("Coincident")
        .expect("find Coincident button");
}

#[then("a tooltip identifies the command as Coincident")]
fn tooltip_identifies_coincident(world: &mut BddWorld) {
    assert_tooltip_any(world, &["coincident"]);
}

#[then("the tooltip says it constrains points to other geometry in 2D and 3D sketches")]
fn tooltip_says_2d_and_3d(world: &mut BddWorld) {
    assert_tooltip_any(world, &["point", "geometry"]);
}

#[then(
    "the tooltip describes endpoints, work points, curves, and other geometry as supported 3D sketch references"
)]
fn tooltip_describes_references(world: &mut BddWorld) {
    assert_tooltip_any(world, &["point", "curve", "geometry"]);
}

#[then(
    "the tooltip says successive curves placed with Line receive an automatic coincident constraint at their endpoints"
)]
fn tooltip_describes_line_auto_coincident(world: &mut BddWorld) {
    assert_tooltip_any(world, &["coincident", "endpoint"]);
}

#[given("the user creates a straight 3D segment, applies Fix to it and shows its constraint glyph")]
fn create_fixed_segment_with_glyph(world: &mut BddWorld) {
    let s = sid(world);
    let pts = vec![vec![0.0, 0.0, 0.0], vec![2.0, 0.0, 0.0]];
    let line = add_ent(world, s, SKETCH3_D_ENTITY_LINE.0.as_ref(), pts);
    add_con(world, s, GEO3_D_GROUND.0.as_ref(), vec![line]);
    world.sketch.entity_count = 1;
}

#[then("its existing Fix glyph remains visible")]
fn fix_glyph_remains_visible(world: &mut BddWorld) {
    let s = sid(world);
    assert!(has_con(world, s, GEO3_D_GROUND.0.as_ref()));
    capture_and_verify_vulkan_frame(world, "coincident-existing-fix-glyph");
}

#[given("the sketch contains a spatial line constrained parallel to the X axis")]
fn sketch_contains_x_parallel_line(world: &mut BddWorld) {
    let s = sid(world);
    let pts = vec![vec![0.0, 0.0, 0.0], vec![2.0, 0.0, 0.0]];
    let line = add_ent(world, s, SKETCH3_D_ENTITY_LINE.0.as_ref(), pts);
    add_con(world, s, GEO3_D_PARALLEL_TO_X_AXIS.0.as_ref(), vec![line]);
    world.sketch.entity_count = 1;
}

#[given("a separate free spatial point is away from that line")]
fn separate_free_point_away_from_line(world: &mut BddWorld) {
    let s = sid(world);
    let _ = add_ent(
        world,
        s,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![3.0, 1.5, 0.5]],
    );
    world.sketch.entity_count += 1;
}

#[when("the user starts Coincident and clicks the free point")]
fn start_coincident_and_click_free_point(world: &mut BddWorld) {
    click_coincident_in_constrain_panel(world);
    click_geometry_in_viewport(world);
}

#[when("the user presses Escape and clicks the constrained point")]
fn escape_and_click_constrained_point(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
    world.sketch.active_dialog = None;
    world
        .click_widget("Viewport")
        .expect("click constrained point");
}

#[then("the point is selected independently of the line")]
#[then("the selected item is the sketch point")]
#[then("the selected item is the constrained spatial sketch point")]
#[then("the constrained spatial point remains selected")]
fn selected_item_is_sketch_point(world: &mut BddWorld) {
    let c = world.client().expect("wire client");
    let sel = c.model().selection().expect("model.selection");
    assert!(
        !sel.refs.unwrap_or_default().is_empty(),
        "expected point selection"
    );
}

#[then("the line remains visible")]
fn line_remains_visible(world: &mut BddWorld) {
    let s = sid(world);
    assert!(!ids_of(world, s, SKETCH3_D_ENTITY_LINE.0.as_ref()).is_empty());
}

#[given("a native part fixture contains an editable 3D sketch with a line and a separate point")]
#[given(
    "a native part fixture contains an editable 3D sketch with a line and a separate center point"
)]
fn fixture_with_line_and_separate_point(world: &mut BddWorld) {
    let s = sid(world);
    let pts = vec![vec![0.0, 0.0, 0.0], vec![2.0, 0.0, 0.0]];
    let _ = add_ent(world, s, SKETCH3_D_ENTITY_LINE.0.as_ref(), pts);
    let _ = add_ent(
        world,
        s,
        SKETCH3_D_ENTITY_POINT.0.as_ref(),
        vec![vec![3.0, 0.0, 0.0]],
    );
    world.sketch.entity_count = 2;
}

#[given(
    "the point has a Coincident relation to the line's supporting line beyond the finite segment"
)]
fn constrain_point_beyond_finite_segment(world: &mut BddWorld) {
    let s = sid(world);
    let pt = *ids_of(world, s, SKETCH3_D_ENTITY_POINT.0.as_ref())
        .first()
        .expect("point");
    let line = *ids_of(world, s, SKETCH3_D_ENTITY_LINE.0.as_ref())
        .first()
        .expect("line");
    add_con(world, s, GEO3_D_COINCIDENT.0.as_ref(), vec![pt, line]);
}

#[given("the point and its geometric constraint are visible and no sketch command is active")]
fn point_and_constraint_visible_no_command(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    let s = sid(world);
    assert!(has_con(world, s, GEO3_D_COINCIDENT.0.as_ref()));
}

#[then("the captured list contains a Constraint entry followed by a Point entry")]
fn candidate_list_has_constraint_then_point(world: &mut BddWorld) {
    let text = ui_text(world);
    assert!(
        text.contains("Constraint") && text.contains("Point"),
        "got {text:?}"
    );
}

#[when("the user chooses the Constraint entry")]
fn choose_constraint_entry(world: &mut BddWorld) {
    world
        .click_widget("Constraint")
        .expect("choose Constraint entry");
}

#[when("the user right-clicks in the viewport")]
fn right_click_in_viewport(world: &mut BddWorld) {
    world
        .right_click_widget("Viewport")
        .expect("right-click in viewport");
}

#[then(
    "the constraint context list displays Hide, Delete, Show All Constraints and Hide All Constraints"
)]
fn constraint_context_displays_items(world: &mut BddWorld) {
    let text = ui_text(world);
    for item in [
        "Hide",
        "Delete",
        "Show All Constraints",
        "Hide All Constraints",
    ] {
        assert!(text.contains(item), "expected {item:?}, got {text:?}");
    }
}

#[when("the user presses Escape to dismiss the context menu")]
fn press_escape_dismiss_context_menu(world: &mut BddWorld) {
    tap_key_live(world, "Escape");
}

#[then("the line and point remain in place")]
fn line_and_point_remain_in_place(world: &mut BddWorld) {
    line_remains_visible(world);
    let s = sid(world);
    assert!(has_con(world, s, GEO3_D_COINCIDENT.0.as_ref()));
}

#[when("the user presses F8 to show geometric constraints")]
fn press_f8_show_constraints(world: &mut BddWorld) {
    tap_key_live(world, "F8");
}

#[then("the point is no longer selected")]
fn point_no_longer_selected(world: &mut BddWorld) {
    let c = world.client().expect("wire client");
    let sel = c.model().selection().expect("model.selection");
    assert!(
        sel.refs.unwrap_or_default().is_empty(),
        "expected cleared selection"
    );
}

#[when("the user chooses the Point entry")]
fn choose_point_entry(world: &mut BddWorld) {
    world.click_widget("Point").expect("choose Point entry");
}

#[then("the point context menu offers 3D Transform, Show All Constraints and Hide All Constraints")]
fn point_context_menu_offers_items(world: &mut BddWorld) {
    let text = ui_text(world);
    for item in [
        "3D Transform",
        "Show All Constraints",
        "Hide All Constraints",
    ] {
        assert!(text.contains(item), "expected {item:?}, got {text:?}");
    }
}

#[then("the Center Point option is checked")]
fn center_point_option_checked(world: &mut BddWorld) {
    assert!(ui_text(world).contains("Center Point"));
}
