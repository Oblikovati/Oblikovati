// SPDX-License-Identifier: GPL-2.0-only
//! The empty spaces in solids, and the solids that other solids hide (#4433).

use crate::{kernel::overlap::have_separate_bounds, tolerances::CONFUSION_TOL};
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topexp::Explorer,
    topods::{self, Compound, Shape, Solid},
};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::top_abs::{ShapeEnum, State};
use martensite_tktopalgo::brep_class3d::{BRepClass3d, BRepClass3dSolidClassifier};

/// The same solids with their outer shell only. Example: `fill_voids(&hollow_ball)?`.
pub(crate) fn fill_voids(shape: &Shape) -> Result<Shape, String> {
    filled(shape).map_err(|cause| format!("fill internal voids: {cause}"))
}

fn filled(shape: &Shape) -> Result<Shape, Failure> {
    let solids = parts_of(shape, ShapeEnum::Solid)?;
    let shells = parts_of(shape, ShapeEnum::Shell)?;
    // Without a second shell in one solid there is no void, and the shape keeps its identity.
    if shells.len() <= solids.len() {
        return Ok(shape.clone());
    }
    let mut full = Vec::with_capacity(solids.len());
    for solid in solids {
        full.push(outer_solid(&topods::solid(&solid)?)?);
    }
    if let [one] = full.as_slice() {
        return Ok(one.clone());
    }
    group_solids(&full)
}

fn group_solids(solids: &[Shape]) -> Result<Shape, Failure> {
    let (builder, mut group) = (BRepBuilder::default(), Compound::default());
    builder.make_compound(&mut group);
    for solid in solids {
        builder.add(&mut group, solid)?;
    }
    Ok(Shape::from(group))
}

fn outer_solid(solid: &Solid) -> Result<Shape, Failure> {
    let outer = BRepClass3d::outer_shell(solid)?;
    let builder = BRepBuilder::default();
    let mut full = Solid::default();
    builder.make_solid(&mut full);
    builder.add(&mut full, &outer)?;
    Ok(Shape::from(full))
}

fn parts_of(shape: &Shape, kind: ShapeEnum) -> Result<Vec<Shape>, Failure> {
    let found = Explorer::new(shape, kind, ShapeEnum::Shape)?;
    Ok(found.collect())
}

/// Each vertex of `inner` is in the material or in a closed space of `outer`, thus nobody sees
/// `inner` from outside. Example: `is_hidden_in(&core, &case)?`.
pub(crate) fn is_hidden_in(inner: &Shape, outer: &Shape) -> Result<bool, String> {
    if have_separate_bounds(inner, outer)? {
        return Ok(false);
    }
    let hidden = all_vertices_inside(inner, &fill_voids(outer)?);
    hidden.map_err(|cause| format!("internal part: {cause}"))
}

fn all_vertices_inside(inner: &Shape, outer: &Shape) -> Result<bool, Failure> {
    let vertices = parts_of(inner, ShapeEnum::Vertex)?;
    let mut classifier = BRepClass3dSolidClassifier::with_shape(outer)?;
    for vertex in &vertices {
        let point = BRepTool::pnt(&topods::vertex(vertex)?)?;
        classifier.perform(&point, CONFUSION_TOL)?;
        if classifier.state() != State::In {
            return Ok(false);
        }
    }
    Ok(!vertices.is_empty())
}
