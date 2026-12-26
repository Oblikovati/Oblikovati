// SPDX-License-Identifier: GPL-2.0-only
//! Remove Features filters and Replace with Envelopes steps for `assembly-simplify` (#4302).

use super::{
    SIMPLIFY_WINDOW, bring_into_view, choose_in_list, field_shows, open_list, open_section,
    rows_of_open_list,
};
use crate::{
    steps::{
        assembly::{component_copy_view::envelope_is_shown, helpers::wait_for_widget},
        expect,
    },
    world::BddWorld,
};
use cucumber::{then, when};

const DETAILS: [&str; 6] = ["Hole", "Fillet", "Chamfer", "Pocket", "Emboss", "Tunnel"];

fn filters_show(world: &mut BddWorld, kinds: &[&str], rule: &str) {
    open_section(world, "Remove Features", "Hole");
    for kind in kinds {
        field_shows(world, kind, rule);
    }
}

fn size_in_mm(world: &mut BddWorld, field: &str) {
    field_shows(world, field, "mm");
    let size = expect::number_in_field(world, field);
    assert!(
        size > 0.0,
        "{field}: expected a size of more than zero, got {size}"
    );
}

#[when("the user expands Remove Features")]
#[when("the user expands Remove Features if it is collapsed")]
fn expand_remove_features(world: &mut BddWorld) {
    open_section(world, "Remove Features", "Hole");
}

#[then("the panel shows Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters")]
fn panel_shows_all_six_filters(world: &mut BddWorld) {
    for label in DETAILS {
        let _ = wait_for_widget(world, label);
    }
}

#[then("each feature filter is set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls are set to All")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show All")]
fn all_filters_set_to_all(world: &mut BddWorld) {
    filters_show(world, &DETAILS, "All");
}

#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel filters show None")]
#[then("the Hole, Fillet, Chamfer, Pocket, Emboss and Tunnel controls show None")]
fn all_filters_show_none(world: &mut BddWorld) {
    filters_show(world, &DETAILS, "None");
}

#[then("the Hole, Fillet, Chamfer, Pocket and Emboss controls show Range")]
fn five_filters_show_range(world: &mut BddWorld) {
    filters_show(world, &DETAILS[..5], "Range");
}

#[then("their maximum fields show 50 mm, 25 mm, 25 mm, 50 mm and 12 mm respectively")]
fn range_fields_show_least_detail_values(world: &mut BddWorld) {
    let sizes = [
        ("Max. Diameter", "50 mm"),
        ("Max. Radius", "25 mm"),
        ("Max. Distance", "25 mm"),
        ("Max. Depth", "50 mm"),
        ("Max. Height", "12 mm"),
    ];
    for (field, size) in sizes {
        field_shows(world, field, size);
    }
}

#[then("the Tunnel control remains set to All")]
fn tunnel_remains_all(world: &mut BddWorld) {
    field_shows(world, "Tunnel", "All");
}

#[then("the panel shows Preserve feature selection and Highlight controls")]
fn preserve_and_highlight_shown(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Preserve feature selection");
    let _ = wait_for_widget(world, "Highlight");
}

#[then("Highlight is unavailable")]
fn highlight_unavailable(world: &mut BddWorld) {
    bring_into_view(world, "Highlight");
    expect::widget_enabled(world, &["Highlight"], false);
}

#[then("the Remove Features controls are not displayed")]
fn remove_features_not_displayed(world: &mut BddWorld) {
    expect::text_absent(world, &["Remove Features", "Hole", "Highlight"]);
}

#[then("the Hole filter is set to All")]
fn hole_filter_all(world: &mut BddWorld) {
    field_shows(world, "Hole", "All");
}

#[when("the user opens the Hole filter list")]
fn open_hole_filter_list(world: &mut BddWorld) {
    open_list(world, "Hole");
}

#[then("the list offers None, All and Range")]
fn list_offers_none_all_range(world: &mut BddWorld) {
    rows_of_open_list(world, &["None", "All", "Range"]);
}

/// The buttons of Replace. A filter list can show the same word, thus the role is important.
fn choose_envelopes(world: &mut BddWorld, scope: &str) {
    open_section(world, "Replace with Envelopes", "Top");
    super::click_button(world, scope);
    let mut scopes = vec!["None", "All", "Top", "Parts"];
    scopes.retain(|other| *other != scope);
    super::button_is_on(world, scope, true);
    for other in scopes {
        super::button_is_on(world, other, false);
    }
}

#[when("the user selects Range for Hole")]
fn select_range_hole(world: &mut BddWorld) {
    choose_in_list(world, "Hole", "Range");
}

#[then("the Hole filter is set to Range")]
fn hole_filter_range(world: &mut BddWorld) {
    field_shows(world, "Hole", "Range");
}

#[then("a Max. Diameter field appears with a millimeter value")]
fn max_diameter_mm(world: &mut BddWorld) {
    size_in_mm(world, "Max. Diameter");
}

#[when("the user selects None for Hole")]
fn select_none_hole(world: &mut BddWorld) {
    choose_in_list(world, "Hole", "None");
}

#[then("the Hole filter is set to None")]
fn hole_filter_none(world: &mut BddWorld) {
    field_shows(world, "Hole", "None");
}

#[then("the Max. Diameter field is not displayed")]
fn max_diameter_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Max. Diameter"]);
}

#[when("the user selects Range for Fillet")]
fn select_range_fillet(world: &mut BddWorld) {
    choose_in_list(world, "Fillet", "Range");
}

#[then("the Max. Radius field is shown with a millimeter value")]
fn max_radius_mm(world: &mut BddWorld) {
    size_in_mm(world, "Max. Radius");
}

#[when("the user selects Range for Chamfer")]
fn select_range_chamfer(world: &mut BddWorld) {
    choose_in_list(world, "Chamfer", "Range");
}

#[then("the Max. Distance field is shown with a millimeter value")]
fn max_distance_mm(world: &mut BddWorld) {
    size_in_mm(world, "Max. Distance");
}

#[when("the user selects Range for Pocket")]
fn select_range_pocket(world: &mut BddWorld) {
    choose_in_list(world, "Pocket", "Range");
}

#[then("the Max. Depth field is shown with a millimeter value")]
fn max_depth_mm(world: &mut BddWorld) {
    size_in_mm(world, "Max. Depth");
}

#[when("the user selects Range for Emboss")]
fn select_range_emboss(world: &mut BddWorld) {
    choose_in_list(world, "Emboss", "Range");
}

#[then("the Max. Height field is shown with a millimeter value")]
fn max_height_mm(world: &mut BddWorld) {
    size_in_mm(world, "Max. Height");
}

#[when("the user opens the Tunnel filter list")]
fn open_tunnel_filter_list(world: &mut BddWorld) {
    open_list(world, "Tunnel");
}

#[then("the list offers None and All")]
fn tunnel_offers_none_and_all(world: &mut BddWorld) {
    rows_of_open_list(world, &["None", "All"]);
}

#[then("the list does not offer Range")]
fn tunnel_does_not_offer_range(world: &mut BddWorld) {
    rows_of_open_list(world, &["None", "All"]);
    let nodes = world.query_widgets().expect("accessible widgets");
    let has_range = nodes.iter().any(|node| node.name == "Range");
    assert!(
        !has_range,
        "Tunnel list: expected no row with the name Range"
    );
    let _ = world.tap_key("Escape");
}

#[when("the user selects the second Replace choice")]
fn select_second_replace(world: &mut BddWorld) {
    choose_envelopes(world, "All");
}

#[when("the user selects the third Replace choice")]
fn select_third_replace(world: &mut BddWorld) {
    choose_envelopes(world, "Top");
}

#[when("the user selects the fourth Replace choice")]
fn select_fourth_replace(world: &mut BddWorld) {
    choose_envelopes(world, "Parts");
}

#[when("the user selects the crossed-circle Replace choice")]
fn select_first_replace(world: &mut BddWorld) {
    choose_envelopes(world, "None");
}

#[when("the user selects \"Oriented Minimum Bounding Box\"")]
fn select_oriented_min_bbox(world: &mut BddWorld) {
    choose_in_list(world, "Type", "Oriented Minimum Bounding Box");
}

#[when("the user selects \"Oriented Minimum Bounding Cylinder\"")]
fn select_oriented_min_cyl(world: &mut BddWorld) {
    choose_in_list(world, "Type", "Oriented Minimum Bounding Cylinder");
}

#[then("the Type control shows \"Orthogonal Bounding Box\"")]
#[then("the envelope Type shows \"Orthogonal Bounding Box\"")]
fn envelope_type_obb(world: &mut BddWorld) {
    open_section(world, "Replace with Envelopes", "Top");
    field_shows(world, "Type", "Orthogonal Bounding Box");
}

#[then("Edge A, Edge B, Edge C and Volume fields are displayed")]
fn edge_and_volume_displayed(world: &mut BddWorld) {
    for field in ["Edge A", "Edge B", "Edge C"] {
        size_in_mm(world, field);
    }
    field_shows(world, "Volume", "mm^3");
    assert!(expect::number_in_field(world, "Volume") > 0.0);
}

#[then("the box and volume fields are no longer displayed")]
#[then("the edge and volume fields are not displayed")]
fn edge_and_volume_hidden(world: &mut BddWorld) {
    expect::text_absent(world, &["Edge A", "Edge B", "Edge C", "Volume"]);
}

#[then("the viewport displays a green cylindrical envelope")]
#[then("the viewport shows a green envelope preview")]
fn viewport_displays_green_envelope(world: &mut BddWorld) {
    envelope_is_shown(world, true);
}

#[when("the user opens the Type list")]
fn open_envelope_type_list(world: &mut BddWorld) {
    // Place Joint has a list with this name too.
    match world.assembly.active_dialog.as_deref() {
        Some(SIMPLIFY_WINDOW) => open_list(world, "Type"),
        _ => crate::steps::assembly::assembly_joint_dialog::fast_click(world, "Type:"),
    }
}

#[then(
    "the list offers \"Orthogonal Bounding Box\", \"Oriented Minimum Bounding Box\" and \"Oriented Minimum Bounding Cylinder\""
)]
fn type_list_offers_three(world: &mut BddWorld) {
    let types = [
        "Orthogonal Bounding Box",
        "Oriented Minimum Bounding Box",
        "Oriented Minimum Bounding Cylinder",
    ];
    rows_of_open_list(world, &types);
}

#[then("the Type control shows \"Oriented Minimum Bounding Box\"")]
fn type_shows_ombb(world: &mut BddWorld) {
    field_shows(world, "Type", "Oriented Minimum Bounding Box");
}

#[then("the Type control shows \"Oriented Minimum Bounding Cylinder\"")]
fn type_shows_ombc(world: &mut BddWorld) {
    field_shows(world, "Type", "Oriented Minimum Bounding Cylinder");
}

/// The label beside an edge has the same text as the field in the window.
#[then("the viewport displays a green box envelope with edge measurements")]
fn viewport_displays_measured_box(world: &mut BddWorld) {
    envelope_is_shown(world, true);
    for field in ["Edge A", "Edge B", "Edge C"] {
        let size = expect::number_in_field(world, field);
        expect::label_shown(world, &format!("{size:.3} mm"));
    }
}
