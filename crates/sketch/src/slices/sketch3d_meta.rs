// SPDX-License-Identifier: GPL-2.0-only
//! Static command metadata table for the 3D Sketch vertical command slices (#4303).

use super::sketch3d_slice::Sketch3DCommandKind;
use oblikovati_api::wire::{
    METHOD_SKETCH3_D_ADD_CONSTRAINT, METHOD_SKETCH3_D_ADD_DIMENSION, METHOD_SKETCH3_D_ADD_ENTITY,
    METHOD_SKETCH3_D_ADD_SURFACE_CURVE, METHOD_SKETCH3_D_INCLUDE, METHOD_SKETCH3_D_TRANSFORM,
};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

#[derive(Clone, Copy)]
pub(super) struct Sketch3DMeta {
    pub(super) id: &'static str,
    pub(super) label: &'static str,
    pub(super) alias: &'static str,
    pub(super) keywords: &'static [&'static str],
    pub(super) prompt: &'static str,
    pub(super) syntax: &'static str,
    pub(super) min_points: usize,
    pub(super) auto_commit_points: Option<usize>,
    pub(super) wire_method: &'static str,
}

const fn entry(
    identity: (&'static str, &'static str, &'static str),
    keywords: &'static [&'static str],
    prompt: &'static str,
    syntax: &'static str,
    points: (usize, Option<usize>),
    wire_method: &'static str,
) -> Sketch3DMeta {
    Sketch3DMeta {
        id: identity.0,
        label: identity.1,
        alias: identity.2,
        keywords,
        prompt,
        syntax,
        min_points: points.0,
        auto_commit_points: points.1,
        wire_method,
    }
}

pub(super) const SKETCH3D_META: &[Sketch3DMeta] = &[
    entry(
        ("Sketch3D.Line", "3D Line", "LINE3D"),
        &["LINE3D"],
        "Pick start and end points for 3D line",
        "LINE3D <x,y,z> <x,y,z>",
        (2, Some(2)),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        ("Sketch3D.Arc", "3D Arc", "ARC3D"),
        &["ARC3D"],
        "Pick center, start, and end points for 3D arc",
        "ARC3D <x,y,z> <x,y,z> <x,y,z>",
        (3, Some(3)),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        ("Sketch3D.Circle", "3D Circle", "CIRCLE3D"),
        &["CIRCLE3D"],
        "Pick center and radius for 3D circle",
        "CIRCLE3D <x,y,z> <radius>",
        (1, None),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        ("Sketch3D.Point", "3D Point", "POINT3D"),
        &["POINT3D"],
        "Pick 3D point coordinates",
        "POINT3D <x,y,z>",
        (1, Some(1)),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        ("Sketch3D.Spline", "3D Spline", "SPLINE3D"),
        &["SPLINE3D", "SPLINEFIT3D", "Sketch3D.SplineFit"],
        "Pick fit points for 3D interpolation spline",
        "SPLINE3D <x,y,z> <x,y,z> ...",
        (3, None),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        ("Sketch3D.ControlPointSpline", "3D CV Spline", "CVSPLINE3D"),
        &["CVSPLINE3D"],
        "Pick control vertices for 3D CV spline",
        "CVSPLINE3D <x,y,z> <x,y,z> ...",
        (3, None),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        ("Sketch3D.SmoothG2", "Smooth (G2)", "SMOOTH3D"),
        &["SMOOTH3D", "Sketch3D.Smooth"],
        "Select 3D spline and connected curve for G2 continuity",
        "SMOOTH3D",
        (0, None),
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
    ),
    entry(
        ("Sketch3D.Bend", "Bend", "BEND3D"),
        &["BEND3D"],
        "Select two connected 3D lines and enter bend radius",
        "BEND3D",
        (0, None),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        ("Sketch3D.HelicalCurve", "Helical Curve", "HELIX3D"),
        &["HELIX3D", "HELICAL3D", "Sketch3D.Helix", "Sketch3D.Helical"],
        "Pick axis and parameters for 3D helical curve",
        "HELIX3D",
        (0, None),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        ("Sketch3D.EquationCurve", "Equation Curve", "EQUATIONCURVE"),
        &["EQUATIONCURVE"],
        "Select a dimension to reference the parameter",
        "EQUATIONCURVE",
        (0, None),
        METHOD_SKETCH3_D_ADD_ENTITY,
    ),
    entry(
        (
            "Sketch3D.IntersectionCurve",
            "Intersection Curve",
            "INTERSECT3D",
        ),
        &["INTERSECT3D"],
        "Select two faces, surfaces, or planes to intersect",
        "INTERSECT3D",
        (0, None),
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
    ),
    entry(
        (
            "Sketch3D.ProjectToSurface",
            "Project to Surface",
            "PROJECT3D",
        ),
        &["PROJECT3D"],
        "Select target face and 3D curve to project",
        "PROJECT3D",
        (0, None),
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
    ),
    entry(
        ("Sketch3D.CurveOnFace", "Curve On Face", "SURFACECURVE"),
        &["SURFACECURVE", "Sketch3D.SurfaceCurve"],
        "Select first point on face or vertex on face",
        "SURFACECURVE",
        (0, None),
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
    ),
    entry(
        (
            "Sketch3D.SilhouetteCurve",
            "Silhouette Curve",
            "SILHOUETTE3D",
        ),
        &["SILHOUETTE3D"],
        "Select faces and pull direction for silhouette curve",
        "SILHOUETTE3D",
        (0, None),
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
    ),
    entry(
        ("Sketch3D.IncludeGeometry", "Include Geometry", "INCLUDE3D"),
        &["INCLUDE3D", "Sketch3D.Include"],
        "Select edge or sketch geometry to include",
        "INCLUDE3D",
        (0, None),
        METHOD_SKETCH3_D_INCLUDE,
    ),
    entry(
        ("Sketch3D.Dimension", "Dimension", "DIMENSION3D"),
        &["DIMENSION3D"],
        "Select geometry to dimension",
        "DIMENSION3D",
        (0, None),
        METHOD_SKETCH3_D_ADD_DIMENSION,
    ),
    entry(
        ("Sketch3D.Transform", "Transform 3D", "TRANSFORM3D"),
        &["TRANSFORM3D"],
        "Select 3D sketch entities and enter transform vector or angle",
        "TRANSFORM3D",
        (0, None),
        METHOD_SKETCH3_D_TRANSFORM,
    ),
    entry(
        ("Sketch3D.Mirror", "Mirror", "MIRROR3D"),
        &["MIRROR3D"],
        "Select geometry to mirror",
        "MIRROR3D",
        (0, None),
        METHOD_SKETCH3_D_TRANSFORM,
    ),
];

const _: () = assert!(SKETCH3D_META.len() == Sketch3DCommandKind::ALL.len());

pub(super) fn build_minimal_spec(meta: Sketch3DMeta) -> PropertyPanelSpec {
    let mut spec = PropertyPanelSpec::new(meta.id, meta.label);
    let ctrl = PanelControlSpec::TextInput {
        id: "points".into(),
        label: "Points".into(),
        value: String::new(),
        required: false,
    };
    spec.sections.push(PanelSection {
        id: "sketch3d_inputs".into(),
        title: meta.label.into(),
        collapsed: false,
        controls: vec![ctrl],
    });
    spec
}

pub(super) fn trim_binding() -> oblikovati_command_core::BindableOperation {
    oblikovati_command_core::BindableOperation {
        operation_id: "Sketch3D.Trim".into(),
        command_id: "Sketch3D.Trim".into(),
        display_name: "Trim".into(),
        scope: oblikovati_command_core::BindingScope::Environment(
            oblikovati_api::types::SKETCH3_D_ENVIRONMENT,
        ),
        trigger: oblikovati_command_core::TriggerMode::PressOnce,
        default_chord: oblikovati_command_core::ShortcutChord::parse("Shift+X").ok(),
    }
}

/// The keys of the placement guides, which are only for the active Line command.
pub(super) fn line_guide_bindings() -> [oblikovati_command_core::BindableOperation; 2] {
    let keys = [
        ("Sketch3D.SwitchPlane", "Switch Sketch Plane", "Shift+Space"),
        ("Sketch3D.OrthoMode", "Ortho Mode", "Ctrl+R"),
    ];
    keys.map(
        |(id, name, chord)| oblikovati_command_core::BindableOperation {
            operation_id: id.into(),
            command_id: id.into(),
            display_name: name.into(),
            scope: oblikovati_command_core::BindingScope::ActiveTool("Sketch3D.Line".into()),
            trigger: oblikovati_command_core::TriggerMode::PressOnce,
            default_chord: oblikovati_command_core::ShortcutChord::parse(chord).ok(),
        },
    )
}
