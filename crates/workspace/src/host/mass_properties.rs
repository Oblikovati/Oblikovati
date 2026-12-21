// SPDX-License-Identifier: GPL-2.0-only
//! Mass property wire handlers: one body, the active Part, or the active Assembly rollup.

use super::{decode_wire_arguments, encode_wire_reply, mass_rollup, part_body::active_part_id};
use crate::{session::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, contract::Material, types::PhysicalProperties, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{AnalyticBodyProperties, MassSystem};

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
    encode_wire_reply(&convert_mass_properties(&props, density)?)
}

pub(super) fn analysis_mass_properties(
    ws: &mut WorkspaceState,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: MassPropertiesArgs = decode_wire_arguments(METHOD_ANALYSIS_MASS_PROPERTIES, request)?;
    validate_options(args.density_g_cm3, &args.accuracy, args.shell_thickness_cm)?;
    let assembly = ws
        .active_document()
        .filter(|doc| args.include_assembly && doc.as_assembly().is_some())
        .map(OpenDocument::id);
    if let Some(id) = assembly {
        return encode_wire_reply(&mass_rollup::assembly_mass_properties(ws, id, &args)?);
    }
    if let Some(first) = args.overrides.iter().flatten().next() {
        return Err(Error(format!(
            "mass override {:?}: expected an active Assembly and includeAssembly true",
            first.occurrence_key
        )));
    }
    let result = part_mass_properties(ws, args.density_g_cm3, args.shell_thickness_cm)?;
    encode_wire_reply(&result)
}

pub(super) fn model_physical_properties(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    let m = part_mass_properties(ws, 0.0, 0.0)?;
    encode_wire_reply(&PhysicalProperties {
        mass: m.mass_g,
        volume: m.volume_mm3 / 1000.0,
        area: m.surface_area_mm2 / 100.0,
        density: m.density_g_cm3,
        centroid: [m.centroid_x_mm, m.centroid_y_mm, m.centroid_z_mm].map(|c| c / 10.0),
    })
}

/// Aggregate the bodies of the active part (kernel parallel-axis composition about the combined
/// centroid); a part without a body of mass yields an all-zero result at `density`.
fn part_mass_properties(
    ws: &mut WorkspaceState,
    density_g_cm3: f64,
    shell_thickness: f64,
) -> Result<MassPropertiesResult, Error> {
    let id = active_part_id(ws)?;
    let density = part_density(ws, id, density_g_cm3)?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let integrals = evaluated
        .combined_mass_integrals(shell_thickness)
        .map_err(|e| Error(e.to_string()))?;
    match integrals {
        Some(props) => convert_mass_properties(&props, density),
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

fn convert_mass_properties(
    props: &AnalyticBodyProperties,
    density: f64,
) -> Result<MassPropertiesResult, Error> {
    // Working lengths are cm; the canonical wire contract reports mm, grams, and g·mm².
    let result = assemble_mass_properties(props, density);
    verify_finite_mass_properties(&result)?;
    Ok(result)
}

fn assemble_mass_properties(props: &AnalyticBodyProperties, density: f64) -> MassPropertiesResult {
    let c = props.geometry.centroid.map(|v| v * 10.0);
    let t = props.inertia.map(|row| row.map(|v| v * density * 100.0));
    let mut r = base_mass_properties(props, density, c);
    r.inertia_xx_gmm2 = t[0][0];
    r.inertia_yy_gmm2 = t[1][1];
    r.inertia_zz_gmm2 = t[2][2];
    r.inertia_xy_gmm2 = t[0][1];
    r.inertia_yz_gmm2 = t[1][2];
    r.inertia_zx_gmm2 = t[2][0];
    r
}

fn base_mass_properties(
    props: &AnalyticBodyProperties,
    density: f64,
    [cx, cy, cz]: [f64; 3],
) -> MassPropertiesResult {
    MassPropertiesResult {
        volume_mm3: props.geometry.volume * 1000.0,
        surface_area_mm2: props.area * 100.0,
        mass_g: props.geometry.volume * density,
        density_g_cm3: density,
        centroid_x_mm: cx,
        centroid_y_mm: cy,
        centroid_z_mm: cz,
        principal_moments_gmm2: props.principal_moments.map(|v| v * density * 100.0),
        principal_axes: props.principal_axes,
        ..MassPropertiesResult::default()
    }
}

/// Convert a composed system (g, cm) to the wire units; the density is the mean of its solids.
pub(super) fn convert_mass_system(system: &MassSystem) -> Result<MassPropertiesResult, Error> {
    let total = &system.total;
    let [cx, cy, cz] = total.centroid.map(|v| v * 10.0);
    let t = total.inertia.map(|row| row.map(|v| v * 100.0));
    let mean_density = if total.volume > 0.0 {
        total.mass / total.volume
    } else {
        0.0
    };
    let result = MassPropertiesResult {
        volume_mm3: total.volume * 1000.0,
        surface_area_mm2: total.area * 100.0,
        mass_g: total.mass,
        density_g_cm3: mean_density,
        centroid_x_mm: cx,
        centroid_y_mm: cy,
        centroid_z_mm: cz,
        inertia_xx_gmm2: t[0][0],
        inertia_yy_gmm2: t[1][1],
        inertia_zz_gmm2: t[2][2],
        inertia_xy_gmm2: t[0][1],
        inertia_yz_gmm2: t[1][2],
        inertia_zx_gmm2: t[2][0],
        principal_moments_gmm2: system.principal_moments.map(|v| v * 100.0),
        principal_axes: system.principal_axes,
    };
    verify_finite_mass_properties(&result)?;
    Ok(result)
}

fn verify_finite_mass_properties(r: &MassPropertiesResult) -> Result<(), Error> {
    if !all_mass_scalars_finite(r) || !all_inertia_scalars_finite(r) {
        return Err(Error(format!(
            "converted body properties {r:?}: expected finite API units"
        )));
    }
    Ok(())
}

fn all_mass_scalars_finite(r: &MassPropertiesResult) -> bool {
    [r.volume_mm3, r.surface_area_mm2, r.mass_g, r.density_g_cm3]
        .into_iter()
        .chain([r.centroid_x_mm, r.centroid_y_mm, r.centroid_z_mm])
        .all(f64::is_finite)
}

fn all_inertia_scalars_finite(r: &MassPropertiesResult) -> bool {
    [r.inertia_xx_gmm2, r.inertia_yy_gmm2, r.inertia_zz_gmm2]
        .into_iter()
        .chain([r.inertia_xy_gmm2, r.inertia_yz_gmm2, r.inertia_zx_gmm2])
        .chain(r.principal_moments_gmm2)
        .all(f64::is_finite)
}
