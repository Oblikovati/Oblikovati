// SPDX-License-Identifier: GPL-2.0-only
//! Mass property wire handlers: one body, the active Part, or the active Assembly rollup.

use super::{decode_wire_arguments, encode_wire_reply, mass_rollup, part_body::active_part_id};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, contract::Material, types::PhysicalProperties, wire::*};
use oblikovati_foundation::DocumentId;

pub(super) fn body_properties(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: BodyPhysicalPropertiesArgs =
        decode_wire_arguments(METHOD_BODY_PHYSICAL_PROPS, request)?;
    validate_options(args.density_g_cm3, &args.accuracy, args.shell_thickness_cm)?;
    let id = active_part_id(ws)?;
    let density = part_density(ws, id, args.density_g_cm3)?;
    let index = usize::try_from(args.body_index).map_err(|_| {
        Error(format!(
            "body index {}: expected a nonnegative body.list index",
            args.body_index
        ))
    })?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let props = evaluated
        .body_mass_integrals(index, args.shell_thickness_cm)
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&props.mass_properties(density).map_err(Error)?)
}

pub(super) fn analysis_mass_properties(
    ws: &mut WorkspaceState,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: MassPropertiesArgs = decode_wire_arguments(METHOD_ANALYSIS_MASS_PROPERTIES, request)?;
    validate_options(args.density_g_cm3, &args.accuracy, args.shell_thickness_cm)?;
    if let Some(id) = active_rollup_assembly(ws, args.include_assembly) {
        return encode_wire_reply(&mass_rollup::assembly_mass_properties(ws, id, &args)?);
    }
    if let Some(first) = args.overrides.iter().flatten().next() {
        return Err(Error(format!(
            "mass override {:?}: expected an active Assembly and includeAssembly true",
            first.occurrence_key
        )));
    }
    let id = active_part_id(ws)?;
    let result = part_mass_properties(ws, id, args.density_g_cm3, args.shell_thickness_cm)?;
    encode_wire_reply(&result)
}

fn active_rollup_assembly(ws: &WorkspaceState, include_assembly: bool) -> Option<DocumentId> {
    ws.active_document()
        .filter(|doc| include_assembly && doc.as_assembly().is_some())
        .map(OpenDocument::id)
}

pub(super) fn model_physical_properties(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let m = part_mass_properties(ws, id, 0.0, 0.0)?;
    encode_wire_reply(&PhysicalProperties {
        mass: m.mass_g,
        volume: m.volume_mm3 / 1000.0,
        area: m.surface_area_mm2 / 100.0,
        density: m.density_g_cm3,
        centroid: [m.centroid_x_mm, m.centroid_y_mm, m.centroid_z_mm].map(|c| c / 10.0),
    })
}

/// The mass of one open part, or of all components of one open assembly.
pub(crate) fn document_mass(
    ws: &mut WorkspaceState,
    id: DocumentId,
) -> Result<MassPropertiesResult, Error> {
    let document = ws.document(id);
    if document.is_some_and(|document| document.as_assembly().is_some()) {
        let args = MassPropertiesArgs::default();
        return mass_rollup::assembly_mass_properties(ws, id, &args);
    }
    part_mass_properties(ws, id, 0.0, 0.0)
}

/// Aggregate the bodies of the part (kernel parallel-axis composition about the combined
/// centroid); a part without a body of mass yields an all-zero result at `density`.
fn part_mass_properties(
    ws: &mut WorkspaceState,
    id: DocumentId,
    density_g_cm3: f64,
    shell_thickness: f64,
) -> Result<MassPropertiesResult, Error> {
    let density = part_density(ws, id, density_g_cm3)?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let integrals = evaluated
        .combined_mass_integrals(shell_thickness)
        .map_err(|e| Error(e.to_string()))?;
    match integrals {
        Some(props) => props.mass_properties(density).map_err(Error),
        None => Ok(MassPropertiesResult {
            density_g_cm3: density,
            ..MassPropertiesResult::default()
        }),
    }
}

fn validate_options(density: f64, accuracy: &str, shell_thickness: f64) -> Result<(), Error> {
    if !["", "low", "medium", "high"].contains(&accuracy) {
        return Err(Error(format!(
            "property accuracy {accuracy:?}: expected low, medium, high, or empty"
        )));
    }
    if !density.is_finite() {
        return Err(Error(format!("density {density}: expected finite g/cm³")));
    }
    if !shell_thickness.is_finite() || shell_thickness < 0.0 {
        return Err(Error(format!(
            "shell thickness {shell_thickness}: expected zero or positive finite cm"
        )));
    }
    Ok(())
}

/// Density of one part: the request value, else its assigned material, else 1.0 g/cm³.
pub(super) fn part_density(
    ws: &WorkspaceState,
    id: DocumentId,
    requested: f64,
) -> Result<f64, Error> {
    let density = if requested == 0.0 {
        part_material_density(ws, id)?
    } else {
        requested
    };
    Ok(if density <= 0.0 { 1.0 } else { density })
}

fn part_material_density(ws: &WorkspaceState, id: DocumentId) -> Result<f64, Error> {
    let assets = ws
        .document(id)
        .and_then(OpenDocument::as_part)
        .ok_or_else(|| Error("part: active document must be a Part".into()))?
        .document()
        .assets();
    match assets.assignments.part_material_id() {
        Some(material) => material_density(ws, assets, material),
        None => Ok(1.0),
    }
}

pub(super) fn material_density(
    ws: &WorkspaceState,
    assets: &oblikovati_assets::DocumentAssets,
    material: &str,
) -> Result<f64, Error> {
    let prefs = ws.preferences();
    assets
        .resolve_material(&prefs.project_assets, &prefs.builtin_assets, material)
        .map(|found| found.density())
        .map_err(Error)
}
