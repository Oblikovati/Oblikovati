// SPDX-License-Identifier: GPL-2.0-only
//! Mesh Subset: the selected triangles become a mesh of their own, or go away (#4405).
use super::{
    KIND_EDIT_MESH,
    cut::{KEEP_ORIGINAL, PIECE},
    region_fields as region,
};
use crate::{
    feature::surfacing_feature::{BOTH_PIECES, MeshToolInputs},
    features::{
        field::{note, toggle},
        panel_input::{PanelInput, PanelRequest},
        spec::{InitialPanelValues, prelude::*},
        surfacing_slices::source_args::SourceArgs,
    },
    surfacing::mesh::{TriangleMesh, region_triangles},
};
use oblikovati_command_core::PanelControlSpec;
use serde_json::{Value, json};

pub(super) const SUBSET: &str = "subset";
/// The user wants only the rest of the mesh. It has no control, because a button sets it.
const DELETES: &str = "deletesRegion";
const INVISIBLE: &str = "makeInvisible";
const DELETE: &str = PanelControlSpec::ACCEPT_DELETE;

/// A row that shows the size of the selection.
const SELECTED: &str = "selectedTriangles";
pub(super) const RESULTS: &[&str] = &[SELECTED];

pub(super) const FIELDS: &[&str] = &[
    region::REGION,
    SELECTED,
    INVISIBLE,
    region::MODE,
    region::ANGLE,
    region::BRUSH,
    "select",
    "growOnce",
    "growAll",
    "invert",
    "clearRegion",
    DELETE,
];
pub(super) const DELETE_REGION: &str = "delete";
/// The fields of the operation that only removes the region.
pub(super) const DELETE_FIELDS: &[&str] = &[
    region::REGION,
    region::MODE,
    region::ANGLE,
    region::BRUSH,
    "select",
    "growOnce",
    "growAll",
    "invert",
    "clearRegion",
];
pub(super) const KEYS: &[&str] = &[region::REGION, PIECE, KEEP_ORIGINAL];

pub(super) const ROWS: &[FieldBlueprint] = &[
    note(SELECTED, "Selected triangles"),
    toggle(INVISIBLE, "Make subsets invisible", false),
    toggle(DELETES, "Delete the region", false),
    FieldBlueprint::Button {
        id: "clearRegion",
        label: "Reset",
        press: region::clear,
    },
    FieldBlueprint::Button {
        id: DELETE,
        label: "Delete",
        press: |values| {
            values.insert(DELETES.into(), PanelValue::Toggle(true));
        },
    },
];

/// Two features for a new subset, and one for a region that goes away. An edit makes the one part of
/// its feature again.
pub(super) fn request(
    input: &mut PanelInput<'_>,
    surface: Value,
) -> Result<PanelRequest, DomainError> {
    input.required_picks(region::REGION)?;
    let mut args = json!({ "operation": SUBSET, "surface": surface });
    region::add_region(input, &mut args)?;
    let part = |piece: usize, keeps: bool| {
        let mut args = args.clone();
        (args[PIECE], args[KEEP_ORIGINAL]) = (json!(piece), json!(keeps));
        PanelRequest::feature(KIND_EDIT_MESH, args)
    };
    if let Some((piece, keeps)) = super::cut::own_piece(input)? {
        return Ok(part(piece, keeps));
    }
    Ok(match input.toggle(DELETES)? {
        true => part(1, false),
        false => part(0, true).and(vec![part(1, false)]),
    })
}

/// One feature without the region; its source goes away.
pub(super) fn delete_request(
    input: &mut PanelInput<'_>,
    surface: Value,
) -> Result<PanelRequest, DomainError> {
    input.required_picks(region::REGION)?;
    let mut args = json!({ "operation": DELETE_REGION, "surface": surface });
    region::add_region(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_EDIT_MESH, args))
}

pub(super) fn inputs(source: SourceArgs<'_>) -> Result<MeshToolInputs, DomainError> {
    let piece = match source.text("operation") {
        Some(DELETE_REGION) => 1,
        _ => source.count(PIECE, BOTH_PIECES)?,
    };
    Ok(MeshToolInputs {
        region: region::region_of(source)?,
        piece,
        ..Default::default()
    })
}

/// How many triangles the selection has.
pub(super) fn result_lines(source: &TriangleMesh, inputs: &MeshToolInputs) -> Option<Vec<String>> {
    let chosen = region_triangles(source, inputs.region.as_ref()?).ok()?;
    let count = chosen.iter().filter(|it| **it).count();
    Some(vec![format!("Selected triangles: {count}")])
}

/// The region and the part of a subset that exists.
pub(super) fn shown(def: &PartFeatureDefinition, inputs: &MeshToolInputs) -> InitialPanelValues {
    let mut shown = inputs
        .region
        .as_ref()
        .map(region::shown)
        .unwrap_or_default();
    shown.extend(super::cut::shown_piece(def, inputs));
    shown
}

/// Whether `request` makes the two meshes of a new subset. An edit, or a region that goes away, makes
/// one mesh only.
///
/// Example: `is_new_subset(&request)`.
pub(crate) fn is_new_subset(request: &PanelRequest) -> bool {
    let body = &request.body;
    let is_subset = body["kind"] == KIND_EDIT_MESH && body["args"]["operation"] == SUBSET;
    is_subset && !request.more.is_empty()
}

/// Whether the new mesh of the subset stays hidden.
///
/// Example: `let hides = hides_subset(values);`
pub(crate) fn hides_subset(values: &InitialPanelValues) -> bool {
    let is_on = |field| values.get(field) == Some(&PanelValue::Toggle(true));
    let operation = values.get("operation");
    let is_subset = matches!(operation, Some(PanelValue::Choice(name)) if name == "Subset");
    is_subset && is_on(INVISIBLE) && !is_on(DELETES)
}

#[cfg(test)]
#[path = "subset_tests.rs"]
mod tests;
