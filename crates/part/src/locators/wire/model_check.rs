// SPDX-License-Identifier: GPL-2.0-only
//! The request for Check Model (#4405).

use super::{
    bodies::{keyed_bodies, listed_bodies},
    fields::{RequestFields, word_of},
};
use crate::{
    PartDocument,
    eval::EvaluatedPart,
    features::wire_helpers::wire_err,
    locators::{
        LocatorOptions,
        list_field::OBJECTS,
        model_check::ModelDefect,
        model_check_fields::{
            CHECK_ANGLE, CHECK_GAP, CHECK_RATIO, CUSTOM, DUPLICATES, KINDS, REPORT,
        },
        model_check_panel::{Check, switched_checks},
        number_field::NumberField,
    },
};
use oblikovati_api::wire::{
    CheckedObject, ContinuityTolerances, ModelCheck, ModelCheckArgs, ModelCheckFinding,
    ModelCheckResult,
};
use oblikovati_foundation::DomainError;

const OBJECT_WORDS: [(&str, &str); 3] =
    [("visible", "Visible"), ("active", "Active"), ("all", "All")];
const KIND_WORDS: [(&str, &str); 3] = [
    ("both", "Both"),
    ("surfaces", "Surfaces"),
    ("curves", "Curves"),
];
const REPORT_WORDS: [(&str, &str); 2] = [("errors", "Errors"), ("all", "All")];
const COPY_WORDS: [(&str, &str); 3] = [
    ("copies", "Copies"),
    ("withinTolerance", "Duplicates Within Tolerance"),
    ("off", "Off"),
];

/// The name of a check in a request: "shortEdges" for the switch "checkShortEdges".
fn word(check: Check) -> String {
    let Some((switch, _)) = check.row() else {
        return "duplicates".into();
    };
    let mut letters = switch.trim_start_matches("check").chars();
    let first = letters.next().map(|first| first.to_ascii_lowercase());
    first.into_iter().chain(letters).collect()
}

fn check_of(name: &str) -> Result<Check, DomainError> {
    let found = switched_checks().find(|check| word(*check) == name);
    found.ok_or_else(|| {
        let known: Vec<String> = switched_checks().map(word).collect();
        wire_err(format!("check {name:?}"), known.join(", "))
    })
}

/// A form of the surface that a receiving system can take, but not each of them.
fn severity(check: Check) -> &'static str {
    match check {
        Check::Rationals
        | Check::Periodics
        | Check::TrimRegions
        | Check::MultipleKnots
        | Check::TangentBreaks
        | Check::Degree
        | Check::Spans
        | Check::Planar => "warning",
        _ => "error",
    }
}

fn refuse_what_has_no_effect(args: &ModelCheckArgs) -> Result<(), DomainError> {
    if args.treat_reversed_as_duplicates.as_deref() == Some(&false) {
        let subject = "treatReversedAsDuplicates false";
        return Err(wire_err(subject, "true: a reversed copy is always a copy"));
    }
    let rate = args.tolerances.as_ref().map(|it| it.curvature_rate_rel);
    if let Some(rate) = rate.filter(|rate| *rate != 0.0) {
        let subject = format!("tolerances.curvatureRateRel {rate}");
        return Err(wire_err(subject, "no value: no check reads it"));
    }
    let has_keys = args.body_keys.as_ref().is_some_and(|keys| !keys.is_empty());
    if has_keys && args.objects != "active" {
        let subject = format!("bodyKeys with objects {:?}", args.objects);
        return Err(wire_err(subject, "objects \"active\""));
    }
    Ok(())
}

fn check_options(doc: &PartDocument, args: &ModelCheckArgs) -> Result<LocatorOptions, DomainError> {
    refuse_what_has_no_effect(args)?;
    let mut fields = RequestFields::new(doc);
    fields.choose(&OBJECTS, word_of("objects", &args.objects, &OBJECT_WORDS)?);
    fields.choose(&KINDS, word_of("kind", &args.kind, &KIND_WORDS)?);
    fields.choose(&REPORT, word_of("report", &args.report, &REPORT_WORDS)?);
    let copies = word_of("duplicates", &args.duplicates, &COPY_WORDS)?;
    fields.choose(&DUPLICATES, copies);
    take_checks(&mut fields, args.checks.as_deref().unwrap_or_default())?;
    if let Some(given) = args.tolerances.as_deref() {
        take_tolerances(&mut fields, given)?;
    }
    let options = fields.options()?;
    refuse_normals_with_short_edges(&options)?;
    Ok(options)
}

/// A list of checks switches all other ones off.
fn take_checks(fields: &mut RequestFields<'_>, checks: &[ModelCheck]) -> Result<(), DomainError> {
    let mut wanted = Vec::new();
    for entry in checks {
        let check = check_of(&entry.check)?;
        if wanted.contains(&check) {
            let subject = format!("check {:?} two times", entry.check);
            return Err(wire_err(subject, "each check one time"));
        }
        wanted.push(check);
        take_limit(fields, check, entry)?;
    }
    let changed = switched_checks().filter(|_| !checks.is_empty());
    for (check, (switch, _)) in changed.filter_map(|check| Some((check, check.row()?))) {
        fields.switch(switch, wanted.contains(&check));
    }
    Ok(())
}

fn take_limit(
    fields: &mut RequestFields<'_>,
    check: Check,
    entry: &ModelCheck,
) -> Result<(), DomainError> {
    if entry.limit.is_empty() {
        return Ok(());
    }
    let name = format!("limit of {:?}", entry.check);
    match check.row().and_then(|(_, limit)| limit) {
        Some(field) => fields.measure(field, (&name, &entry.limit)),
        None => {
            let subject = format!("{name} {:?}", entry.limit);
            Err(wire_err(subject, "no limit for this check"))
        }
    }
}

fn take_tolerances(
    fields: &mut RequestFields<'_>,
    given: &ContinuityTolerances,
) -> Result<(), DomainError> {
    fields.switch(CUSTOM, true);
    take_tolerance(fields, &CHECK_GAP, ("position", given.position, 1.0))?;
    let degree = 1.0_f64.to_radians();
    take_tolerance(
        fields,
        &CHECK_ANGLE,
        ("tangentDeg", given.tangent_deg, degree),
    )?;
    take_tolerance(
        fields,
        &CHECK_RATIO,
        ("curvatureRel", given.curvature_rel, 1.0),
    )
}

/// A tolerance that is 0 is not in the request.
fn take_tolerance(
    fields: &mut RequestFields<'_>,
    field: &NumberField,
    (name, given, unit): (&str, f64, f64),
) -> Result<(), DomainError> {
    if given == 0.0 {
        return Ok(());
    }
    fields.number(field, (&format!("tolerances.{name} {given}"), given * unit))
}

fn refuse_normals_with_short_edges(options: &LocatorOptions) -> Result<(), DomainError> {
    let normals = [Check::VisualNormals, Check::GeometricNormals];
    let normal = normals.into_iter().find(|check| check.is_on(options));
    match normal.filter(|_| Check::ShortEdges.is_on(options)) {
        Some(check) => {
            let subject = format!("check {:?} with \"shortEdges\"", word(check));
            Err(wire_err(
                subject,
                "one of the two: correct short edges first",
            ))
        }
        None => Ok(()),
    }
}

impl EvaluatedPart {
    /// The answer to the request `analysis.checkModel` for `part`. `picked` has the selected items,
    /// such as `body:<key>`, for the objects "active" without a list of bodies.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::wire::ModelCheckArgs;
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// let found = evaluated.answer_model_check(&part, &ModelCheckArgs::default(), &[]).unwrap();
    /// assert_eq!(found.checked_count, 0);
    /// ```
    pub fn answer_model_check(
        &self,
        part: &PartDocument,
        args: &ModelCheckArgs,
        picked: &[String],
    ) -> Result<ModelCheckResult, DomainError> {
        let options = check_options(part, args)?;
        let bodies = keyed_bodies(self)?;
        let listed = listed_bodies(&bodies, args.body_keys.as_deref())?;
        let listed: Vec<String> = listed
            .iter()
            .map(|body| format!("body:{}", body.key))
            .collect();
        let items = if listed.is_empty() { picked } else { &listed };
        let (count, found) = self.checked_model(part, &options, items)?;
        Ok(reply_of(count, &found, REPORT.of(&options) == 1))
    }
}

fn reply_of(count: usize, found: &[ModelDefect], lists_passed: bool) -> ModelCheckResult {
    let passed = found.iter().filter(|it| !it.is_problem());
    let passed = passed.map(|it| CheckedObject {
        body_key: it.body.clone(),
        name: it.object.clone(),
    });
    ModelCheckResult {
        checked_count: count as i64,
        findings: Some(found.iter().filter_map(finding_of).collect()),
        passed: lists_passed.then(|| passed.collect()),
    }
}

fn finding_of(defect: &ModelDefect) -> Option<ModelCheckFinding> {
    let check = defect.check?;
    let measured = defect.measured;
    // A curve of a sketch has no key of a face or an edge.
    let keys = ["face:", "edge:"].into_iter();
    let key = keys.filter_map(|kind| defect.surface.strip_prefix(kind));
    Some(ModelCheckFinding {
        check: word(check),
        severity: severity(check).into(),
        body_key: defect.body.clone(),
        entity_key: key.map(str::to_owned).next().unwrap_or_default(),
        name: defect.object.clone(),
        problem: defect.problem.clone(),
        value: measured.map(|it| Box::new(it.value)),
        limit: measured.map(|it| Box::new(it.limit)),
        unit: measured.map_or_else(String::new, |it| it.unit.into()),
        at: Some(Box::new(defect.at)),
    })
}
