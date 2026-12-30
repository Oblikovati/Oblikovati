// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Show Constraints (`features/sketch3d/show-constraints`) (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::shared_live::{
        active_sketch3d_index, add_line_3d, assert_accessible_contains, assert_widget_visible,
        click_viewport_offset, create_and_edit_sketch3d, ensure_active_sketch3d, sketch3d_entities,
        status_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{
        GEO3_D_COINCIDENT, GEO3_D_PARALLEL, GEO3_D_PARALLEL_TO_X_AXIS, GEO3_D_PARALLEL_TO_XZ_PLANE,
        GEO3_D_PARALLEL_TO_Y_AXIS, GEO3_D_PARALLEL_TO_Z_AXIS, GEO3_D_PERPENDICULAR,
    },
    wire::{AddSketch3DConstraintArgs, Sketch3DArgs},
};

const ALL_FILTERS: &[&str] = &[
    "Perpendicular",
    "Tangent",
    "Coincident",
    "Collinear",
    "Parallel",
    "Smooth (G2)",
    "Equal",
    "Symmetric",
    "Fix",
    "Reference",
];

fn add_constraint_3d(world: &BddWorld, sid: i64, kind: &str, entities: Vec<u64>) {
    world
        .client()
        .expect("wire client")
        .sketch3_d()
        .add_constraint(&AddSketch3DConstraintArgs {
            sketch_index: sid,
            kind: kind.into(),
            entities: Some(entities),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("sketch3d.addConstraint({kind}): {e}"));
}

#[given(
    "the user creates and finishes 3D Sketch1 and 3D Sketch2, then creates and edits 3D Sketch3"
)]
fn create_and_edit_three_spatial_sketches(world: &mut BddWorld) {
    for name in ["3D Sketch1", "3D Sketch2"] {
        let sid = create_and_edit_sketch3d(world, name);
        world
            .client()
            .expect("wire client")
            .sketch3_d()
            .exit_edit(&Sketch3DArgs { sketch_index: sid })
            .expect("sketch3d.exitEdit");
    }
    create_and_edit_sketch3d(world, "3D Sketch3");
}

#[when("the user clicks Command Search and types \"Constraint Visibility\"")]
fn click_command_search_constraint_visibility(world: &mut BddWorld) {
    super::command_search::search(world, "Constraint Visibility");
}

#[then("one command result appears under \"3D Sketch > Constrain > Constraint Visibility\"")]
fn one_constraint_visibility_search_result(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::command_search::step_names_a_row(world, &step.value);
}

#[given("no sketch geometry is selected")]
fn no_sketch_geometry_selected(world: &mut BddWorld) {
    click_viewport_offset(world, -120, -120);
}

#[then("the status remains Ready")]
fn status_remains_ready(world: &mut BddWorld) {
    let text = status_text(world);
    assert!(
        text.contains("Ready"),
        "expected Ready status, got {text:?}"
    );
}

#[then("the visible sketch geometry does not change")]
fn visible_sketch_geometry_unchanged(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    assert_eq!(
        sketch3d_entities(world, sid).len(),
        world.sketch.entity_count
    );
}

#[when("the user hovers over Show Constraints in the 3D Sketch ribbon's Constrain panel")]
fn hover_show_constraints_button(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    world
        .hover_widget("Show Constraints")
        .expect("hover Show Constraints");
}

#[then("the tooltip says the command displays constraint information for selected sketch geometry")]
fn tooltip_displays_constraint_info(world: &mut BddWorld) {
    assert_accessible_contains(world, "constraint");
}

#[then("the tooltip says Constraint Visibility applies display filters")]
fn tooltip_mentions_constraint_visibility(world: &mut BddWorld) {
    assert_accessible_contains(world, "Constraint Visibility");
}

#[given(
    regex = r"^the user creates the specified (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments) and its single required relation in the active sketch$"
)]
fn create_specified_geometry_with_relation(world: &mut BddWorld, geometry: String) {
    let sid = ensure_active_sketch3d(world, None);
    let l1 = add_line_3d(world, sid, [0.0, 0.0, 0.0], [5.0, 0.0, 0.0], false);
    apply_specified_relation(world, sid, l1, &geometry);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
}

fn apply_specified_relation(world: &mut BddWorld, sid: i64, l1: u64, geometry: &str) {
    match geometry {
        "one of two parallel line segments" => {
            let l2 = add_line_3d(world, sid, [0.0, 2.0, 0.0], [5.0, 2.0, 0.0], false);
            add_constraint_3d(world, sid, &GEO3_D_PARALLEL.0, vec![l1, l2]);
        }
        "one of two perpendicular line segments" => {
            let l2 = add_line_3d(world, sid, [0.0, 0.0, 0.0], [0.0, 5.0, 0.0], false);
            add_constraint_3d(world, sid, &GEO3_D_PERPENDICULAR.0, vec![l1, l2]);
        }
        _ => add_single_line_axis_relation(world, sid, l1, geometry),
    }
}

fn add_single_line_axis_relation(world: &mut BddWorld, sid: i64, l1: u64, geometry: &str) {
    let kind = match geometry {
        "a line constrained parallel to Y" => &GEO3_D_PARALLEL_TO_Y_AXIS.0,
        "a line constrained parallel to Z" => &GEO3_D_PARALLEL_TO_Z_AXIS.0,
        "a line constrained parallel to XZ" => &GEO3_D_PARALLEL_TO_XZ_PLANE.0,
        _ => &GEO3_D_PARALLEL_TO_X_AXIS.0,
    };
    add_constraint_3d(world, sid, kind, vec![l1]);
}

#[given(
    regex = r"^the active 3D sketch contains (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments) with one visible constraint$"
)]
fn active_sketch_contains_geometry_with_constraint(world: &mut BddWorld, geom: String) {
    assert!(!geom.trim().is_empty(), "expected geometry kind");
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(!constraints.is_empty(), "expected constraint for {geom}");
}

#[when(
    regex = r"^the user clicks (?:a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments)$"
)]
fn click_specified_geometry(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, "line", 0);
}

#[when("the user clicks the constrained line endpoint")]
fn click_constrained_line_endpoint(world: &mut BddWorld) {
    super::constraint_ops::aim_and_click_nth_entity(world, "point", 0);
}

#[given(
    "the user creates and edits 3D Sketch1, creates a line and constrains one endpoint On Face to a visible solid face"
)]
fn create_sketch1_line_on_face(world: &mut BddWorld) {
    let sid = create_and_edit_sketch3d(world, "3D Sketch1");
    add_line_3d(world, sid, [0.0, 0.0, 0.0], [5.0, 0.0, 0.0], false);
    let ents = sketch3d_entities(world, sid);
    if let Some(pt) = ents.iter().find(|e| e.kind == "point") {
        super::shared_live::add_constraint_3d_live(world, sid, "ground", vec![pt.id]);
    }
    world.sketch.entity_count = ents.len();
}

#[then("the status reads \"1 constraints\"")]
fn status_reads_one_constraint(world: &mut BddWorld) {
    super::constraint_ops::assert_status_contains(world, "1 constraints");
}

#[then("a constraint glyph appears for the selected geometry")]
#[then("a constraint glyph appears for the endpoint")]
#[then("the constraint glyph remains visible")]
fn constraint_glyph_is_visible(world: &mut BddWorld) {
    super::marks::are_shown(world, true);
}

/// Show or hide the glyphs of all relations. The rows are in the menu of the empty view.
///
/// # Example
/// `show_constraints::set_all_marks(world, true)`
pub(super) fn set_all_marks(world: &mut BddWorld, shown: bool) {
    let row = if shown {
        "Show All Constraints"
    } else {
        "Hide All Constraints"
    };
    super::arc::live::right_click_viewport(world, -120, -120);
    super::arc::live::click_control(world, row);
}

#[given("the user creates two connected 3D lines and displays their Coincident glyphs")]
fn create_connected_lines_with_coincident_glyphs(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    let first = super::shared_live::add_entity_3d(
        world,
        sid,
        "line",
        Some(vec![Some(vec![0.0, 0.0, 0.0]), Some(vec![3.0, 0.0, 0.0])]),
        false,
    );
    let second = super::shared_live::add_entity_3d(
        world,
        sid,
        "line",
        Some(vec![Some(vec![3.0, 0.0, 0.0]), Some(vec![3.0, 3.0, 0.0])]),
        false,
    );
    let shared_a = first
        .point_i_ds
        .as_deref()
        .and_then(|ids| ids.last().copied())
        .expect("first line end point id");
    let shared_b = second
        .point_i_ds
        .as_deref()
        .and_then(|ids| ids.first().copied())
        .expect("second line start point id");
    add_constraint_3d(world, sid, &GEO3_D_COINCIDENT.0, vec![shared_a, shared_b]);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
    set_all_marks(world, true);
    super::marks::is_shown(world, "Coincident", true);
}

#[given("3D Sketch3 is active")]
#[given(
    "3D Sketch3 is active with coincident constraint glyphs visible along the connected line pair"
)]
fn sketch3_is_active(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let info = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .get(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.get");
    assert_eq!(info.name, "3D Sketch3");
    assert!(info.editing, "expected 3D Sketch3 editing");
}

#[given("the coincident constraint glyphs for the connected line pair are displayed")]
fn coincident_glyphs_are_displayed(world: &mut BddWorld) {
    super::marks::is_shown(world, "Coincident", true);
}

#[given("all available Constraint Visibility filters are selected")]
fn all_constraint_visibility_filters_selected(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    if world
        .query_widgets()
        .is_ok_and(|n| crate::a11y::find_widget_by_name(&n, "Select All").is_some())
    {
        world
            .click_widget("Select All")
            .unwrap_or_else(|e| panic!("click Constraint Visibility \"Select All\": {e}"));
    }
}

#[when("the user clicks the result under \"3D Sketch > Constrain > Constraint Visibility\"")]
fn click_constraint_visibility_search_result(world: &mut BddWorld) {
    world
        .click_widget_with_role("Constraint Visibility", "list item")
        .or_else(|_| world.click_widget("Constraint Visibility"))
        .expect("click Constraint Visibility result");
}

#[then("a modal dialog shows constraint-type filters in two columns")]
fn modal_dialog_shows_two_columns(world: &mut BddWorld) {
    expect::dialog_open(world, true);
    super::shared_live::assert_widget_visible(world, "Perpendicular");
    super::shared_live::assert_widget_visible(world, "Coincident");
}

#[then(
    "Perpendicular, Tangent, Coincident, Collinear, Parallel, Smooth (G2), Equal, Symmetric, Fix, and Reference are checked"
)]
#[then("every available filter is checked")]
fn filter_checkboxes_checked(world: &mut BddWorld) {
    for &name in ALL_FILTERS {
        super::shared_live::assert_widget_checked(world, name);
    }
}

#[then("all enabled constraint-type filters are unchecked")]
fn filter_checkboxes_unchecked(world: &mut BddWorld) {
    for &name in ALL_FILTERS {
        super::shared_live::assert_widget_unchecked(world, name);
    }
}

#[then("Concentric, Horizontal, Vertical, and Pattern appear disabled")]
#[then("Concentric, Horizontal, Vertical, and Pattern remain disabled")]
fn disabled_filters_are_visible_and_disabled(world: &mut BddWorld) {
    for name in ["Concentric", "Horizontal", "Vertical", "Pattern"] {
        super::shared_live::assert_widget_disabled(world, name);
    }
}

#[then("Select All, Clear All, OK, Cancel, and Apply controls are visible")]
fn dialog_controls_visible(world: &mut BddWorld) {
    for name in ["Select All", "Clear All", "OK", "Cancel", "Apply"] {
        assert_widget_visible(world, name);
    }
}

#[when("the user clicks Clear All")]
fn click_clear_all(world: &mut BddWorld) {
    world.click_widget("Clear All").expect("click Clear All");
}

#[when("the user clicks Select All")]
fn click_select_all(world: &mut BddWorld) {
    world.click_widget("Select All").expect("click Select All");
}

#[when(
    regex = r"^the user clicks (?:only )?the (Perpendicular|Tangent|Coincident|Collinear|Parallel|Smooth \(G2\)|Equal|Symmetric|Fix|Reference) checkbox$"
)]
fn click_filter_checkbox(world: &mut BddWorld, name: String) {
    world
        .click_widget(&name)
        .unwrap_or_else(|e| panic!("click filter checkbox {name:?}: {e}"));
}

#[then(
    regex = r"^(Perpendicular|Tangent|Coincident|Collinear|Parallel|Smooth \(G2\)|Equal|Symmetric|Fix|Reference) is the only checked available filter$"
)]
fn only_specified_filter_checked(world: &mut BddWorld, name: String) {
    super::shared_live::assert_widget_checked(world, &name);
    for &other in ALL_FILTERS {
        if other != name {
            super::shared_live::assert_widget_unchecked(world, other);
        }
    }
}

#[then("the displayed constraint glyphs disappear from the curve")]
#[then("the coincident glyphs disappear from the connected line pair")]
#[then("constraint glyphs reappear along the curve")]
#[then("the coincident glyphs reappear")]
#[then("the original glyph markers are visible again")]
#[then("the constraint glyphs are visible again")]
fn constraint_glyphs_visibility_updated(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::marks::are_shown(world, !step.value.contains("disappear"));
}

#[given(
    "the user creates two separate 3D lines, applies Perpendicular, and shows the resulting relation glyphs"
)]
fn create_perpendicular_lines_and_show_glyphs(world: &mut BddWorld) {
    let sid = ensure_active_sketch3d(world, None);
    let l1 = add_line_3d(world, sid, [0.0, 0.0, 0.0], [5.0, 0.0, 0.0], false);
    let l2 = add_line_3d(world, sid, [0.0, 0.0, 0.0], [0.0, 5.0, 0.0], false);
    add_constraint_3d(world, sid, &GEO3_D_PERPENDICULAR.0, vec![l1, l2]);
    world.sketch.entity_count = sketch3d_entities(world, sid).len();
    super::constraint_ops::tap_key_live(world, "F8");
    super::marks::is_shown(world, "Perpendicular", true);
}

#[then(
    regex = r"^the previously visible glyph markers (remain visible|disappear) on the captured curve$"
)]
fn perpendicular_glyphs_filter_outcome(world: &mut BddWorld, outcome: String) {
    super::marks::are_shown(world, outcome == "remain visible");
}
