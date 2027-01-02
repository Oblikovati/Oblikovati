// SPDX-License-Identifier: GPL-2.0-only
//! The values that the panel of Edit Curve shows for a feature that exists.
use super::{
    super::{
        curve_input::shown_curve,
        keep_source::{KEEP_ORIGINALS, replaces_source},
        panel_parts::{number, shown_reference, shown_surfaces},
    },
    AXES, KEPT_PARTS,
    division_args::shown_division,
    edited_curve,
    reshape_args::shown_reshape,
};
use crate::{
    feature::surfacing_feature::{
        CurveEditRecipe, SurfacingCurveKind, SurfacingFeatureDefinition, SurfacingOperation,
    },
    features::spec::prelude::*,
    surfacing::curve_tools::reshape::CutPlaces,
};

pub(super) fn show(def: &PartFeatureDefinition, doc: &PartDocument) -> InitialPanelValues {
    let Some(edited) = edited_curve(def) else {
        return InitialPanelValues::new();
    };
    let mut shown = panel_map([
        ("curve", shown_curve(def, 0)),
        ("surfaces", shown_surfaces(def)),
        ("plane", shown_plane(edited)),
        ("operation", choice_value(shown_tool(edited))),
        ("cutter", shown_curve(def, 1)),
        ("second", shown_curve(def, 1)),
        ("rail1", shown_curve(def, 1)),
        ("rail2", shown_curve(def, 2)),
    ]);
    let keeps = PanelValue::Toggle(!replaces_source(edited, doc));
    shown.insert(KEEP_ORIGINALS.into(), keeps);
    let sizes = edited.curve_edit_recipe().map(shown_sizes);
    shown.extend(sizes.unwrap_or_default());
    shown
}

fn shown_plane(edited: &SurfacingFeatureDefinition) -> PanelValue {
    let references = edited.input_refs().face_refs.iter();
    sel_val(references.filter_map(shown_reference).collect())
}

/// The operation that makes each kind of curve.
const MADE_BY: [(SurfacingCurveKind, &str); 14] = [
    (SurfacingCurveKind::ReverseCurve, "Reverse"),
    (SurfacingCurveKind::RebuildCurve, "Rebuild"),
    (SurfacingCurveKind::FairCurve, "Fair"),
    (SurfacingCurveKind::OffsetCurve, "Offset"),
    (SurfacingCurveKind::TrimmedCurve, "Trim"),
    (SurfacingCurveKind::ProjectedCurve, "Project"),
    (SurfacingCurveKind::CombinedCurve, "Combine"),
    (SurfacingCurveKind::TangentLine, "Line Tangent"),
    (SurfacingCurveKind::ExtendedCurve, "Add Points"),
    (SurfacingCurveKind::StretchedCurve, "Stretch"),
    (SurfacingCurveKind::DuplicateCurve, "Duplicate"),
    (SurfacingCurveKind::FittedCurve, "Fit"),
    (SurfacingCurveKind::RailedCurve, "Transform to Rails"),
    (SurfacingCurveKind::ProjectedTangent, "Project Tangent"),
];

/// A curve of a different tool shows no operation, and the edit then refuses the feature.
fn shown_tool(edited: &SurfacingFeatureDefinition) -> &'static str {
    let kind = match edited.operation() {
        SurfacingOperation::CurvePieces { .. } => return shown_cuts(edited),
        SurfacingOperation::Curve3D { kind, .. } => *kind,
        _ => return "",
    };
    if kind == SurfacingCurveKind::OffsetCurve && !edited.input_refs().body_refs.is_empty() {
        return "Offset on Surface";
    }
    let found = MADE_BY.iter().find(|(made, _)| *made == kind);
    found.map_or("", |(_, label)| *label)
}

fn shown_cuts(edited: &SurfacingFeatureDefinition) -> &'static str {
    let Some(CurveEditRecipe::Divide { division }) = edited.curve_edit_recipe() else {
        return "";
    };
    match division.places {
        CutPlaces::Inflections {} => "Break at Inflections",
        CutPlaces::Crossings { with_itself: true } => "Break at Crossings",
        _ => "Section",
    }
}

fn shown_fair_sizes(smoothing_factor: f64, iterations: usize, lock: bool) -> InitialPanelValues {
    panel_map([
        ("smoothing", number(smoothing_factor)),
        ("iterations", number(iterations as f64)),
        ("lockEnds", PanelValue::Toggle(lock)),
    ])
}

fn shown_kept_part(keep_end: bool) -> InitialPanelValues {
    let (label, ..) = KEPT_PARTS[usize::from(keep_end)];
    panel_map([("keep", choice_value(label))])
}

fn shown_offset(distance: f64, cut_loops: bool) -> InitialPanelValues {
    panel_map([
        ("distance", expr_val(distance, "cm")),
        ("cutLoops", PanelValue::Toggle(cut_loops)),
    ])
}

fn shown_directions(directions: Option<[[f64; 3]; 2]>) -> InitialPanelValues {
    let mut shown = panel_map([(
        "automaticDirection",
        PanelValue::Toggle(directions.is_none()),
    )]);
    let label = |direction: [f64; 3]| {
        let axis = direction.iter().position(|part| *part != 0.0);
        choice_value(AXES[axis.unwrap_or(2)].0)
    };
    if let Some([first, second]) = directions {
        let given = [("direction1", label(first)), ("direction2", label(second))];
        shown.extend(panel_map(given));
    }
    shown
}

fn shown_sizes(recipe: &CurveEditRecipe) -> InitialPanelValues {
    match recipe {
        CurveEditRecipe::Rebuild { degree, spans } => panel_map([
            ("degree", number(*degree as f64)),
            ("spans", number(*spans as f64)),
        ]),
        CurveEditRecipe::Fair {
            smoothing_factor,
            iterations,
            lock_end_tangents,
        } => shown_fair_sizes(*smoothing_factor, *iterations, *lock_end_tangents),
        CurveEditRecipe::Offset {
            distance,
            cut_loops,
        } => shown_offset(*distance, *cut_loops),
        _ => shown_two_curves(recipe),
    }
}

/// The sizes of a curve that has two curves as its sources.
fn shown_two_curves(recipe: &CurveEditRecipe) -> InitialPanelValues {
    match recipe {
        CurveEditRecipe::Trim { keep_end } => shown_kept_part(*keep_end),
        CurveEditRecipe::Combine { directions } => shown_directions(*directions),
        CurveEditRecipe::Reshape { reshape } => shown_reshape(reshape),
        CurveEditRecipe::Divide { division } => shown_division(division),
        CurveEditRecipe::TangentLine { solution } => {
            panel_map([("solution", number(*solution as f64))])
        }
        _ => InitialPanelValues::new(),
    }
}
