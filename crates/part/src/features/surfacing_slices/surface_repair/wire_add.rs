// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Untrim Surface and Edit Mesh.
use super::{
    super::source_args::{SourceArgs, finalize_from_sources, selected_body},
    KIND_EDIT_MESH, KIND_UNTRIM, OFFSET_OUTPUTS, QUALITIES, STAGES, bridge, cut,
    mesh_tools::{API_NAMES, BOUNDARIES, INTERSECT, MESH_TOOLS},
    panel::BORDERS,
    position,
    reduce::{self, ReduceLimit},
    smooth, subset,
    wire_inputs::tool_inputs,
};
use crate::surfacing::mesh::{TriangleMesh, joined_meshes};
use crate::{
    feature::{
        non_parametric_base::BrepBodyModel,
        surfacing_feature::{
            FLAT_PATCH, MeshToolInputs, OFFSET_SHELL, SurfacingEvalOptions, SurfacingGeometryRef,
            SurfacingInputRefs, SurfacingMeshKind, SurfacingOperation, mesh_of_body,
        },
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
        wire_surfacing_refs::{
            ResolvedSurfaceInput, finalize_with_mesh_options, live_sources,
            resolve_canonical_surface, single_body_refs, surface_reference,
        },
    },
};
use oblikovati_api::wire::featureargs;
use serde_json::Value;
use std::collections::BTreeSet;

pub(crate) const UNTRIM_ARGS: ArgTable = ArgTable {
    choice: &[("stages", &["all", "last"])],
    ..ArgTable::of(fields_of::<featureargs::Untrim>)
};

pub(crate) const EDIT_MESH_ARGS: ArgTable = ArgTable {
    choice: &[
        ("operation", API_NAMES),
        ("output", &["solid", "offset"]),
        ("quality", &["faired", "flat"]),
    ],
    limited: &[
        ("edgeDistance", &[]),
        ("samplingFactor", &["0"]),
        ("createFillet", &["false"]),
        ("filletType", &[]),
    ],
    ..ArgTable::of(fields_of::<featureargs::EditMesh>)
};

fn selected_surface(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<ResolvedSurfaceInput, DomainError> {
    let key = source.required("surface")?;
    resolve_canonical_surface(doc, eval, 0, key, "", &source.label("surface"))
}

fn untrim_operation(
    surface: ResolvedSurfaceInput,
    source: SourceArgs<'_>,
    last_only: bool,
) -> Result<SurfacingOperation, DomainError> {
    let (body, face_index) = trimmed_face(surface)
        .ok_or_else(|| wire_err(source.label("surface"), "a trimmed NURBS surface"))?;
    Ok(SurfacingOperation::UntrimSurface {
        body: Box::new(body),
        face_index,
        last_only,
    })
}

/// Remove all trims, or the newest trim, of the selected face.
pub(crate) fn add_untrim(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let source = SourceArgs {
        args,
        kind: KIND_UNTRIM,
    };
    let last_only = source.text("stages").is_some() && source.choice("stages", STAGES)? == "last";
    let surface = selected_surface(doc, eval, source)?;
    let refs = single_body_refs(surface.geom_ref.clone());
    let op = untrim_operation(surface, source, last_only)?;
    let opts = (None, SurfacingEvalOptions::default());
    finalize_from_sources((doc, eval), KIND_UNTRIM, op, refs, opts)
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
    let source = mesh_source(args);
    let (op, refs) = mesh_operation(doc, eval, source)?;
    let made = finalize_with_mesh_options(doc, KIND_EDIT_MESH, op, refs, Default::default())?;
    cut::with_source(source, made)
}

fn mesh_operation(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
) -> Result<(SurfacingOperation, SurfacingInputRefs), DomainError> {
    let (kind, iterations, factor) = mesh_settings(doc, source)?;
    let (mut body_refs, mesh) = mesh_targets(doc, eval, source, kind)?;
    let (inputs, curves) = match kind {
        SurfacingMeshKind::MeshCut => cut::cut_inputs(doc, eval, source)?,
        SurfacingMeshKind::MeshPosition => {
            let inputs = position::inputs(doc, eval, (source, &mesh), &mut body_refs)?;
            (inputs, Vec::new())
        }
        _ => (tool_inputs(doc, source, (kind, &mesh))?, Vec::new()),
    };
    Ok((
        mesh_tool_operation((kind, iterations, factor), mesh, inputs),
        mesh_refs(body_refs, curves),
    ))
}

fn mesh_tool_operation(
    (kind, iterations, factor): MeshSettings,
    mesh: TriangleMesh,
    inputs: MeshToolInputs,
) -> SurfacingOperation {
    SurfacingOperation::MeshSurface {
        kind,
        mesh,
        iterations,
        factor,
        inputs,
    }
}

fn mesh_refs(
    body_refs: Vec<SurfacingGeometryRef>,
    sketch_curve_refs: Vec<SurfacingGeometryRef>,
) -> SurfacingInputRefs {
    SurfacingInputRefs {
        sketch_curve_refs,
        body_refs,
        ..Default::default()
    }
}

fn mesh_source(args: &Value) -> SourceArgs<'_> {
    let kind = KIND_EDIT_MESH;
    SourceArgs { args, kind }
}

/// The selected meshes, and one mesh with all of their triangles.
fn mesh_targets(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    kind: SurfacingMeshKind,
) -> Result<(Vec<SurfacingGeometryRef>, TriangleMesh), DomainError> {
    let keys = mesh_keys(kind, source)?;
    let found = keys
        .iter()
        .map(|key| resolve_mesh_target(doc, eval, (source, "surface"), key));
    let found = found.collect::<Result<Vec<_>, _>>()?;
    let (surfaces, meshes): (Vec<_>, Vec<_>) = found.into_iter().unzip();
    // Each triangle of a mesh is a face, thus two keys can be on one mesh (#4405).
    let is_twice = |(at, mesh): (usize, &TriangleMesh)| meshes[..at].contains(mesh);
    if meshes.iter().enumerate().any(is_twice) {
        let label = format!("{} {keys:?}", source.label("surfaces"));
        return Err(wire_err(label, "two or more different meshes"));
    }
    Ok((surfaces, joined_meshes(&meshes)))
}

/// The selected meshes: two or more for a merge, and one for each other operation.
fn mesh_keys(kind: SurfacingMeshKind, source: SourceArgs<'_>) -> Result<Vec<String>, DomainError> {
    if kind == SurfacingMeshKind::MeshBridge {
        return bridge::mesh_keys(source);
    }
    if kind != SurfacingMeshKind::MeshMerge {
        return Ok(vec![source.required("surface")?.to_owned()]);
    }
    let given = source.args.get("surfaces").and_then(Value::as_array);
    let keys = given.into_iter().flatten().filter_map(Value::as_str);
    let keys: BTreeSet<String> = keys.map(str::to_owned).collect();
    match keys.len() {
        0 | 1 => Err(wire_err(
            format!("{} {keys:?}", source.label("surfaces")),
            "two or more different meshes",
        )),
        _ => Ok(keys.into_iter().collect()),
    }
}

/// The reference and the mesh of the body `key`, which is the argument `name`.
///
/// Example: `let (reference, mesh) = resolve_mesh_target(doc, eval, (source, "target"), key)?;`
pub(super) fn resolve_mesh_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (source, name): (SourceArgs<'_>, &str),
    key: &str,
) -> Result<(SurfacingGeometryRef, TriangleMesh), DomainError> {
    let selector = selected_body(key);
    let label = source.label(name);
    let surface = surface_reference(doc, eval, &selector, &label)?;
    let sources = live_sources(doc, eval)?;
    let mesh = mesh_of_body(&sources, &surface, doc.first_rolled_back())
        .map_err(|cause| wire_err(label, cause))?;
    Ok((surface, mesh))
}

type MeshSettings = (SurfacingMeshKind, u32, f64);

fn only_mesh_keys(source: SourceArgs<'_>, used: &[&str]) -> Result<(), DomainError> {
    source.only(&[&["surface", "operation"], used].concat())
}

fn smooth_settings(source: SourceArgs<'_>) -> Result<MeshSettings, DomainError> {
    only_mesh_keys(source, smooth::KEYS)?;
    Ok((
        SurfacingMeshKind::MeshSmooth,
        count(source, "passes", 3)?,
        strength(source)?,
    ))
}

fn reduce_settings(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<MeshSettings, DomainError> {
    only_mesh_keys(source, &["triangles", "deviation", "percent"])?;
    let (count, deviation) = match reduce::limit(doc, source)? {
        ReduceLimit::Triangles(count) => (count, 0.0),
        ReduceLimit::Deviation(most) | ReduceLimit::Percent(_, most) => (0, most),
    };
    Ok((SurfacingMeshKind::MeshReduce, count, deviation))
}

fn offset_settings(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<MeshSettings, DomainError> {
    only_mesh_keys(source, &["distance", "output"])?;
    // A recipe from before has no output, and makes the offset surface.
    let is_solid =
        source.text("output").is_some() && source.choice("output", OFFSET_OUTPUTS)? == "solid";
    Ok((
        SurfacingMeshKind::MeshOffset,
        if is_solid { OFFSET_SHELL } else { 0 },
        source.length(doc, "distance")?,
    ))
}

/// A recipe from before has no size and no quality: each hole is filled, and the patch is faired.
fn fill_settings(source: SourceArgs<'_>) -> Result<MeshSettings, DomainError> {
    only_mesh_keys(source, &["quality", "holeSize"])?;
    let is_flat =
        source.text("quality").is_some() && source.choice("quality", QUALITIES)? == "flat";
    Ok((
        SurfacingMeshKind::MeshHoleFill,
        count(source, "holeSize", 0)?,
        if is_flat { FLAT_PATCH } else { 0.0 },
    ))
}

/// The largest distance in cm between the vertices that become one vertex.
fn gap_settings(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    (kind, default_cm): (SurfacingMeshKind, f64),
) -> Result<MeshSettings, DomainError> {
    only_mesh_keys(source, &["tolerance"])?;
    Ok((kind, 0, above_zero(doc, source, ("tolerance", default_cm))?))
}

/// A length in cm that is not zero, or `default_cm` when the request does not have it.
pub(super) fn above_zero(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    (key, default_cm): (&str, f64),
) -> Result<f64, DomainError> {
    let length = source.length_or(doc, key, default_cm)?;
    match length > 0.0 {
        true => Ok(length),
        false => Err(wire_err(
            format!("{} {length} cm", source.label(key)),
            "more than 0",
        )),
    }
}

fn patch_settings(doc: &PartDocument, source: SourceArgs<'_>) -> Result<MeshSettings, DomainError> {
    only_mesh_keys(source, &["maxEdgeLength", "tolerance", BORDERS])?;
    let longest = above_zero(doc, source, ("maxEdgeLength", 1.0))?;
    Ok((SurfacingMeshKind::MeshPatch, 0, longest))
}

fn mesh_settings(doc: &PartDocument, source: SourceArgs<'_>) -> Result<MeshSettings, DomainError> {
    match source.choice("operation", MESH_TOOLS)? {
        "smooth" => smooth_settings(source),
        "reduce" => reduce_settings(doc, source),
        "offset" => offset_settings(doc, source),
        "fillHoles" => fill_settings(source),
        "weld" => gap_settings(doc, source, (SurfacingMeshKind::MeshWeld, 0.001)),
        "stitch" => gap_settings(doc, source, (SurfacingMeshKind::MeshStitch, 0.05)),
        "patch" => patch_settings(doc, source),
        BOUNDARIES | INTERSECT => Err(wire_err(
            source.label("operation"),
            format!("one of {API_NAMES:?}, because cvCurve makes the curves"),
        )),
        operation => settings_without_numbers(source, operation),
    }
}

const REPAIR_KEYS: &[&str] = &["onlyCheck", "checkFolded", "checkCrossings"];

fn settings_without_numbers(
    source: SourceArgs<'_>,
    operation: &str,
) -> Result<MeshSettings, DomainError> {
    use SurfacingMeshKind as K;
    let (kind, keys) = operation_keys(operation);
    match kind {
        // These two can have several meshes.
        K::MeshMerge | K::MeshBridge => source.only(keys)?,
        _ => only_mesh_keys(source, keys)?,
    }
    Ok((kind, 0, 0.0))
}

/// The operation without numbers, and the arguments that it reads.
fn operation_keys(operation: &str) -> (SurfacingMeshKind, &'static [&'static str]) {
    use SurfacingMeshKind as K;
    match operation {
        "merge" => (K::MeshMerge, &["surfaces", "operation"]),
        bridge::BRIDGE => (K::MeshBridge, bridge::KEYS),
        position::POSITION => (K::MeshPosition, position::KEYS),
        "reverse" => (K::MeshReverse, &["component", "near"]),
        "repair" => (K::MeshRepair, REPAIR_KEYS),
        cut::CUT => (K::MeshCut, cut::KEYS),
        subset::SUBSET => (K::MeshSubset, subset::KEYS),
        subset::DELETE_REGION => (K::MeshSubset, &["region"]),
        _ => (K::NurbsToMesh, &[]),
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
