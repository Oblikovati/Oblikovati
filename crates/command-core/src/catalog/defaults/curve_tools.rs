// SPDX-License-Identifier: GPL-2.0-only
//! Names of the commands that draw and change space curves (#4405).

pub(super) const NAMES: &[(&str, &str)] = &[
    ("Surface.PlanarizeCurve", "Curve Planarize"),
    ("Surface.KeypointLines", "Lines"),
    ("Surface.FitCurve", "Fit Curve"),
    ("Surface.SketchCurve", "New Sketch Curve"),
    ("Surface.KeypointArc", "Arc"),
    ("Surface.KeypointLineArc", "Line-arc"),
    ("Surface.KeypointCircle", "Circular Arc"),
    ("Surface.KeypointEllipse", "Ellipse"),
    ("Surface.KeypointRectangle", "Rectangle"),
    ("Surface.BreakJoin", "Break & Join"),
    ("Surface.ProjectCos", "Project"),
    ("Surface.OffsetCurve", "Curve & COS Offset"),
    ("Surface.TrimCurve", "Curve & COS Trim"),
    ("Surface.CombineCurves", "Combine Curves"),
    ("Surface.LineTangent", "Line Tangent"),
    ("Surface.ReverseCurve", "Reverse Curve"),
    ("Surface.CurveAddPoints", "Add Points"),
    ("Surface.BreakAtInflections", "Break Curve at Inflections"),
    ("Surface.IntersectAndDetach", "Intersect Curves and Detach"),
    ("Surface.SortSections", "Sort Sections"),
];
