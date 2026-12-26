// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Untrim Surface and Edit Mesh.
use super::{
    super::source_args::{SourceArgs, finalize_from_sources},
    KIND_EDIT_MESH, KIND_UNTRIM, MESH_TOOLS, STAGES,
};
use crate::{
    feature::{
        non_parametric_base::BrepBodyModel,
        surfacing_feature::{
            MeshFeatureOptions, SurfacingEvalOptions, SurfacingGeometryRef, SurfacingMeshKind,
            SurfacingOperation, mesh_of_body,
        },
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_refs::{
            ResolvedSurfaceInput, finalize_with_mesh_options, resolve_canonical_surface,
            single_body_refs, surface_reference,
        },
    },
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use serde_json::Value;

pub(crate) const UNTRIM_ARGS: ArgTable = ArgTable {
    text: &["surface"],
    choice: &[("stages", &["all", "last"])],
    ..NO_ARGS
};

pub(crate) const EDIT_MESH_ARGS: ArgTable = ArgTable {
    integer: &["passes", "triangles"],
    number: &["strength"],
    text: &["surface", "distance"],
    choice: &[(
        "operation",
        &["convert", "fillHoles", "smooth", "reduce", "offset"],
    )],
    ..NO_ARGS
};

fn selected_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let key = source.required("surface")?;
    resolve_canonical_surface(doc, eval, 0, key, "", &source.label("surface"))
}

/// Remove all trims, or the newest trim, of the selected face.
pub(crate) fn add_untrim(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_UNTRIM;
    let source = SourceArgs { args, kind };
    let last_only = match source.text("stages") {
        None => false,
        Some(_) => source.choice("stages", STAGES)? == "last",
    };
    let surface = selected_surface(doc, eval, source)?;
    let refs = single_body_refs(surface.geom_ref.clone());
    let trimmed = trimmed_face(surface);
    let (body, face_index) =
        trimmed.ok_or_else(|| wire_err(source.label("surface"), "a trimmed NURBS surface"))?;
    let operation = SurfacingOperation::UntrimSurface {
        body: Box::new(body),
        face_index,
        last_only,
    };
    let options = SurfacingEvalOptions::default();
    finalize_from_sources(doc, kind, operation, refs, (None, options))
}

/// The body and the place of the selected face, when the face has a trim.
fn trimmed_face(surface: ResolvedSurfaceInput) -> Option<(BrepBodyModel, usize)> {
    let place = match &surface.geom_ref {
        Some(SurfacingGeometryRef::SurfaceBody { face_index, .. }) => *face_index,
        _ => 0,
    };
    let body = surface.body?;
    let is_trimmed = !body.faces.get(place)?.loops.is_empty();
    is_trimmed.then_some((body, place))
}

/// Make a mesh from a surface, or a changed mesh from a mesh.
pub(crate) fn add_edited_mesh(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_EDIT_MESH;
    let source = SourceArgs { args, kind };
    let (mesh_kind, iterations, factor) = mesh_settings(doc, source)?;
    let selector = SurfacingEntityRef {
        reference_key: source.required("surface")?.to_owned(),
        ..Default::default()
    };
    let label = source.label("surface");
    let surface = surface_reference(doc, eval, &selector, &label)?;
    let mesh = mesh_of_body(&doc.to_eval_snapshot(), &surface, doc.first_rolled_back());
    let operation = SurfacingOperation::MeshSurface {
        kind: mesh_kind,
        mesh: mesh.map_err(|cause| wire_err(label, cause))?,
        iterations,
        factor,
    };
    let refs = single_body_refs(Some(surface));
    finalize_with_mesh_options(doc, kind, operation, refs, MeshFeatureOptions::default())
}

type MeshSettings = (SurfacingMeshKind, u32, f64);

fn mesh_settings(doc: &PartDocument, source: SourceArgs<'_>) -> Result<MeshSettings, DomainError> {
    let only = |used: &[&str]| source.only(&[&["surface", "operation"], used].concat());
    match source.choice("operation", MESH_TOOLS)? {
        "smooth" => {
            only(&["passes", "strength"])?;
            let passes = count(source, "passes", 3)?;
            Ok((SurfacingMeshKind::MeshSmooth, passes, strength(source)?))
        }
        "reduce" => {
            only(&["triangles"])?;
            let triangles = count(source, "triangles", 100)?;
            Ok((SurfacingMeshKind::MeshReduce, triangles, 0.0))
        }
        "offset" => {
            only(&["distance"])?;
            let distance = source.length(doc, "distance")?;
            Ok((SurfacingMeshKind::MeshOffset, 0, distance))
        }
        "fillHoles" => only(&[]).map(|()| (SurfacingMeshKind::MeshHoleFill, 0, 0.0)),
        _ => only(&[]).map(|()| (SurfacingMeshKind::NurbsToMesh, 0, 0.0)),
    }
}

fn count(source: SourceArgs<'_>, key: &str, default: usize) -> Result<u32, DomainError> {
    let count = source.count(key, default)?;
    let label = format!("{} {count}", source.label(key));
    u32::try_from(count).map_err(|cause| wire_err(label, cause))
}

/// The part of the distance to the smooth shape that a vertex moves in one pass.
fn strength(source: SourceArgs<'_>) -> Result<f64, DomainError> {
    let given = source.args.get("strength").and_then(Value::as_f64);
    let strength = given.unwrap_or(0.5);
    let label = format!("{} {strength}", source.label("strength"));
    match strength > 0.0 && strength < 1.0 {
        true => Ok(strength),
        false => Err(wire_err(label, "more than 0 and less than 1")),
    }
}
