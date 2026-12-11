// SPDX-License-Identifier: GPL-2.0-only
//! Declarative `oblikovati-command-core` `PropertyPanelSpec` definitions for Wave 3
//! 3D Sketch tools (line, arc, spline, point, bend, helical curve, equation curve,
//! curve on face, intersection curve, project to surface, silhouette curve,
//! include geometry, mirror, 3D dimension, and insert points; #4303).

use super::surfacing_panels::{choice, quantity, section, selector, toggle};
use oblikovati_command_core::{PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode};
use oblikovati_foundation::Dimension;

/// Exhaustive catalog of Wave 3 declarative 3D Sketch panels rendered by [`super::GenericPropertyPanel`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Sketch3dPanelKind {
    Line3d,
    Arc3d,
    Spline3d,
    Point3d,
    Bend,
    HelicalCurve,
    EquationCurve,
    CurveOnFace,
    IntersectionCurve,
    ProjectToSurface,
    SilhouetteCurve,
    IncludeGeometry,
    Mirror3d,
    Dimension3d,
    InsertPoints,
}

impl Sketch3dPanelKind {
    /// Complete ordered list of every declarative 3D Sketch panel kind.
    pub const ALL: &'static [Self] = &[
        Self::Line3d,
        Self::Arc3d,
        Self::Spline3d,
        Self::Point3d,
        Self::Bend,
        Self::HelicalCurve,
        Self::EquationCurve,
        Self::CurveOnFace,
        Self::IntersectionCurve,
        Self::ProjectToSurface,
        Self::SilhouetteCurve,
        Self::IncludeGeometry,
        Self::Mirror3d,
        Self::Dimension3d,
        Self::InsertPoints,
    ];

    const fn meta(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Line3d => (
                "Sketch3D.Line",
                "3D Line",
                "Pick start and end points using the 3D coordinate triad",
            ),
            Self::Arc3d => (
                "Sketch3D.Arc",
                "3D Arc",
                "Select three points or center and endpoints to define a 3D arc",
            ),
            Self::Spline3d => (
                "Sketch3D.Spline",
                "3D Spline",
                "Pick interpolation or control-vertex points in 3D space",
            ),
            Self::Point3d => (
                "Sketch3D.Point",
                "3D Point",
                "Enter X, Y, Z coordinates or click in the 3D viewport",
            ),
            Self::Bend => (
                "Sketch3D.Bend",
                "3D Bend",
                "Select two intersecting 3D lines and enter the corner bend radius",
            ),
            Self::HelicalCurve => (
                "Sketch3D.HelicalCurve",
                "Helical Curve",
                "Define axis, diameter, pitch, revolutions, and taper angle",
            ),
            Self::EquationCurve => (
                "Sketch3D.EquationCurve",
                "Equation Curve",
                "Enter parametric X(t), Y(t), Z(t) equations and parameter range",
            ),
            Self::CurveOnFace => (
                "Sketch3D.CurveOnFace",
                "Spline on Face",
                "Select a target solid or surface face and pick fit points on it",
            ),
            Self::IntersectionCurve => (
                "Sketch3D.IntersectionCurve",
                "Intersection Curve",
                "Select two intersecting faces, surfaces, or work planes",
            ),
            Self::ProjectToSurface => (
                "Sketch3D.ProjectToSurface",
                "Project to Surface",
                "Select target faces, 3D curves, and projection output mode",
            ),
            Self::SilhouetteCurve => (
                "Sketch3D.SilhouetteCurve",
                "Silhouette Curve",
                "Select target body faces and pull direction vector",
            ),
            Self::IncludeGeometry => (
                "Sketch3D.IncludeGeometry",
                "Include Geometry",
                "Select model edges, vertices, or 2D sketch curves to include",
            ),
            Self::Mirror3d => (
                "Sketch3D.Mirror",
                "3D Mirror",
                "Select 3D sketch curves and a symmetry plane",
            ),
            Self::Dimension3d => (
                "Sketch3D.Dimension",
                "3D Dimension",
                "Select 3D sketch geometry and enter driving or driven dimension value",
            ),
            Self::InsertPoints => (
                "Sketch3D.InsertPoints",
                "Insert Points",
                "Import CSV or spreadsheet coordinate point lists into the 3D sketch",
            ),
        }
    }

    /// Interactive status prompt shown in the command bar for this 3D Sketch tool.
    pub const fn prompt(self) -> &'static str {
        self.meta().2
    }

    /// Build the canonical declarative [`PropertyPanelSpec`] for this 3D Sketch tool.
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let (id, base_title, _) = self.meta();
        let title = match mode {
            ToolLaunchMode::Create => base_title.to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {base_title}"),
        };
        let mut spec = PropertyPanelSpec::new(id, title);
        spec.sections = build_sections(self);
        spec
    }
}

fn build_sections(kind: Sketch3dPanelKind) -> Vec<PanelSection> {
    match kind {
        Sketch3dPanelKind::Line3d | Sketch3dPanelKind::Point3d => vec![section(
            "coords",
            "Precise Input",
            vec![
                quantity("x", "X", Dimension::Length, "0 mm"),
                quantity("y", "Y", Dimension::Length, "0 mm"),
                quantity("z", "Z", Dimension::Length, "0 mm"),
                toggle("construction", "Construction", false),
            ],
        )],
        Sketch3dPanelKind::Arc3d => vec![section(
            "arc",
            "3D Arc",
            vec![
                choice(
                    "mode",
                    "Method",
                    &["Three Point", "Center Point"],
                    "Three Point",
                ),
                quantity("radius", "Radius", Dimension::Length, "15 mm"),
                toggle("construction", "Construction", false),
            ],
        )],
        Sketch3dPanelKind::Spline3d => vec![section(
            "spline",
            "3D Spline",
            vec![
                choice(
                    "method",
                    "Type",
                    &["Interpolation", "Control Vertex"],
                    "Interpolation",
                ),
                toggle("closed", "Closed Loop", false),
                toggle("show_curvature", "Curvature Comb", false),
            ],
        )],
        Sketch3dPanelKind::Bend => vec![section(
            "bend",
            "Corner Bend",
            vec![
                selector("lines", "Lines", SelectorKind::Edge, 2, Some(2)),
                quantity("radius", "Radius", Dimension::Length, "5 mm"),
                toggle("equal_radius", "Equal Radius", true),
            ],
        )],
        Sketch3dPanelKind::HelicalCurve => vec![section(
            "helix",
            "Helix Shape",
            vec![
                choice(
                    "type",
                    "Definition",
                    &[
                        "Pitch and Revolution",
                        "Pitch and Height",
                        "Revolution and Height",
                        "Spiral",
                    ],
                    "Pitch and Revolution",
                ),
                quantity("diameter", "Diameter", Dimension::Length, "20 mm"),
                quantity("pitch", "Pitch", Dimension::Length, "5 mm"),
                quantity("revolutions", "Revolutions", Dimension::Unitless, "3"),
                toggle("clockwise", "Clockwise", true),
            ],
        )],
        Sketch3dPanelKind::EquationCurve => vec![section(
            "equation",
            "Parametric Equations",
            vec![
                choice(
                    "coords",
                    "Coordinate System",
                    &["Cartesian", "Cylindrical", "Spherical"],
                    "Cartesian",
                ),
                quantity("t_min", "t min", Dimension::Unitless, "0"),
                quantity("t_max", "t max", Dimension::Unitless, "1"),
                toggle("show_units", "Show Units", true),
            ],
        )],
        Sketch3dPanelKind::CurveOnFace => vec![section(
            "cof",
            "Curve on Face",
            vec![
                selector("face", "Target Face", SelectorKind::Face, 1, Some(1)),
                toggle("construction", "Construction", false),
            ],
        )],
        Sketch3dPanelKind::IntersectionCurve => vec![section(
            "intersect",
            "Intersecting Geometry",
            vec![
                selector("first", "Surface 1", SelectorKind::Face, 1, Some(1)),
                selector("second", "Surface 2", SelectorKind::Face, 1, Some(1)),
            ],
        )],
        Sketch3dPanelKind::ProjectToSurface => vec![section(
            "project",
            "Projection",
            vec![
                selector("faces", "Faces", SelectorKind::Face, 1, None),
                selector("curves", "Curves", SelectorKind::Edge, 1, None),
                choice(
                    "output",
                    "Output",
                    &[
                        "Project Along Vector",
                        "Project to Closest Point",
                        "Wrap to Surface",
                    ],
                    "Project Along Vector",
                ),
            ],
        )],
        Sketch3dPanelKind::SilhouetteCurve => vec![section(
            "silhouette",
            "Silhouette",
            vec![
                selector("body", "Body", SelectorKind::Body, 1, Some(1)),
                selector(
                    "direction",
                    "Direction",
                    SelectorKind::WorkPlane,
                    1,
                    Some(1),
                ),
                toggle("associative", "Associative", true),
            ],
        )],
        Sketch3dPanelKind::IncludeGeometry => vec![section(
            "include",
            "Include Geometry",
            vec![
                selector("refs", "Edges / Curves", SelectorKind::Edge, 1, None),
                toggle("associative", "Associative", true),
            ],
        )],
        Sketch3dPanelKind::Mirror3d => vec![section(
            "mirror",
            "3D Mirror",
            vec![
                selector("curves", "Curves", SelectorKind::Edge, 1, None),
                selector("plane", "Mirror Plane", SelectorKind::WorkPlane, 1, Some(1)),
            ],
        )],
        Sketch3dPanelKind::Dimension3d => vec![section(
            "dim",
            "3D Dimension",
            vec![
                selector("entities", "Geometry", SelectorKind::Edge, 1, Some(2)),
                quantity("value", "Value", Dimension::Length, "25 mm"),
                toggle("driven", "Driven", false),
            ],
        )],
        Sketch3dPanelKind::InsertPoints => vec![section(
            "import",
            "Point Import",
            vec![
                choice(
                    "units",
                    "Units",
                    &["Millimeter", "Centimeter", "Inch"],
                    "Millimeter",
                ),
                choice("output", "Create", &["Points", "Lines", "Spline"], "Spline"),
            ],
        )],
    }
}
