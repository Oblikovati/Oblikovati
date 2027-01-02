// SPDX-License-Identifier: GPL-2.0-only
//! The curve, the surface, or the plane that a subdivision tool follows beside its bodies (#4405).
use super::{
    BridgeProfile, CageTool, SurfacingGeometryRef, SurfacingInputRefs,
    inputs_resolve::{
        resolve_curve_ref_before, resolve_surface_body_ref_before, resolve_work_plane_ref,
    },
};
use crate::{
    eval_source::PartEvalSnapshot,
    feature::FeatureId,
    surfacing::{
        NurbsCurve3D,
        primary_surfaces::{NurbsSurfacePatch, rail_shape::part},
        subd::{MirrorPlane, SubdError},
    },
};

/// The geometry that a tool reads from the references of its feature.
#[derive(Clone, Debug, Default)]
pub(crate) struct CageTargets {
    curve: Option<NurbsCurve3D>,
    surface: Option<NurbsSurfacePatch>,
    plane: Option<MirrorPlane>,
}

impl CageTargets {
    /// The targets of `tool` as they are before the feature `before`.
    ///
    /// Example: `let targets = CageTargets::read(&tool, &snapshot, &refs, None)?;`
    pub(crate) fn read(
        tool: &CageTool,
        snapshot: &PartEvalSnapshot,
        refs: &SurfacingInputRefs,
        before: Option<FeatureId>,
    ) -> Result<Self, String> {
        match tool {
            CageTool::AlignToCurve { alignment, .. } => {
                let curve = curve_of(snapshot, refs, before)?;
                Ok(Self::with_curve(part(&curve, alignment.range)?))
            }
            CageTool::BridgeEdges { form, .. } | CageTool::BridgeFaces { form, .. }
                if form.profile == BridgeProfile::Path =>
            {
                Ok(Self::with_curve(curve_of(snapshot, refs, before)?))
            }
            _ => Self::beside_curves(tool, snapshot, refs, before),
        }
    }

    fn with_curve(curve: NurbsCurve3D) -> Self {
        Self {
            curve: Some(curve),
            ..Self::default()
        }
    }

    fn beside_curves(
        tool: &CageTool,
        snapshot: &PartEvalSnapshot,
        refs: &SurfacingInputRefs,
        before: Option<FeatureId>,
    ) -> Result<Self, String> {
        let mut found = Self::default();
        if matches!(tool, CageTool::AlignToSurface { .. }) {
            let surface = first(&refs.face_refs, "a surface to align to")?;
            let surface = resolve_surface_body_ref_before(snapshot, surface, before)?;
            found.surface = Some(surface.0);
        } else if matches!(tool, CageTool::SymmetryAlign { .. }) {
            let plane = first(&refs.face_refs, "a symmetry plane")?;
            let (origin, normal) = resolve_work_plane_ref(snapshot, plane)?;
            let plane = MirrorPlane::new(origin, normal);
            found.plane = Some(plane.map_err(|cause| cause.to_string())?);
        }
        Ok(found)
    }

    pub(super) fn curve(&self) -> Result<&NurbsCurve3D, SubdError> {
        self.curve.as_ref().ok_or_else(|| missing("curve"))
    }

    pub(super) fn surface(&self) -> Result<&NurbsSurfacePatch, SubdError> {
        self.surface.as_ref().ok_or_else(|| missing("surface"))
    }

    pub(super) fn plane(&self) -> Result<MirrorPlane, SubdError> {
        self.plane.ok_or_else(|| missing("plane"))
    }
}

fn missing(name: &str) -> SubdError {
    SubdError::InvalidCage(format!("no target, expected a {name} of the part"))
}

fn first<'a>(
    refs: &'a [SurfacingGeometryRef],
    expected: &str,
) -> Result<&'a SurfacingGeometryRef, String> {
    refs.first()
        .ok_or_else(|| format!("no reference, expected {expected}"))
}

fn curve_of(
    snapshot: &PartEvalSnapshot,
    refs: &SurfacingInputRefs,
    before: Option<FeatureId>,
) -> Result<NurbsCurve3D, String> {
    let curve = first(&refs.sketch_curve_refs, "a curve to follow")?;
    resolve_curve_ref_before(snapshot, curve, before)
}
