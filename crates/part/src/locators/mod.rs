// SPDX-License-Identifier: GPL-2.0-only
//! Measurement locators: a value that stays with the geometry that it measures (#4405).
//!
//! All tools use one model and one measurement. A tool is a [`LocatorKind`]: it tells what the
//! user selects, and the measurement reads the exact B-rep and never the mesh of the display.

mod anchor;
mod angle_comb;
mod angular;
#[cfg(test)]
mod angular_tests;
mod arc_length;
#[cfg(test)]
mod arc_length_tests;
mod cache;
#[cfg(test)]
mod cache_tests;
mod cleanup;
#[cfg(test)]
mod cleanup_tests;
mod comb_density;
mod comb_needles;
mod comb_options;
#[cfg(test)]
mod comb_options_tests;
mod comb_stations;
mod contact_analysis;
#[cfg(test)]
mod contact_analysis_tests;
mod continuity;
#[cfg(test)]
mod continuity_tests;
mod continuity_verdict;
mod curvature_comb;
mod curve_chain;
mod curve_continuity;
#[cfg(test)]
mod curve_continuity_tests;
mod curve_curvature;
#[cfg(test)]
mod curve_curvature_tests;
mod curve_deviation;
#[cfg(test)]
mod curve_deviation_tests;
mod deviation;
mod deviation_display;
#[cfg(test)]
mod deviation_display_tests;
mod deviation_map;
#[cfg(test)]
mod deviation_map_tests;
mod deviation_samples;
mod deviation_table;
#[cfg(test)]
mod deviation_table_tests;
#[cfg(test)]
mod deviation_tests;
mod document;
mod edit;
#[cfg(test)]
mod edit_tests;
mod gap;
#[cfg(test)]
mod gap_tests;
mod interior;
#[cfg(test)]
mod interior_tests;
mod list_field;
mod measurement;
mod mesh_deviation;
#[cfg(test)]
mod mesh_deviation_tests;
mod min_max_curvature;
#[cfg(test)]
mod min_max_curvature_tests;
mod model_check;
mod model_check_breaks;
mod model_check_curves;
mod model_check_fields;
mod model_check_form;
mod model_check_objects;
mod model_check_pairs;
mod model_check_panel;
mod model_check_results;
mod model_check_shape;
#[cfg(test)]
mod model_check_shape_tests;
mod model_check_sketches;
#[cfg(test)]
mod model_check_tests;
mod number_field;
mod paint;
mod panel;
mod patch_precision;
#[cfg(test)]
mod patch_precision_tests;
mod pick;
mod pickable;
mod subdiv_check;
mod subdiv_check_fields;
mod subdiv_check_forms;
mod subdiv_check_panel;
#[cfg(test)]
mod subdiv_check_tests;
mod successor;
mod surface_curve_panel;
mod surface_curves;
#[cfg(test)]
mod surface_curves_tests;
mod surface_grid;
mod surface_set;
mod table_fields;
mod table_rows;
mod table_tools;
mod table_view;
#[cfg(test)]
pub(crate) mod tests;
mod tools;
mod value_text;
mod wire;

pub(crate) use anchor::LocatorAnchor;
pub(crate) use cache::LocatorCache;
pub(crate) use deviation_map::Ramp as MapRamp;
pub(crate) use measurement::angle_between;
pub use pick::ShownLocator;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
pub(crate) use tools::{LocatorSlot, LocatorTool, tool_of_command};
pub(crate) use wire::{
    bodies::{KeyedBody, body_of_key, keyed_bodies},
    try_dispatch_model_tools,
};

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
    /// The distance between the borders of two sides.
    GapCheck,
    /// How smooth two surfaces are along their shared edges.
    SurfaceContinuity,
    /// How smooth two curves are at their joint.
    CurveContinuity,
    /// The angle between two surfaces along a shared edge.
    AngularDeviation,
    /// The length of a curve and the length to a marker on it.
    ArcLength,
    /// The places of the smallest and the largest curvature of surfaces.
    MinMaxCurvature,
    /// The comb with the curvature of a curve.
    CurveCurvature,
    /// The smallest and the largest distance from the corners of a mesh to a surface.
    MeshDeviation,
    /// The colors of the distances to a reference.
    DeviationMap,
    /// Where a sphere touches surfaces, and where they are too sharp.
    ContactAnalysis,
    /// The isoparametric curves on a surface.
    PatchPrecision,
    /// The curves on surfaces along which a curvature has one value.
    CurvatureCurves,
    /// The curves where surfaces turn away from an eye or from a parallel view.
    Horizon,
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
    /// The numbers that the user typed, by the identity of their field. A length is in cm.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) numbers: BTreeMap<String, f64>,
    /// The chosen options of the lists, by the identity of their list.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) choices: BTreeMap<String, String>,
}

impl LocatorOptions {
    /// The measured part (0 to 1) of the first curve.
    fn part(&self) -> [f64; 2] {
        self.range.unwrap_or([0.0, 1.0])
    }

    /// The range of a locator of this `kind`, or the full curve while the range is off.
    fn measured_part(&self, kind: LocatorKind) -> [f64; 2] {
        match kind.shows(self, gap::MODIFY_RANGE) {
            true => self.part(),
            false => [0.0, 1.0],
        }
    }
}

impl Locator {
    /// What the browser tells about the options.
    fn option_rows(&self, units: &oblikovati_foundation::UnitsOfMeasure) -> Vec<String> {
        match self.kind {
            LocatorKind::GapCheck => gap::gap_rows(&self.options, units),
            LocatorKind::SurfaceContinuity => continuity::continuity_rows(&self.options, units),
            LocatorKind::CurveContinuity => {
                curve_continuity::curve_continuity_rows(&self.options, units)
            }
            LocatorKind::CurveDeviation => curve_deviation::curve_deviation_rows(&self.options),
            LocatorKind::CurveCurvature => comb_options::comb_rows(&self.options, units),
            LocatorKind::AngularDeviation => angular::angular_rows(&self.options, units),
            LocatorKind::MinMaxCurvature => min_max_curvature::curvature_rows(&self.options),
            LocatorKind::DeviationMap => deviation_map::map_rows(&self.options, units),
            LocatorKind::ContactAnalysis => contact_analysis::contact_rows(&self.options, units),
            kind if kind.draws_curves() => {
                surface_curve_panel::surface_curve_rows(kind, &self.options, units)
            }
            _ => Vec::new(),
        }
    }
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
