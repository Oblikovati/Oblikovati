// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the base feature and the mesh as API arguments (#4308).
use super::panel_parts::{operation, toggle};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        PartFeatureKind,
        panel_input::{PanelInput, PanelRequest, PanelRequestFn},
        spec::prelude::*,
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::featureargs::{KIND_CONVERT_TO_BASE_FEATURE, KIND_MESH};
use serde_json::json;

pub(super) const CONVERT_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "convert_base",
    title: "Convert to Base Feature",
    collapsed: false,
    fields: &[FieldBlueprint::Selector {
        id: "body",
        label: "Body",
        kind: SelectorKind::Body,
        min_count: 1,
        max_count: Some(1),
    }],
}];

pub(super) const MESH_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "mesh_surface",
    title: "Mesh",
    collapsed: false,
    fields: &[
        FieldBlueprint::Text {
            id: "path",
            label: "ASCII STL File",
        },
        toggle("solid", "Solid Body", false),
    ],
}];

pub(super) fn panel_request(kind: PartFeatureKind) -> Option<PanelRequestFn> {
    Some(match kind {
        PartFeatureKind::ConvertToBaseFeature => convert_request,
        PartFeatureKind::Mesh => mesh_request,
        _ => return None,
    })
}

fn convert_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({ "bodyKey": hex_key(&input.single_body("body")?), "name": "" });
    Ok(PanelRequest::feature(KIND_CONVERT_TO_BASE_FEATURE, args))
}

fn mesh_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let args = json!({ "path": input.text("path")?, "solid": input.toggle("solid")? });
    Ok(PanelRequest::feature(KIND_MESH, args))
}

/// A base feature has a copy of the body and not its source, so an edit has nothing to change.
pub(super) fn hydrate_convert(_: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    InitialPanelValues::new()
}

/// The feature has the triangles and not the file, so the panel shows no path.
pub(super) fn hydrate_mesh(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let (PartFeatureDefinition::Surfacing(mesh), Some(SurfacingOperation::MeshSurface { .. })) =
        (def, operation(def))
    else {
        return InitialPanelValues::new();
    };
    let solid = mesh.mesh_options().is_some_and(|options| options.solid);
    panel_map([("solid", PanelValue::Toggle(solid))])
}
