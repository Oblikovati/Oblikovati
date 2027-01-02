// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Symmetric Fillet.
use super::{
    super::{
        curve_line::{CONTACT_CURVES, CurveLine, EdgeUse, LineRequest, curve_line},
        source_args::SourceArgs,
    },
    FLOWS, MODES, SECTIONS, SIDES, TRIMS, place,
};
use crate::{
    feature::surfacing_feature::{SurfacingInputRefs, SurfacingOperation},
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, NO_ARGS},
        spec::prelude::*,
        wire_surfacing_fillets::{parse_curvature_side, parse_trim_type, resolve_set_surface},
        wire_surfacing_refs::{
            ResolvedSurfaceInput, collect_refs, eval_scalar_expr_or, finalize_with_refs,
        },
    },
    surfacing::{
        NurbsCurve3D,
        fillets_blends::{FilletContact, SurfaceFilletMode, SurfaceFilletSpec},
        primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_api::wire::featureargs::{KIND_SYMMETRIC_FILLET, SymmetricFillet};
use serde_json::Value;

/// The start of the name of a new feature.
const NAME: &str = "SymmetricFillet";
const SET_B_LABEL: &str = "symmetricFillet.setB";

pub(crate) const SYMMETRIC_FILLET_ARGS: ArgTable = ArgTable {
    number: &["rangeStart", "rangeEnd"],
    text: &["formFactor"],
    boolean: &["flipFillet", "chainSelect"],
    list: &[CONTACT_CURVES, "setB"],
    object: &["flowControl"],
    choice: &[
        (
            "sectionMode",
            &[SECTIONS[0].1, SECTIONS[1].1, SECTIONS[2].1, SECTIONS[3].1],
        ),
        ("curvatureSide", &[SIDES[0].1, SIDES[1].1, SIDES[2].1]),
        ("trimType", &[TRIMS[0].1, TRIMS[1].1, TRIMS[2].1]),
    ],
    limited: &[("flowControl", &[FLOWS[0].1, FLOWS[1].1])],
    ..NO_ARGS
};

/// Make a fillet from a curve on one surface to a second surface.
pub(crate) fn add_symmetric_fillet(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let request = serde_json::from_value(args.clone());
    let request: SymmetricFillet =
        request.map_err(|cause| wire_err(KIND_SYMMETRIC_FILLET, cause))?;
    let kind = KIND_SYMMETRIC_FILLET;
    let source = SourceArgs { args, kind };
    let follows_line = follows_line(source)?;
    let line = contact_line((doc, eval), source, &request)?;
    let second = resolve_set_surface(doc, eval, request.set_b.as_deref(), SET_B_LABEL)?;
    let contact = contact(&request, line.curves.clone(), follows_line);
    let sides = [line.host.patch.clone(), second.patch.clone()];
    let spec = fillet_spec(doc, source, &request, sides, contact)?;
    let op = SurfacingOperation::SurfaceFillet { spec };
    let (_, made) = finalize_with_refs(doc, KIND_SYMMETRIC_FILLET, op, references(line, second))?;
    Ok((NAME.into(), made))
}

/// The fillet needs the surface on the two sides of its contact line.
fn contact_line(
    part: (&mut PartDocument, &mut PartEvaluationService),
    source: SourceArgs<'_>,
    request: &SymmetricFillet,
) -> Result<CurveLine, DomainError> {
    let line = LineRequest {
        items: request.contact_curves.as_deref(),
        label: source.label(CONTACT_CURVES),
        edges: EdgeUse::Refused,
        chain: request.chain_select,
    };
    curve_line(part, &line)
}

fn references(line: CurveLine, second: ResolvedSurfaceInput) -> SurfacingInputRefs {
    SurfacingInputRefs {
        body_refs: collect_refs([line.host.geom_ref, second.geom_ref]),
        sketch_curve_refs: line.references,
        ..Default::default()
    }
}

fn contact(
    request: &SymmetricFillet,
    curves: Vec<NurbsCurve3D>,
    follows_line: bool,
) -> FilletContact {
    let range = [(&request.range_start, 0.0), (&request.range_end, 1.0)];
    FilletContact {
        flip: request.flip_fillet,
        range: range.map(|(given, default)| given.as_deref().copied().unwrap_or(default)),
        follows_line,
        chain: request.chain_select,
        ..FilletContact::along(curves)
    }
}

fn fillet_spec(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    request: &SymmetricFillet,
    sides: [NurbsSurfacePatch; 2],
    contact: FilletContact,
) -> Result<Box<SurfaceFilletSpec>, DomainError> {
    let section = source.choice_or_first("sectionMode", &SECTIONS)?;
    let mode = MODES[place(&SECTIONS.map(|(_, name)| name), &section)];
    let side = (source.kind, request.curvature_side.as_str());
    let trim = source.choice_or_first("trimType", &TRIMS)?;
    let factor = source.label("formFactor");
    Ok(Box::new(SurfaceFilletSpec {
        mode,
        curvature_side: parse_curvature_side(side, has_curvature(mode))?,
        form_factor: eval_scalar_expr_or(doc, &request.form_factor, 1.0, &factor)?,
        trim_type: parse_trim_type((source.kind, trim))?,
        ..SurfaceFilletSpec::from_contact(sides, contact)
    }))
}

fn has_curvature(mode: SurfaceFilletMode) -> bool {
    use SurfaceFilletMode::{G2Curvature, G3Curvature};
    matches!(mode, G2Curvature | G3Curvature)
}

/// The interior of the fillet follows the parameters of the contact line. The first and the last
/// edge are always free, because this version has no function for the other values (#4405).
fn follows_line(source: SourceArgs<'_>) -> Result<bool, DomainError> {
    let flow = &source.args["flowControl"];
    let is_free = |end: &&str| matches!(flow[*end].as_str(), None | Some("" | "free"));
    if let Some(end) = ["start", "end"].into_iter().find(|end| !is_free(end)) {
        let subject = format!("{}.{end} {}", source.label("flowControl"), flow[end]);
        return Err(wire_err(subject, "\"free\", the only supported value"));
    }
    Ok(flow["interior"] == FLOWS[1].1)
}
