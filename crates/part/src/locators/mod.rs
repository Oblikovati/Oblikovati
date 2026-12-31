// SPDX-License-Identifier: GPL-2.0-only
//! Measurement locators: a value that stays with the geometry that it measures (#4405).
//!
//! All tools use one model and one measurement. A tool is a [`LocatorKind`]: it tells what the
//! user selects, and the measurement reads the exact B-rep and never the mesh of the display.

mod anchor;
mod cache;
#[cfg(test)]
mod cache_tests;
mod deviation;
#[cfg(test)]
mod deviation_tests;
mod document;
mod measurement;
mod panel;
mod pick;
#[cfg(test)]
mod tests;
mod value_text;

pub(crate) use anchor::LocatorAnchor;
pub(crate) use cache::LocatorCache;
pub(crate) use measurement::angle_between;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// The tool that made a locator.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum LocatorKind {
    Distance,
    Radius,
    Diameter,
    Angle,
    ClosestPoint,
    /// A text with a leader; it has no value.
    Annotation,
    /// The distance from a place of a curve.
    Deviation,
    CurveDeviation,
    CurveSurfaceDeviation,
    SurfaceDeviation,
    PlaneDeviation,
}

/// What one click gives to a locator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LocatorSlot {
    /// A point, or a place on an edge or a face.
    Place,
    /// A place on an edge.
    OnCurve,
    /// A round edge.
    Circle,
    /// An edge or a face as a whole.
    Target,
    Curve,
    Surface,
    /// A plane, or an edge or a face as a whole.
    PlaneOrObject,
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

const TOOLS: [LocatorTool; 11] = [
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
            (LocatorSlot::Curve, "Select a curve to measure from"),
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
                "Select a plane OR select a curve or surface",
            ),
            (
                LocatorSlot::PlaneOrObject,
                "Select the plane or the object that is missing",
            ),
        ],
    },
];

impl LocatorKind {
    pub(crate) fn tool(self) -> &'static LocatorTool {
        let found = TOOLS.iter().find(|tool| tool.kind == self);
        found.expect("each kind has a row in the table of the tools")
    }
}

pub(crate) fn tool_of_command(command: &str) -> Option<&'static LocatorTool> {
    TOOLS.iter().find(|tool| tool.command == command)
}

/// The choices of a locator. A file keeps only the ones that are not the usual ones.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct LocatorOptions {
    /// The view direction on which the value is projected; `None` gives the true value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) projected_along: Option<[f64; 3]>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub(crate) show_prefix: bool,
    /// The words of an annotation; empty until the user types them.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) text: String,
    /// Which of Min, Mean, Max, and Comb the user switched on or off.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) switched: BTreeMap<String, bool>,
    /// The part (0 to 1) of the first curve that the locator measures.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) range: Option<[f64; 2]>,
}

/// A measurement in the document.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(crate) struct Locator {
    pub(crate) id: u64,
    pub(crate) name: String,
    pub(crate) kind: LocatorKind,
    pub(crate) anchors: Vec<LocatorAnchor>,
    #[serde(default)]
    pub(crate) options: LocatorOptions,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub(crate) hidden: bool,
    /// How far in cm the user moved the label of a value from its place.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) label_offsets: BTreeMap<String, [f64; 3]>,
}
