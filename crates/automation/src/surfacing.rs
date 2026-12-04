// SPDX-License-Identifier: GPL-2.0-only
//! Automation & scripting entry points for first-class M49 `Surfacing` features
//! (`skin`, `rail`, `square`, `surfaceRevolve`, `surfacePrimitive`; #4251, #4261).

use oblikovati_api::{Error, wire::AddFeatureArgs};
use oblikovati_model::{
    feature::surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
    history::DocumentSnapshot,
    surfacing::{
        NurbsCurve3D,
        fillets_blends::{FlangeSpec, FreeformBlendSpec},
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::Deserialize;

pub const KIND_SKIN: &str = "skin";
pub const KIND_RAIL: &str = "rail";
pub const KIND_SQUARE: &str = "square";
pub const KIND_SURFACE_REVOLVE: &str = "surfaceRevolve";
pub const KIND_SURFACE_PRIMITIVE: &str = "surfacePrimitive";
pub const KIND_SET_PLANAR: &str = "setPlanar";
pub const KIND_SURFACE_OFFSET: &str = "surfaceOffset";
pub const KIND_FREEFORM_BLEND: &str = "freeformBlend";
pub const KIND_FLANGE: &str = "flange";

fn default_planarity_tol() -> f64 {
    1e-4
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireSkinArgs {
    sections: Vec<NurbsCurve3D>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireRailArgs {
    profile: NurbsCurve3D,
    rail_1: NurbsCurve3D,
    #[serde(default)]
    rail_2: Option<NurbsCurve3D>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireSquareArgs {
    c0: NurbsCurve3D,
    c1: NurbsCurve3D,
    d0: NurbsCurve3D,
    d1: NurbsCurve3D,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireSurfaceRevolveArgs {
    profile: NurbsCurve3D,
    axis_origin: [f64; 3],
    axis_dir: [f64; 3],
    angle_rad: f64,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireSurfacePrimitiveArgs {
    primitive: String,
    #[serde(default)]
    origin: Option<[f64; 3]>,
    #[serde(default)]
    center: Option<[f64; 3]>,
    #[serde(default)]
    u_axis: Option<[f64; 3]>,
    #[serde(default)]
    v_axis: Option<[f64; 3]>,
    #[serde(default)]
    axis: Option<[f64; 3]>,
    #[serde(default)]
    width: Option<f64>,
    #[serde(default)]
    height: Option<f64>,
    #[serde(default)]
    radius: Option<f64>,
    #[serde(default)]
    bottom_radius: Option<f64>,
    #[serde(default)]
    top_radius: Option<f64>,
    #[serde(default)]
    major_radius: Option<f64>,
    #[serde(default)]
    minor_radius: Option<f64>,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireSetPlanarArgs {
    boundary: NurbsCurve3D,
    #[serde(default = "default_planarity_tol")]
    planarity_tol: f64,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireSurfaceOffsetArgs {
    base_surface: NurbsSurfacePatch,
    distance: f64,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireFreeformBlendArgs {
    spec: FreeformBlendSpec,
    #[serde(default)]
    name: Option<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct WireFlangeArgs {
    spec: FlangeSpec,
    #[serde(default)]
    name: Option<String>,
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let kind = request.kind.as_str();
    let raw = request.args.0.unwrap_or_default();
    let (operation, requested_name) = parse_operation(kind, raw)?;
    let prefix = operation.default_feature_prefix();
    let definition = SurfacingFeatureDefinition::new(operation).map_err(Error)?;
    let (document, owner, policy, guid) =
        crate::part_feature_transaction::prepare_certified_part_base(files, replay, kind)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let name = resolve_feature_name(snapshot, requested_name.as_deref(), prefix);
    crate::part_feature_transaction::commit_blend_feature(
        files,
        owner,
        document,
        guid,
        policy,
        prefix,
        |snapshot, ids| {
            snapshot
                .create_surfacing_feature(&name, definition, ids)
                .map_err(|cause| Error(cause.to_string()))
        },
    )
}

fn parse_operation(
    kind: &str,
    raw: serde_json::Value,
) -> Result<(SurfacingOperation, Option<String>), Error> {
    match kind {
        KIND_SKIN => {
            let args: WireSkinArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_SKIN} arguments: {cause}")))?;
            Ok((
                SurfacingOperation::Skin {
                    sections: args.sections,
                },
                args.name,
            ))
        }
        KIND_RAIL => {
            let args: WireRailArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_RAIL} arguments: {cause}")))?;
            Ok((
                SurfacingOperation::Rail {
                    profile: args.profile,
                    rail_1: args.rail_1,
                    rail_2: args.rail_2,
                },
                args.name,
            ))
        }
        KIND_SQUARE => {
            let args: WireSquareArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_SQUARE} arguments: {cause}")))?;
            Ok((
                SurfacingOperation::Square {
                    c0: args.c0,
                    c1: args.c1,
                    d0: args.d0,
                    d1: args.d1,
                },
                args.name,
            ))
        }
        KIND_SURFACE_REVOLVE => {
            let args: WireSurfaceRevolveArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_SURFACE_REVOLVE} arguments: {cause}")))?;
            Ok((
                SurfacingOperation::Revolve {
                    profile: args.profile,
                    axis_origin: args.axis_origin,
                    axis_dir: args.axis_dir,
                    angle_rad: args.angle_rad,
                },
                args.name,
            ))
        }
        KIND_SURFACE_PRIMITIVE => {
            let args: WireSurfacePrimitiveArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_SURFACE_PRIMITIVE} arguments: {cause}")))?;
            let op = parse_primitive(&args)?;
            Ok((op, args.name))
        }
        KIND_SET_PLANAR => {
            let args: WireSetPlanarArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_SET_PLANAR} arguments: {cause}")))?;
            Ok((
                SurfacingOperation::SetPlanar {
                    boundary: args.boundary,
                    planarity_tol: args.planarity_tol,
                },
                args.name,
            ))
        }
        KIND_SURFACE_OFFSET => {
            let args: WireSurfaceOffsetArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_SURFACE_OFFSET} arguments: {cause}")))?;
            Ok((
                SurfacingOperation::SurfaceOffset {
                    base_surface: args.base_surface,
                    distance: args.distance,
                },
                args.name,
            ))
        }
        KIND_FREEFORM_BLEND => {
            let args: WireFreeformBlendArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_FREEFORM_BLEND} arguments: {cause}")))?;
            Ok((
                SurfacingOperation::FreeformBlend {
                    spec: Box::new(args.spec),
                },
                args.name,
            ))
        }
        KIND_FLANGE => {
            let args: WireFlangeArgs = serde_json::from_value(raw)
                .map_err(|cause| Error(format!("{KIND_FLANGE} arguments: {cause}")))?;
            Ok((
                SurfacingOperation::Flange {
                    spec: Box::new(args.spec),
                },
                args.name,
            ))
        }
        other => Err(Error(format!(
            "unsupported surfacing feature kind {other:?}"
        ))),
    }
}

fn parse_primitive(args: &WireSurfacePrimitiveArgs) -> Result<SurfacingOperation, Error> {
    match args.primitive.trim() {
        "plane" => Ok(SurfacingOperation::PrimitivePlane {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            u_axis: args.u_axis.unwrap_or([1.0, 0.0, 0.0]),
            v_axis: args.v_axis.unwrap_or([0.0, 1.0, 0.0]),
            width: args
                .width
                .ok_or_else(|| Error("surfacePrimitive plane: missing width".into()))?,
            height: args
                .height
                .ok_or_else(|| Error("surfacePrimitive plane: missing height".into()))?,
        }),
        "cylinder" => Ok(SurfacingOperation::PrimitiveCylinder {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            radius: args
                .radius
                .ok_or_else(|| Error("surfacePrimitive cylinder: missing radius".into()))?,
            height: args
                .height
                .ok_or_else(|| Error("surfacePrimitive cylinder: missing height".into()))?,
        }),
        "sphere" => Ok(SurfacingOperation::PrimitiveSphere {
            center: args.center.or(args.origin).unwrap_or([0.0, 0.0, 0.0]),
            radius: args
                .radius
                .ok_or_else(|| Error("surfacePrimitive sphere: missing radius".into()))?,
        }),
        "cone" => Ok(SurfacingOperation::PrimitiveCone {
            origin: args.origin.unwrap_or([0.0, 0.0, 0.0]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            bottom_radius: args
                .bottom_radius
                .ok_or_else(|| Error("surfacePrimitive cone: missing bottomRadius".into()))?,
            top_radius: args.top_radius.unwrap_or(0.0),
            height: args
                .height
                .ok_or_else(|| Error("surfacePrimitive cone: missing height".into()))?,
        }),
        "torus" => Ok(SurfacingOperation::PrimitiveTorus {
            center: args.center.or(args.origin).unwrap_or([0.0, 0.0, 0.0]),
            axis: args.axis.unwrap_or([0.0, 0.0, 1.0]),
            major_radius: args
                .major_radius
                .ok_or_else(|| Error("surfacePrimitive torus: missing majorRadius".into()))?,
            minor_radius: args
                .minor_radius
                .ok_or_else(|| Error("surfacePrimitive torus: missing minorRadius".into()))?,
        }),
        other => Err(Error(format!(
            "surfacePrimitive {other:?}: expected \"plane\", \"cylinder\", \"sphere\", \"cone\", or \"torus\""
        ))),
    }
}

fn resolve_feature_name(
    snapshot: &DocumentSnapshot,
    requested: Option<&str>,
    prefix: &str,
) -> String {
    if let Some(raw) = requested.map(str::trim)
        && !raw.is_empty()
    {
        return raw.to_string();
    }
    for idx in 1usize.. {
        let candidate = format!("{prefix}{idx}");
        let taken = snapshot
            .work_geometry
            .features()
            .iter()
            .any(|feature| feature.name() == candidate);
        if !taken {
            return candidate;
        }
    }
    format!("{prefix}1")
}
