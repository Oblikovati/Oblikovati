// SPDX-License-Identifier: GPL-2.0-only
//! Why a feature cannot have the value of a field, when the reason needs other fields (#4432).
use super::{
    super::{extrude, hole, loft, revolve, sweep, thicken_offset},
    Shown, is_shown, missing_selection, thicken_shows,
};
use crate::features::{
    source_files::derive_panel,
    spec::InitialPanelValues,
    surfacing_slices::{
        align_panel, attach, contour, detach, mesh_curves, place_tool, planarize, project_curve,
        rolled_edge, symmetry_align,
    },
};
use oblikovati_command_core::PanelValue;
use oblikovati_parameters::ParameterSheet;

/// Why the feature cannot have the value of a field, when the reason needs other fields.
pub(crate) fn refusal(
    command: &str,
    field: &str,
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
) -> Option<String> {
    match command {
        extrude::COMMAND => extrude::ends::missing_face(field, values),
        derive_panel::COMMAND => derive_panel::missing_plane(field, values),
        hole::COMMAND | "Modify.Slot" => hole::refusal(field, values, parameters),
        "Modify.CopyObject" => copy_object_refusal(field, values),
        revolve::COMMAND => revolve_refusal(field, values),
        sweep::COMMAND => sweep_refusal(field, values),
        loft::COMMAND => loft_refusal(field, values),
        thicken_offset::COMMAND => thicken_refusal(field, values),
        _ => rolled_edge::refusal(command, field, values, parameters)
            .or_else(|| surface_refusal(command, field, values)),
    }
}

fn surface_refusal(command: &str, field: &str, values: &InitialPanelValues) -> Option<String> {
    match command {
        "Surface.Extend" => extend_refusal(field, values),
        "Surface.RuledSurface" => ruled_refusal(field, values),
        planarize::COMMAND => planarize::refusal(field, values),
        project_curve::COMMAND => project_curve::refusal(field, values),
        mesh_curves::COMMAND => mesh_curves::refusal(field, values),
        detach::COMMAND => detach::refusal(field, values),
        attach::COMMAND => attach::refusal(field, values),
        place_tool::COMMAND => place_tool::refusal(field, values),
        contour::COMMAND => contour::refusal(field, values),
        symmetry_align::COMMAND => symmetry_align::refusal(field, values),
        align_panel::COMMAND => align_panel::align_refusal(field, values),
        _ => None,
    }
}

fn thicken_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    if field != "approx_percent" || !thicken_shows("approx_percent", Shown(values)) {
        return None;
    }
    let raw = match values.get("approx_percent") {
        Some(PanelValue::Expression(s)) => s.trim(),
        _ => "",
    };
    let ok = raw
        .parse::<f64>()
        .is_ok_and(|p| p.is_finite() && p > 0.0 && p <= 100.0);
    (!ok).then(|| "enter a percentage in (0, 100]".into())
}

fn copy_object_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let join = Shown(values).choice("output", "Surface") == "Join Existing";
    (field == "target" && join && missing_selection("target", values))
        .then(|| "select an existing surface target".into())
}

fn extend_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let to_extent = Shown(values).choice("extent", "Distance") == "To";
    (field == "target" && to_extent && missing_selection("target", values))
        .then(|| "select a termination target".into())
}

fn ruled_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let sweep = Shown(values).choice("type", "Normal") == "Sweep";
    (field == "direction" && sweep && missing_selection("direction", values))
        .then(|| "select a sweep direction".into())
}

fn revolve_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let to_extent = Shown(values).choice("extent", "Angle") == "To";
    (field == "to_face" && to_extent && missing_selection("to_face", values))
        .then(|| "select a termination face".into())
}

fn sweep_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let guide = Shown(values).choice("orientation", sweep::FOLLOW_PATH) == sweep::GUIDE;
    (field == "guide" && guide && missing_selection("guide", values))
        .then(|| "select a guide rail or surface".into())
}

fn loft_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let needs_line = is_shown(loft::COMMAND, "centerline", values);
    (field == "centerline" && needs_line && missing_selection("centerline", values))
        .then(|| "select a center line".into())
}
