// SPDX-License-Identifier: GPL-2.0-only
//! What the panel tells about the sources of mesh curves that exist.
use crate::{
    document::PartDocument,
    feature::{
        FeatureId,
        part::PartFeatureDefinition,
        surfacing_feature::{MeshCurveTool, SurfacingFeatureDefinition},
    },
};

/// The direction, the source curves and the meshes of the feature `id`. Other features give no
/// line.
///
/// Example: `let lines = source_lines(doc, id); // "Direction: 0.000, 0.000, -1.000"`
pub(crate) fn source_lines(doc: &PartDocument, id: FeatureId) -> Vec<String> {
    let Some((made, tool)) = mesh_tool(doc, id) else {
        return Vec::new();
    };
    let name = |id: FeatureId| Some(doc.features().get(id).ok()?.name().to_owned());
    let refs = made.input_refs();
    let curves = refs.sketch_curve_refs.iter();
    let curves = curves.filter_map(|it| Some(format!("Curve: {}", name(it.bound_feature_id()?)?)));
    let meshes = refs.body_refs.iter();
    let meshes = meshes.filter_map(|it| Some(format!("Mesh: {}", name(it.bound_feature_id()?)?)));
    way_line(tool)
        .into_iter()
        .chain(curves)
        .chain(meshes)
        .collect()
}

fn mesh_tool(
    doc: &PartDocument,
    id: FeatureId,
) -> Option<(&SurfacingFeatureDefinition, &MeshCurveTool)> {
    match doc.features().get(id).ok()?.definition() {
        PartFeatureDefinition::Surfacing(made) => Some((made, made.mesh_curve_tool()?)),
        _ => None,
    }
}

fn way_line(tool: &MeshCurveTool) -> Option<String> {
    let (label, numbers) = match tool {
        MeshCurveTool::ProjectAlong { direction } => ("Direction", direction),
        MeshCurveTool::ProjectFrom { eye } => ("Eye", eye),
        _ => return None,
    };
    // The sum with zero removes the sign of a negative zero.
    let [x, y, z] = numbers.map(|part| part + 0.0);
    Some(format!("{label}: {x:.3}, {y:.3}, {z:.3}"))
}
