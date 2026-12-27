// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Fit Mesh Face.
use super::{KIND_FIT_MESH_FACE, face_type};
use crate::{
    feature::fit_mesh_face::{FitMeshFaceDefinition, FitMeshFaceRecipe, FitMeshFaceType},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        feature_args::{named_arg, optional_index_arg, positive_length},
        selection::{BodySelection, face_selection, find_body_by_key},
        spec::prelude::*,
    },
};

const TYPES: &[&str] = &["automatic", "plane", "cylinder", "cone", "sphere"];

pub(crate) const ARGS: ArgTable = ArgTable {
    integer: &["brushSize"],
    text: &["tolerance"],
    list: &["facetRefs"],
    choice: &[("faceType", TYPES)],
    ..NO_ARGS
};

fn fit_tolerance_cm(doc: &PartDocument, v: &Value) -> Result<f64, DomainError> {
    let tolerance = positive_length(doc, v, "tolerance", KIND_FIT_MESH_FACE)?;
    tolerance
        .resolve(doc.parameters())
        .map_err(|cause| wire_err(format!("{KIND_FIT_MESH_FACE} tolerance"), cause))
}

fn build_fit_recipe(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<FitMeshFaceRecipe, DomainError> {
    let tolerance_cm = fit_tolerance_cm(doc, v)?;
    let brush_size = brush_size(v)?;
    let BodySelection { body, keys } = facets(doc, eval, v, (brush_size, tolerance_cm))?;
    Ok(FitMeshFaceRecipe {
        version: 1,
        target_body: body,
        facets: keys,
        face_type: selected_type(v)?,
        brush_size,
        tolerance_cm,
    })
}

/// Fit one surface to the selected facets, or to the flat area around one selected facet.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let recipe = build_fit_recipe(doc, eval, v)?;
    let fit = FitMeshFaceDefinition::from_recipe(recipe)
        .map_err(|cause| wire_err(KIND_FIT_MESH_FACE, cause))?;
    let def = PartFeatureDefinition::FitMeshFace(Box::new(fit));
    Ok((json_name(v, "Surface"), def))
}

fn selected_type(v: &Value) -> Result<FitMeshFaceType, DomainError> {
    let names: Vec<_> = TYPES.iter().map(|name| (*name, *name)).collect();
    let name = named_arg(v, "faceType", &names, KIND_FIT_MESH_FACE)?;
    face_type(name).ok_or_else(|| wire_err(format!("faceType {name:?}"), TYPES.join(", ")))
}

fn brush_size(v: &Value) -> Result<u32, DomainError> {
    let size = optional_index_arg(v, "brushSize")?.unwrap_or(1);
    let refuse = || wire_err(format!("brushSize {size}"), "a number of 1 or more");
    let size = u32::try_from(size).map_err(|_| refuse())?;
    if size == 0 { Err(refuse()) } else { Ok(size) }
}

/// The brush adds the adjacent coplanar facets of one facet; a longer selection stays as it is.
fn facets(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    (brush_size, tolerance_cm): (u32, f64),
) -> Result<BodySelection, DomainError> {
    let refs: Option<Vec<String>> = serde_json::from_value(v["facetRefs"].clone())
        .map_err(|cause| wire_err("facetRefs", cause))?;
    let keys = decode_wire_refs(refs.as_deref(), "facetRefs")?;
    let part = eval.evaluate(doc)?;
    let mut picked = face_selection(&part, keys, None, "facetRefs")?;
    if let [seed] = picked.keys.as_slice() {
        let body = find_body_by_key(&part, &picked.body, "facetRefs")?;
        let (scope, guid) = (part.scope(), part.document_guid());
        let area = body.expand_mesh_brush_facets(scope, guid, seed, brush_size, tolerance_cm);
        picked.keys = area.map_err(|cause| wire_err("facetRefs", cause))?;
    }
    Ok(picked)
}
