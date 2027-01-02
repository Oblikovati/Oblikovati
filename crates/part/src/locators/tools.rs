// SPDX-License-Identifier: GPL-2.0-only
//! The table of the tools that measure: their words, and what each one takes (#4405).

use super::{
    LocatorKind, LocatorOptions, continuity, gap, interior::INTERIOR, surface_curve_panel::POINT,
};

/// What one click gives to a locator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LocatorSlot {
    /// A point, or a place on an edge or a face.
    Place,
    /// A place on an edge.
    OnCurve,
    /// A place on an edge, as a part of its length.
    AlongCurve,
    /// A round edge.
    Circle,
    /// An edge or a face as a whole.
    Target,
    Curve,
    Surface,
    /// A plane, or an edge or a face as a whole.
    PlaneOrObject,
    /// A full mesh.
    Mesh,
    /// A full mesh, or a surface.
    SurfaceOrMesh,
    /// All surfaces that are one body.
    Body,
}

/// The words of a tool and what it takes.
pub(crate) struct LocatorTool {
    pub(crate) kind: LocatorKind,
    pub(crate) command: &'static str,
    pub(crate) name: &'static str,
    /// `None` for a tool that has no options.
    pub(crate) panel: Option<&'static str>,
    /// What the user must select, in the sequence of the clicks, with the prompt of each one.
    pub(crate) slots: &'static [(LocatorSlot, &'static str)],
}

const TOOLS: [LocatorTool; 24] = [
    LocatorTool {
        kind: LocatorKind::CurvatureCurves,
        command: "Inspect.CurvatureEvaluation",
        name: "Curvature Evaluation",
        panel: Some("Curvature Control"),
        slots: &[(LocatorSlot::Surface, "Select surface(s) to evaluate.")],
    },
    LocatorTool {
        kind: LocatorKind::Horizon,
        command: "Inspect.Horizon",
        name: "Horizon",
        panel: Some("Horizon Control"),
        slots: &[(
            LocatorSlot::Surface,
            "Select surface(s) to evaluate, move the horizon origin.",
        )],
    },
    LocatorTool {
        kind: LocatorKind::Distance,
        command: "Inspect.MeasureDistance",
        name: "Distance",
        panel: Some("Distance Options"),
        slots: &[
            (LocatorSlot::Place, "Select the first point"),
            (LocatorSlot::Place, "Select the second point"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::ArcLength,
        command: "Inspect.MeasureArcLength",
        name: "Arc Length",
        panel: None,
        slots: &[(LocatorSlot::AlongCurve, "Select a curve")],
    },
    LocatorTool {
        kind: LocatorKind::Radius,
        command: "Inspect.MeasureRadius",
        name: "Radius",
        panel: None,
        slots: &[(
            LocatorSlot::OnCurve,
            "Select curve to get radius of curvature OR existing radius (Shift + middle button toggles display)",
        )],
    },
    LocatorTool {
        kind: LocatorKind::Diameter,
        command: "Inspect.MeasureDiameter",
        name: "Diameter",
        panel: None,
        slots: &[(
            LocatorSlot::Circle,
            "Select circle to get diameter OR an existing diameter (Shift + middle button toggles display)",
        )],
    },
    LocatorTool {
        kind: LocatorKind::Angle,
        command: "Inspect.MeasureAngle",
        name: "Angle",
        panel: Some("Angle Options"),
        slots: &[
            (LocatorSlot::Place, "Select a point on the first side"),
            (LocatorSlot::Place, "Select the vertex of the angle"),
            (LocatorSlot::Place, "Select a point on the second side"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::ClosestPoint,
        command: "Inspect.ClosestPoint",
        name: "Closest Point",
        panel: Some("Closest Point Deviation Options"),
        slots: &[
            (LocatorSlot::Place, "Select the source point"),
            (LocatorSlot::Target, "Select the target curve or surface"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::Annotation,
        command: "Inspect.Annotate",
        name: "Annotation",
        panel: Some("Annotate Options"),
        slots: &[(LocatorSlot::Place, "Select the point for the text")],
    },
    LocatorTool {
        kind: LocatorKind::Deviation,
        command: "Inspect.Deviation",
        name: "Deviation",
        panel: None,
        slots: &[
            (
                LocatorSlot::OnCurve,
                "Select the place on the curve to measure from",
            ),
            (
                LocatorSlot::Target,
                "Select the curve or the surface to measure to",
            ),
        ],
    },
    LocatorTool {
        kind: LocatorKind::CurveDeviation,
        command: "Inspect.CurveDeviation",
        name: "Curve Deviation",
        panel: Some("Curve to Curve Deviation"),
        slots: &[
            (
                LocatorSlot::Curve,
                "Select a curve to measure from, or Shift+LMB to add a deviation locator to an active locator, or pick another locator",
            ),
            (LocatorSlot::Curve, "Select a curve to measure to"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::CurveSurfaceDeviation,
        command: "Inspect.CurveSurfaceDeviation",
        name: "Curve Surface Deviation",
        panel: Some("Curve to Surface Deviation Options"),
        slots: &[
            (LocatorSlot::Curve, "Select a curve to measure from"),
            (LocatorSlot::Surface, "Select a surface to measure to"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::SurfaceDeviation,
        command: "Inspect.SurfaceDeviation",
        name: "Surface Deviation",
        panel: Some("Surface to Surface Deviation Options"),
        slots: &[
            (LocatorSlot::Surface, "Select a surface to measure from"),
            (LocatorSlot::Surface, "Select a surface to measure to"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::PlaneDeviation,
        command: "Inspect.PlaneDeviation",
        name: "Plane Deviation",
        panel: Some("Object to Plane Deviation Control"),
        slots: &[
            (
                LocatorSlot::PlaneOrObject,
                "Select a plane OR select a curve, surface, or mesh",
            ),
            (
                LocatorSlot::PlaneOrObject,
                "Select the plane or the object that is missing",
            ),
        ],
    },
    LocatorTool {
        kind: LocatorKind::GapCheck,
        command: "Inspect.GapCheck",
        name: "Gap Check",
        panel: Some("Gap Check Control"),
        slots: &[
            (
                LocatorSlot::Surface,
                "Pick Side A surface(s) or an existing Gap Check Locator",
            ),
            (LocatorSlot::Surface, "Pick Side B surface(s)"),
            (LocatorSlot::Curve, "Pick the guide curve"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::SurfaceContinuity,
        command: continuity::CONTINUITY,
        name: "Surface Continuity",
        panel: Some("Surface Continuity Options"),
        slots: &[
            (LocatorSlot::Target, "Select the first surface or its edge"),
            (LocatorSlot::Target, "Select the second surface or its edge"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::AngularDeviation,
        command: "Inspect.AngularDeviation",
        name: "Angular Deviation",
        panel: Some("Angular Deviation Control"),
        slots: &[(
            LocatorSlot::Curve,
            "Select two connected edge sets for angular deviation measurement.",
        )],
    },
    LocatorTool {
        kind: LocatorKind::MeshDeviation,
        command: "Inspect.MeshDeviation",
        name: "Mesh to Surface",
        panel: Some("Mesh to Surface Deviation Options"),
        slots: &[
            (LocatorSlot::Mesh, "Select a mesh to measure from"),
            (LocatorSlot::Surface, "Select a surface to measure to"),
        ],
    },
    LocatorTool {
        kind: LocatorKind::DeviationMap,
        command: "Inspect.DeviationMap",
        name: "Deviation Map",
        panel: Some("Deviation Map Control"),
        slots: &[
            (
                LocatorSlot::SurfaceOrMesh,
                "Select the surface or the mesh to color",
            ),
            (
                LocatorSlot::SurfaceOrMesh,
                "Select the surfaces or the meshes to measure to",
            ),
        ],
    },
    LocatorTool {
        kind: LocatorKind::ContactAnalysis,
        command: "Inspect.ContactAnalysis",
        name: "Contact Analysis",
        panel: Some("Contact Analysis Control"),
        slots: &[(LocatorSlot::Body, "Select surfaces to analyse")],
    },
    LocatorTool {
        kind: LocatorKind::PatchPrecision,
        command: "Surface.PatchPrecision",
        name: "Patch Precision",
        panel: None,
        slots: &[(
            LocatorSlot::Body,
            "Enter number of curves per patch (ABS), with Abs/Rel entry modes",
        )],
    },
    LocatorTool {
        kind: LocatorKind::MinMaxCurvature,
        command: "Inspect.MinMaxCurvature",
        name: "Min Max Curvature",
        panel: Some("Min/Max Curvature Options"),
        slots: &[(LocatorSlot::Surface, "Select surfaces")],
    },
    LocatorTool {
        kind: LocatorKind::CurveCurvature,
        command: "Inspect.CurveCurvature",
        name: "Curve Curvature",
        panel: Some("Curve Curvature"),
        slots: &[(LocatorSlot::Curve, "Select a curve for the comb")],
    },
    LocatorTool {
        kind: LocatorKind::CurveContinuity,
        command: "Inspect.CurveContinuity",
        name: "Curve Continuity",
        panel: Some("Curve Continuity Options"),
        slots: &[
            (
                LocatorSlot::OnCurve,
                "Select an intersection between at least two curves: the first curve near the joint",
            ),
            (
                LocatorSlot::OnCurve,
                "Select the second curve near the joint",
            ),
        ],
    },
];

/// The item that a click gives to Horizon while the field Point waits for it.
const VIEW_POINT: (LocatorSlot, &str) = (LocatorSlot::Place, "Select the view point");

impl LocatorKind {
    /// The word of a kind in a file and in a request, such as "curveDeviation".
    pub(super) fn word(self) -> String {
        let word = serde_json::to_value(self).ok();
        let word = word.as_ref().and_then(|word| word.as_str());
        word.unwrap_or_default().to_owned()
    }

    /// Each kind, in the sequence of the tools.
    pub(super) fn all() -> impl Iterator<Item = Self> {
        TOOLS.iter().map(|tool| tool.kind)
    }

    pub(crate) fn tool(self) -> &'static LocatorTool {
        let found = TOOLS.iter().find(|tool| tool.kind == self);
        found.expect("each kind has a row in the table of the tools")
    }
}

impl LocatorTool {
    /// The items that the user must select with these options.
    pub(super) fn wanted_slots(
        &self,
        options: &LocatorOptions,
    ) -> &'static [(LocatorSlot, &'static str)] {
        let has_one_less = match self.kind {
            LocatorKind::GapCheck => !self.kind.shows(options, gap::GUIDE),
            LocatorKind::MinMaxCurvature => options.is_for_all(),
            LocatorKind::SurfaceContinuity => self.kind.shows(options, INTERIOR),
            _ => false,
        };
        &self.slots[..self.slots.len() - usize::from(has_one_less)]
    }

    /// The item `index`. The last item repeats when the tool takes more than its usual number.
    pub(super) fn slot(
        &self,
        index: usize,
        options: &LocatorOptions,
    ) -> Option<&'static (LocatorSlot, &'static str)> {
        if self.kind == LocatorKind::Horizon && self.kind.shows(options, POINT) {
            return Some(&VIEW_POINT);
        }
        let last = self.slots.len() - 1;
        self.slots.get(if self.takes_more(options) {
            index.min(last)
        } else {
            index
        })
    }

    /// The user can select more items than the tool needs.
    pub(super) fn takes_more(&self, options: &LocatorOptions) -> bool {
        match self.kind {
            LocatorKind::MinMaxCurvature
            | LocatorKind::CurvatureCurves
            | LocatorKind::Horizon
            | LocatorKind::DeviationMap
            | LocatorKind::ContactAnalysis => true,
            LocatorKind::SurfaceContinuity => self.kind.shows(options, INTERIOR),
            _ => false,
        }
    }
}

pub(crate) fn tool_of_command(command: &str) -> Option<&'static LocatorTool> {
    TOOLS.iter().find(|tool| tool.command == command)
}
