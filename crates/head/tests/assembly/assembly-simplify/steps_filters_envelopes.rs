// SPDX-License-Identifier: GPL-2.0-only
//! Remove Features filter steps and Replace with Envelopes steps for `assembly/assembly-simplify`.
use super::super::*;
use super::{
    click_combo_beside, click_popup_item, click_simplify_control, expand_section,
    find_run_in_simplify_scrolling, green_envelope_pixels, settle, simplify_panel_text,
    try_run_in_simplify,
};
use cucumber::{then, when};

fn combo_value_beside(world: &mut ApplicationWorld, label: &str) -> String {
    let row = find_run_in_simplify_scrolling(world, label);
    let y = row.center()[1];
    world
        .frame
        .runs
        .iter()
        .filter(|run| {
            run.minimum[0] > row.maximum[0]
                && (run.center()[1] - y).abs() <= 10.0
                && run.minimum[0] < row.minimum[0] + 280.0
        })
        .map(|run| run.text.as_str())
        .collect::<Vec<_>>()
        .join(" ")
}

fn select_filter_mode(world: &mut ApplicationWorld, filter: &str, mode: &str) {
    expand_section(world, "Remove Features");
    let has_open_popup = world.frame.runs.iter().any(|run| run.text == "None")
        && world.frame.runs.iter().any(|run| run.text == "All")
        && world.frame.runs.iter().any(|run| run.text == "Range");
    if !has_open_popup {
        click_combo_beside(world, filter);
    }
    click_popup_item(world, mode);
}

#[when("the user expands Remove Features")]
#[when("the user expands Remove Features if it is collapsed")]
fn expand_remove_features(world: &mut ApplicationWorld) {
    expand_section(world, "Remove Features");
}

#[then("the panel shows Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters")]
fn panel_shows_all_six_filters(world: &mut ApplicationWorld) {
    for filter in ["Hole", "Fillet", "Chamfer", "Pocket", "Emboss", "Tunnel"] {
        let _ = find_run_in_simplify_scrolling(world, filter);
    }
}

#[then("each feature filter is set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls are set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show All")]
fn all_filters_set_to_all(world: &mut ApplicationWorld) {
    expand_section(world, "Remove Features");
    for filter in ["Hole", "Fillet", "Chamfer", "Pocket", "Emboss", "Tunnel"] {
        let value = combo_value_beside(world, filter);
        assert!(
            value.contains("All"),
            "expected {filter:?} filter set to All, saw {value:?}"
        );
    }
}

#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters show None")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show None")]
fn all_filters_show_none(world: &mut ApplicationWorld) {
    expand_section(world, "Remove Features");
    for filter in ["Hole", "Fillet", "Chamfer", "Pocket", "Emboss", "Tunnel"] {
        let value = combo_value_beside(world, filter);
        assert!(
            value.contains("None"),
            "expected {filter:?} filter set to None, saw {value:?}"
        );
    }
}

#[then("the Hole, Fillet, Chamfer, Pocket and Emboss controls show Range")]
fn five_filters_show_range(world: &mut ApplicationWorld) {
    expand_section(world, "Remove Features");
    for filter in ["Hole", "Fillet", "Chamfer", "Pocket", "Emboss"] {
        let value = combo_value_beside(world, filter);
        assert!(
            value.contains("Range"),
            "expected {filter:?} filter set to Range, saw {value:?}"
        );
    }
}

#[then("their maximum fields show 50 mm, 25 mm, 25 mm, 50 mm and 12 mm respectively")]
fn range_fields_show_least_detail_values(world: &mut ApplicationWorld) {
    expand_section(world, "Remove Features");
    for (label, expected) in [
        ("Max. Diameter", "50mm"),
        ("Max. Radius", "25mm"),
        ("Max. Distance", "25mm"),
        ("Max. Depth", "50mm"),
        ("Max. Height", "12mm"),
    ] {
        let _ = find_run_in_simplify_scrolling(world, label);
        let value = world::squeezed(&combo_value_beside(world, label));
        assert!(
            value.contains(expected),
            "expected {label:?} to show {expected:?}, saw {value:?}"
        );
    }
}

#[then("the Tunnel control remains set to All")]
fn tunnel_remains_all(world: &mut ApplicationWorld) {
    expand_section(world, "Remove Features");
    let value = combo_value_beside(world, "Tunnel");
    assert!(value.contains("All"), "expected Tunnel=All, saw {value:?}");
}

#[then("the panel shows Preserve feature selection and Highlight controls")]
fn preserve_and_highlight_shown(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Preserve feature selection");
    let _ = find_run_in_simplify_scrolling(world, "Highlight");
}

#[then("Highlight is unavailable")]
fn highlight_unavailable(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Highlight");
    assert!(!world.run_is_enabled("Highlight"));
}

#[then("the Remove Features controls are not displayed")]
fn remove_features_not_displayed(world: &mut ApplicationWorld) {
    assert!(try_run_in_simplify(world, "Preserve feature selection").is_none());
    assert!(try_run_in_simplify(world, "Highlight").is_none());
}

#[then("the Hole filter is set to All")]
fn hole_filter_all(world: &mut ApplicationWorld) {
    assert!(combo_value_beside(world, "Hole").contains("All"));
}

#[when("the user opens the Hole filter list")]
fn open_hole_filter_list(world: &mut ApplicationWorld) {
    expand_section(world, "Remove Features");
    click_combo_beside(world, "Hole");
}

#[then("the list offers None, All and Range")]
fn list_offers_none_all_range(world: &mut ApplicationWorld) {
    for item in ["None", "All", "Range"] {
        world.expect_text(item);
    }
    world.escape();
    settle(world);
}

#[when("the user selects Range for Hole")]
fn select_range_hole(world: &mut ApplicationWorld) {
    select_filter_mode(world, "Hole", "Range");
}

#[then("the Hole filter is set to Range")]
fn hole_filter_range(world: &mut ApplicationWorld) {
    assert!(combo_value_beside(world, "Hole").contains("Range"));
}

#[then("a Max. Diameter field appears with a millimeter value")]
fn max_diameter_mm(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Max. Diameter");
    assert!(combo_value_beside(world, "Max. Diameter").contains("mm"));
}

#[when("the user selects None for Hole")]
fn select_none_hole(world: &mut ApplicationWorld) {
    select_filter_mode(world, "Hole", "None");
}

#[then("the Hole filter is set to None")]
fn hole_filter_none(world: &mut ApplicationWorld) {
    assert!(combo_value_beside(world, "Hole").contains("None"));
}

#[then("the Max. Diameter field is not displayed")]
fn max_diameter_hidden(world: &mut ApplicationWorld) {
    assert!(try_run_in_simplify(world, "Max. Diameter").is_none());
}

#[when("the user selects Range for Fillet")]
fn select_range_fillet(world: &mut ApplicationWorld) {
    select_filter_mode(world, "Fillet", "Range");
}

#[then("the Max. Radius field is shown with a millimeter value")]
fn max_radius_mm(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Max. Radius");
    assert!(combo_value_beside(world, "Max. Radius").contains("mm"));
}

#[when("the user selects Range for Chamfer")]
fn select_range_chamfer(world: &mut ApplicationWorld) {
    select_filter_mode(world, "Chamfer", "Range");
}

#[then("the Max. Distance field is shown with a millimeter value")]
fn max_distance_mm(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Max. Distance");
    assert!(combo_value_beside(world, "Max. Distance").contains("mm"));
}

#[when("the user selects Range for Pocket")]
fn select_range_pocket(world: &mut ApplicationWorld) {
    select_filter_mode(world, "Pocket", "Range");
}

#[then("the Max. Depth field is shown with a millimeter value")]
fn max_depth_mm(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Max. Depth");
    assert!(combo_value_beside(world, "Max. Depth").contains("mm"));
}

#[when("the user selects Range for Emboss")]
fn select_range_emboss(world: &mut ApplicationWorld) {
    select_filter_mode(world, "Emboss", "Range");
}

#[then("the Max. Height field is shown with a millimeter value")]
fn max_height_mm(world: &mut ApplicationWorld) {
    let _ = find_run_in_simplify_scrolling(world, "Max. Height");
    assert!(combo_value_beside(world, "Max. Height").contains("mm"));
}

#[when("the user opens the Tunnel filter list")]
fn open_tunnel_filter_list(world: &mut ApplicationWorld) {
    expand_section(world, "Remove Features");
    click_combo_beside(world, "Tunnel");
}

#[then("the list offers None and All")]
fn tunnel_offers_none_and_all(world: &mut ApplicationWorld) {
    world.expect_text("None");
    world.expect_text("All");
}

#[then("the list does not offer Range")]
fn tunnel_does_not_offer_range(world: &mut ApplicationWorld) {
    let tunnel_y = world
        .frame
        .runs
        .iter()
        .find(|r| r.text == "Tunnel")
        .map(|r| r.minimum[1])
        .unwrap_or(0.0);
    let popup_has_range = world
        .frame
        .runs
        .iter()
        .any(|r| r.text == "Range" && r.minimum[1] > tunnel_y);
    assert!(!popup_has_range, "Tunnel filter list must not offer Range");
    world.escape();
    settle(world);
}

#[when("the user selects the second Replace choice")]
fn select_second_replace(world: &mut ApplicationWorld) {
    expand_section(world, "Replace with Envelopes");
    click_simplify_control(world, "All");
}

#[when("the user selects the third Replace choice")]
fn select_third_replace(world: &mut ApplicationWorld) {
    expand_section(world, "Replace with Envelopes");
    click_simplify_control(world, "Top");
}

#[when("the user selects the fourth Replace choice")]
fn select_fourth_replace(world: &mut ApplicationWorld) {
    expand_section(world, "Replace with Envelopes");
    click_simplify_control(world, "Parts");
}

#[when("the user selects the crossed-circle Replace choice")]
fn select_first_replace(world: &mut ApplicationWorld) {
    expand_section(world, "Replace with Envelopes");
    click_simplify_control(world, "None");
}

#[then("the Type control shows \"Orthogonal Bounding Box\"")]
#[then("the envelope Type shows \"Orthogonal Bounding Box\"")]
fn envelope_type_obb(world: &mut ApplicationWorld) {
    expand_section(world, "Replace with Envelopes");
    let text = simplify_panel_text(world);
    assert!(text.contains("OrthogonalBoundingBox"));
}

#[then("Edge A, Edge B, Edge C and Volume fields are displayed")]
fn edge_and_volume_displayed(world: &mut ApplicationWorld) {
    for label in ["Edge A", "Edge B", "Edge C", "Volume"] {
        let _ = find_run_in_simplify_scrolling(world, label);
    }
}

#[then("the box and volume fields are no longer displayed")]
#[then("the edge and volume fields are not displayed")]
fn edge_and_volume_hidden(world: &mut ApplicationWorld) {
    for label in ["Edge A", "Edge B", "Edge C", "Volume"] {
        assert!(
            try_run_in_simplify(world, label).is_none(),
            "expected {label:?} to be hidden"
        );
    }
}

#[then("the viewport displays a green box envelope with edge measurements")]
#[then("the viewport displays a green cylindrical envelope")]
#[then("the viewport shows a green envelope preview")]
fn viewport_displays_green_envelope(world: &mut ApplicationWorld) {
    let green = green_envelope_pixels(world);
    assert!(
        green > 100,
        "expected green envelope preview in viewport, saw {green} green pixels"
    );
}

#[when("the user opens the Type list")]
fn open_envelope_type_list(world: &mut ApplicationWorld) {
    if super::super::assembly_joint_dialog::handle_open_type_list(world) {
        return;
    }
    expand_section(world, "Replace with Envelopes");
    click_combo_beside(world, "Type");
}

#[then(
    "the list offers \"Orthogonal Bounding Box\", \"Oriented Minimum Bounding Box\" and \"Oriented Minimum Bounding Cylinder\""
)]
fn type_list_offers_three(world: &mut ApplicationWorld) {
    for item in [
        "Orthogonal Bounding Box",
        "Oriented Minimum Bounding Box",
        "Oriented Minimum Bounding Cylinder",
    ] {
        world.expect_text(item);
    }
    world.escape();
    settle(world);
}

#[then("the Type control shows \"Oriented Minimum Bounding Box\"")]
fn type_shows_ombb(world: &mut ApplicationWorld) {
    assert!(simplify_panel_text(world).contains("OrientedMinimumBoundingBox"));
}

#[then("the Type control shows \"Oriented Minimum Bounding Cylinder\"")]
fn type_shows_ombc(world: &mut ApplicationWorld) {
    assert!(simplify_panel_text(world).contains("OrientedMinimumBoundingCylinder"));
}
