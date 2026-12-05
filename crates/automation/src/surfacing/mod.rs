// SPDX-License-Identifier: GPL-2.0-only
//! Automation & scripting entry points for first-class M49 `Surfacing` features
//! (#4251, #4252, #4253, #4254, #4257, #4261).

mod parse;
mod parse_blend_flange;
mod parse_curve3d;
mod parse_refs;
pub(crate) mod parse_unified;
mod reports;
mod wire;
mod wire_refs;

use oblikovati_api::{Error, wire::AddFeatureArgs};
use oblikovati_model::{
    feature::surfacing_feature::SurfacingFeatureDefinition, history::DocumentSnapshot,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

pub const KIND_SKIN: &str = "skin";
pub const KIND_RAIL: &str = "rail";
pub const KIND_SQUARE: &str = "square";
pub const KIND_SURFACE_REVOLVE: &str = "surfaceRevolve";
pub const KIND_SURFACE_PRIMITIVE: &str = "surfacePrimitive";
pub const KIND_SET_PLANAR: &str = "setPlanar";
pub const KIND_SURFACE_OFFSET: &str = "surfaceOffset";
pub const KIND_FREEFORM_BLEND: &str = "freeformBlend";
pub const KIND_FLANGE: &str = "flange";
pub const KIND_SURFACE_FILLET: &str = "surfaceFillet";
pub const KIND_TRIM_SURFACE: &str = "trimSurface";
pub const KIND_UNTRIM_SURFACE: &str = "untrimSurface";
pub const KIND_EXTEND_SURFACE: &str = "extendSurface";
pub const KIND_ALIGN_SURFACE: &str = "alignSurface";
pub const KIND_REBUILD_SURFACE: &str = "rebuildSurface";
pub const KIND_FAIR_SURFACE: &str = "fairSurface";
pub const KIND_SUBD_SURFACE: &str = "subdSurface";
pub const KIND_CURVE_3D: &str = "curve3d";
pub const KIND_CV_CURVE: &str = "cvCurve";
pub const KIND_EDIT_POINT_CURVE: &str = "editPointCurve";
pub const KIND_SECTION_CURVE: &str = "sectionCurve";
pub const KIND_CV_SCULPT: &str = "cvSculpt";
pub const KIND_CONVERT_FREEFORM_TO_NURBS: &str = "convertFreeformToNurbs";
pub const KIND_SURFACE_FROM_SUBDIV: &str = "surfaceFromSubdiv";

/// All first-class M49 surfacing `features.add` kinds routed to [`apply`].
pub const ALL_SURFACING_KINDS: &[&str] = &[
    KIND_SKIN,
    KIND_RAIL,
    KIND_SQUARE,
    KIND_SURFACE_REVOLVE,
    KIND_SURFACE_PRIMITIVE,
    KIND_SET_PLANAR,
    KIND_SURFACE_OFFSET,
    KIND_FREEFORM_BLEND,
    KIND_FLANGE,
    KIND_SURFACE_FILLET,
    KIND_TRIM_SURFACE,
    KIND_UNTRIM_SURFACE,
    KIND_EXTEND_SURFACE,
    KIND_ALIGN_SURFACE,
    KIND_REBUILD_SURFACE,
    KIND_FAIR_SURFACE,
    KIND_SUBD_SURFACE,
    KIND_CURVE_3D,
    KIND_CV_CURVE,
    KIND_EDIT_POINT_CURVE,
    KIND_SECTION_CURVE,
    KIND_CV_SCULPT,
    KIND_CONVERT_FREEFORM_TO_NURBS,
    KIND_SURFACE_FROM_SUBDIV,
];

/// Return `true` when `kind` is a first-class M49 surfacing feature kind.
pub fn is_surfacing_kind(kind: &str) -> bool {
    ALL_SURFACING_KINDS.contains(&kind)
}

pub(crate) fn apply<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    replay: Option<&mut dyn crate::PartUpdateAccess<O, W, F>>,
    request: AddFeatureArgs,
) -> Result<Vec<u8>, Error> {
    let kind = request.kind.as_str();
    let raw = request.args.0.unwrap_or_default();
    let (document, owner, policy, guid) =
        crate::part_feature_transaction::prepare_certified_part_base(files, replay, kind)?;
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let (operation, input_refs, requested_name) = parse::parse_operation(snapshot, kind, raw)?;
    let prefix = operation.default_feature_prefix();
    let definition =
        SurfacingFeatureDefinition::new_with_refs(operation, input_refs).map_err(Error)?;
    let name = resolve_feature_name(snapshot, requested_name.as_deref(), prefix);
    let encoded = crate::part_feature_transaction::commit_blend_feature(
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
    )?;
    reports::attach_surfacing_report(files, document, encoded)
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
    let used: std::collections::HashSet<usize> = snapshot
        .work_geometry
        .features()
        .iter()
        .filter_map(|feature| feature.name().strip_prefix(prefix)?.parse::<usize>().ok())
        .collect();
    for idx in 1usize.. {
        if !used.contains(&idx) {
            return format!("{prefix}{idx}");
        }
    }
    format!("{prefix}1")
}
