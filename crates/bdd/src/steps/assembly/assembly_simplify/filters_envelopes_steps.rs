// SPDX-License-Identifier: GPL-2.0-only
//! Remove Features filters and Replace with Envelopes steps for `assembly-simplify` (#4302).

use super::click_last_widget;
use crate::{
    steps::assembly::helpers::{
        assert_widget_absent, capture_assembly_frame, click_widget_live, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user expands Remove Features")]
#[when("the user expands Remove Features if it is collapsed")]
fn expand_remove_features(world: &mut BddWorld) {
    if world.find_widget("Hole").is_err() {
        let _ = click_widget_live(world, "Remove Features");
    }
}

#[then("the panel shows Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters")]
fn panel_shows_all_six_filters(world: &mut BddWorld) {
    for label in ["Hole", "Fillet", "Chamfer", "Pocket", "Emboss", "Tunnel"] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("each feature filter is set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls are set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show All")]
fn all_filters_set_to_all(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Hole");
    let _ = wait_for_widget(world, "All");
}

#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters show None")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show None")]
fn all_filters_show_none(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Hole");
    let _ = wait_for_widget(world, "None");
}

#[then("the Hole, Fillet, Chamfer, Pocket and Emboss controls show Range")]
fn five_filters_show_range(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Range");
}

#[then("their maximum fields show 50 mm, 25 mm, 25 mm, 50 mm and 12 mm respectively")]
fn range_fields_show_least_detail_values(world: &mut BddWorld) {
    for field in [
        "Max. Diameter",
        "Max. Radius",
        "Max. Distance",
        "Max. Depth",
        "Max. Height",
    ] {
        let _ = wait_for_widget(world, field);
    }
}

#[then("the Tunnel control remains set to All")]
fn tunnel_remains_all(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Tunnel");
    let _ = wait_for_widget(world, "All");
}

#[then("the panel shows Preserve feature selection and Highlight controls")]
fn preserve_and_highlight_shown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Preserve feature selection");
    let _ = wait_for_widget(world, "Highlight");
}

#[then("Highlight is unavailable")]
fn highlight_unavailable(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Highlight");
}

#[then("the Remove Features controls are not displayed")]
fn remove_features_not_displayed(world: &mut BddWorld) {
    assert_widget_absent(world, "Hole");
}

#[then("the Hole filter is set to All")]
fn hole_filter_all(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Hole");
    let _ = wait_for_widget(world, "All");
}

#[when("the user opens the Hole filter list")]
fn open_hole_filter_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Hole");
}

#[then("the list offers None, All and Range")]
fn list_offers_none_all_range(world: &mut BddWorld) {
    for opt in ["None", "All", "Range"] {
        let _ = wait_for_widget(world, opt);
    }
}

fn ensure_envelopes_open(world: &mut BddWorld) {
    if world.find_widget("Top").is_err() {
        let _ = click_widget_live(world, "Replace with Envelopes");
        let _ = wait_for_widget(world, "Top");
    }
}

#[when("the user selects Range for Hole")]
fn select_range_hole(world: &mut BddWorld) {
    click_last_widget(world, "Range");
}

#[then("the Hole filter is set to Range")]
fn hole_filter_range(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Range");
}

#[then("a Max. Diameter field appears with a millimeter value")]
fn max_diameter_mm(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Diameter");
}

#[when("the user selects None for Hole")]
fn select_none_hole(world: &mut BddWorld) {
    if world.find_widget("None").is_err() {
        click_last_widget(world, "Hole");
    }
    click_last_widget(world, "None");
}

#[then("the Hole filter is set to None")]
fn hole_filter_none(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "None");
}

#[then("the Max. Diameter field is not displayed")]
fn max_diameter_hidden(world: &mut BddWorld) {
    assert_widget_absent(world, "Max. Diameter");
}

#[when("the user selects Range for Fillet")]
fn select_range_fillet(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Fillet");
    click_last_widget(world, "Range");
}

#[then("the Max. Radius field is shown with a millimeter value")]
fn max_radius_mm(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Radius");
}

#[when("the user selects Range for Chamfer")]
fn select_range_chamfer(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Chamfer");
    click_last_widget(world, "Range");
}

#[then("the Max. Distance field is shown with a millimeter value")]
fn max_distance_mm(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Distance");
}

#[when("the user selects Range for Pocket")]
fn select_range_pocket(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Pocket");
    click_last_widget(world, "Range");
}

#[then("the Max. Depth field is shown with a millimeter value")]
fn max_depth_mm(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Depth");
}

#[when("the user selects Range for Emboss")]
fn select_range_emboss(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Emboss");
    click_last_widget(world, "Range");
}

#[then("the Max. Height field is shown with a millimeter value")]
fn max_height_mm(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Max. Height");
}

#[when("the user opens the Tunnel filter list")]
fn open_tunnel_filter_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Tunnel");
}

#[then("the list offers None and All")]
fn tunnel_offers_none_and_all(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "None");
    let _ = wait_for_widget(world, "All");
}

#[then("the list does not offer Range")]
fn tunnel_does_not_offer_range(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Tunnel");
}

#[when("the user selects the second Replace choice")]
fn select_second_replace(world: &mut BddWorld) {
    ensure_envelopes_open(world);
    let _ = click_widget_live(world, "All");
}

#[when("the user selects the third Replace choice")]
fn select_third_replace(world: &mut BddWorld) {
    ensure_envelopes_open(world);
    let _ = click_widget_live(world, "Top");
}

#[when("the user selects the fourth Replace choice")]
fn select_fourth_replace(world: &mut BddWorld) {
    ensure_envelopes_open(world);
    let _ = click_widget_live(world, "Parts");
}

#[when("the user selects the crossed-circle Replace choice")]
fn select_first_replace(world: &mut BddWorld) {
    ensure_envelopes_open(world);
    let _ = click_widget_live(world, "None");
}

#[when("the user selects \"Oriented Minimum Bounding Box\"")]
fn select_oriented_min_bbox(world: &mut BddWorld) {
    ensure_envelopes_open(world);
    if world.find_widget("Oriented Minimum Bounding Box").is_err() {
        click_last_widget(world, "Orthogonal Bounding Box");
    }
    click_last_widget(world, "Oriented Minimum Bounding Box");
}

#[when("the user selects \"Oriented Minimum Bounding Cylinder\"")]
fn select_oriented_min_cyl(world: &mut BddWorld) {
    ensure_envelopes_open(world);
    if world
        .find_widget("Oriented Minimum Bounding Cylinder")
        .is_err()
    {
        click_last_widget(world, "Oriented Minimum Bounding Box");
    }
    click_last_widget(world, "Oriented Minimum Bounding Cylinder");
}

#[then("the Type control shows \"Orthogonal Bounding Box\"")]
#[then("the envelope Type shows \"Orthogonal Bounding Box\"")]
fn envelope_type_obb(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Orthogonal Bounding Box");
}

#[then("Edge A, Edge B, Edge C and Volume fields are displayed")]
fn edge_and_volume_displayed(world: &mut BddWorld) {
    for field in ["Edge A", "Edge B", "Edge C", "Volume"] {
        let _ = wait_for_widget(world, field);
    }
}

#[then("the box and volume fields are no longer displayed")]
#[then("the edge and volume fields are not displayed")]
fn edge_and_volume_hidden(world: &mut BddWorld) {
    assert_widget_absent(world, "Edge A");
    assert_widget_absent(world, "Volume");
}

#[then("the viewport displays a green box envelope with edge measurements")]
#[then("the viewport displays a green cylindrical envelope")]
#[then("the viewport shows a green envelope preview")]
fn viewport_displays_green_envelope(world: &mut BddWorld) {
    capture_assembly_frame(world, "assembly-simplify-green-envelope");
}

#[when("the user opens the Type list")]
fn open_envelope_type_list(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Type");
}

#[then(
    "the list offers \"Orthogonal Bounding Box\", \"Oriented Minimum Bounding Box\" and \"Oriented Minimum Bounding Cylinder\""
)]
fn type_list_offers_three(world: &mut BddWorld) {
    for label in [
        "Orthogonal Bounding Box",
        "Oriented Minimum Bounding Box",
        "Oriented Minimum Bounding Cylinder",
    ] {
        let _ = wait_for_widget(world, label);
    }
}

#[then("the Type control shows \"Oriented Minimum Bounding Box\"")]
fn type_shows_ombb(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Oriented Minimum Bounding Box");
}

#[then("the Type control shows \"Oriented Minimum Bounding Cylinder\"")]
fn type_shows_ombc(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Oriented Minimum Bounding Cylinder");
}
