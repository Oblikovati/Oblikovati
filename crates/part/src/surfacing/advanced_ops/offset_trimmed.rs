// SPDX-License-Identifier: GPL-2.0-only
//! Offset of a trimmed sheet, with its trims (#4405).

use super::offset_recipe::OffsetRecipe;
use crate::{
    feature::non_parametric_base::{
        BrepBodyModel, BrepFaceModel, BrepLoopModel, BrepShellModel, BsplinePoint2,
    },
    surfacing::{SurfaceBoundaryEdge, primary_surfaces::NurbsSurfacePatch},
    tolerances::CURVE_PARAM_KNOT_TOL,
};

/// The face `face_index` of `body` as a sheet of its own, or `None` when its loops remove nothing.
/// A loop curve without U and V is refused: the full surface is not a correct replacement.
///
/// # Example
/// `let sheet = trimmed_face_sheet(&body, 0)?;`
pub fn trimmed_face_sheet(
    body: &BrepBodyModel,
    face_index: usize,
) -> Result<Option<BrepBodyModel>, String> {
    let count = body.faces.len();
    let face = body.faces.get(face_index);
    let face = face.ok_or_else(|| format!("face_index {face_index} out of range 0..{count}"))?;
    let surface = surface_of(face)?;
    if !has_effect(face, &surface)? {
        return Ok(None);
    }
    let mut sheet = surface.to_brep_body_model();
    copy_trims(face, &mut sheet.faces[0]);
    Ok(Some(sheet))
}

/// Whether the loops of a NURBS face remove a part of its surface.
///
/// # Example
/// `let has_trim = is_trimmed(&body.faces[0])?;`
pub fn is_trimmed(face: &BrepFaceModel) -> Result<bool, String> {
    has_effect(face, &surface_of(face)?)
}

/// The parts of the surface of face `face_index` as a body of their own, and the place of that face
/// among them. The other surfaces of `body` are not in the result.
///
/// # Example
/// `let (parts, place) = surface_parts(&body, 2)?;`
pub fn surface_parts(
    body: &BrepBodyModel,
    face_index: usize,
) -> Result<(BrepBodyModel, usize), String> {
    let count = body.faces.len();
    let out_of_range = || format!("face_index {face_index} out of range 0..{count}");
    let selected = body.faces.get(face_index).ok_or_else(out_of_range)?;
    let full = surface_of(selected)?.to_brep_body_model();
    let is_part = |(index, face): &(usize, &BrepFaceModel)| {
        let is_trimmed = !selected.loops.is_empty() && !face.loops.is_empty();
        *index == face_index || (is_trimmed && face.surface == selected.surface)
    };
    let parts: Vec<_> = body.faces.iter().enumerate().filter(is_part).collect();
    let place = parts.iter().position(|(index, _)| *index == face_index);
    let mut sheet = sheet_of_parts(full, parts.iter().map(|(_, face)| *face));
    let sources = parts.iter().map(|(_, face)| *face);
    copy_curves_on_surface(sources, &mut sheet);
    Ok((sheet, place.unwrap_or(0)))
}

fn copy_curves_on_surface<'a>(
    sources: impl Iterator<Item = &'a BrepFaceModel>,
    sheet: &mut BrepBodyModel,
) {
    for (part, source) in sheet.faces.iter_mut().zip(sources) {
        part.curves_on_surface.clone_from(&source.curves_on_surface);
    }
}

/// Give the one surface of `full` the trims of each of `parts`, with one shell for each part.
fn sheet_of_parts<'a>(
    mut full: BrepBodyModel,
    parts: impl Iterator<Item = &'a BrepFaceModel>,
) -> BrepBodyModel {
    let surface = full.faces.remove(0);
    full.lumps[0].shells.clear();
    for (part, number) in parts.zip(0..) {
        let mut face = surface.clone();
        copy_trims(part, &mut face);
        full.faces.push(face);
        let faces = vec![number];
        full.lumps[0].shells.push(BrepShellModel { faces });
    }
    full
}

/// Give `changed` the trims of `parts`, which has the parts of the surface before the change. The
/// trims are curves in U and V, thus they are right only when the change keeps the ranges of U and V.
///
/// # Example
/// `let body = with_trims_of(fair.to_brep_body_model(), &parts)?;`
pub fn with_trims_of(
    changed: BrepBodyModel,
    parts: &BrepBodyModel,
) -> Result<BrepBodyModel, String> {
    if parts.faces.len() == 1 && trimmed_face_sheet(parts, 0)?.is_none() {
        return Ok(changed);
    }
    let ([new], [old, ..]) = (changed.faces.as_slice(), parts.faces.as_slice()) else {
        let counts = [&changed, parts].map(|body| body.faces.len());
        return Err(format!("trims for {counts:?} faces: expected one surface"));
    };
    let [new, old] = [surface_of(new)?, surface_of(old)?].map(|it| (it.u_domain(), it.v_domain()));
    if new != old {
        return Err(format!(
            "a trimmed surface with U and V {old:?} became {new:?}: expected a surface without a \
             trim. Untrim or use a natural boundary"
        ));
    }
    Ok(sheet_of_parts(changed, parts.faces.iter()))
}

/// Refuse a change of the side `edge` when the trims of `parts` removed that side. A trim keeps its
/// place in U and V, thus the moved side would not be in the surface.
///
/// # Example
/// `refuse_trimmed_side(&parts, SurfaceBoundaryEdge::UMin)?;`
pub fn refuse_trimmed_side(parts: &BrepBodyModel, edge: SurfaceBoundaryEdge) -> Result<(), String> {
    for face in &parts.faces {
        let surface = surface_of(face)?;
        if !has_effect(face, &surface)? || keeps_side(face, &surface, edge) {
            return Ok(());
        }
    }
    Err(format!(
        "the edge {edge:?} of a trimmed surface: expected an edge that no trim removed. Untrim or \
         use a natural boundary"
    ))
}

/// Whether a loop curve is on the side `edge` for its full length.
fn keeps_side(
    face: &BrepFaceModel,
    surface: &NurbsSurfacePatch,
    edge: SurfaceBoundaryEdge,
) -> bool {
    let ((u_min, u_max), (v_min, v_max)) = (surface.u_domain(), surface.v_domain());
    let is_on = |at: &BsplinePoint2| {
        let gap = match edge {
            SurfaceBoundaryEdge::UMin => at.x - u_min,
            SurfaceBoundaryEdge::UMax => at.x - u_max,
            SurfaceBoundaryEdge::VMin => at.y - v_min,
            SurfaceBoundaryEdge::VMax => at.y - v_max,
        };
        gap.abs() <= CURVE_PARAM_KNOT_TOL
    };
    let uses = face.loops.iter().flat_map(|one| &one.uses);
    let mut curves = uses.filter_map(|one| one.pcurve.as_ref());
    curves.any(|curve| curve.poles.iter().all(is_on))
}

/// Offset a sheet from [`trimmed_face_sheet`] by `distance` cm along the normal of its surface.
/// The offset has the domain of the source, thus the trims stay valid on it.
///
/// # Example
/// `let offset = offset_trimmed_sheet(&sheet, 0.1, &OffsetRecipe::default())?;`
pub fn offset_trimmed_sheet(
    sheet: &BrepBodyModel,
    distance: f64,
    recipe: &OffsetRecipe,
) -> Result<BrepBodyModel, String> {
    let [face] = sheet.faces.as_slice() else {
        let count = sheet.faces.len();
        return Err(format!(
            "trimmed sheet with {count} faces: expected one face"
        ));
    };
    let mut offset = (recipe.offset(&surface_of(face)?, distance)?).to_brep_body_model();
    copy_trims(face, &mut offset.faces[0]);
    Ok(offset)
}

/// The curves in U and V hold the trims, thus the copy does not refer to the edges of the source.
fn copy_trims(source: &BrepFaceModel, target: &mut BrepFaceModel) {
    target.param_reversed = source.param_reversed;
    target.loops.clone_from(&source.loops);
    target.trim_stages.clone_from(&source.trim_stages);
    let stages = target.trim_stages.iter_mut();
    let earlier = stages.flat_map(|stage| &mut stage.loops);
    for trim in target.loops.iter_mut().chain(earlier) {
        trim.uses.iter_mut().for_each(|side| side.edge = 0);
    }
}

fn surface_of(face: &BrepFaceModel) -> Result<NurbsSurfacePatch, String> {
    let surface = face.surface.bspline.as_ref().ok_or_else(|| {
        let kind = &face.surface.kind;
        format!("trimmed face has surface kind {kind:?}, expected \"bspline\" with payload")
    })?;
    NurbsSurfacePatch::from_bspline_surface_model(surface).map_err(|e| e.to_string())
}

/// The trim loops of the face remove a part of the surface.
fn has_effect(face: &BrepFaceModel, surface: &NurbsSurfacePatch) -> Result<bool, String> {
    let mut on_sides = true;
    for trim in &face.loops {
        on_sides &= follows_natural_sides(trim, surface)?;
    }
    Ok(!face.loops.is_empty() && !(on_sides && face.loops.len() == 1))
}

/// Each curve of the loop lies on one natural side. A closed loop with an area that has only such
/// curves goes around the full surface, whatever number of points it has.
fn follows_natural_sides(
    trim: &BrepLoopModel,
    surface: &NurbsSurfacePatch,
) -> Result<bool, String> {
    let mut on_sides = true;
    for side in &trim.uses {
        let curve = side.pcurve.as_ref().ok_or_else(|| {
            let edge = side.edge;
            format!("trim edge {edge} has no curve in U and V, expected a curve on the surface")
        })?;
        on_sides &= lies_on_one_side(&curve.poles, surface);
    }
    Ok(on_sides)
}

fn lies_on_one_side(poles: &[BsplinePoint2], surface: &NurbsSurfacePatch) -> bool {
    let near = |a: f64, b: f64| (a - b).abs() <= CURVE_PARAM_KNOT_TOL * b.abs().max(1.0);
    let ((u0, u1), (v0, v1)) = (surface.u_domain(), surface.v_domain());
    let along_u = [v0, v1].map(|v| poles.iter().all(|pole| near(pole.y, v)));
    let along_v = [u0, u1].map(|u| poles.iter().all(|pole| near(pole.x, u)));
    along_u.into_iter().chain(along_v).any(|is_on| is_on)
}

#[cfg(test)]
#[path = "offset_trimmed_tests.rs"]
mod tests;
