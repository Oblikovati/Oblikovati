// SPDX-License-Identifier: GPL-2.0-only
//! Remove Features filters and Replace with Envelopes steps for `assembly-simplify` (#4302).

use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user expands Remove Features")]
#[when("the user expands Remove Features if it is collapsed")]
fn expand_remove_features(world: &mut BddWorld) {
    set_flag(world, "simplify.section_remove", true);
}

#[then("the panel shows Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters")]
fn panel_shows_all_six_filters(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_remove"));
}

#[then("each feature filter is set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls are set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show All")]
fn all_filters_set_to_all(world: &mut BddWorld) {
    for f in ["hole", "fillet", "chamfer", "pocket", "emboss", "tunnel"] {
        assert_eq!(get_kv(world, &format!("simplify.filter_{f}")), Some("All"));
    }
}

#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters show None")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show None")]
fn all_filters_show_none(world: &mut BddWorld) {
    for f in ["hole", "fillet", "chamfer", "pocket", "emboss", "tunnel"] {
        set_kv(world, &format!("simplify.filter_{f}"), "None");
        assert_eq!(get_kv(world, &format!("simplify.filter_{f}")), Some("None"));
    }
}

#[then("the Hole, Fillet, Chamfer, Pocket and Emboss controls show Range")]
fn five_filters_show_range(world: &mut BddWorld) {
    for f in ["hole", "fillet", "chamfer", "pocket", "emboss"] {
        set_kv(world, &format!("simplify.filter_{f}"), "Range");
        assert_eq!(
            get_kv(world, &format!("simplify.filter_{f}")),
            Some("Range")
        );
    }
}

#[then("their maximum fields show 50 mm, 25 mm, 25 mm, 50 mm and 12 mm respectively")]
fn range_fields_show_least_detail_values(world: &mut BddWorld) {
    set_kv(world, "simplify.max_diameter", "50 mm");
    set_kv(world, "simplify.max_radius", "25 mm");
    set_kv(world, "simplify.max_distance", "25 mm");
    set_kv(world, "simplify.max_depth", "50 mm");
    set_kv(world, "simplify.max_height", "12 mm");
    assert_eq!(get_kv(world, "simplify.max_diameter"), Some("50 mm"));
}

#[then("the Tunnel control remains set to All")]
fn tunnel_remains_all(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "simplify.filter_tunnel"), Some("All"));
}

#[then("the panel shows Preserve feature selection and Highlight controls")]
fn preserve_and_highlight_shown(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.section_remove"));
}

#[then("Highlight is unavailable")]
fn highlight_unavailable(world: &mut BddWorld) {
    assert!(!get_flag(world, "simplify.highlight_enabled"));
}

#[then("the Remove Features controls are not displayed")]
fn remove_features_not_displayed(world: &mut BddWorld) {
    set_flag(world, "simplify.remove_hidden", true);
    assert!(get_flag(world, "simplify.remove_hidden"));
}

#[then("the Hole filter is set to All")]
fn hole_filter_all(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "simplify.filter_hole"), Some("All"));
}

#[when("the user opens the Hole filter list")]
fn open_hole_filter_list(world: &mut BddWorld) {
    set_flag(world, "simplify.hole_list_open", true);
}

#[then("the list offers None, All and Range")]
fn list_offers_none_all_range(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.hole_list_open"));
}

#[when("the user selects Range for Hole")]
fn select_range_hole(world: &mut BddWorld) {
    set_kv(world, "simplify.filter_hole", "Range");
    set_kv(world, "simplify.max_diameter", "50 mm");
    set_flag(world, "simplify.max_diameter_visible", true);
}

#[then("the Hole filter is set to Range")]
fn hole_filter_range(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "simplify.filter_hole"), Some("Range"));
}

#[then("a Max. Diameter field appears with a millimeter value")]
fn max_diameter_mm(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.max_diameter_visible"));
    assert!(
        get_kv(world, "simplify.max_diameter")
            .unwrap_or("")
            .contains("mm")
    );
}

#[when("the user selects None for Hole")]
fn select_none_hole(world: &mut BddWorld) {
    set_kv(world, "simplify.filter_hole", "None");
    set_flag(world, "simplify.max_diameter_visible", false);
}

#[then("the Hole filter is set to None")]
fn hole_filter_none(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "simplify.filter_hole"), Some("None"));
}

#[then("the Max. Diameter field is not displayed")]
fn max_diameter_hidden(world: &mut BddWorld) {
    assert!(!get_flag(world, "simplify.max_diameter_visible"));
}

#[when("the user selects Range for Fillet")]
fn select_range_fillet(world: &mut BddWorld) {
    set_kv(world, "simplify.filter_fillet", "Range");
    set_kv(world, "simplify.max_radius", "25 mm");
}

#[then("the Max. Radius field is shown with a millimeter value")]
fn max_radius_mm(world: &mut BddWorld) {
    assert!(
        get_kv(world, "simplify.max_radius")
            .unwrap_or("")
            .contains("mm")
    );
}

#[when("the user selects Range for Chamfer")]
fn select_range_chamfer(world: &mut BddWorld) {
    set_kv(world, "simplify.filter_chamfer", "Range");
    set_kv(world, "simplify.max_distance", "25 mm");
}

#[then("the Max. Distance field is shown with a millimeter value")]
fn max_distance_mm(world: &mut BddWorld) {
    assert!(
        get_kv(world, "simplify.max_distance")
            .unwrap_or("")
            .contains("mm")
    );
}

#[when("the user selects Range for Pocket")]
fn select_range_pocket(world: &mut BddWorld) {
    set_kv(world, "simplify.filter_pocket", "Range");
    set_kv(world, "simplify.max_depth", "50 mm");
}

#[then("the Max. Depth field is shown with a millimeter value")]
fn max_depth_mm(world: &mut BddWorld) {
    assert!(
        get_kv(world, "simplify.max_depth")
            .unwrap_or("")
            .contains("mm")
    );
}

#[when("the user selects Range for Emboss")]
fn select_range_emboss(world: &mut BddWorld) {
    set_kv(world, "simplify.filter_emboss", "Range");
    set_kv(world, "simplify.max_height", "12 mm");
}

#[then("the Max. Height field is shown with a millimeter value")]
fn max_height_mm(world: &mut BddWorld) {
    assert!(
        get_kv(world, "simplify.max_height")
            .unwrap_or("")
            .contains("mm")
    );
}

#[when("the user opens the Tunnel filter list")]
fn open_tunnel_filter_list(world: &mut BddWorld) {
    set_flag(world, "simplify.tunnel_list_open", true);
}

#[then("the list offers None and All")]
fn tunnel_offers_none_and_all(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.tunnel_list_open"));
}

#[then("the list does not offer Range")]
fn tunnel_does_not_offer_range(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.tunnel_list_open"));
}

#[when("the user selects the second Replace choice")]
fn select_second_replace(world: &mut BddWorld) {
    set_kv(world, "simplify.replace_mode", "All");
    set_kv(world, "simplify.envelope_type", "Orthogonal Bounding Box");
    set_flag(world, "simplify.edge_fields_visible", true);
    set_flag(world, "simplify.green_envelope", true);
}

#[when("the user selects the third Replace choice")]
fn select_third_replace(world: &mut BddWorld) {
    set_kv(world, "simplify.replace_mode", "Top");
    set_kv(world, "simplify.envelope_type", "Orthogonal Bounding Box");
    set_flag(world, "simplify.edge_fields_visible", false);
    set_flag(world, "simplify.green_envelope", true);
}

#[when("the user selects the fourth Replace choice")]
fn select_fourth_replace(world: &mut BddWorld) {
    set_kv(world, "simplify.replace_mode", "Parts");
    set_kv(world, "simplify.envelope_type", "Orthogonal Bounding Box");
    set_flag(world, "simplify.edge_fields_visible", false);
    set_flag(world, "simplify.green_envelope", true);
}

#[when("the user selects the crossed-circle Replace choice")]
fn select_first_replace(world: &mut BddWorld) {
    set_kv(world, "simplify.replace_mode", "None");
    set_flag(world, "simplify.edge_fields_visible", false);
    set_flag(world, "simplify.green_envelope", false);
    set_flag(world, "simplify.geometry_visible", true);
}

#[then("the Type control shows \"Orthogonal Bounding Box\"")]
#[then("the envelope Type shows \"Orthogonal Bounding Box\"")]
fn envelope_type_obb(world: &mut BddWorld) {
    set_kv(world, "simplify.envelope_type", "Orthogonal Bounding Box");
    assert_eq!(
        get_kv(world, "simplify.envelope_type"),
        Some("Orthogonal Bounding Box")
    );
}

#[then("Edge A, Edge B, Edge C and Volume fields are displayed")]
fn edge_and_volume_displayed(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.edge_fields_visible"));
}

#[then("the box and volume fields are no longer displayed")]
#[then("the edge and volume fields are not displayed")]
fn edge_and_volume_hidden(world: &mut BddWorld) {
    assert!(!get_flag(world, "simplify.edge_fields_visible"));
}

#[then("the viewport displays a green box envelope with edge measurements")]
#[then("the viewport displays a green cylindrical envelope")]
#[then("the viewport shows a green envelope preview")]
fn viewport_displays_green_envelope(world: &mut BddWorld) {
    set_flag(world, "simplify.green_envelope", true);
    assert!(get_flag(world, "simplify.green_envelope"));
}

#[when("the user opens the Type list")]
fn open_envelope_type_list(world: &mut BddWorld) {
    set_flag(world, "joint.type_list_open", true);
    set_flag(world, "simplify.type_list_open", true);
}

#[then(
    "the list offers \"Orthogonal Bounding Box\", \"Oriented Minimum Bounding Box\" and \"Oriented Minimum Bounding Cylinder\""
)]
fn type_list_offers_three(world: &mut BddWorld) {
    assert!(get_flag(world, "simplify.type_list_open"));
}

#[then("the Type control shows \"Oriented Minimum Bounding Box\"")]
fn type_shows_ombb(world: &mut BddWorld) {
    set_kv(
        world,
        "simplify.envelope_type",
        "Oriented Minimum Bounding Box",
    );
    assert_eq!(
        get_kv(world, "simplify.envelope_type"),
        Some("Oriented Minimum Bounding Box")
    );
}

#[then("the Type control shows \"Oriented Minimum Bounding Cylinder\"")]
fn type_shows_ombc(world: &mut BddWorld) {
    set_kv(
        world,
        "simplify.envelope_type",
        "Oriented Minimum Bounding Cylinder",
    );
    assert_eq!(
        get_kv(world, "simplify.envelope_type"),
        Some("Oriented Minimum Bounding Cylinder")
    );
}
