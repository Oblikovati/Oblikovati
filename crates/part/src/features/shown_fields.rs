// SPDX-License-Identifier: GPL-2.0-only
//! The fields that a panel shows for the choices of the user. A field that has no effect for the
//! chosen type stays out of the panel (#4432).

use super::{
    body_name, chamfer, decal, emboss, extrude,
    field::NEW_SOLID,
    hole,
    list_field::has_steps,
    loft, mirror,
    pattern_fields::BY_POINT,
    revolve, simplify,
    source_files::derive_panel,
    spec::InitialPanelValues,
    surfacing_slices::{
        achieved, attach, contour, curve_edit, curve_fillet, curve_kept, curve_panels, detach,
        fill_panel, fillet_panel, freeform_edits, freeform_face, freeform_mirror, freeform_thicken,
        planarize, project_curve, refine_panels, shape_panels, skin, symmetric_fillet,
        symmetry_align,
    },
    sweep, thicken_offset, work_plane,
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_parameters::ParameterSheet;

/// The field of the partial chamfer that follows from the other two dimensions.
fn driven_field(driven: &str) -> &'static str {
    match driven {
        "To Start" => "partial_start",
        "Chamfer" => "partial_length",
        _ => "partial_end",
    }
}

/// The values of a panel. A new panel has no value for a choice that the user did not change yet.
#[derive(Clone, Copy)]
struct Shown<'a>(&'a InitialPanelValues);

impl Shown<'_> {
    fn choice(&self, id: &str, first: &'static str) -> &str {
        match self.0.get(id) {
            Some(PanelValue::Choice(choice)) => choice,
            _ => first,
        }
    }

    fn is_on(&self, id: &str) -> bool {
        self.0.get(id) == Some(&PanelValue::Toggle(true))
    }

    fn is_off(&self, id: &str) -> bool {
        self.0.get(id) == Some(&PanelValue::Toggle(false))
    }

    fn has_steps(&self, id: &str) -> bool {
        has_steps(self.0.get(id))
    }
}

/// True when the panel of `command` shows `field` for these values.
pub(crate) fn is_shown(command: &str, field: &str, values: &InitialPanelValues) -> bool {
    let shown = Shown(values);
    match command {
        _ if field == body_name::FIELD => body_name::makes_body(command, values),
        extrude::COMMAND => extrude::ends::is_shown(field, values),
        hole::COMMAND | "Modify.Slot" => slot_shows(command, field, shown, values),
        derive_panel::COMMAND => derive_panel::is_shown(field, values),
        planarize::COMMAND | project_curve::COMMAND => projection_shows(command, field, values),
        "Modify.Fillet" => fillet_shows(field, shown),
        "Modify.Chamfer" => chamfer_shows(field, shown),
        "Modify.CopyObject" | "Surface.Extend" | "Surface.RuledSurface" | decal::COMMAND => {
            surfacing_or_decal_shows(command, field, shown, values)
        }
        emboss::COMMAND => emboss_shows(field, shown),
        revolve::COMMAND | sweep::COMMAND => swept_shows(command, field, shown),
        "Pattern.Mirror" => mirror_shows(field, shown),
        "Pattern.Circular" | "Pattern.Rectangular" => pattern_shows(field, shown),
        _ => modify_shows(command, field, shown),
    }
}

fn projection_shows(command: &str, field: &str, values: &InitialPanelValues) -> bool {
    match command {
        planarize::COMMAND => planarize::is_shown(field, values),
        _ => project_curve::is_shown(field, values),
    }
}

fn modify_shows(command: &str, field: &str, shown: Shown<'_>) -> bool {
    match command {
        "Modify.MoveBodies" => move_shows(field, shown),
        // A selected axis has its own place, thus the coordinate system has no effect.
        "Modify.DirectEdit" => field != "coordinate" || missing_selection("axis", shown.0),
        "Modify.Sculpt" => field != "solid" || shown.choice("operation", "Fill") != NEW_SOLID,
        "Surface.CvSculpt" => shape_panels::sculpt_shows(field, shown.choice("falloff", "None")),
        "Modify.Thread" => !matches!(field, "length" | "offset") || shown.is_off("full_length"),
        "Pattern.SketchDriven" => {
            field != "reference_face"
                || shown.choice("orientation", "Identical") == "Reference Face"
        }
        thicken_offset::COMMAND => thicken_shows(field, shown),
        loft::COMMAND => loft_shows(field, shown),
        "Part.Simplify" => simplify_shows(field, shown),
        work_plane::general::COMMAND => work_plane::general::is_shown(field, shown.0),
        _ => freeform_shows(command, field, shown),
    }
}

fn freeform_shows(command: &str, field: &str, shown: Shown<'_>) -> bool {
    match command {
        freeform_face::CONVERT_COMMAND => freeform_face::convert_shows(field, shown.0),
        freeform_edits::WELD_COMMAND => freeform_edits::weld_shows(field, shown.0),
        freeform_mirror::COMMAND => freeform_mirror::is_shown(field, shown.0),
        freeform_thicken::COMMAND => freeform_thicken::is_shown(field, shown.0),
        curve_edit::COMMAND => curve_edit::is_shown(field, shown.0),
        contour::COMMAND => contour::is_shown(field, shown.0),
        "Surface.NetworkSurface" => skin::is_shown(field, shown.0),
        "Surface.CvCurve" | "Surface.EditPointCurve" => curve_kept::is_shown(field),
        "Surface.BlendCurve" => curve_panels::blend_shows(field, shown.0),
        fill_panel::COMMAND => fill_panel::is_shown(field, shown.0),
        fillet_panel::COMMAND => fillet_panel::is_shown(field, shown.0),
        symmetric_fillet::COMMAND => symmetric_fillet::is_shown(field, shown.0),
        symmetry_align::COMMAND => symmetry_align::is_shown(field, shown.0),
        "Surface.Rebuild" | "Surface.Fair" => achieved::is_shown(field, shown.0),
        "Surface.Align" => refine_panels::align_shows(field, shown.0),
        _ => true,
    }
}

fn loft_shows(field: &str, shown: Shown<'_>) -> bool {
    let path = shown.choice("path", loft::RAILS);
    loft::is_shown(field, path, shown.choice("start", "Free"))
}

fn simplify_shows(field: &str, shown: Shown<'_>) -> bool {
    let envelope = shown.choice("envelope", "None");
    simplify::is_shown(field, envelope, shown.is_on("by_size"))
}

fn thicken_shows(field: &str, shown: Shown<'_>) -> bool {
    match field {
        thicken_offset::OUTPUT => !shown.is_on("automatic_blending"),
        "approx_type" | "approx_tolerance" => shown.is_on("allow_approximation"),
        "approx_percent" => {
            shown.is_on("allow_approximation")
                && shown.choice("approx_tolerance", "Optimized") == "Specified"
        }
        _ => true,
    }
}

fn slot_shows(command: &str, field: &str, shown: Shown<'_>, values: &InitialPanelValues) -> bool {
    if command == "Modify.Slot" {
        match field {
            "end_mill_point_angle" => return shown.choice("end_mill", "Flat") == "Angle",
            "width" => return shown.choice("hole_type", "Simple") == "Simple",
            _ => {}
        }
    }
    hole::is_shown(field, values)
}

fn fillet_shows(field: &str, shown: Shown<'_>) -> bool {
    let mode = shown.choice("type", "Constant");
    match field {
        // A radius that changes needs exactly one edge, thus a chain has no effect there.
        "radius" | "chain" => mode != "Variable",
        "sets" => mode == "Constant",
        "positions" | "smooth_transition" => mode == "Variable",
        "setback_vertex" | "setback_minimal" => mode == "Corner Setback",
        "setback_edge_1" | "setback_edge_2" | "setback_edge_3" => {
            mode == "Corner Setback" && !shown.is_on("setback_minimal")
        }
        "rho" => shown.choice("section", "Arc") == "Conic",
        _ => true,
    }
}

fn chamfer_shows(field: &str, shown: Shown<'_>) -> bool {
    let mode = shown.choice("mode", "EqualDistance");
    match field {
        "distance2" | "swap" => mode == "TwoDistances",
        "angle" => mode == "DistanceAndAngle",
        "reference_face" => mode != "EqualDistance",
        chamfer::EDGE_LENGTH => false,
        id if id.starts_with("partial_") => {
            // The driven dimension is the rest of the edge, thus the user cannot type it.
            let driven = driven_field(shown.choice("partial_driven", "To End"));
            shown.is_on("partial") && driven != id
        }
        _ => true,
    }
}

fn move_shows(field: &str, shown: Shown<'_>) -> bool {
    let mode = shown.choice("mode", "FreeDrag");
    match field {
        "dx" | "dy" | "dz" => mode == "FreeDrag",
        "axis" | "reverse" => mode != "FreeDrag",
        "distance" => mode == "MoveAlongRay",
        "angle" => mode == "RotateAboutLine",
        _ => true,
    }
}

fn surfacing_shows(command: &str, field: &str, shown: Shown<'_>) -> bool {
    match command {
        "Modify.CopyObject" => {
            field != "target" || shown.choice("output", "Surface") == "Join Existing"
        }
        "Surface.RuledSurface" => field != "direction" || shown.choice("type", "Normal") == "Sweep",
        _ => extend_shows(field, shown),
    }
}

fn extend_shows(field: &str, shown: Shown<'_>) -> bool {
    let extent = shown.choice("extent", "Distance");
    match field {
        "distance" => extent == "Distance",
        "percent" => extent != "To",
        "target" => extent == "To",
        _ => true,
    }
}

fn emboss_shows(field: &str, shown: Shown<'_>) -> bool {
    let is_on_face = shown.choice("mode", "") != emboss::FROM_PLANE;
    match field {
        "wrap" => is_on_face,
        "wrap_face" => is_on_face && shown.is_on("wrap"),
        _ => true,
    }
}

fn swept_shows(command: &str, field: &str, shown: Shown<'_>) -> bool {
    let to_extent = command == revolve::COMMAND && shown.choice("extent", "Angle") == "To";
    match (command, field) {
        (revolve::COMMAND, "from" | "to_face") => to_extent,
        (revolve::COMMAND, "direction" | "angle" | "full") => !to_extent,
        (revolve::COMMAND, "angle2") => {
            !to_extent && shown.choice("direction", "") == revolve::ASYMMETRIC
        }
        (sweep::COMMAND, "taper" | "twist") => {
            shown.choice("orientation", sweep::FOLLOW_PATH) == sweep::FOLLOW_PATH
        }
        (sweep::COMMAND, "guide") => {
            shown.choice("orientation", sweep::FOLLOW_PATH) == sweep::GUIDE
        }
        (_, "boolean") => !shown.is_on("surface"),
        _ => true,
    }
}

fn mirror_shows(field: &str, shown: Shown<'_>) -> bool {
    let mode = shown.choice("mode", "Solid");
    match field {
        mirror::SURFACES => mode == "Solid",
        // A mirrored solid is always an exact copy.
        "creation_method" => mode == "Features",
        _ => true,
    }
}

/// The two patterns do not have a field with the same name and another condition.
fn pattern_shows(field: &str, shown: Shown<'_>) -> bool {
    match field {
        "base_point" => shown.choice("orientation", "Rotational") == "Fixed",
        "members" | "member_angle" => shown.has_steps("irregular"),
        "members1" | "member_distance1" => shown.has_steps("irregular1"),
        "members2" | "member_distance2" => shown.has_steps("irregular2"),
        "occurrence_base" => shown.choice("inclusion", "") == BY_POINT,
        _ => true,
    }
}

/// The number of items that a selector has.
pub(crate) fn selected_count(field: &str, values: &InitialPanelValues) -> usize {
    match values.get(field) {
        Some(PanelValue::Selection(items)) => items.len(),
        _ => 0,
    }
}

/// True when a selector has no item.
pub(crate) fn missing_selection(field: &str, values: &InitialPanelValues) -> bool {
    let is_empty = |items: &PanelValue| matches!(items, PanelValue::Selection(s) if s.is_empty());
    values.get(field).is_none_or(is_empty)
}

/// Tell the panel that a refused selector without an item needs one, thus the view does not keep
/// the preview of the values before (#4432).
pub(crate) fn require_item(panel: &mut PropertyPanelSpec, field: &str) {
    let controls = panel.sections.iter_mut().flat_map(|it| &mut it.controls);
    for control in controls {
        if let PanelControlSpec::Selector {
            id,
            min_count,
            selected_count: 0,
            ..
        } = control
            && id == field
        {
            *min_count = (*min_count).max(1);
        }
    }
}

/// The fields that the panel shows but that have no effect for the other values.
pub(crate) fn disabled_fields(
    command: &str,
    values: &InitialPanelValues,
) -> &'static [&'static str] {
    match command {
        planarize::COMMAND => planarize::disabled(values),
        project_curve::COMMAND => project_curve::disabled(values),
        curve_fillet::COMMAND => curve_fillet::disabled(values),
        symmetric_fillet::COMMAND => symmetric_fillet::disabled(values),
        detach::COMMAND => detach::disabled(values),
        extrude::COMMAND => extrude::output::disabled(),
        attach::COMMAND => attach::disabled(values),
        "Surface.Extend" if Shown(values).choice("extent", "Distance") == "Distance" => {
            &["percent"]
        }
        _ => achieved::disabled(command),
    }
}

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
        _ => surface_refusal(command, field, values),
    }
}

fn surface_refusal(command: &str, field: &str, values: &InitialPanelValues) -> Option<String> {
    match command {
        "Surface.Extend" => extend_refusal(field, values),
        "Surface.RuledSurface" => ruled_refusal(field, values),
        planarize::COMMAND => planarize::refusal(field, values),
        project_curve::COMMAND => project_curve::refusal(field, values),
        detach::COMMAND => detach::refusal(field, values),
        attach::COMMAND => attach::refusal(field, values),
        contour::COMMAND => contour::refusal(field, values),
        symmetry_align::COMMAND => symmetry_align::refusal(field, values),
        "Surface.Align" => refine_panels::align_refusal(field, values),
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

/// A line with a computed size, and the field above it.
pub(crate) fn computed_size(
    command: &str,
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
) -> Option<(&'static str, String)> {
    match command {
        // Without a partial chamfer the panel has no such control, and thus no line.
        "Modify.Chamfer" => {
            chamfer::driven_note(values, parameters).map(|text| ("partial_driven", text))
        }
        hole::COMMAND | "Modify.Slot" => hole::bore_note(values, parameters),
        thicken_offset::COMMAND => thicken_surface_note(values),
        extrude::COMMAND => extrude::output::kept_distance(values),
        _ => None,
    }
}

fn thicken_surface_note(values: &InitialPanelValues) -> Option<(&'static str, String)> {
    let is_surface =
        Shown(values).choice(thicken_offset::OUTPUT, "Join") == thicken_offset::SURFACE;
    is_surface.then(|| (thicken_offset::OUTPUT, "OffsetSrf".into()))
}

/// A choice field without the option that the other values do not permit.
pub(crate) fn without_unavailable(
    command: &str,
    mut control: PanelControlSpec,
    values: &InitialPanelValues,
) -> PanelControlSpec {
    let through_all = PanelValue::Choice("Through All".into());
    if command == extrude::COMMAND && values.get("extent") == Some(&through_all) {
        strip_through_all_join(&mut control);
    }
    if command == thicken_offset::COMMAND && Shown(values).is_on("automatic_blending") {
        strip_option(&mut control, "direction", "Symmetric");
    }
    control
}

fn strip_option(control: &mut PanelControlSpec, field: &str, hidden: &str) {
    if let PanelControlSpec::EnumChoice {
        id,
        options,
        selected,
        ..
    } = control
        && id == field
    {
        options.retain(|option| option != hidden || option == selected);
    }
}

fn surfacing_or_decal_shows(
    command: &str,
    field: &str,
    shown: Shown<'_>,
    values: &InitialPanelValues,
) -> bool {
    if command == decal::COMMAND {
        return decal_shows(field, values);
    }
    surfacing_shows(command, field, shown)
}

fn decal_shows(field: &str, values: &InitialPanelValues) -> bool {
    if field != "wrap_to_face" {
        return true;
    }
    !matches!(values.get("face"), Some(PanelValue::Selection(items)) if !items.is_empty())
}

fn strip_through_all_join(control: &mut PanelControlSpec) {
    if let PanelControlSpec::EnumChoice {
        id,
        options,
        selected,
        ..
    } = control
        && id == "boolean"
    {
        // A join through all material has no end. An option that is in use stays in view.
        options.retain(|option| option != "Join" || option == selected);
    }
}
