// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F12 FFD lattice deformation and global space deformers
//! (`bend`, `twist`, `taper`, `stretch`) (#4259).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingDeformKind, SurfacingOperation},
    },
    features::{wire_helpers::wire_err, wire_surfacing::finalize_surfacing_feature},
    surfacing::primary_surfaces::NurbsSurfacePatch,
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;
use serde_json::Value;

fn default_range_max() -> f64 {
    1.0
}

/// Parse `features.add` for F12 deform surfacing kinds (`deformSurface`, `latticeFfd`,
/// `bendDeform`, `twistDeform`, `taperDeform`, `stretchDeform`).
pub(crate) fn wire_add_surfacing_deform(
    doc: &PartDocument,
    kind: &str,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: DeformSurfaceWireArgs =
        serde_json::from_value(p.clone()).map_err(|e| wire_err(kind, e))?;
    let deform_kind = resolve_deform_kind(kind, args.mode.as_deref())?;
    validate_deform_args(kind, deform_kind, &args)?;
    let op = SurfacingOperation::DeformSurface {
        kind: deform_kind,
        base_surface: args.base_surface,
        magnitude: args.magnitude,
        axis: args.axis,
        range_min: args.range_min,
        range_max: args.range_max,
        lattice_counts: args.lattice_counts,
    };
    finalize_surfacing_feature(doc, kind, args.name, op)
}

fn resolve_deform_kind(kind: &str, mode: Option<&str>) -> Result<SurfacingDeformKind, DomainError> {
    let raw = match kind {
        "deformSurface" => mode.map(str::trim).unwrap_or("bend"),
        other => other,
    };
    match raw {
        "latticeFfd" | "lattice" | "ffd" => Ok(SurfacingDeformKind::LatticeFfd),
        "bendDeform" | "bend" => Ok(SurfacingDeformKind::Bend),
        "twistDeform" | "twist" => Ok(SurfacingDeformKind::Twist),
        "taperDeform" | "taper" => Ok(SurfacingDeformKind::Taper),
        "stretchDeform" | "stretch" => Ok(SurfacingDeformKind::Stretch),
        other => Err(wire_err(
            "deformSurface mode",
            format!("latticeFfd|bend|twist|taper|stretch, got {other:?}"),
        )),
    }
}

fn validate_deform_args(
    kind: &str,
    deform_kind: SurfacingDeformKind,
    args: &DeformSurfaceWireArgs,
) -> Result<(), DomainError> {
    if !args.magnitude.is_finite() {
        return Err(wire_err(format!("{kind}.magnitude"), "finite number"));
    }
    if matches!(deform_kind, SurfacingDeformKind::Stretch) && args.magnitude <= 0.0 {
        return Err(wire_err(
            format!("{kind}.magnitude"),
            format!("positive stretch scale, got {}", args.magnitude),
        ));
    }
    if args.axis > 2 {
        return Err(wire_err(
            format!("{kind}.axis"),
            format!("0 (X), 1 (Y), or 2 (Z), got {}", args.axis),
        ));
    }
    if !args.range_min.is_finite()
        || !args.range_max.is_finite()
        || !(0.0..=1.0).contains(&args.range_min)
        || !(0.0..=1.0).contains(&args.range_max)
        || args.range_min >= args.range_max
    {
        return Err(wire_err(
            format!("{kind}.range"),
            format!(
                "0.0 <= rangeMin < rangeMax <= 1.0, got [{}, {}]",
                args.range_min, args.range_max
            ),
        ));
    }
    if let Some([u, v, w]) = args.lattice_counts
        && (!(2..=8).contains(&u) || !(2..=8).contains(&v) || !(2..=8).contains(&w))
    {
        return Err(wire_err(
            format!("{kind}.latticeCounts"),
            format!("counts in 2..=8, got [{u}, {v}, {w}]"),
        ));
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeformSurfaceWireArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default, alias = "operation")]
    mode: Option<String>,
    base_surface: NurbsSurfacePatch,
    magnitude: f64,
    #[serde(default)]
    axis: u8,
    #[serde(default)]
    range_min: f64,
    #[serde(default = "default_range_max")]
    range_max: f64,
    #[serde(default)]
    lattice_counts: Option<[usize; 3]>,
}
