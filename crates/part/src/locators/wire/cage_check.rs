// SPDX-License-Identifier: GPL-2.0-only
//! The request for the checks of control cages (#4405).

use super::{
    bodies::{KeyedBody, keyed_bodies, listed_bodies},
    fields::RequestFields,
};
use crate::{
    PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
    },
    locators::{
        LocatorOptions,
        subdiv_check::{CageCheck, CageFault, CageFaults},
    },
};
use oblikovati_api::wire::{self, CageCheckArgs, CageCheckResult, METHOD_FREEFORM_CHECK_CAGES};
use oblikovati_foundation::DomainError;

/// A check with its switch, and the name and the text of its limit in the request.
type RequestedCheck = (CageCheck, bool, Option<(&'static str, String)>);

pub(super) fn check_cages(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: CageCheckArgs = decode_json(METHOD_FREEFORM_CHECK_CAGES, json)?;
    let options = cage_options(doc, &args)?;
    let evaluated = eval.evaluate(doc)?;
    let bodies = keyed_bodies(&evaluated)?;
    let listed = listed_bodies(&bodies, args.body_keys.as_deref())?;
    let forms = requested_forms(doc, &evaluated, &listed)?;
    let found = doc.checked_cages(&options, &forms);
    encode_json(&reply_of(&found, &bodies))
}

/// A hidden body is examined when the request names it.
fn requested_forms(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    listed: &[&KeyedBody<'_>],
) -> Result<Vec<u64>, DomainError> {
    if listed.is_empty() {
        return Ok(evaluated.checked_cage_forms(doc, None));
    }
    let forms = doc.shown_forms();
    let without = listed.iter().find(|body| !forms.contains(&body.feature.0));
    if let Some(body) = without {
        let subject = format!("bodyKeys {:?}", body.key);
        return Err(wire_err(subject, "a subdivision body with a control cage"));
    }
    let is_listed = |form: &u64| listed.iter().any(|body| body.feature.0 == *form);
    Ok(forms.into_iter().filter(is_listed).collect())
}

/// A number that is 0 is not in the request.
fn count_text(number: i64) -> String {
    match number {
        0 => String::new(),
        number => number.to_string(),
    }
}

fn requested_checks(args: &CageCheckArgs) -> [RequestedCheck; 5] {
    let triangles = args.check_triangles.as_deref().copied().unwrap_or(true);
    let valence = ("leastValence", count_text(args.least_valence));
    let sides = ("leastSides", count_text(args.least_sides));
    let gap = ("cvTolerance", args.cv_tolerance.clone());
    let length = ("cageEdgeTolerance", args.cage_edge_tolerance.clone());
    let overlaps = args.check_overlapping_cvs;
    [
        (CageCheck::StarPoints, args.check_star_points, Some(valence)),
        (CageCheck::Triangles, triangles, None),
        (CageCheck::FacesBySides, args.check_face_sides, Some(sides)),
        (CageCheck::OverlappingCvs, overlaps, Some(gap)),
        (CageCheck::ShortEdges, args.check_cage_edges, Some(length)),
    ]
}

fn cage_options(doc: &PartDocument, args: &CageCheckArgs) -> Result<LocatorOptions, DomainError> {
    let mut fields = RequestFields::new(doc);
    for (check, is_on, limit) in requested_checks(args) {
        fields.switch(check.field(), is_on);
        let Some((name, typed)) = limit.filter(|(_, typed)| !typed.is_empty()) else {
            continue;
        };
        if !is_on {
            let expected = format!("{} true, because the limit is for it", check.field());
            return Err(wire_err(format!("{name} {typed:?}"), expected));
        }
        if let Some(field) = check.limit() {
            fields.measure(field, (name, &typed))?;
        }
    }
    fields.options()
}

/// The name of the check in a reply.
fn word(check: CageCheck) -> String {
    match check {
        CageCheck::StarPoints => "starPoints",
        CageCheck::Triangles => "triangles",
        CageCheck::FacesBySides => "facesBySides",
        CageCheck::OverlappingCvs => "overlappingCvs",
        CageCheck::ShortEdges => "shortEdges",
    }
    .into()
}

fn reply_of(found: &CageFaults, bodies: &[KeyedBody<'_>]) -> CageCheckResult {
    let faults = found.faults.iter().map(|fault| fault_of(fault, bodies));
    let counts = found.counts.iter().map(|(check, count)| {
        let (check, count) = (word(*check), *count as i64);
        wire::CageCheckCount { check, count }
    });
    CageCheckResult {
        cages: found.cages as i64,
        faults: Some(faults.collect()),
        counts: Some(counts.collect()),
        unread: (!found.unread.is_empty()).then(|| found.unread.clone()),
    }
}

fn fault_of(fault: &CageFault, bodies: &[KeyedBody<'_>]) -> wire::CageFault {
    let body = bodies.iter().find(|body| body.feature.0 == fault.form);
    wire::CageFault {
        check: word(fault.check),
        body_key: body.map(|body| body.key.clone()).unwrap_or_default(),
        name: fault.object.clone(),
        problem: fault.problem.clone(),
        at: fault.at,
        corners: Some(fault.corners.clone()),
    }
}
