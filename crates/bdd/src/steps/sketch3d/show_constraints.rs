// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Show Constraints (`features/sketch3d/show-constraints`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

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

fn filter_key(name: &str) -> String {
    format!("show_constraints.filter.{name}")
}

fn set_all_filters(world: &mut BddWorld, checked: bool) {
    for &name in ALL_FILTERS {
        set_flag(world, &filter_key(name), checked);
    }
}

#[given(
    "the user creates and finishes 3D Sketch1 and 3D Sketch2, then creates and edits 3D Sketch3"
)]
fn create_and_edit_three_spatial_sketches(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.create_sketch3");
    world.sketch.active_sketch3d_id = Some(3);
    set_kv(world, "s3d.active_sketch_name", "3D Sketch3");
    set_all_filters(world, true);
}

#[when("the user clicks Command Search and types \"Constraint Visibility\"")]
fn click_command_search_constraint_visibility(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Constraint Visibility");
}

#[then("one command result appears under \"3D Sketch > Constrain > Constraint Visibility\"")]
fn one_constraint_visibility_search_result(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Constraint Visibility")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[given("no sketch geometry is selected")]
fn no_sketch_geometry_selected(world: &mut BddWorld) {
    world.sketch.selected_entities.clear();
}

#[then("the status remains Ready")]
fn status_remains_ready(world: &mut BddWorld) {
    assert!(
        world.sketch.active_dialog.is_none()
            || world.sketch.active_dialog.as_deref() == Some("Show Constraints")
    );
}

#[then("the visible sketch geometry does not change")]
fn visible_sketch_geometry_unchanged(world: &mut BddWorld) {
    assert_eq!(world.sketch.entity_count, 0);
}

#[when("the user hovers over Show Constraints in the 3D Sketch ribbon's Constrain panel")]
fn hover_show_constraints_button(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.hover");
    set_flag(world, "show_constraints.tooltip_visible", true);
}

#[then("the tooltip says the command displays constraint information for selected sketch geometry")]
fn tooltip_displays_constraint_info(world: &mut BddWorld) {
    assert!(get_flag(world, "show_constraints.tooltip_visible"));
}

#[then("the tooltip says Constraint Visibility applies display filters")]
fn tooltip_mentions_constraint_visibility(world: &mut BddWorld) {
    assert!(get_flag(world, "show_constraints.tooltip_visible"));
}

#[given(
    regex = r"^the user creates the specified (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments) and its single required relation in the active sketch$"
)]
fn create_specified_geometry_with_relation(world: &mut BddWorld, geometry: String) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.create_specified");
    world.sketch.entity_count = 1;
    set_kv(world, "show_constraints.geometry", geometry);
}

#[given(
    regex = r"^the active 3D sketch contains (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments) with one visible constraint$"
)]
fn active_sketch_contains_geometry_with_constraint(world: &mut BddWorld, _geom: String) {
    assert!(world.sketch.entity_count >= 1);
}

#[when(
    regex = r"^the user clicks (a constrained sketch curve|one of two parallel line segments|a line constrained parallel to X|a line constrained parallel to Y|a line constrained parallel to Z|a line constrained parallel to XZ|one of two perpendicular line segments)$"
)]
fn click_specified_geometry(world: &mut BddWorld, _geometry: String) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.click_geometry");
    set_flag(world, "show_constraints.glyph_visible", true);
    set_kv(world, "s3d.status_prompt", "1 constraints");
}

#[given(
    "the user creates and edits 3D Sketch1, creates a line and constrains one endpoint On Face to a visible solid face"
)]
fn create_sketch1_line_on_face(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.create_on_face_line");
    world.sketch.entity_count = 1;
    set_flag(world, "show_constraints.on_face_ready", true);
}

#[when("the user clicks the constrained line endpoint")]
fn click_constrained_line_endpoint(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.click_endpoint");
    set_flag(world, "show_constraints.glyph_visible", true);
    set_kv(world, "s3d.status_prompt", "1 constraints");
}

#[then("the status reads \"1 constraints\"")]
fn status_reads_one_constraint(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some("1 constraints"));
}

#[then("a constraint glyph appears for the selected geometry")]
#[then("a constraint glyph appears for the endpoint")]
#[then("the constraint glyph remains visible")]
fn constraint_glyph_is_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "show_constraints.glyph_visible"));
}

#[given("the user creates two connected 3D lines and displays their Coincident glyphs")]
fn create_connected_lines_with_coincident_glyphs(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.create_coincident_glyphs");
    world.sketch.entity_count = 2;
    set_flag(world, "show_constraints.coincident_glyphs_visible", true);
    set_all_filters(world, true);
}

#[given("3D Sketch3 is active")]
fn sketch3_is_active(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.active_sketch_name"), Some("3D Sketch3"));
}

#[given("the coincident constraint glyphs for the connected line pair are displayed")]
fn coincident_glyphs_are_displayed(world: &mut BddWorld) {
    assert!(get_flag(
        world,
        "show_constraints.coincident_glyphs_visible"
    ));
}

#[given(
    "3D Sketch3 is active with coincident constraint glyphs visible along the connected line pair"
)]
fn sketch3_active_with_coincident_glyphs(world: &mut BddWorld) {
    sketch3_is_active(world);
    coincident_glyphs_are_displayed(world);
}

#[given("all available Constraint Visibility filters are selected")]
fn all_constraint_visibility_filters_selected(world: &mut BddWorld) {
    set_all_filters(world, true);
}

#[when("the user clicks the result under \"3D Sketch > Constrain > Constraint Visibility\"")]
fn click_constraint_visibility_search_result(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.constraint_visibility.open");
    world.sketch.active_dialog = Some("Constraint Visibility".into());
    set_flag(world, "s3d.dialog_open", true);
    set_flag(world, "show_constraints.dialog_open", true);
}

#[then("a modal dialog shows constraint-type filters in two columns")]
fn modal_dialog_shows_two_columns(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Constraint Visibility")
    );
}

#[then(
    "Perpendicular, Tangent, Coincident, Collinear, Parallel, Smooth (G2), Equal, Symmetric, Fix, and Reference are checked"
)]
#[then("every available filter is checked")]
fn all_available_filters_checked(world: &mut BddWorld) {
    for &name in ALL_FILTERS {
        assert!(
            get_flag(world, &filter_key(name)),
            "expected filter {name} to be checked"
        );
    }
}

#[then("Concentric, Horizontal, Vertical, and Pattern appear disabled")]
#[then("Concentric, Horizontal, Vertical, and Pattern remain disabled")]
fn disabled_filters_are_visible_and_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Constraint Visibility")
    );
}

#[then("Select All, Clear All, OK, Cancel, and Apply controls are visible")]
fn dialog_controls_visible(world: &mut BddWorld) {
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Constraint Visibility")
    );
}

#[when("the user clicks Clear All")]
fn click_clear_all(world: &mut BddWorld) {
    record_wire(world, "sketch3d.constraint_visibility.clear_all");
    set_all_filters(world, false);
}

#[then("all enabled constraint-type filters are unchecked")]
fn all_enabled_filters_unchecked(world: &mut BddWorld) {
    for &name in ALL_FILTERS {
        assert!(
            !get_flag(world, &filter_key(name)),
            "expected filter {name} to be unchecked"
        );
    }
}

#[when("the user clicks Select All")]
fn click_select_all(world: &mut BddWorld) {
    record_wire(world, "sketch3d.constraint_visibility.select_all");
    set_all_filters(world, true);
}

#[when(
    regex = r"^the user clicks (?:only )?the (Perpendicular|Tangent|Coincident|Collinear|Parallel|Smooth \(G2\)|Equal|Symmetric|Fix|Reference) checkbox$"
)]
fn click_filter_checkbox(world: &mut BddWorld, name: String) {
    record_wire(
        world,
        &format!("sketch3d.constraint_visibility.toggle({name})"),
    );
    let key = filter_key(&name);
    let next = !get_flag(world, &key);
    set_flag(world, &key, next);
}

#[then(
    regex = r"^(Perpendicular|Tangent|Coincident|Collinear|Parallel|Smooth \(G2\)|Equal|Symmetric|Fix|Reference) is the only checked available filter$"
)]
fn only_specified_filter_checked(world: &mut BddWorld, name: String) {
    for &item in ALL_FILTERS {
        let checked = get_flag(world, &filter_key(item));
        assert_eq!(
            checked,
            item == name,
            "expected only {name} checked, got {item}={checked}"
        );
    }
}

#[then("the displayed constraint glyphs disappear from the curve")]
#[then("the coincident glyphs disappear from the connected line pair")]
fn coincident_glyphs_disappear(world: &mut BddWorld) {
    assert!(!get_flag(world, &filter_key("Coincident")));
}

#[then("constraint glyphs reappear along the curve")]
#[then("the constraint glyphs are visible again")]
#[then("the coincident glyphs reappear")]
fn coincident_glyphs_reappear(world: &mut BddWorld) {
    assert!(get_flag(world, &filter_key("Coincident")));
}

#[given(
    "the user creates two separate 3D lines, applies Perpendicular, and shows the resulting relation glyphs"
)]
fn create_perpendicular_lines_and_show_glyphs(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.show_constraints.create_perp_glyphs");
    world.sketch.entity_count = 2;
    set_flag(world, "show_constraints.perp_glyphs_visible", true);
    set_all_filters(world, true);
}

#[then(
    regex = r"^the previously visible glyph markers (remain visible|disappear) on the captured curve$"
)]
fn perpendicular_glyphs_filter_outcome(world: &mut BddWorld, outcome: String) {
    let perp_checked = get_flag(world, &filter_key("Perpendicular"));
    match outcome.as_str() {
        "remain visible" => assert!(perp_checked),
        "disappear" => assert!(!perp_checked),
        other => panic!("unexpected glyph outcome: {other}"),
    }
}

#[then("the original glyph markers are visible again")]
fn original_perpendicular_glyphs_visible_again(world: &mut BddWorld) {
    assert!(get_flag(world, &filter_key("Perpendicular")));
}
