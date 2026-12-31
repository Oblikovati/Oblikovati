// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the align, rebuild, and fair tools as API arguments (#4308).
use super::achieved;
use super::panel_parts::{
    choice, continuity, number, operation, quantity, shown_continuity, shown_surfaces, surfaces,
    toggle,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
    },
    surfacing::{
        ContinuityOrder,
        align_rebuild::{AlignIntersection, AlignModifyMode, AlignSurfaceOptions},
    },
};
use oblikovati_api::wire::featureargs::{
    KIND_ALIGN_SURFACE, KIND_FAIR_SURFACE, KIND_REBUILD_SURFACE,
};
use serde_json::{Value, json};

const MODIFY_MODES: &[(&str, &str)] = &[("Edge", "edge"), ("Project", "project")];
const MODIFIED: &str = "modify";
const CHANGED: [(&str, &str); 2] = [("Moved", "slave"), ("Both", "both")];
const INTERSECTION: &str = "intersection";
const EDGE_PLACES: [(&str, &str); 2] = [("Fixed", "fixed"), ("Free", "free")];
const INFLUENCE: &str = "positionInfluence";
const SIDES: &[&str] = &["UMin", "UMax", "VMin", "VMax"];

pub(super) const ALIGN_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "align_surface",
    title: "Align Surface",
    collapsed: false,
    fields: &[
        surfaces("Fixed and Moved Surface", 2, 2),
        choice("masterEdge", "Fixed Edge", SIDES, "UMax"),
        choice("slaveEdge", "Moved Edge", SIDES, "UMin"),
        continuity("continuity", "Continuity", "G2"),
        choice("modifyMode", "Modify", &["Edge", "Project"], "Edge"),
        choice(
            MODIFIED,
            "Surfaces to Modify",
            &[CHANGED[0].0, CHANGED[1].0],
            CHANGED[0].0,
        ),
        choice(
            INTERSECTION,
            "Intersection",
            &[EDGE_PLACES[0].0, EDGE_PLACES[1].0],
            EDGE_PLACES[0].0,
        ),
        quantity(INFLUENCE, "Position Influence", Dimension::Unitless, "0"),
        toggle("lockPosition", "Lock Position", false),
        toggle("lockTangent", "Lock Tangent", false),
        quantity("tangentScale", "Tangent Scale", Dimension::Unitless, "1.0"),
        quantity(
            "curvatureScale",
            "Curvature Scale",
            Dimension::Unitless,
            "1.0",
        ),
        achieved::REACHED_ROW,
        achieved::RATE_ROW,
    ],
}];

pub(super) const REBUILD_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "rebuild_surface",
    title: "Rebuild Surface",
    collapsed: false,
    fields: &[
        surfaces("Target Surface", 1, 1),
        quantity("degreeU", "Degree U", Dimension::Unitless, "3"),
        quantity("degreeV", "Degree V", Dimension::Unitless, "3"),
        quantity("spansU", "Spans U", Dimension::Unitless, "2"),
        quantity("spansV", "Spans V", Dimension::Unitless, "2"),
        toggle("nonRational", "Non-Rational", false),
        // Zero means that the spans stay as they are. A longer label leaves no space for the value.
        quantity("maxDeviation", "Max Deviation", Dimension::Length, "0 cm"),
        achieved::ROW,
    ],
}];

pub(super) const FAIR_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "fair_surface",
    title: "Fair Surface",
    collapsed: false,
    fields: &[
        surfaces("Target Surface", 1, 1),
        quantity(
            "smoothingFactor",
            "Smoothing Factor",
            Dimension::Unitless,
            "0.4",
        ),
        quantity("iterations", "Iterations", Dimension::Unitless, "10"),
        toggle("lockBoundary", "Lock Boundary", true),
        toggle("smoothU", "Smooth U", true),
        toggle("smoothV", "Smooth V", true),
        quantity(
            "edgeInfluence",
            "Edge Influence",
            Dimension::Unitless,
            "1.0",
        ),
        achieved::ROW,
    ],
}];

/// Two different surfaces.
pub(super) fn surface_pair(input: &mut PanelInput<'_>) -> Result<[String; 2], DomainError> {
    match <[String; 2]>::try_from(input.surfaces("surfaces")?) {
        Ok(pair) if pair[0] != pair[1] => Ok(pair),
        _ => Err(input.refuse("surfaces", "two different surfaces")),
    }
}

fn one_surface(input: &mut PanelInput<'_>) -> Result<String, DomainError> {
    match <[String; 1]>::try_from(input.surfaces("surfaces")?) {
        Ok([only]) => Ok(only),
        Err(_) => Err(input.refuse("surfaces", "one surface")),
    }
}

pub(super) fn align_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[achieved::REACHED, achieved::RATE]);
    let [fixed, moved] = surface_pair(input)?;
    let mut args = json!({
        "masterFaceKey": fixed,
        "slaveFaceKey": moved,
        "masterEdgeKey": input.choice("masterEdge")?,
        "slaveEdgeKey": input.choice("slaveEdge")?,
        "continuity": input.choice("continuity")?.to_lowercase(),
        "modifyMode": input.choice_as("modifyMode", MODIFY_MODES)?,
        "lockPositionRow": input.toggle("lockPosition")?,
        "lockTangentRow": input.toggle("lockTangent")?,
        "tangentScale": input.expression("tangentScale")?,
        "curvatureScale": input.expression("curvatureScale")?,
        MODIFIED: input.choice_as(MODIFIED, &CHANGED)?,
    });
    add_shared_change(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_ALIGN_SURFACE, args))
}

/// Each choice has its own field for the change of the fixed surface.
fn add_shared_change(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let is_both = args[MODIFIED] == CHANGED[1].1;
    match is_both {
        true => args[INTERSECTION] = json!(input.choice_as(INTERSECTION, &EDGE_PLACES)?),
        false => input.not_applicable(&[INTERSECTION]),
    }
    match !is_both && args["continuity"] == "g0" {
        true => args[INFLUENCE] = json!(input.expression(INFLUENCE)?),
        false => input.not_applicable(&[INFLUENCE]),
    }
    Ok(())
}

fn is_chosen(field: &str, option: &str, values: &InitialPanelValues) -> bool {
    matches!(values.get(field), Some(PanelValue::Choice(chosen)) if chosen == option)
}

/// True when the alignment panel shows `field`.
pub(crate) fn align_shows(field: &str, values: &InitialPanelValues) -> bool {
    let is_both = is_chosen(MODIFIED, CHANGED[1].0, values);
    match field {
        INTERSECTION => is_both,
        INFLUENCE => !is_both && is_chosen("continuity", "G0", values),
        _ => achieved::is_shown(field, values),
    }
}

/// Why the panel cannot align yet: a locked tangent leaves nothing for the other surface.
pub(crate) fn align_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let is_locked = values.get("lockTangent") == Some(&PanelValue::Toggle(true));
    let is_both = is_chosen(MODIFIED, CHANGED[1].0, values);
    (field == "lockTangent" && is_locked && is_both)
        .then(|| "Lock Tangent needs Moved in Surfaces to Modify".into())
}

pub(super) fn rebuild_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[achieved::FIELD]);
    let mut args = json!({
        "targetFaceKey": one_surface(input)?,
        "degreeU": input.count("degreeU")?,
        "degreeV": input.count("degreeV")?,
        "spansU": input.count("spansU")?,
        "spansV": input.count("spansV")?,
        "nonRational": input.toggle("nonRational")?,
    });
    if input.length_cm("maxDeviation")? != 0.0 {
        args["maxDeviation"] = json!(input.expression("maxDeviation")?);
    }
    Ok(PanelRequest::feature(KIND_REBUILD_SURFACE, args))
}

pub(super) fn fair_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[achieved::FIELD]);
    let args = json!({
        "targetFaceKey": one_surface(input)?,
        "smoothingFactor": input.expression("smoothingFactor")?,
        "iterations": input.count("iterations")?,
        "lockBoundary": input.toggle("lockBoundary")?,
        "smoothU": input.toggle("smoothU")?,
        "smoothV": input.toggle("smoothV")?,
        "edgeInfluence": input.expression("edgeInfluence")?,
    });
    Ok(PanelRequest::feature(KIND_FAIR_SURFACE, args))
}

pub(super) fn hydrate_align(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::AlignSurface {
        master_edge,
        slave_edge,
        continuity,
        options,
        ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    let options = options.unwrap_or_default();
    let mut shown = align_panel_values(def, master_edge, slave_edge, *continuity, options);
    shown.extend(shared_change_values(options));
    shown
}

fn align_panel_values(
    def: &PartFeatureDefinition,
    master_edge: &impl std::fmt::Debug,
    slave_edge: &impl std::fmt::Debug,
    continuity: ContinuityOrder,
    opt: AlignSurfaceOptions,
) -> InitialPanelValues {
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("masterEdge", choice_value(&format!("{master_edge:?}"))),
        ("slaveEdge", choice_value(&format!("{slave_edge:?}"))),
        ("continuity", shown_continuity(continuity)),
        ("modifyMode", choice_value(align_modify_label(opt.modify))),
        ("lockPosition", PanelValue::Toggle(opt.lock_position)),
        ("lockTangent", PanelValue::Toggle(opt.lock_tangent)),
        ("tangentScale", number(opt.tangent_scale)),
        ("curvatureScale", number(opt.curvature_scale)),
    ])
}

fn shared_change_values(opt: AlignSurfaceOptions) -> InitialPanelValues {
    let changed = CHANGED[usize::from(opt.both.is_some())].0;
    panel_map([
        (MODIFIED, choice_value(changed)),
        (INTERSECTION, choice_value(intersection_label(opt.both))),
        (INFLUENCE, number(opt.position_influence.unwrap_or(0.0))),
    ])
}

const fn intersection_label(both: Option<AlignIntersection>) -> &'static str {
    match both {
        Some(AlignIntersection::Free) => EDGE_PLACES[1].0,
        _ => EDGE_PLACES[0].0,
    }
}

fn align_modify_label(mode: AlignModifyMode) -> &'static str {
    if matches!(mode, AlignModifyMode::Project) {
        "Project"
    } else {
        "Edge"
    }
}

pub(super) fn hydrate_rebuild(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::RebuildSurface {
        u_degree,
        v_degree,
        u_spans,
        v_spans,
        non_rational,
        max_deviation,
        ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    rebuild_panel_values(
        def,
        (*u_degree, *v_degree, *u_spans, *v_spans),
        *non_rational,
        *max_deviation,
    )
}

fn rebuild_panel_values(
    def: &PartFeatureDefinition,
    (u_deg, v_deg, u_spans, v_spans): (usize, usize, usize, usize),
    non_rational: bool,
    max_deviation: Option<f64>,
) -> InitialPanelValues {
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("degreeU", number(u_deg as f64)),
        ("degreeV", number(v_deg as f64)),
        ("spansU", number(u_spans as f64)),
        ("spansV", number(v_spans as f64)),
        ("nonRational", PanelValue::Toggle(non_rational)),
        ("maxDeviation", expr_val(max_deviation.unwrap_or(0.0), "cm")),
    ])
}

pub(super) fn hydrate_fair(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::FairSurface {
        smoothing_factor,
        iterations,
        lock_boundary,
        smooth_u,
        smooth_v,
        edge_influence,
        ..
    }) = operation(def)
    else {
        return InitialPanelValues::new();
    };
    fair_panel_values(
        def,
        (*smoothing_factor, *iterations, *edge_influence),
        (*lock_boundary, *smooth_u, *smooth_v),
    )
}

fn fair_panel_values(
    def: &PartFeatureDefinition,
    (smoothing_factor, iterations, edge_influence): (f64, usize, f64),
    (lock_boundary, smooth_u, smooth_v): (bool, bool, bool),
) -> InitialPanelValues {
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("smoothingFactor", number(smoothing_factor)),
        ("iterations", number(iterations as f64)),
        ("lockBoundary", PanelValue::Toggle(lock_boundary)),
        ("smoothU", PanelValue::Toggle(smooth_u)),
        ("smoothV", PanelValue::Toggle(smooth_v)),
        ("edgeInfluence", number(edge_influence)),
    ])
}
