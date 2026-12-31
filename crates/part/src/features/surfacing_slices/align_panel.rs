// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Align Surface as API arguments (#4308, #4405).
use super::{
    achieved, align_direction_panel, align_spread_panel, align_structure_panel,
    panel_parts::{
        choice, continuity, number, operation, quantity, shown_continuity, shown_surfaces,
        surfaces, toggle,
    },
    refine_panels::surface_pair,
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
        symmetry::SurfaceBoundaryEdge,
    },
};
use oblikovati_api::wire::featureargs::KIND_ALIGN_SURFACE;
use serde_json::{Value, json};

pub(crate) const COMMAND: &str = "Surface.Align";

const MODIFY_MODES: &[(&str, &str)] = &[("Edge", "edge"), ("Project", "project")];
const MODIFIED: &str = "modify";
/// The first selected surface is the `slave` of the contract, and the second one is the `master`.
const CHANGED: [(&str, &str); 3] = [("First", "slave"), ("Second", "master"), ("Both", "both")];
const LOCK_TANGENT: &str = "lockTangent";
const INTERSECTION: &str = "intersection";
const EDGE_PLACES: [(&str, &str); 2] = [("Fixed", "fixed"), ("Free", "free")];
const INFLUENCE: &str = "positionInfluence";
const SIDES: &[&str] = &["UMin", "UMax", "VMin", "VMax"];

pub(super) const ALIGN_SECTIONS: &[SectionBlueprint] = &[SectionBlueprint {
    id: "align_surface",
    title: "Align Surface",
    collapsed: false,
    fields: &[
        surfaces("First and Second Surface", 2, 2),
        choice("slaveEdge", "First Edge", SIDES, "UMin"),
        choice("masterEdge", "Second Edge", SIDES, "UMax"),
        continuity("continuity", "Continuity", "G2"),
        choice(
            MODIFIED,
            "Modify",
            &[CHANGED[0].0, CHANGED[1].0, CHANGED[2].0],
            CHANGED[0].0,
        ),
        choice("modifyMode", "Rows to Modify", &["Edge", "Project"], "Edge"),
        choice(
            INTERSECTION,
            "Intersection",
            &[EDGE_PLACES[0].0, EDGE_PLACES[1].0],
            EDGE_PLACES[0].0,
        ),
        quantity(INFLUENCE, "Position Influence", Dimension::Unitless, "0"),
        align_direction_panel::ALIGNMENT_TYPE,
        align_direction_panel::VECTOR_OPTIONS,
        align_direction_panel::VECTOR_X,
        align_direction_panel::VECTOR_Y,
        align_direction_panel::VECTOR_Z,
        toggle("lockPosition", "Lock Position", false),
        toggle(LOCK_TANGENT, "Lock Tangent", false),
        quantity("tangentScale", "Tangent Scale", Dimension::Unitless, "1.0"),
        align_spread_panel::ENDS_ROW,
        align_spread_panel::START_SCALE,
        align_spread_panel::END_SCALE,
        quantity(
            "curvatureScale",
            "Curvature Scale",
            Dimension::Unitless,
            "1.0",
        ),
        align_spread_panel::BLENDING_ROW,
        align_spread_panel::EXTRA_ROWS,
        align_spread_panel::PARTIAL_ROW,
        align_spread_panel::START_ROW,
        align_spread_panel::END_ROW,
        align_structure_panel::EXPLICIT_CONTROL,
        align_structure_panel::DEGREE_ROW,
        align_structure_panel::SPANS_ROW,
        achieved::REACHED_ROW,
        achieved::RATE_ROW,
    ],
}];

pub(super) fn align_request(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.not_applicable(&[achieved::REACHED, achieved::RATE]);
    let [first, second] = surface_pair(input)?;
    let mut args = json!({
        "masterFaceKey": second,
        "slaveFaceKey": first,
        "masterEdgeKey": input.choice("masterEdge")?,
        "slaveEdgeKey": input.choice("slaveEdge")?,
        "continuity": input.choice("continuity")?.to_lowercase(),
        "modifyMode": input.choice_as("modifyMode", MODIFY_MODES)?,
        "lockPositionRow": input.toggle("lockPosition")?,
        "lockTangentRow": input.toggle(LOCK_TANGENT)?,
        "curvatureScale": input.expression("curvatureScale")?,
        MODIFIED: input.choice_as(MODIFIED, &CHANGED)?,
    });
    add_options(input, &mut args)?;
    Ok(PanelRequest::feature(KIND_ALIGN_SURFACE, args))
}

fn add_options(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    add_shared_change(input, args)?;
    align_direction_panel::add_direction(input, args)?;
    align_spread_panel::add_spread(input, args)?;
    align_structure_panel::add_structure(input, args)
}

/// Each choice has its own field for the change of the fixed surface.
fn add_shared_change(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let is_both = args[MODIFIED] == CHANGED[2].1;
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
    let is_both = is_chosen(MODIFIED, CHANGED[2].0, values);
    match field {
        INTERSECTION => is_both,
        INFLUENCE => !is_both && is_chosen("continuity", "G0", values),
        _ => align_direction_panel::is_shown(field, values)
            .or_else(|| align_spread_panel::is_shown(field, values))
            .or_else(|| align_structure_panel::is_shown(field, values))
            .unwrap_or_else(|| achieved::is_shown(field, values)),
    }
}

/// Why the panel cannot align yet: a locked tangent leaves nothing for the other surface.
pub(crate) fn align_refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let is_both = is_chosen(MODIFIED, CHANGED[2].0, values);
    if field == LOCK_TANGENT && is_locked(values) && is_both {
        return Some("Lock Tangent needs First or Second in Modify".into());
    }
    align_direction_panel::refusal(field, values)
}

fn is_locked(values: &InitialPanelValues) -> bool {
    values.get(LOCK_TANGENT) == Some(&PanelValue::Toggle(true))
}

/// The user locked the tangent row, thus only the first surface changes from now on. A later
/// choice of the user stays.
pub(super) fn follow_edit(field: &str, values: &mut InitialPanelValues) {
    if field == LOCK_TANGENT && is_locked(values) {
        values.insert(MODIFIED.into(), choice_value(CHANGED[0].0));
    }
    align_spread_panel::follow_edit(field, values);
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
    let mut shown = align_panel_values([slave_edge, master_edge], *continuity, options);
    shown.insert("surfaces".into(), picked_surfaces(def, options));
    shown.extend(shared_change_values(options));
    shown.extend(align_direction_panel::shown(options.direction));
    shown.extend(align_spread_panel::shown(options));
    shown.extend(align_structure_panel::shown(options.structure));
    shown
}

/// The definition has the fixed surface first, and the panel has the order of the picks.
fn picked_surfaces(def: &PartFeatureDefinition, options: AlignSurfaceOptions) -> PanelValue {
    let mut picked = shown_surfaces(def);
    if let (PanelValue::Selection(keys), false) = (&mut picked, options.moves_second) {
        keys.reverse();
    }
    picked
}

fn align_panel_values(
    [moved, fixed]: [&SurfaceBoundaryEdge; 2],
    continuity: ContinuityOrder,
    opt: AlignSurfaceOptions,
) -> InitialPanelValues {
    let [first, second] = match opt.moves_second {
        true => [fixed, moved],
        false => [moved, fixed],
    };
    panel_map([
        ("slaveEdge", choice_value(&format!("{first:?}"))),
        ("masterEdge", choice_value(&format!("{second:?}"))),
        ("continuity", shown_continuity(continuity)),
        ("modifyMode", choice_value(align_modify_label(opt.modify))),
        ("lockPosition", PanelValue::Toggle(opt.lock_position)),
        (LOCK_TANGENT, PanelValue::Toggle(opt.lock_tangent)),
        ("curvatureScale", number(opt.curvature_scale)),
    ])
}

fn shared_change_values(opt: AlignSurfaceOptions) -> InitialPanelValues {
    let changed = match (opt.both, opt.moves_second) {
        (Some(_), _) => CHANGED[2].0,
        (None, true) => CHANGED[1].0,
        (None, false) => CHANGED[0].0,
    };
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
