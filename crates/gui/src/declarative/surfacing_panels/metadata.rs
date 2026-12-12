// SPDX-License-Identifier: GPL-2.0-only
//! Command ID, title, and prompt metadata lookup for every [`super::SurfacingPanelKind`].

use super::SurfacingPanelKind as K;
use super::metadata_f07_f13::PANEL_META_F07_F13;

/// Static metadata row `(kind, command_id, title, prompt)` indexed by `SurfacingPanelKind as usize`.
pub(super) struct SurfacingPanelMeta {
    pub(super) kind: K,
    pub(super) command_id: &'static str,
    pub(super) title: &'static str,
    pub(super) prompt: &'static str,
}

pub(super) const fn entry(
    kind: K,
    command_id: &'static str,
    title: &'static str,
    prompt: &'static str,
) -> SurfacingPanelMeta {
    SurfacingPanelMeta {
        kind,
        command_id,
        title,
        prompt,
    }
}

/// Ordered metadata rows for F01–F06 (`ConstructionPlane` through `ShellBoolean`).
const PANEL_META_F01_F06: &[SurfacingPanelMeta] = &[
    entry(
        K::ConstructionPlane,
        "Surfacing.ConstructionPlane",
        "Construction Plane",
        "Select reference plane or face and specify offset",
    ),
    entry(
        K::ConstructionPoint,
        "Surfacing.ConstructionPoint",
        "Construction Point",
        "Pick 3D position or curve keypoint for construction point",
    ),
    entry(
        K::ConstructionVector,
        "Surfacing.ConstructionVector",
        "Construction Vector",
        "Pick origin and direction for construction vector",
    ),
    entry(
        K::PickFilter,
        "Surfacing.PickFilter",
        "Pick Filter",
        "Choose active surfacing pick filter (Object, CV, Hull, Edge, COS)",
    ),
    entry(
        K::StudioCamera,
        "Surfacing.StudioCamera",
        "Studio Camera",
        "Configure studio camera lens, clipping, and true-scale view",
    ),
    entry(
        K::SymmetryPlane,
        "Surfacing.SymmetryPlane",
        "Symmetry Plane",
        "Select symmetry work plane and centerline continuity",
    ),
    entry(
        K::CvSculpt,
        "Surfacing.CvSculpt",
        "CV Sculpt",
        "Select surface CVs and drag in XYZ, NUV, or Slide frame",
    ),
    entry(
        K::MoveCvNormal,
        "Surfacing.MoveCvNormal",
        "Move CV Normal",
        "Select surface CVs to displace along local surface normal",
    ),
    entry(
        K::ProportionalCvMod,
        "Surfacing.ProportionalCvMod",
        "Proportional CV",
        "Select anchor CV and adjust falloff radius and profile",
    ),
    entry(
        K::TransformObject,
        "Surfacing.TransformObject",
        "Transform Object",
        "Select curves or surfaces to translate, rotate, or scale",
    ),
    entry(
        K::SetPivot,
        "Surfacing.SetPivot",
        "Set Pivot",
        "Pick new object pivot point and local axes orientation",
    ),
    entry(
        K::SurfaceArray,
        "Surfacing.SurfaceArray",
        "Surface Array",
        "Select source geometry and surface or path array count",
    ),
    entry(
        K::CvCurve,
        "Surfacing.CvCurve",
        "CV Curve",
        "Click control vertices in 3D space to author a NURBS curve",
    ),
    entry(
        K::EditPointCurve,
        "Surfacing.EditPointCurve",
        "Edit-Point Curve",
        "Click interpolated edit points to fit a 3D NURBS curve",
    ),
    entry(
        K::KeypointCurve,
        "Surfacing.KeypointCurve",
        "Keypoint Curve",
        "Choose line, 3-point arc, circle, or ellipse keypoint curve",
    ),
    entry(
        K::BlendCurve,
        "Surfacing.BlendCurve",
        "Blend Curve",
        "Select two curves or edges to create a G0-G3 blend curve",
    ),
    entry(
        K::CurveFillet,
        "Surfacing.CurveFillet",
        "Curve Fillet",
        "Select two intersecting curves and specify fillet radius",
    ),
    entry(
        K::OffsetCurve,
        "Surfacing.OffsetCurve",
        "Offset Curve",
        "Select curve and specify planar or normal offset distance",
    ),
    entry(
        K::SectionCurve,
        "Surfacing.SectionCurve",
        "Section Curve",
        "Select surface and cutting plane to extract section curve",
    ),
    entry(
        K::Skin,
        "Surfacing.Skin",
        "Skin Surface",
        "Select two or more section curves to loft a Class-A skin surface",
    ),
    entry(
        K::Rail,
        "Surfacing.Rail",
        "Rail Surface",
        "Select generation profile and one or two rail curves",
    ),
    entry(
        K::Square,
        "Surfacing.Square",
        "Square Surface",
        "Select four closed boundary curves to build a Gordon/Coons patch",
    ),
    entry(
        K::SurfaceRevolve,
        "Surfacing.SurfaceRevolve",
        "Surface Revolve",
        "Select 3D profile curve and revolution axis",
    ),
    entry(
        K::SurfacePrimitive,
        "Surfacing.SurfacePrimitive",
        "Surface Primitive",
        "Choose NURBS plane, cylinder, sphere, cone, torus, or cube",
    ),
    entry(
        K::SetPlanar,
        "Surfacing.SetPlanar",
        "Set Planar",
        "Select closed planar boundary curve to cap with a surface",
    ),
    entry(
        K::SurfaceOffset,
        "Surfacing.SurfaceOffset",
        "Surface Offset",
        "Select surface and specify signed normal offset distance",
    ),
    entry(
        K::SurfaceFillet,
        "Surfacing.SurfaceFillet",
        "Surface Fillet",
        "Select two surfaces for circular, chordal, or G2 Class-A fillet",
    ),
    entry(
        K::FreeformBlend,
        "Surfacing.FreeformBlend",
        "Freeform Blend",
        "Select two surface edges to build a G1-G3 freeform blend",
    ),
    entry(
        K::Flange,
        "Surfacing.Flange",
        "Draft Flange",
        "Select surface edge, pull direction, draft angle, and flange length",
    ),
    entry(
        K::BallCorner,
        "Surfacing.BallCorner",
        "Ball Corner",
        "Select three converging fillets to close with a Class-A ball corner",
    ),
    entry(
        K::TubeFlange,
        "Surfacing.TubeFlange",
        "Tube Flange",
        "Select spine edge and tube radius for automotive tube flange",
    ),
    entry(
        K::TrimSurface,
        "Surfacing.TrimSurface",
        "Trim Surface",
        "Select surface and UV loop, curve, or plane trim boundary",
    ),
    entry(
        K::UntrimSurface,
        "Surfacing.UntrimSurface",
        "Untrim Surface",
        "Select trimmed face to restore its natural NURBS domain",
    ),
    entry(
        K::ExtendSurface,
        "Surfacing.ExtendSurface",
        "Extend Surface",
        "Select boundary edge and specify extend distance and mode",
    ),
    entry(
        K::ReverseSurface,
        "Surfacing.ReverseSurface",
        "Reverse Normal",
        "Select surface or shell faces to reverse normal orientation",
    ),
    entry(
        K::ShellBoolean,
        "Surfacing.ShellBoolean",
        "Shell Boolean",
        "Select two shells and choose union, subtract, or intersect",
    ),
];

const _: () = {
    assert!(PANEL_META_F01_F06.len() + PANEL_META_F07_F13.len() == K::ALL.len());
    let mut index = 0;
    while index < K::ALL.len() {
        assert!(lookup_row(K::ALL[index]).kind as usize == index);
        index += 1;
    }
};

const fn lookup_row(kind: K) -> &'static SurfacingPanelMeta {
    let idx = kind as usize;
    if idx < PANEL_META_F01_F06.len() {
        &PANEL_META_F01_F06[idx]
    } else {
        &PANEL_META_F07_F13[idx - PANEL_META_F01_F06.len()]
    }
}

/// Return `(command_id, title, prompt)` for `kind` from the split F01–F06 / F07–F13 metadata tables.
pub(super) const fn panel_meta(kind: K) -> (&'static str, &'static str, &'static str) {
    let row = lookup_row(kind);
    (row.command_id, row.title, row.prompt)
}

#[cfg(test)]
#[path = "metadata_tests.rs"]
mod tests;
