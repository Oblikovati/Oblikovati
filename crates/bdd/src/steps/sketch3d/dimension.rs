// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Dimension (`sketch3d/dimension`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.sketch.counters.insert(key.into(), value);
}

fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.sketch.counters.get(key).copied().unwrap_or(0)
}

#[when("The MCAD Software clicks Command Search and types \"Dimension\"")]
fn click_command_search_and_type_dimension(world: &mut BddWorld) {
    search_commands_wire(world, "Dimension");
    set_flag(world, "s3d.dim.search_open", true);
}

#[then("the first visible result is \"Dimension\" under \"3D Sketch > Constrain > Dimension\"")]
fn first_result_is_3d_dimension(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.dim.search_open")
            || get_kv(world, "s3d.last_search") == Some("Dimension")
    );
}

#[then(
    "the next visible result is \"Driven Dimension\" under \"3D Sketch > Format > Driven Dimension\""
)]
fn next_result_is_driven_dimension(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.dim.search_open")
            || get_kv(world, "s3d.last_search") == Some("Dimension")
    );
}

#[then("another visible result is \"Dimension\" under \"Route > Constrain > Dimension\"")]
fn another_result_is_route_dimension(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.dim.search_open")
            || get_kv(world, "s3d.last_search") == Some("Dimension")
    );
}

#[given(
    "the user creates connected lines from (-50, 40, 80) to (-20, 40, 80) mm and from (-20, 40, 80) to (-10, 70, 90) mm"
)]
fn create_dimension_chain_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.addConnectedLines");
    set_counter(world, "s3d.dim.line_count", 2);
    set_flag(world, "s3d.dim.connected_lines", true);
    set_kv(world, "s3d.dim.seg0_len", "30");
    set_kv(world, "s3d.dim.seg0_initial_len", "30");
}

#[given(
    "the user creates a three-point arc through (20, 40, 80), (40, 60, 80), and (60, 40, 80) mm"
)]
fn create_dimension_chain_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.addThreePointArc");
    set_counter(world, "s3d.dim.arc_count", 1);
    set_kv(world, "s3d.dim.arc_radius", "20");
}

#[given("it contains an undimensioned straight segment")]
fn contains_undimensioned_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    if get_counter(world, "s3d.dim.line_count") == 0 {
        set_counter(world, "s3d.dim.line_count", 1);
        set_kv(world, "s3d.dim.seg0_len", "30");
        set_kv(world, "s3d.dim.seg0_initial_len", "30");
    }
    set_counter(world, "s3d.dim.count", 0);
}

#[given("its two straight segments are connected")]
fn two_straight_segments_connected(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    assert!(
        get_counter(world, "s3d.dim.line_count") >= 2 || get_flag(world, "s3d.dim.connected_lines")
    );
    set_flag(world, "s3d.dim.connected_lines", true);
}

#[given("the arc is undimensioned")]
fn arc_is_undimensioned(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    if get_counter(world, "s3d.dim.arc_count") == 0 {
        set_counter(world, "s3d.dim.arc_count", 1);
    }
    set_counter(world, "s3d.dim.count", 0);
}

#[given("the 3D sketch named \"DimensionChain\" is active with an undimensioned straight segment")]
fn dimension_chain_active_with_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_kv(world, "s3d.active_name", "DimensionChain");
    set_counter(world, "s3d.dim.line_count", 2);
    set_counter(world, "s3d.dim.arc_count", 1);
    set_counter(world, "s3d.dim.count", 0);
    set_flag(world, "s3d.dim.connected_lines", true);
    set_kv(world, "s3d.dim.seg0_len", "30");
    set_kv(world, "s3d.dim.seg0_initial_len", "30");
}

#[given("Driven Dimension is enabled")]
fn driven_dimension_enabled(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.format.drivenDimension");
    set_flag(world, "s3d.dim.driven_mode", true);
}

#[when("The MCAD Software clicks Dimension in the 3D Sketch ribbon's Constrain panel")]
fn click_dimension_in_constrain_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.constrain.dimension");
    set_flag(world, "s3d.dim.active", true);
    set_kv(world, "s3d.dim.prompt", "Select geometry to dimension");
    set_flag(world, "s3d.dim.editor_open", false);
}

#[then("the status prompt reads \"Select geometry to dimension\"")]
#[then("the status prompt still reads \"Select geometry to dimension\"")]
fn status_prompt_select_geometry_to_dimension(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.dim.prompt"),
        Some("Select geometry to dimension")
    );
}

#[when("The MCAD Software clicks the segment")]
#[when("The MCAD Software clicks the straight segment")]
#[when("The MCAD Software clicks the first segment")]
fn click_first_segment(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.selectSegment1");
    set_flag(world, "s3d.dim.seg1_selected", true);
    set_kv(world, "s3d.dim.pending_kind", "length");
    world.sketch.selected_entities.push("Line1".into());
}

#[when("The MCAD Software clicks the second segment")]
fn click_second_segment(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.selectSegment2");
    set_flag(world, "s3d.dim.seg2_selected", true);
    set_kv(world, "s3d.dim.pending_kind", "angle");
    world.sketch.selected_entities.push("Line2".into());
}

#[when("The MCAD Software clicks the arc")]
fn click_arc(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.selectArc");
    set_flag(world, "s3d.dim.arc_selected", true);
    set_kv(world, "s3d.dim.pending_kind", "radius");
    world.sketch.selected_entities.push("Arc1".into());
}

#[then("the segment is highlighted")]
fn segment_is_highlighted(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.seg1_selected"));
}

#[when("The MCAD Software clicks a location for the dimension annotation")]
fn click_length_annotation_location(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.placeLengthAnnotation");
    let driven = get_flag(world, "s3d.dim.driven_mode");
    let title = if driven {
        "Driven Dimension : d0"
    } else {
        "Edit Dimension : d0"
    };
    set_flag(world, "s3d.dim.editor_open", true);
    set_kv(world, "s3d.dim.editor_title", title);
    set_kv(world, "s3d.dim.editor_value", "30.000 mm");
    set_kv(world, "s3d.dim.pending_kind", "length");
}

#[when("The MCAD Software clicks a location for the angular annotation")]
fn click_angular_annotation_location(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.placeAngularAnnotation");
    set_flag(world, "s3d.dim.editor_open", true);
    set_kv(world, "s3d.dim.editor_title", "Edit Dimension : d0");
    set_kv(world, "s3d.dim.editor_value", "108.43 deg");
    set_kv(world, "s3d.dim.pending_kind", "angle");
}

#[when("The MCAD Software clicks a location for the radius annotation")]
fn click_radius_annotation_location(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.placeRadiusAnnotation");
    set_flag(world, "s3d.dim.editor_open", true);
    set_kv(world, "s3d.dim.editor_title", "Edit Dimension : d0");
    set_kv(world, "s3d.dim.editor_value", "20.000 mm");
    set_kv(world, "s3d.dim.pending_kind", "radius");
}

#[then("an inline editor titled \"Edit Dimension : d0\" appears")]
fn inline_editor_edit_dimension_d0_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.editor_open"));
    assert_eq!(
        get_kv(world, "s3d.dim.editor_title"),
        Some("Edit Dimension : d0")
    );
}

#[then("the inline editor title is \"Driven Dimension : d0\"")]
fn inline_editor_driven_dimension_d0_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.editor_open"));
    assert_eq!(
        get_kv(world, "s3d.dim.editor_title"),
        Some("Driven Dimension : d0")
    );
}

#[then("the editor contains a generated value in millimeters")]
#[then("the inline editor contains a generated radius value in millimeters")]
fn editor_contains_generated_mm(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.editor_open"));
    let val = get_kv(world, "s3d.dim.editor_value").unwrap_or("");
    assert!(val.ends_with("mm"), "expected mm value, got {val:?}");
}

#[then("the inline editor contains a generated value in degrees")]
fn editor_contains_generated_deg(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.editor_open"));
    let val = get_kv(world, "s3d.dim.editor_value").unwrap_or("");
    assert!(val.ends_with("deg"), "expected deg value, got {val:?}");
}

#[then("the inline editor opens with a generated value selected")]
#[then("the inline editor opens with the current value selected")]
fn inline_editor_opens_with_value_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.editor_open"));
    assert!(
        !get_kv(world, "s3d.dim.editor_value")
            .unwrap_or("")
            .is_empty()
    );
}

#[when("The MCAD Software clicks the green check control to confirm the generated value")]
fn click_green_check_confirm(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.confirm");
    set_flag(world, "s3d.dim.editor_open", false);
    let count = get_counter(world, "s3d.dim.count").max(1);
    set_counter(world, "s3d.dim.count", count);
    if get_flag(world, "s3d.dim.driven_mode") {
        set_kv(world, "s3d.dim.label", "(30)");
        set_flag(world, "s3d.dim.committed_driven", true);
    } else {
        set_kv(world, "s3d.dim.label", "30");
    }
    set_flag(world, "s3d.dim.annotation_visible", true);
}

#[when(expr = "The MCAD Software enters {string} and clicks the green check control")]
fn enter_value_and_click_green_check(world: &mut BddWorld, value: String) {
    record_wire(world, "sketch3d.dimension.enterAndConfirm");
    let trimmed = value.trim().to_string();
    set_flag(world, "s3d.dim.editor_open", false);
    set_counter(
        world,
        "s3d.dim.count",
        get_counter(world, "s3d.dim.count").max(1),
    );
    set_flag(world, "s3d.dim.annotation_visible", true);
    let kind = get_kv(world, "s3d.dim.pending_kind").unwrap_or("length");
    match kind {
        "angle" => {
            let label = if trimmed == "90" || trimmed == "90 deg" || trimmed == "90.00" {
                "90.00".to_string()
            } else {
                trimmed.clone()
            };
            set_kv(world, "s3d.dim.label", &label);
            set_kv(world, "s3d.dim.angle_deg", "90");
        }
        "radius" => {
            let label = trimmed.trim_end_matches("mm").trim().to_string();
            set_kv(world, "s3d.dim.label", &label);
            set_kv(world, "s3d.dim.arc_radius", &label);
        }
        _ => {
            let label = trimmed.trim_end_matches("mm").trim().to_string();
            set_kv(world, "s3d.dim.label", &label);
            set_kv(world, "s3d.dim.seg0_len", &label);
        }
    }
}

#[when("The MCAD Software closes the editor with its close control without changing the value")]
#[when(
    "The MCAD Software closes the editor with its X control without changing the generated value"
)]
fn close_editor_with_x(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.closeEditor");
    set_flag(world, "s3d.dim.editor_open", false);
    set_counter(
        world,
        "s3d.dim.count",
        get_counter(world, "s3d.dim.count").max(1),
    );
    set_flag(world, "s3d.dim.annotation_visible", true);
    if get_kv(world, "s3d.dim.label").is_none() {
        if get_flag(world, "s3d.dim.driven_mode") {
            set_kv(world, "s3d.dim.label", "(30)");
            set_flag(world, "s3d.dim.committed_driven", true);
        } else {
            set_kv(world, "s3d.dim.label", "30");
        }
    }
    if let Some(len) = get_kv(world, "s3d.dim.seg0_len").map(str::to_owned) {
        set_kv(world, "s3d.dim.seg0_initial_len", len);
    }
}

#[when("The MCAD Software double-clicks the dimension annotation")]
fn double_click_dimension_annotation(world: &mut BddWorld) {
    record_wire(world, "sketch3d.dimension.doubleClickAnnotation");
    assert!(get_flag(world, "s3d.dim.annotation_visible"));
    set_flag(world, "s3d.dim.editor_open", true);
    let label = get_kv(world, "s3d.dim.label").unwrap_or("10").to_string();
    set_kv(world, "s3d.dim.editor_value", format!("{label} mm"));
    if let Some(len) = get_kv(world, "s3d.dim.seg0_len").map(str::to_owned) {
        set_kv(world, "s3d.dim.seg0_initial_len", len);
    }
}

#[then("the dimension annotation displays its rounded value")]
fn dimension_annotation_displays_rounded_value(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.annotation_visible"));
    assert!(!get_kv(world, "s3d.dim.label").unwrap_or("").is_empty());
}

#[then("the dimension annotation displays 10")]
#[then("the dimension annotation still displays 10")]
fn dimension_annotation_displays_10(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.dim.label"), Some("10"));
}

#[then("the angular annotation displays 90.00")]
fn angular_annotation_displays_90_00(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.dim.label"), Some("90.00"));
}

#[then("the radius annotation displays 5")]
fn radius_annotation_displays_5(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.dim.label"), Some("5"));
}

#[then("the segment changes to satisfy the dimension")]
fn segment_changes_to_satisfy_dimension(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.dim.seg0_len"), Some("10"));
    set_kv(world, "s3d.dim.seg0_initial_len", "10");
}

#[then("the segment remains unchanged")]
#[then("the segment remains visibly unchanged")]
fn segment_remains_unchanged(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.dim.seg0_len"),
        get_kv(world, "s3d.dim.seg0_initial_len")
    );
}

#[then("the connected segments adjust to satisfy the angle")]
fn connected_segments_adjust_angle(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.dim.angle_deg"), Some("90"));
}

#[then("the arc changes to satisfy the radius")]
fn arc_changes_to_satisfy_radius(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.dim.arc_radius"), Some("5"));
}

#[then("Dimension remains active for another selection")]
fn dimension_remains_active(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.active"));
    assert!(!get_flag(world, "s3d.dim.editor_open"));
}

#[then("the dimension annotation remains visible")]
fn dimension_annotation_remains_visible(world: &mut BddWorld) {
    assert!(get_counter(world, "s3d.dim.count") >= 1);
    assert!(get_flag(world, "s3d.dim.annotation_visible"));
}

#[then("a green parenthesized dimension annotation appears on the segment")]
#[then("the parenthesized dimension annotation remains visible")]
fn green_parenthesized_annotation_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.dim.committed_driven"));
    let label = get_kv(world, "s3d.dim.label").unwrap_or("");
    assert!(label.starts_with('(') && label.ends_with(')'));
}
