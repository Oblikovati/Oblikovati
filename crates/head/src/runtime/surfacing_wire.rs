// SPDX-License-Identifier: GPL-2.0-only
//! Runtime wire dispatch for F11 mesh surfacing (`meshSurface` and shorthands)
//! and F12 deformation surfacing (`deformSurface` and shorthands) on the live desktop window.

use super::wire_server::{WireRequest, WireResponse};
use crate::scripts::ScriptDocumentOwner;
use oblikovati_api::{
    types::{
        DisplayModeEnum, HIDDEN_EDGE_RENDERING, ILLUSTRATION_RENDERING, MONOCHROME_RENDERING,
        REALISTIC_RENDERING, SHADED_RENDERING, SHADED_WITH_EDGES_RENDERING,
        SHADED_WITH_HIDDEN_EDGES_RENDERING, TECHNICAL_ILLUSTRATION_RENDERING, WATERCOLOR_RENDERING,
        WIREFRAME_NO_HIDDEN_EDGES, WIREFRAME_RENDERING, WIREFRAME_WITH_HIDDEN_EDGES_RENDERING,
    },
    wire::{
        AddFeatureArgs, DisplayModeInfo, DisplayModeView, FeatureInfo, ListDisplayModesResult,
        METHOD_FEATURES_ADD, METHOD_VIEW_GET_DISPLAY_MODE, METHOD_VIEW_GET_SHADOWS,
        METHOD_VIEW_LIST_DISPLAY_MODES, METHOD_VIEW_SET_DISPLAY_MODE, METHOD_VIEW_SET_SHADOWS,
        SetDisplayModeArgs, ShadowSettings,
    },
};
use oblikovati_model::{
    feature::surfacing_feature::{
        SurfacingDeformKind, SurfacingFeatureDefinition, SurfacingMeshKind, SurfacingOperation,
    },
    surfacing::{mesh::TriangleMesh, primary_surfaces::NurbsSurfacePatch},
};
use serde::Deserialize;
use serde_json::Value;

const STUDIO_DISPLAY_MODES: [(DisplayModeEnum, &str); 12] = [
    (SHADED_RENDERING, "Shaded"),
    (SHADED_WITH_EDGES_RENDERING, "Shaded with Edges"),
    (
        SHADED_WITH_HIDDEN_EDGES_RENDERING,
        "Shaded with Hidden Edges",
    ),
    (WIREFRAME_RENDERING, "Wireframe"),
    (WIREFRAME_NO_HIDDEN_EDGES, "Wireframe with Visible Edges"),
    (
        WIREFRAME_WITH_HIDDEN_EDGES_RENDERING,
        "Wireframe with Hidden Edges",
    ),
    (HIDDEN_EDGE_RENDERING, "Hidden Edge"),
    (REALISTIC_RENDERING, "Realistic"),
    (ILLUSTRATION_RENDERING, "Illustration"),
    (TECHNICAL_ILLUSTRATION_RENDERING, "Technical Illustration"),
    (MONOCHROME_RENDERING, "Monochrome"),
    (WATERCOLOR_RENDERING, "Watercolor"),
];

/// Session-persistent display mode and studio shadow state for `NativeAutomation` (#4260).
pub(super) struct RuntimeStudioViewState {
    display_mode: DisplayModeEnum,
    shadows: ShadowSettings,
}

impl Default for RuntimeStudioViewState {
    fn default() -> Self {
        Self {
            display_mode: SHADED_WITH_EDGES_RENDERING,
            shadows: ShadowSettings::default(),
        }
    }
}

impl RuntimeStudioViewState {
    /// Persist `view.{get,set,list}DisplayMode` and `view.{get,set}Shadows` across RPC calls.
    pub(super) fn try_dispatch(
        &mut self,
        req: &WireRequest,
        payload: &[u8],
    ) -> Option<WireResponse> {
        let val = match req.method.as_str() {
            METHOD_VIEW_GET_DISPLAY_MODE => {
                let name = display_mode_label(self.display_mode).unwrap_or("Shaded with Edges");
                serde_json::to_value(DisplayModeView {
                    mode: self.display_mode,
                    name: name.to_owned(),
                })
                .map_err(|e| e.to_string())
            }
            METHOD_VIEW_SET_DISPLAY_MODE => self.set_display_mode(payload),
            METHOD_VIEW_LIST_DISPLAY_MODES => {
                let modes: Vec<DisplayModeInfo> = STUDIO_DISPLAY_MODES
                    .iter()
                    .map(|&(mode, name)| DisplayModeInfo {
                        mode,
                        name: name.to_owned(),
                        active: mode == self.display_mode,
                    })
                    .collect();
                serde_json::to_value(ListDisplayModesResult { modes: Some(modes) })
                    .map_err(|e| e.to_string())
            }
            METHOD_VIEW_GET_SHADOWS => {
                serde_json::to_value(&self.shadows).map_err(|e| e.to_string())
            }
            METHOD_VIEW_SET_SHADOWS => self.set_shadows(payload),
            _ => return None,
        };
        Some(match val {
            Ok(v) => WireResponse::ok(req.id, v),
            Err(err) => WireResponse::err(req.id, err),
        })
    }

    fn set_display_mode(&mut self, payload: &[u8]) -> Result<Value, String> {
        let args: SetDisplayModeArgs =
            serde_json::from_slice(payload).map_err(|e| format!("view.setDisplayMode: {e}"))?;
        let name = display_mode_label(args.mode).ok_or_else(|| {
            format!(
                "view.setDisplayMode: unknown DisplayModeEnum {}",
                args.mode.0
            )
        })?;
        self.display_mode = args.mode;
        serde_json::to_value(DisplayModeView {
            mode: args.mode,
            name: name.to_owned(),
        })
        .map_err(|e| e.to_string())
    }

    fn set_shadows(&mut self, payload: &[u8]) -> Result<Value, String> {
        let shadows: ShadowSettings =
            serde_json::from_slice(payload).map_err(|e| format!("view.setShadows: {e}"))?;
        if !shadows.density.is_finite() || !(0.0..=1.0).contains(&shadows.density) {
            return Err(format!(
                "view.setShadows density {}: expected finite value in [0.0, 1.0]",
                shadows.density
            ));
        }
        if !shadows.softness.is_finite() || !(0.0..=1.0).contains(&shadows.softness) {
            return Err(format!(
                "view.setShadows softness {}: expected finite value in [0.0, 1.0]",
                shadows.softness
            ));
        }
        self.shadows = shadows.clone();
        serde_json::to_value(&shadows).map_err(|e| e.to_string())
    }
}

fn display_mode_label(mode: DisplayModeEnum) -> Option<&'static str> {
    STUDIO_DISPLAY_MODES
        .iter()
        .find(|&&(m, _)| m == mode)
        .map(|&(_, name)| name)
}

/// Intercept `features.add` for F11/F12 surfacing kinds not present in frozen `crates/automation`.
pub(super) fn try_dispatch_runtime_surfacing<D: ScriptDocumentOwner>(
    req: &WireRequest,
    payload: &[u8],
    owner: &mut D,
) -> Option<WireResponse> {
    if req.method != METHOD_FEATURES_ADD {
        return None;
    }
    let args: AddFeatureArgs = serde_json::from_slice(payload).ok()?;
    let p = args.args.0.as_ref().unwrap_or(&Value::Null);
    let parsed = parse_mesh_feature(args.kind.as_str(), p)
        .or_else(|| parse_deform_feature(args.kind.as_str(), p))?;
    match parsed.and_then(|(name, def)| commit_surfacing(owner, name, def)) {
        Ok(Some(info)) => encode_feature_info(req.id, info),
        Ok(None) => None,
        Err(err) => Some(WireResponse::err(req.id, err)),
    }
}

fn commit_surfacing<D: ScriptDocumentOwner>(
    owner: &mut D,
    name: Option<String>,
    def: SurfacingFeatureDefinition,
) -> Result<Option<FeatureInfo>, String> {
    let Some((id, final_name, kind)) = owner.add_surfacing_operation(name, def)? else {
        return Ok(None);
    };
    Ok(Some(FeatureInfo {
        id,
        name: final_name,
        kind,
        suppressed: false,
        health: String::new(),
    }))
}

fn encode_feature_info(id: u64, info: FeatureInfo) -> Option<WireResponse> {
    Some(match serde_json::to_value(info) {
        Ok(val) => WireResponse::ok(id, val),
        Err(err) => WireResponse::err(id, format!("wire encode features.add: {err}")),
    })
}

fn parse_mesh_feature(
    kind: &str,
    p: &Value,
) -> Option<Result<(Option<String>, SurfacingFeatureDefinition), String>> {
    if !matches!(
        kind,
        "meshSurface"
            | "nurbsToMesh"
            | "meshSmooth"
            | "meshReduce"
            | "meshHoleFill"
            | "meshOffset"
            | "fitNurbsFromMesh"
    ) {
        return None;
    }
    Some(build_mesh_definition(kind, p))
}

fn build_mesh_definition(
    kind: &str,
    p: &Value,
) -> Result<(Option<String>, SurfacingFeatureDefinition), String> {
    let args: MeshArgs =
        serde_json::from_value(p.clone()).map_err(|e| format!("{kind}: invalid args: {e}"))?;
    let raw = if kind == "meshSurface" {
        args.mode
            .as_deref()
            .map(str::trim)
            .unwrap_or("fitNurbsFromMesh")
    } else {
        kind
    };
    let mesh_kind = match raw {
        "nurbsToMesh" => SurfacingMeshKind::NurbsToMesh,
        "meshSmooth" | "smooth" => SurfacingMeshKind::MeshSmooth,
        "meshReduce" | "reduce" => SurfacingMeshKind::MeshReduce,
        "meshHoleFill" | "holeFill" => SurfacingMeshKind::MeshHoleFill,
        "meshOffset" | "offset" => SurfacingMeshKind::MeshOffset,
        "fitNurbsFromMesh" | "fitNurbs" => SurfacingMeshKind::FitNurbsFromMesh,
        other => return Err(format!("{kind}: unsupported mesh mode {other:?}")),
    };
    let mesh = match args.mesh {
        Some(m) => m,
        None => TriangleMesh {
            vertices: args
                .vertices
                .ok_or_else(|| format!("{kind}: expected mesh or vertices+triangles"))?,
            triangles: args
                .triangles
                .ok_or_else(|| format!("{kind}: expected triangles array"))?,
        },
    };
    mesh.validate().map_err(|e| format!("{kind}: {e}"))?;
    if !args.factor.is_finite() || args.iterations > 200 {
        return Err(format!("{kind}: invalid factor/iterations"));
    }
    let op = SurfacingOperation::MeshSurface {
        kind: mesh_kind,
        mesh,
        iterations: args.iterations,
        factor: args.factor,
    };
    let def = SurfacingFeatureDefinition::new(op).map_err(|e| format!("{kind}: {e}"))?;
    Ok((args.name, def))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MeshArgs {
    #[serde(default)]
    name: Option<String>,
    #[serde(default, alias = "operation")]
    mode: Option<String>,
    #[serde(default)]
    mesh: Option<TriangleMesh>,
    #[serde(default)]
    vertices: Option<Vec<[f64; 3]>>,
    #[serde(default)]
    triangles: Option<Vec<[usize; 3]>>,
    #[serde(default)]
    iterations: u32,
    #[serde(default)]
    factor: f64,
}

fn default_range_max() -> f64 {
    1.0
}

fn parse_deform_feature(
    kind: &str,
    p: &Value,
) -> Option<Result<(Option<String>, SurfacingFeatureDefinition), String>> {
    if !matches!(
        kind,
        "deformSurface"
            | "latticeFfd"
            | "bendDeform"
            | "twistDeform"
            | "taperDeform"
            | "stretchDeform"
    ) {
        return None;
    }
    Some(build_deform_definition(kind, p))
}

fn build_deform_definition(
    kind: &str,
    p: &Value,
) -> Result<(Option<String>, SurfacingFeatureDefinition), String> {
    let args: DeformArgs =
        serde_json::from_value(p.clone()).map_err(|e| format!("{kind}: invalid args: {e}"))?;
    let raw = if kind == "deformSurface" {
        args.mode.as_deref().map(str::trim).unwrap_or("bend")
    } else {
        kind
    };
    let deform_kind = match raw {
        "latticeFfd" | "lattice" | "ffd" => SurfacingDeformKind::LatticeFfd,
        "bendDeform" | "bend" => SurfacingDeformKind::Bend,
        "twistDeform" | "twist" => SurfacingDeformKind::Twist,
        "taperDeform" | "taper" => SurfacingDeformKind::Taper,
        "stretchDeform" | "stretch" => SurfacingDeformKind::Stretch,
        other => return Err(format!("{kind}: unsupported deform mode {other:?}")),
    };
    if !args.magnitude.is_finite() || args.axis > 2 || args.range_min >= args.range_max {
        return Err(format!("{kind}: invalid magnitude, axis, or range"));
    }
    let op = SurfacingOperation::DeformSurface {
        kind: deform_kind,
        base_surface: args.base_surface,
        magnitude: args.magnitude,
        axis: args.axis,
        range_min: args.range_min,
        range_max: args.range_max,
        lattice_counts: args.lattice_counts,
    };
    let def = SurfacingFeatureDefinition::new(op).map_err(|e| format!("{kind}: {e}"))?;
    Ok((args.name, def))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DeformArgs {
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
