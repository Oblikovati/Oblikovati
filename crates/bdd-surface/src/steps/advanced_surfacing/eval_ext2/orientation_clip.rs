// SPDX-License-Identifier: GPL-2.0-only
//! Orientation of meshes and surfaces, sorted sections, and visual clip (#4304).

use crate::steps::{
    advanced_surfacing::{
        audit::{
            body_groups::pick_bodies,
            collections::{body_keys, find_collection},
            drawn_panels::{click_panel, click_place, look_down_at},
        },
        eval::blackbox::assert_selection_count,
        geometry_probe::{Point3, dot, edit_arguments},
        section_view::{add_sectioned_box, assert_half_drawn, click_hidden_half, clip},
        shared::{create_cv_curve, list_model_features, start_named_tool},
        subd_mesh_ext::meshes::{Triangle, add_mesh, cross, triangles_of},
        surfaces_ext::orientation::{add_facing, drawn_normal_z},
    },
    expect,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const REVERSE_MESH: &str = "Reverse Mesh Orientation";
const REVERSE_VISUAL: &str = "Reverse Visual Surface Orientation";
/// Kind of a feature that has no input.
const BASE: &str = "convertToBaseFeature";
const MESH: &str = "ShellMesh";
const FLIPPED: &str = "FlippedSrf";
/// Lowest corners in cm of the two shells of the mesh, and their side.
const SHELLS: [Point3; 2] = [[0.0; 3], [8.0, 0.0, 0.0]];
const SHELL_SIDE: f64 = 4.0;
/// Name of each section, the axis that is normal to its plane, and the place of the plane in cm.
const SECTIONS: [(&str, usize, f64); 4] = [
    ("SectionX1", 0, 0.0),
    ("SectionX2", 0, 1.0),
    ("SectionY", 1, 2.0),
    ("SectionZ", 2, 0.5),
];

/// The 12 triangles of a cube. Their normals point out of it, or into it.
fn cube_shell(low: Point3, side: f64, is_outward: bool) -> Vec<Triangle> {
    let corner = |axis: usize, [far, u, v]: [f64; 3]| {
        let mut at = low;
        at[axis] += far * side;
        at[(axis + 1) % 3] += u * side;
        at[(axis + 2) % 3] += v * side;
        at
    };
    let sides = (0..3).flat_map(|axis| [(axis, 0.0), (axis, 1.0)]);
    sides
        .flat_map(|(axis, far)| {
            let ring = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
            let mut ring = ring.map(|[u, v]| corner(axis, [far, u, v]));
            if (far == 1.0) != is_outward {
                ring.reverse();
            }
            [[ring[0], ring[1], ring[2]], [ring[0], ring[2], ring[3]]]
        })
        .collect()
}

/// Six times the volume of the triangles. It is positive when the normals point outward.
fn signed_volume(triangles: &[Triangle]) -> f64 {
    triangles
        .iter()
        .map(|[a, b, c]| dot(*a, cross(*b, *c)))
        .sum()
}

#[given("a mesh whose normals point inward")]
fn given_inward_mesh(world: &mut BddWorld) {
    add_mesh(world, MESH, &cube_shell(SHELLS[0], SHELL_SIDE, false));
    let volume = signed_volume(&triangles_of(world, MESH));
    assert!(volume < 0.0, "expected inward normals, got {volume}");
}

#[given("a mesh with two disconnected shells")]
fn given_two_shell_mesh(world: &mut BddWorld) {
    let shells = SHELLS.map(|low| cube_shell(low, SHELL_SIDE, true));
    add_mesh(world, MESH, &shells.concat());
}

/// Start the tool that reverses a mesh, and click the top of the first shell.
fn reverse_first_shell(world: &mut BddWorld) {
    start_named_tool(world, REVERSE_MESH);
    let half = SHELL_SIDE / 2.0;
    let top = [half, half, SHELL_SIDE];
    look_down_at(world, top);
    click_place(world, top);
}

#[when("I reverse its orientation")]
#[when("I click one shell")]
fn when_reverse_mesh_orientation(world: &mut BddWorld) {
    reverse_first_shell(world);
}

#[then("its normals point outward")]
fn then_normals_outward(world: &mut BddWorld) {
    let volume = signed_volume(&newest_mesh(world));
    assert!(volume > 0.0, "expected outward normals, got {volume}");
}

/// The triangles of the last feature, because the tool can make a new mesh.
fn newest_mesh(world: &BddWorld) -> Vec<Triangle> {
    let last = list_model_features(world).pop().expect("the mesh feature");
    triangles_of(world, &last.name)
}

#[then("only that shell's normals are reversed")]
fn then_only_one_shell_reversed(world: &mut BddWorld) {
    let is_first = |triangle: &Triangle| triangle[0][0] < SHELLS[1][0] - 1.0;
    let (first, second) = newest_mesh(world)
        .into_iter()
        .partition::<Vec<_>, _>(is_first);
    let volumes = [signed_volume(&first), signed_volume(&second)];
    assert!(
        volumes[0] < 0.0 && volumes[1] > 0.0,
        "expected only the first shell inward, got the signed volumes {volumes:?}"
    );
}

#[given("a surface committed in the Model Browser")]
fn given_surface_created_with_history(world: &mut BddWorld) {
    add_facing(world, FLIPPED, 0.0, true);
}

#[given("a visually flipped surface committed in the Model Browser")]
fn given_visually_flipped_surface(world: &mut BddWorld) {
    add_facing(world, FLIPPED, 0.0, true);
    flip_drawn_side(world);
}

fn flip_drawn_side(world: &mut BddWorld) {
    let before = drawn_normal_z(world, FLIPPED);
    start_named_tool(world, REVERSE_VISUAL);
    click_panel(world, FLIPPED);
    assert_flipped(world, before);
}

fn assert_flipped(world: &BddWorld, before: f64) {
    let drawn = drawn_normal_z(world, FLIPPED);
    assert!(
        drawn * before < 0.0,
        "expected the other side in front, got {drawn} along Z after {before}"
    );
}

#[when("I reverse its visual orientation")]
fn when_reverse_visual_orientation(world: &mut BddWorld) {
    start_named_tool(world, REVERSE_VISUAL);
    click_panel(world, FLIPPED);
}

/// The new first curve is higher than the old one, thus the surface is tilted.
#[when("I edit its input curve")]
fn when_edit_input_curve(world: &mut BddWorld) {
    let row = |y: f64, z: f64| [0.0, 2.5, 5.0].map(|x| [x, y, z]);
    let curves = json!({ "uCurves": [row(0.0, 1.0), row(2.5, 0.5), row(5.0, 0.0)] });
    edit_arguments(world, FLIPPED, &curves);
}

/// The surface is one flat patch, and its own normal points up.
#[then("its visual front and back swap and its history remains")]
fn then_visual_swapped_history_remains(world: &mut BddWorld) {
    assert_flipped(world, 1.0);
    let features = list_model_features(world);
    let is_input = |name: &str| {
        features
            .iter()
            .any(|f| f.name == name && !f.kind.eq_ignore_ascii_case(BASE))
    };
    assert!(is_input(FLIPPED), "expected {FLIPPED:?} in {features:?}");
}

#[then("the rebuilt surface is still visually flipped")]
fn then_rebuilt_still_flipped(world: &mut BddWorld) {
    assert_flipped(world, 1.0);
}

/// Add a bent curve in the plane at `place` cm that is normal to `axis`.
fn add_section(world: &mut BddWorld, (name, axis, place): (&str, usize, f64)) {
    let points = [[0.0, 0.0], [1.0, 1.0], [2.0, 1.0], [3.0, 0.0]].map(|[u, v]| {
        let mut at = [0.0; 3];
        at[axis] = place;
        at[(axis + 1) % 3] = u;
        at[(axis + 2) % 3] = v;
        at
    });
    create_cv_curve(world, name, &points);
}

#[given("section curves cut along X, Y and Z")]
fn given_sections_xyz(world: &mut BddWorld) {
    for section in &SECTIONS[1..] {
        add_section(world, *section);
    }
}

#[given("two curves in planes x=0 and x=10 and one curve in plane z=5")]
fn given_two_x_one_z_sections(world: &mut BddWorld) {
    for section in [SECTIONS[0], SECTIONS[1], SECTIONS[3]] {
        add_section(world, section);
    }
}

#[when(regex = r#"^I sort (?:sections|them)$"#)]
fn when_sort_sections(world: &mut BddWorld) {
    let features = list_model_features(world);
    let sections: Vec<&str> = features.iter().map(|it| it.name.as_str()).collect();
    pick_bodies(world, &sections);
    start_named_tool(world, "Sort Sections");
    expect::status(world, &[&format!("{} curves sorted", sections.len())]);
}

/// The layer `layer` has exactly the curves `sections`.
fn assert_layer_holds(world: &BddWorld, layer: &str, sections: &[&str]) {
    let mut wanted = body_keys(world, sections);
    let mut held = find_collection(world, layer).body_keys.unwrap_or_default();
    wanted.sort_unstable();
    held.sort_unstable();
    assert_eq!(held, wanted, "bodies on the layer {layer:?}");
}

#[then("the X, Y and Z sections are placed on separate layers")]
fn then_xyz_on_separate_layers(world: &mut BddWorld) {
    let layers = ["sections_X", "sections_Y", "sections_Z"];
    for (layer, section) in layers.into_iter().zip(&SECTIONS[1..]) {
        assert_layer_holds(world, layer, &[section.0]);
    }
}

#[then("two curves are on layer sections_X and one on sections_Z")]
fn then_two_on_x_one_on_z(world: &mut BddWorld) {
    assert_layer_holds(world, "sections_X", &["SectionX1", "SectionX2"]);
    assert_layer_holds(world, "sections_Z", &["SectionZ"]);
}

#[given("a closed model with a section plane")]
fn given_closed_model_section_plane(world: &mut BddWorld) {
    add_sectioned_box(world);
}

#[given("visual clip is on with the box half clipped away")]
fn given_visual_clip_on_box(world: &mut BddWorld) {
    add_sectioned_box(world);
    clip(world);
}

#[when("I enable visual clip")]
fn when_enable_visual_clip(world: &mut BddWorld) {
    clip(world);
}

#[when("I click on the clipped half")]
fn when_click_clipped_half(world: &mut BddWorld) {
    click_hidden_half(world);
}

#[then(
    "only the part of the model on one side of the plane is drawn and the section lines remain visible"
)]
fn then_one_side_drawn_section_visible(world: &mut BddWorld) {
    assert_half_drawn(world);
}

#[then("nothing is selected")]
fn then_nothing_selected(world: &mut BddWorld) {
    assert_selection_count(world, 0);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sign_of_the_volume_tells_the_side_of_the_normals() {
        for low in SHELLS {
            let outward = signed_volume(&cube_shell(low, 2.0, true));
            assert!((outward - 6.0 * 8.0).abs() < 1e-9, "{outward}");
            let inward = signed_volume(&cube_shell(low, 2.0, false));
            assert!((inward + 6.0 * 8.0).abs() < 1e-9, "{inward}");
        }
    }
}
