// SPDX-License-Identifier: GPL-2.0-only
//! The panels of the surface fillet, align, rebuild, and fair tools as API arguments (#4308).
use super::achieved;
use super::panel_parts::{
    choice, continuity, number, operation, quantity, shown_choice, shown_continuity,
    shown_surfaces, surfaces, toggle,
};
use crate::{
    feature::surfacing_feature::SurfacingOperation,
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
    },
    surfacing::{
        ContinuityOrder,
        align_rebuild::{AlignModifyMode, AlignSurfaceOptions},
        fillets_blends::{FilletTrimType, SurfaceFilletMode},
    },
};
use oblikovati_api::wire::featureargs::{
    KIND_ALIGN_SURFACE, KIND_FAIR_SURFACE, KIND_REBUILD_SURFACE, KIND_SURFACE_FILLET,
};
use serde_json::json;

const SECTION_MODES: &[(&str, &str)] = &[
    ("Circular", "circular"),
    ("Chordal", "chordal"),
    ("G2Curvature", "g2Curvature"),
    ("G3", "g3"),
    ("G1Tangent", "g1Tangent"),
    ("Chamfer", "chamfer"),
];
pub(super) const SECTION_MODE_OPTS: &[&str] = &[
    "Circular",
    "Chordal",
    "G2Curvature",
    "G3",
    "G1Tangent",
    "Chamfer",
];
const TRIM_TYPES: &[(&str, &str)] = &[
    ("Off", "off"),
    ("Automatic", "auto"),
    ("Curves on Surface", "curvesOnSurface"),
];
const MODIFY_MODES: &[(&str, &str)] = &[("Edge", "edge"), ("Project", "project")];
const SIDES: &[&str] = &["UMin", "UMax", "VMin", "VMax"];

pub(super) const FILLET_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "surface_fillet",
    title: "Surface Fillet",
    collapsed: false,
    fields: &[
        surfaces("Support Surfaces", 2, 2),
        quantity("radius", "Radius or Chord", Dimension::Length, "1.0 cm"),
        choice("sectionMode", "Section Mode", SECTION_MODE_OPTS, "Circular"),
        quantity("formFactor", "Form Factor", Dimension::Unitless, "1.0"),
        choice(
            "trimType",
            "Trim Surfaces",
            &["Off", "Automatic", "Curves on Surface"],
            "Off",
        ),
        toggle("flipNormalA", "Flip Side A", false),
        toggle("flipNormalB", "Flip Side B", false),
    ],
}];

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
fn surface_pair(input: &mut PanelInput<'_>) -> Result<[String; 2], DomainError> {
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

pub(super) fn fillet_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let [first, second] = surface_pair(input)?;
    let args = json!({
        "setA": [{ "referenceKey": first }],
        "setB": [{ "referenceKey": second }],
        "radius": input.expression("radius")?,
        "sectionMode": input.choice_as("sectionMode", SECTION_MODES)?,
        "formFactor": input.expression("formFactor")?,
        "trimType": input.choice_as("trimType", TRIM_TYPES)?,
        "flipNormalA": input.toggle("flipNormalA")?,
        "flipNormalB": input.toggle("flipNormalB")?,
    });
    Ok(PanelRequest::feature(KIND_SURFACE_FILLET, args))
}

pub(super) fn align_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[achieved::REACHED, achieved::RATE]);
    let [fixed, moved] = surface_pair(input)?;
    let args = json!({
        "masterFaceKey": fixed,
        "slaveFaceKey": moved,
        "masterEdgeKey": input.choice("masterEdge")?,
        "slaveEdgeKey": input.choice("slaveEdge")?,
        "continuity": input.choice("continuity")?.to_lowercase(),
        "modifyMode": input.choice_as("modifyMode", MODIFY_MODES)?,
        "tangentScale": input.expression("tangentScale")?,
        "curvatureScale": input.expression("curvatureScale")?,
    });
    Ok(PanelRequest::feature(KIND_ALIGN_SURFACE, args))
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

pub(super) fn hydrate_fillet(def: &PartFeatureDefinition, _: &PartDocument) -> InitialPanelValues {
    let Some(SurfacingOperation::SurfaceFillet { spec }) = operation(def) else {
        return InitialPanelValues::new();
    };
    let trim = match spec.trim_type {
        FilletTrimType::Automatic => "auto",
        FilletTrimType::Manual => "curvesOnSurface",
        FilletTrimType::None => "off",
    };
    let mode = shown_choice(SECTION_MODES, fillet_mode_wire(spec.mode));
    panel_map([
        ("surfaces", shown_surfaces(def)),
        ("radius", expr_val(spec.radius, "cm")),
        ("sectionMode", mode),
        ("formFactor", number(spec.form_factor)),
        ("trimType", shown_choice(TRIM_TYPES, trim)),
        ("flipNormalA", PanelValue::Toggle(spec.flip_normal_a)),
        ("flipNormalB", PanelValue::Toggle(spec.flip_normal_b)),
    ])
}

fn fillet_mode_wire(mode: SurfaceFilletMode) -> &'static str {
    match mode {
        SurfaceFilletMode::Circular => "circular",
        SurfaceFilletMode::Chordal => "chordal",
        SurfaceFilletMode::G2Curvature => "g2Curvature",
        SurfaceFilletMode::G3Curvature => "g3",
        SurfaceFilletMode::G1Tangent => "g1Tangent",
        SurfaceFilletMode::G0Chamfer => "chamfer",
    }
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
    align_panel_values(
        def,
        master_edge,
        slave_edge,
        *continuity,
        options.unwrap_or_default(),
    )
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
        ("tangentScale", number(opt.tangent_scale)),
        ("curvatureScale", number(opt.curvature_scale)),
    ])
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
