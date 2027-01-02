// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::feature::freeform::{
    FORM_VERSION, FreeformCylinderSpec, FreeformPlaneSpec, FreeformRecipe, FreeformThickenOp,
};

fn cylinder(height_faces: u32, capped: bool) -> FreeformPrimitive {
    FreeformPrimitive::Cylinder(FreeformCylinderSpec {
        diameter_faces: 6,
        height_faces,
        capped,
        ..Default::default()
    })
}

fn plane() -> FreeformPrimitive {
    FreeformPrimitive::Plane(FreeformPlaneSpec::default())
}

fn numbers(primitives: Vec<FreeformPrimitive>, thickens: Vec<FreeformThickenOp>) -> CageNumbers {
    let form = FreeformDefinition::from_recipe(FreeformRecipe {
        version: FORM_VERSION,
        finished: true,
        primitives,
        thickens,
    });
    CageNumbers::of(&form.unwrap()).unwrap()
}

fn edits(vertices: &[usize], edges: &[[usize; 2]]) -> FreeformCageEdits {
    FreeformCageEdits {
        level: 2,
        vertex_offsets: vertices.iter().map(|at| (*at, [1.0, 0.0, 0.0])).collect(),
        edge_creases: edges.iter().map(|edge| (*edge, 0.5)).collect(),
    }
}

#[test]
fn an_equal_cage_keeps_all_numbers() {
    for primitive in [plane(), cylinder(1, false)] {
        let numbers = numbers(vec![primitive], Vec::new());
        assert!(!numbers.has_changed());
        let edits = edits(&[0, 8], &[[0, 1]]);
        assert_eq!(numbers.moved(&edits), edits);
    }
}

/// The old cage had 12 vertices and the present one has 24. The rings between the ends are last.
#[test]
fn an_edge_along_a_cylinder_goes_through_the_new_rings() {
    let numbers = numbers(vec![cylinder(3, false), plane()], Vec::new());
    assert!(numbers.has_changed());
    let moved = numbers.moved(&edits(&[7, 12], &[[1, 7], [6, 7], [12, 13]]));
    assert_eq!(
        moved,
        edits(&[7, 24], &[[1, 13], [13, 19], [7, 19], [6, 7], [24, 25]])
    );
}

#[test]
fn a_cap_changes_the_numbers_of_the_faces() {
    assert!(numbers(vec![cylinder(1, true)], Vec::new()).has_changed());
}

#[test]
fn both_sides_of_a_thickness_get_the_change_of_the_sheet() {
    let numbers = numbers(vec![plane(), plane()], vec![FreeformThickenOp::default()]);
    assert!(numbers.has_changed());
    let layer = numbers.parts[0].layer;
    let moved = numbers.moved(&edits(&[1, layer], &[[0, 1]]));
    let (second, other) = (2 * layer, [layer, layer + 1]);
    assert_eq!(moved, edits(&[1, layer + 1, second], &[[0, 1], other]));
}

#[test]
fn a_change_of_a_vertex_that_was_not_in_the_cage_goes_away() {
    let moved = numbers(vec![cylinder(2, false)], Vec::new()).moved(&edits(&[12], &[[0, 12]]));
    assert_eq!(moved, edits(&[], &[]));
}
