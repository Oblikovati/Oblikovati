// SPDX-License-Identifier: GPL-2.0-only
//! Assembly of definition faces into solids, sheets, and free wires.
use super::shell_nesting::nest_shells;
use crate::feature::non_parametric_base::{BrepBodyModel, BrepLumpModel};
use martensite_tkbrep::{
    brep::BRepBuilder,
    topods::{self, Compound, Edge, Face, Shape, Shell},
};
use martensite_tkernel::message::ProgressRange;
use martensite_tktopalgo::brep_builder_api::{
    BRepBuilderAPIMakeSolid, BRepBuilderAPIMakeWire, BRepBuilderAPISewing,
};

/// Assemble the lumps of a definition. One piece stays as it is; more pieces give a compound
/// (#4253, #4261). Example: `assemble_lumps(&definition, &edges, &faces, &[])?`.
pub(super) fn assemble_lumps(
    def: &BrepBodyModel,
    edges: &[Edge],
    faces: &[Face],
    cos_edges: &[Edge],
) -> Result<Shape, String> {
    let mut pieces = Vec::new();
    if def.lumps.is_empty() {
        pieces.extend(default_lump_pieces(def.solid, edges, faces)?);
    }
    for lump in &def.lumps {
        pieces.extend(lump_pieces(def.solid, lump, edges, faces)?);
    }
    for (ci, edge) in cos_edges.iter().enumerate() {
        let label = format!("definition curvesOnSurface[{ci}]");
        pieces.push(free_wire(&label, std::slice::from_ref(edge))?);
    }
    match pieces.len() {
        1 => Ok(pieces.remove(0)),
        _ => compound(&pieces),
    }
}

fn default_lump_pieces(solid: bool, edges: &[Edge], faces: &[Face]) -> Result<Vec<Shape>, String> {
    if faces.is_empty() {
        return Ok(vec![free_wire("definition wire", edges)?]);
    }
    shell_pieces(solid, &[sew_faces(faces)?])
}

fn lump_pieces(
    solid: bool,
    lump: &BrepLumpModel,
    edges: &[Edge],
    faces: &[Face],
) -> Result<Vec<Shape>, String> {
    let sewn: Vec<_> = lump
        .shells
        .iter()
        .map(|s| {
            sew_faces(
                &s.faces
                    .iter()
                    .map(|&i| faces[i as usize].clone())
                    .collect::<Vec<_>>(),
            )
        })
        .collect::<Result<_, _>>()?;
    let mut pieces = shell_pieces(solid, &sewn)?;
    for wire in &lump.wires {
        let picked: Vec<_> = wire
            .edges
            .iter()
            .map(|&i| edges[i as usize].clone())
            .collect();
        pieces.push(free_wire("definition free wire", &picked)?);
    }
    Ok(pieces)
}

fn shell_pieces(solid: bool, sewn: &[Shape]) -> Result<Vec<Shape>, String> {
    match sewn {
        shells if !solid => Ok(shells.to_vec()),
        [only] => Ok(vec![promote_solid_or_keep(only.clone())]),
        shells => nest_shells(shells),
    }
}

fn compound(pieces: &[Shape]) -> Result<Shape, String> {
    let builder = BRepBuilder::default();
    let mut compound = Compound::default();
    builder.make_compound(&mut compound);
    for piece in pieces {
        builder
            .add(&mut compound, piece)
            .map_err(|cause| cause.to_string())?;
    }
    Ok(Shape::from(compound))
}

fn free_wire(label: &str, edges: &[Edge]) -> Result<Shape, String> {
    let mut maker = BRepBuilderAPIMakeWire::new();
    for (index, edge) in edges.iter().enumerate() {
        maker
            .add_edge(edge)
            .map_err(|cause| format!("{label} edge {index}: {cause}"))?;
    }
    maker
        .wire()
        .map(Shape::from)
        .map_err(|cause| format!("{label}: {cause}"))
}

fn sew_faces(faces: &[Face]) -> Result<Shape, String> {
    if faces.len() == 1 {
        return single_face_shell(&faces[0]);
    }
    let mut sewing = BRepBuilderAPISewing::new(
        crate::tolerances::COARSE_SOLVER_TOL,
        true,
        true,
        true,
        false,
    );
    for f in faces {
        sewing
            .add(&Shape::from(f.clone()))
            .map_err(|cause| format!("definition sewing add: {cause}"))?;
    }
    sewing
        .perform(&ProgressRange::default())
        .map_err(|cause| format!("definition sewing: {cause}"))?;
    Ok(sewing.sewed_shape().clone())
}

fn single_face_shell(face: &Face) -> Result<Shape, String> {
    let builder = BRepBuilder::default();
    let mut shell = Shell::default();
    builder.make_shell(&mut shell);
    builder
        .add(&mut shell, &Shape::from(face.clone()))
        .map_err(|cause| cause.to_string())?;
    Ok(Shape::from(shell))
}

/// Make a solid of a sewn shell; a shape that is not a shell stays as it is.
/// Example: `promote_solid_or_keep(sewn)`.
pub(super) fn promote_solid_or_keep(shape: Shape) -> Shape {
    let solid = topods::shell(&shape)
        .and_then(|shell| BRepBuilderAPIMakeSolid::from_shell(&shell)?.solid());
    solid.map_or(shape, Shape::from)
}
