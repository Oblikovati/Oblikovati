// SPDX-License-Identifier: GPL-2.0-only
//! Closed shells of one lump as solids with voids.
//!
//! A definition lists the shells of a lump but does not name the outer one. The nesting depth
//! tells: a shell at an even depth holds material, a shell at an odd depth is a void in it.
use super::definition_lumps::promote_solid_or_keep;
use crate::tolerances::CONFUSION_TOL;
use martensite_tkbrep::{
    brep::{BRepBuilder, BRepTool},
    topexp::Explorer,
    topods::{self, Shape, Solid},
};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::top_abs::{ShapeEnum, State};
use martensite_tktopalgo::{
    brep_class3d::BRepClass3dSolidClassifier, brep_lib::orient_closed_solid,
};

/// Join each void with the solid around it. Example: `nest_shells(&[outer, void])?.len() == 1`.
pub(super) fn nest_shells(sewn: &[Shape]) -> Result<Vec<Shape>, String> {
    let mut pieces = Vec::new();
    let mut closed = Vec::new();
    for shape in sewn {
        let piece = promote_solid_or_keep(shape.clone());
        match outward_solid(&piece).map_err(text)? {
            Some(solid) => closed.push(solid),
            None => pieces.push(piece),
        }
    }
    let around = containment(&closed)?;
    let depth = |index: usize| around[index].iter().filter(|inside| **inside).count();
    for outer in (0..closed.len()).filter(|index| depth(*index) % 2 == 0) {
        let voids = (0..closed.len())
            .filter(|inner| around[*inner][outer] && depth(*inner) == depth(outer) + 1)
            .map(|inner| &closed[inner]);
        pieces.push(hollow_solid(&closed[outer], voids).map_err(text)?);
    }
    Ok(pieces)
}

/// The solid of a closed shell with its material inside, or nothing for an open shell.
fn outward_solid(piece: &Shape) -> Result<Option<Solid>, Failure> {
    let Ok(mut solid) = topods::solid(piece) else {
        return Ok(None);
    };
    if !BRepTool::is_closed(&shell_of(&solid)?)? {
        return Ok(None);
    }
    Ok(orient_closed_solid(&mut solid)?.then_some(solid))
}

fn shell_of(solid: &Solid) -> Result<Shape, Failure> {
    let shells = Explorer::new(solid, ShapeEnum::Shell, ShapeEnum::Shape)?;
    Ok(shells.current().clone())
}

/// Row i, column j: shell i is inside solid j.
fn containment(solids: &[Solid]) -> Result<Vec<Vec<bool>>, String> {
    let row = |inner: usize| {
        let contains =
            |outer: usize| Ok(outer != inner && is_inside(&solids[inner], &solids[outer])?);
        (0..solids.len()).map(contains).collect()
    };
    (0..solids.len()).map(row).collect()
}

/// Shells of one body do not cross, so the first vertex off the boundary decides.
fn is_inside(inner: &Solid, outer: &Solid) -> Result<bool, String> {
    let mut classifier = BRepClass3dSolidClassifier::with_shape(outer).map_err(text)?;
    let vertices = Explorer::new(inner, ShapeEnum::Vertex, ShapeEnum::Shape).map_err(text)?;
    for vertex in vertices {
        let vertex = topods::vertex(&vertex).map_err(text)?;
        let point = BRepTool::pnt(&vertex).map_err(text)?;
        classifier.perform(&point, CONFUSION_TOL).map_err(text)?;
        match classifier.state() {
            State::In => return Ok(true),
            State::Out => return Ok(false),
            State::On | State::Unknown => {}
        }
    }
    Ok(false)
}

fn hollow_solid<'a>(
    outer: &Solid,
    voids: impl Iterator<Item = &'a Solid>,
) -> Result<Shape, Failure> {
    let builder = BRepBuilder::default();
    let mut solid = Solid::default();
    builder.make_solid(&mut solid);
    builder.add(&mut solid, &shell_of(outer)?)?;
    for inner in voids {
        builder.add(&mut solid, &shell_of(inner)?.reversed())?;
    }
    Ok(Shape::from(solid))
}

fn text(cause: Failure) -> String {
    cause.to_string()
}
