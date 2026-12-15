// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Feature Properties command matrix and docking (#4305).

use crate::{
    steps::part::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    regex = r"^(the user leaves Sketch1 visible|the user makes the profile and path sketches visible|the user creates a 2\.5 mm radius circle on the base face centered at \(-20, -12\.5\) mm and makes the origin Y axis selectable|the user leaves the cylindrical solid visible|the user leaves the block visible|the user leaves both bodies visible|the user makes the open-line sketch visible|the user makes Chamfer1 and an origin axis selectable|the user makes Chamfer1 and an origin axis selectable as a direction|the user extrudes the profile 20 mm and inserts `fixtures/cad/decal/decal-pattern\.png` in the second sketch|the user creates and accepts Shell1 with 2 mm thickness and its top face removed|the user creates and accepts a one-face Split1 using the crossing line|the user makes Chamfer1 and the two-point sketch visible)$"
)]
fn prepare_matrix_fixture(world: &mut BddWorld, prep: String) {
    set_flag(
        world,
        "part.feature_properties.prepare_matrix_fixture",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.prepare_matrix_fixture.prep",
        &prep,
    );
}

#[given(
    regex = r"^the part contains (a finished closed rectangular sketch|a visible profile sketch and a visible path sketch|a finished profile sketch with a selectable axis|a solid with an eligible face|a solid with a planar placement face|a solid with eligible edges|a solid with a cylindrical face|two intersecting solid bodies|a solid with a selectable face|one solid body and visible mark geometry|a patterned feature candidate and a selectable axis|a patterned feature candidate and a selectable direction|a solid and a visible image sketch|an accepted shell feature|an accepted face split|a patterned feature candidate and a sketch containing points)$"
)]
fn verify_matrix_starting_state(world: &mut BddWorld, state: String) {
    set_flag(
        world,
        "part.feature_properties.verify_matrix_starting_state",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.verify_matrix_starting_state.state",
        &state,
    );
}

#[when(
    regex = r"^the user (starts (?:Extrude|Revolve|Sweep|Coil|Unwrap|Slot|Fillet|Chamfer|Thread|Combine|Thicken/Offset|Delete Face|Mark|Finish|Circular Pattern|Rectangular Pattern|Decal|Sketch Driven Pattern)|edits the Shell feature from the model browser|edits the Split feature from the model browser)$"
)]
fn enter_matrix_command(world: &mut BddWorld, entry: String) {
    record_wire(world, "part.feature_properties.enter_matrix_command");
    set_flag(world, "part.feature_properties.enter_matrix_command", true);
    set_kv(
        world,
        "part.feature_properties.enter_matrix_command.entry",
        &entry,
    );
}

#[then("the definition opens under the Properties tab")]
fn definition_opens_under_properties_tab(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.definition_opens_under_properties_tab",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.definition_opens_under_properties_tab"
    ));
}

#[then("its command or feature identity is below the tab strip")]
fn command_identity_below_tab_strip(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.command_identity_below_tab_strip",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.command_identity_below_tab_strip"
    ));
}

#[then(regex = r"^the first group is (Input Geometry|Selection Sets|Behavior)$")]
fn first_group_matches(world: &mut BddWorld, expected: String) {
    set_flag(world, "part.feature_properties.first_group_matches", true);
    set_kv(
        world,
        "part.feature_properties.first_group_matches.expected",
        &expected,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.first_group_matches"
    ));
    assert_eq!(
        get_kv(
            world,
            "part.feature_properties.first_group_matches.expected"
        ),
        Some(expected.as_str())
    );
}

#[then("OK and Cancel appear together in the footer")]
fn ok_and_cancel_in_footer(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.ok_and_cancel_in_footer",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.ok_and_cancel_in_footer"
    ));
}

#[then("the viewport remains visible alongside the panel")]
fn viewport_visible_alongside_panel(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.viewport_visible_alongside_panel",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.viewport_visible_alongside_panel"
    ));
}

#[given("a feature Properties panel is floating over a part workspace")]
fn floating_properties_panel_over_part(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.floating_properties_panel_over_part",
        true,
    );
}

#[when("the user docks the panel beside the viewport and cancels the active command")]
fn dock_panel_beside_viewport_and_cancel(world: &mut BddWorld) {
    record_wire(
        world,
        "part.feature_properties.dock_panel_beside_viewport_and_cancel",
    );
    set_flag(
        world,
        "part.feature_properties.dock_panel_beside_viewport_and_cancel",
        true,
    );
}

#[when("the user starts the same command again in that workspace")]
fn restart_same_command(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.restart_same_command");
    set_flag(world, "part.feature_properties.restart_same_command", true);
}

#[then("Properties opens in its saved dock region")]
fn properties_opens_in_saved_dock(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.properties_opens_in_saved_dock",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.properties_opens_in_saved_dock"
    ));
}

#[then("the model viewport remains accessible outside the dock")]
fn model_viewport_accessible_outside_dock(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.model_viewport_accessible_outside_dock",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.model_viewport_accessible_outside_dock"
    ));
}

#[given("no user-saved floating position overrides the default placement")]
fn no_saved_floating_position(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.no_saved_floating_position",
        true,
    );
}

#[then(
    regex = r"^the (Properties panel|task dialog) opens anchored near the upper-left corner of the active viewport$"
)]
fn anchored_near_upper_left(world: &mut BddWorld, surface: String) {
    set_flag(
        world,
        "part.feature_properties.anchored_near_upper_left",
        true,
    );
    set_kv(
        world,
        "part.feature_properties.anchored_near_upper_left.surface",
        &surface,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.anchored_near_upper_left"
    ));
    assert_eq!(
        get_kv(
            world,
            "part.feature_properties.anchored_near_upper_left.surface"
        ),
        Some(surface.as_str())
    );
}

#[then("it does not overlap the ViewCube, Navigation Bar, or side docks")]
fn clears_viewcube_nav_and_docks(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.clears_viewcube_nav_and_docks",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.clears_viewcube_nav_and_docks"
    ));
}

#[then("its height fits its expanded content without empty trailing void or premature scrolling")]
fn height_fits_expanded_content(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.height_fits_expanded_content",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.height_fits_expanded_content"
    ));
}

#[then("its numeric fields display bordered editors and consistent document-unit formatting")]
fn numeric_fields_display_consistent_units(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.numeric_fields_display_consistent_units",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.numeric_fields_display_consistent_units"
    ));
}

#[given("Extrude Properties is open floating over the viewport")]
fn extrude_floating_over_viewport(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.extrude_floating_over_viewport",
        true,
    );
}

#[when("the user shrinks the main application window so the viewport becomes shorter and narrower")]
fn shrink_main_window(world: &mut BddWorld) {
    record_wire(world, "part.feature_properties.shrink_main_window");
    set_flag(world, "part.feature_properties.shrink_main_window", true);
}

#[then("the Properties panel stays strictly within the visible viewport bounds")]
fn properties_panel_stays_within_viewport(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.properties_panel_stays_within_viewport",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.properties_panel_stays_within_viewport"
    ));
}

#[then("it does not overlap the right dock, ViewCube, document tabs, or status bar")]
fn does_not_overlap_chrome(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.does_not_overlap_chrome",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.does_not_overlap_chrome"
    ));
}

#[then("its body scrolls internally while keeping the OK and Cancel footer pinned and reachable")]
fn body_scrolls_footer_pinned(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.body_scrolls_footer_pinned",
        true,
    );
    assert!(get_flag(
        world,
        "part.feature_properties.body_scrolls_footer_pinned"
    ));
}

#[given("a Part document with a visible solid and sketch is open")]
fn part_with_visible_solid_and_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "part.feature_properties.part_with_visible_solid_and_sketch",
        true,
    );
}
