// SPDX-License-Identifier: GPL-2.0-only
//! Shells from the faces that stay in a surface body (#4405).
//!
//! A shell is connected. The faces that stay can be several surfaces that have no common edge, thus
//! each connected group of them becomes a shell of its own.
use super::*;
use martensite_tkbrep::{
    brep::BRepBuilder,
    topexp,
    topods::{Compound, Shell},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use std::collections::BTreeSet;

/// One shell for connected `faces`, or a compound with a shell for each connected group.
///
/// Example: `let body = shells_of_faces(&kept)?;`
pub(super) fn shells_of_faces(faces: &[Shape]) -> Result<Shape, String> {
    let mut shells = Vec::new();
    for group in connected_groups(faces)? {
        shells.push(shell_of(group.into_iter().map(|index| &faces[index]))?);
    }
    if shells.len() == 1 {
        return Ok(shells.remove(0));
    }
    let (builder, mut compound) = (BRepBuilder::default(), Compound::default());
    builder.make_compound(&mut compound);
    for shell in &shells {
        let added = builder.add(&mut compound, shell);
        added.map_err(|cause| format!("compound of {} shells: {cause}", shells.len()))?;
    }
    Ok(compound.into_shape())
}

fn shell_of<'a>(faces: impl Iterator<Item = &'a Shape>) -> Result<Shape, String> {
    let (builder, mut shell) = (BRepBuilder::default(), Shell::default());
    builder.make_shell(&mut shell);
    for face in faces {
        let added = builder.add(&mut shell, face);
        added.map_err(|cause| format!("shell from the remaining faces: {cause}"))?;
    }
    Ok(shell.into_shape())
}

/// The faces of each group in the order of `faces`; two faces with a common edge are in one group.
fn connected_groups(faces: &[Shape]) -> Result<Vec<Vec<usize>>, String> {
    let mut edges = IndexedMapOfShape::default();
    let mut groups: Vec<(Vec<usize>, BTreeSet<usize>)> = Vec::new();
    for (index, face) in faces.iter().enumerate() {
        let own = edge_numbers(face, &mut edges)?;
        let touches = |group: &mut (Vec<usize>, BTreeSet<usize>)| !group.1.is_disjoint(&own);
        let joined: Vec<_> = groups.extract_if(.., touches).collect();
        let mut group = (vec![index], own);
        for (members, sides) in joined {
            group.0.extend(members);
            group.1.extend(sides);
        }
        group.0.sort_unstable();
        groups.push(group);
    }
    let mut groups: Vec<_> = groups.into_iter().map(|(members, _)| members).collect();
    groups.sort_unstable();
    Ok(groups)
}

/// The numbers of the edges of `face` in the map of all edges.
fn edge_numbers(face: &Shape, edges: &mut IndexedMapOfShape) -> Result<BTreeSet<usize>, String> {
    let mut own = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Edge, &mut own).map_err(|c| c.to_string())?;
    let mut numbers = BTreeSet::new();
    for index in 1..=own.extent() {
        let edge = own.find_key(index).map_err(|cause| cause.to_string())?;
        numbers.insert(edges.add(edge.clone()));
    }
    Ok(numbers)
}
