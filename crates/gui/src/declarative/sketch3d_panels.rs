// SPDX-License-Identifier: GPL-2.0-only
//! Declarative 3D Sketch tool panel specs and viewport-interaction state wired from
//! `DesktopRuntime` (#4303).

use oblikovati_command_core::{
    PanelControlSpec, PanelSection, PropertyPanelSpec, SelectorKind, ToolLaunchMode,
};
use oblikovati_foundation::Dimension;

/// Interactive 3D Sketch tool panels wired to `DesktopRuntime` and `GenericPropertyPanel`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum Sketch3DPanelKind {
    Line,
    Arc,
    Circle,
    Point,
    Spline,
    ControlPointSpline,
    SmoothG2,
    Bend,
    HelicalCurve,
    EquationCurve,
    IntersectionCurve,
    ProjectToSurface,
    CurveOnFace,
    SilhouetteCurve,
    IncludeGeometry,
    Dimension,
    Transform,
}

const SKETCH3D_PANEL_META: &[(Sketch3DPanelKind, &str, &str, &str)] = &[
    (
        Sketch3DPanelKind::Line,
        "Sketch3D.Line",
        "3D Line",
        "Pick start and end points for 3D line",
    ),
    (
        Sketch3DPanelKind::Arc,
        "Sketch3D.Arc",
        "3D Arc",
        "Pick center, start, and end points for 3D arc",
    ),
    (
        Sketch3DPanelKind::Circle,
        "Sketch3D.Circle",
        "3D Circle",
        "Pick center and radius for 3D circle",
    ),
    (
        Sketch3DPanelKind::Point,
        "Sketch3D.Point",
        "3D Point",
        "Pick 3D point coordinates",
    ),
    (
        Sketch3DPanelKind::Spline,
        "Sketch3D.Spline",
        "3D Spline",
        "Pick fit points for 3D interpolation spline",
    ),
    (
        Sketch3DPanelKind::ControlPointSpline,
        "Sketch3D.ControlPointSpline",
        "3D CV Spline",
        "Pick control vertices for 3D CV spline",
    ),
    (
        Sketch3DPanelKind::SmoothG2,
        "Sketch3D.SmoothG2",
        "Smooth (G2)",
        "Select 3D spline and connected curve for G2 continuity",
    ),
    (
        Sketch3DPanelKind::Bend,
        "Sketch3D.Bend",
        "Bend",
        "Select two connected 3D lines and enter bend radius",
    ),
    (
        Sketch3DPanelKind::HelicalCurve,
        "Sketch3D.HelicalCurve",
        "Helical Curve",
        "Pick axis and parameters for 3D helical curve",
    ),
    (
        Sketch3DPanelKind::EquationCurve,
        "Sketch3D.EquationCurve",
        "Equation Curve",
        "Enter parametric equations x(t), y(t), z(t) and t range",
    ),
    (
        Sketch3DPanelKind::IntersectionCurve,
        "Sketch3D.IntersectionCurve",
        "Intersection Curve",
        "Select two faces, surfaces, or planes to intersect",
    ),
    (
        Sketch3DPanelKind::ProjectToSurface,
        "Sketch3D.ProjectToSurface",
        "Project to Surface",
        "Select target face and 3D curve to project",
    ),
    (
        Sketch3DPanelKind::CurveOnFace,
        "Sketch3D.CurveOnFace",
        "Curve on Face",
        "Select face and pick UV points for curve on face",
    ),
    (
        Sketch3DPanelKind::SilhouetteCurve,
        "Sketch3D.SilhouetteCurve",
        "Silhouette Curve",
        "Select faces and pull direction for silhouette curve",
    ),
    (
        Sketch3DPanelKind::IncludeGeometry,
        "Sketch3D.IncludeGeometry",
        "Include Geometry",
        "Select model edges, vertices, or 2D sketch geometry to include",
    ),
    (
        Sketch3DPanelKind::Dimension,
        "Sketch3D.Dimension",
        "3D Dimension",
        "Select 3D sketch entity to dimension",
    ),
    (
        Sketch3DPanelKind::Transform,
        "Sketch3D.Transform",
        "Transform 3D",
        "Select 3D sketch entities and enter transform vector or angle",
    ),
];

const _: () = assert!(SKETCH3D_PANEL_META.len() == Sketch3DPanelKind::ALL.len());

impl Sketch3DPanelKind {
    /// Complete ordered list of every declarative 3D Sketch tool panel kind.
    pub const ALL: &'static [Self] = &[
        Self::Line,
        Self::Arc,
        Self::Circle,
        Self::Point,
        Self::Spline,
        Self::ControlPointSpline,
        Self::SmoothG2,
        Self::Bend,
        Self::HelicalCurve,
        Self::EquationCurve,
        Self::IntersectionCurve,
        Self::ProjectToSurface,
        Self::CurveOnFace,
        Self::SilhouetteCurve,
        Self::IncludeGeometry,
        Self::Dimension,
        Self::Transform,
    ];

    /// Canonical command ID for this 3D Sketch panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// assert_eq!(Sketch3DPanelKind::HelicalCurve.command_id(), "Sketch3D.HelicalCurve");
    /// ```
    pub const fn command_id(self) -> &'static str {
        SKETCH3D_PANEL_META[self as usize].1
    }

    /// Resolve a canonical command ID or catalog alias into its [`Sketch3DPanelKind`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// assert_eq!(Sketch3DPanelKind::from_command_id("Sketch3D.Line"), Some(Sketch3DPanelKind::Line));
    /// assert_eq!(Sketch3DPanelKind::from_command_id("Sketch3D.Helix"), Some(Sketch3DPanelKind::HelicalCurve));
    /// ```
    pub fn from_command_id(id: &str) -> Option<Self> {
        if let Some(kind) = Self::ALL.iter().copied().find(|k| k.command_id() == id) {
            return Some(kind);
        }
        match id {
            "Sketch3D.Helix" | "Sketch3D.Helical" => Some(Self::HelicalCurve),
            "Sketch3D.Include" => Some(Self::IncludeGeometry),
            "Sketch3D.Smooth" => Some(Self::SmoothG2),
            "Sketch3D.SplineFit" => Some(Self::Spline),
            "Sketch3D.SurfaceCurve" => Some(Self::CurveOnFace),
            _ => None,
        }
    }

    /// Human-readable panel title displayed in the docked `Properties` panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// assert_eq!(Sketch3DPanelKind::Bend.title(), "Bend");
    /// ```
    pub const fn title(self) -> &'static str {
        SKETCH3D_PANEL_META[self as usize].2
    }

    /// Status-bar and AccessKit prompt shown while this 3D Sketch tool awaits viewport picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// assert!(!Sketch3DPanelKind::Line.prompt().is_empty());
    /// ```
    pub const fn prompt(self) -> &'static str {
        SKETCH3D_PANEL_META[self as usize].3
    }

    /// Build the declarative [`PropertyPanelSpec`] for this 3D Sketch tool panel.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::ToolLaunchMode;
    /// use oblikovati_gui::Sketch3DPanelKind;
    /// let spec = Sketch3DPanelKind::Bend.panel_spec(ToolLaunchMode::Create);
    /// assert_eq!(spec.command_id, "Sketch3D.Bend");
    /// assert!(!spec.sections.is_empty());
    /// ```
    pub fn panel_spec(self, mode: ToolLaunchMode) -> PropertyPanelSpec {
        let title = match mode {
            ToolLaunchMode::Create => self.title().to_owned(),
            ToolLaunchMode::Edit { .. } => format!("Edit {}", self.title()),
        };
        let mut spec = PropertyPanelSpec::new(self.command_id(), title);
        spec.sections.push(panel_section_for(self));
        spec
    }
}

fn panel_section_for(kind: Sketch3DPanelKind) -> PanelSection {
    let controls = match kind {
        Sketch3DPanelKind::Line
        | Sketch3DPanelKind::Arc
        | Sketch3DPanelKind::Circle
        | Sketch3DPanelKind::Point => basic_curve_controls(kind),
        Sketch3DPanelKind::Spline
        | Sketch3DPanelKind::ControlPointSpline
        | Sketch3DPanelKind::SmoothG2 => spline_controls(kind),
        Sketch3DPanelKind::Bend
        | Sketch3DPanelKind::HelicalCurve
        | Sketch3DPanelKind::EquationCurve => parametric_curve_controls(kind),
        Sketch3DPanelKind::IntersectionCurve
        | Sketch3DPanelKind::ProjectToSurface
        | Sketch3DPanelKind::CurveOnFace
        | Sketch3DPanelKind::SilhouetteCurve
        | Sketch3DPanelKind::IncludeGeometry => surface_and_include_controls(kind),
        Sketch3DPanelKind::Dimension | Sketch3DPanelKind::Transform => dim_transform_controls(kind),
    };
    PanelSection {
        id: "sketch3d_inputs".into(),
        title: "Input Geometry".into(),
        collapsed: false,
        controls,
    }
}

fn basic_curve_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    let mut out = vec![selector("points", "Points", SelectorKind::Vertex, 1, None)];
    if matches!(kind, Sketch3DPanelKind::Circle | Sketch3DPanelKind::Arc) {
        out.push(qty("radius", "Radius", Dimension::Length, "10 mm"));
    }
    out.push(toggle("construction", "Construction", false));
    out
}

fn spline_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    if kind == Sketch3DPanelKind::SmoothG2 {
        return vec![
            selector("spline", "Spline", SelectorKind::Edge, 1, Some(1)),
            selector("curve", "Connected Curve", SelectorKind::Edge, 1, Some(1)),
        ];
    }
    vec![
        selector(
            "points",
            "Fit / Control Points",
            SelectorKind::Vertex,
            3,
            None,
        ),
        toggle("closed", "Closed", false),
        toggle("construction", "Construction", false),
    ]
}

fn parametric_curve_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    match kind {
        Sketch3DPanelKind::Bend => vec![
            selector("lines", "Lines", SelectorKind::Edge, 2, Some(2)),
            qty("radius", "Bend Radius", Dimension::Length, "5 mm"),
        ],
        Sketch3DPanelKind::HelicalCurve => vec![
            enum_choice(
                "mode",
                "Type",
                &[
                    "Pitch and Revolution",
                    "Pitch and Height",
                    "Revolution and Height",
                    "Spiral",
                ],
            ),
            qty("diameter", "Diameter", Dimension::Length, "20 mm"),
            qty("pitch", "Pitch", Dimension::Length, "10 mm"),
            text_input("revolutions", "Revolutions", "3"),
            toggle("clockwise", "Clockwise", false),
        ],
        _ => vec![
            enum_choice(
                "coordinateSystem",
                "Coordinate System",
                &["Cartesian", "Cylindrical", "Spherical"],
            ),
            text_input("xExpr", "x(t)", "t"),
            text_input("yExpr", "y(t)", "sin(t)"),
            text_input("zExpr", "z(t)", "cos(t)"),
            text_input("t0", "t min", "0"),
            text_input("t1", "t max", "6.283185"),
        ],
    }
}

fn surface_and_include_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    match kind {
        Sketch3DPanelKind::IntersectionCurve => vec![
            selector(
                "firstSet",
                "First Surface / Face",
                SelectorKind::Face,
                1,
                None,
            ),
            selector(
                "secondSet",
                "Second Surface / Plane",
                SelectorKind::Face,
                1,
                None,
            ),
        ],
        Sketch3DPanelKind::ProjectToSurface => vec![
            selector("faces", "Faces", SelectorKind::Face, 1, None),
            selector("curves", "Curves", SelectorKind::Edge, 1, None),
            enum_choice(
                "output",
                "Output",
                &[
                    "Project Along Vector",
                    "Project to Closest Point",
                    "Wrap to Surface",
                ],
            ),
        ],
        Sketch3DPanelKind::CurveOnFace => vec![
            selector("face", "Target Face", SelectorKind::Face, 1, Some(1)),
            selector("points", "Fit Points", SelectorKind::Vertex, 2, None),
        ],
        Sketch3DPanelKind::SilhouetteCurve => vec![
            selector("faces", "Body / Faces", SelectorKind::Face, 1, None),
            selector("direction", "Direction", SelectorKind::Axis, 1, Some(1)),
        ],
        _ => vec![selector(
            "geometry",
            "Edges / Vertices / Sketch",
            SelectorKind::Edge,
            1,
            None,
        )],
    }
}

fn dim_transform_controls(kind: Sketch3DPanelKind) -> Vec<PanelControlSpec> {
    if kind == Sketch3DPanelKind::Dimension {
        return vec![
            selector("entities", "Geometry", SelectorKind::Edge, 1, Some(2)),
            qty("expression", "Value", Dimension::Length, "25 mm"),
            toggle("driven", "Driven", false),
        ];
    }
    vec![
        selector("entities", "Entities", SelectorKind::Edge, 1, None),
        enum_choice("op", "Operation", &["Move", "Copy", "Rotate", "Delete"]),
        qty("angle", "Angle", Dimension::Angle, "0 deg"),
    ]
}

fn selector(
    id: &str,
    label: &str,
    kind: SelectorKind,
    min_count: usize,
    max_count: Option<usize>,
) -> PanelControlSpec {
    PanelControlSpec::Selector {
        id: id.into(),
        label: label.into(),
        kind,
        min_count,
        max_count,
        selected_count: 0,
    }
}

fn qty(id: &str, label: &str, dimension: Dimension, expr: &str) -> PanelControlSpec {
    PanelControlSpec::QuantityInput {
        id: id.into(),
        label: label.into(),
        dimension,
        expression: expr.into(),
        parameter_menu: true,
    }
}

fn toggle(id: &str, label: &str, checked: bool) -> PanelControlSpec {
    PanelControlSpec::Toggle {
        id: id.into(),
        label: label.into(),
        checked,
    }
}

fn text_input(id: &str, label: &str, value: &str) -> PanelControlSpec {
    PanelControlSpec::TextInput {
        id: id.into(),
        label: label.into(),
        value: value.into(),
        required: true,
    }
}

fn enum_choice(id: &str, label: &str, options: &[&str]) -> PanelControlSpec {
    let selected = options.first().copied().unwrap_or_default().to_owned();
    PanelControlSpec::EnumChoice {
        id: id.into(),
        label: label.into(),
        options: options.iter().map(|s| (*s).to_owned()).collect(),
        selected,
        radio: false,
    }
}

/// Active 3D Sketch declarative panel state owned by `DesktopRuntime`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sketch3DPanelInteraction {
    active_panel: Option<Sketch3DPanelKind>,
}

impl Sketch3DPanelInteraction {
    /// Activate a declarative 3D Sketch panel (`state.activate(Sketch3DPanelKind::Line)`).
    pub fn activate(&mut self, kind: Sketch3DPanelKind) {
        self.active_panel = Some(kind);
    }

    /// Clear any active 3D Sketch panel and return whether one was active (`state.cancel()`).
    pub fn cancel(&mut self) -> bool {
        self.active_panel.take().is_some()
    }

    /// Return the currently active 3D Sketch panel, if any (`state.active_panel()`).
    pub fn active_panel(&self) -> Option<Sketch3DPanelKind> {
        self.active_panel
    }

    /// Return the status-bar prompt for the active 3D Sketch panel (`state.active_prompt()`).
    pub fn active_prompt(&self) -> Option<&'static str> {
        self.active_panel.map(Sketch3DPanelKind::prompt)
    }
}
