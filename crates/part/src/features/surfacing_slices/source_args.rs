// SPDX-License-Identifier: GPL-2.0-only
//! Arguments of the tools that make a curve or a mesh from selected sources, which it follows.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    eval_source::PartEvalSnapshot,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            CurveEditRecipe, SurfacingEvalOptions, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation,
        },
    },
    features::{
        add_registry::AddedFeature,
        arg_schema::FEATURE_NAME,
        feature_args::{optional_index_arg, vector_arg},
        wire_helpers::{dto::eval_length_expr_cm, wire_err},
        wire_plane_ref::resolve_origin_or_work_plane,
        wire_surfacing_refs::{finalize_surfacing_def, live_snapshot},
        wire_surfacing_trim::plane_reference,
    },
};
use oblikovati_api::wire::featureargs::SurfacingEntityRef;
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// The arguments of one `features.add` call and its kind, for the messages.
#[derive(Clone, Copy)]
pub(super) struct SourceArgs<'a> {
    pub(super) args: &'a Value,
    pub(super) kind: &'static str,
}

impl<'a> SourceArgs<'a> {
    pub(super) fn text(self, key: &str) -> Option<&'a str> {
        let text = self.args.get(key).and_then(Value::as_str);
        text.filter(|text| !text.trim().is_empty())
    }

    pub(super) fn required(self, key: &str) -> Result<&'a str, DomainError> {
        self.text(key)
            .ok_or_else(|| wire_err(self.label(key), "a value: it is missing"))
    }

    pub(super) fn length(self, doc: &PartDocument, key: &str) -> Result<f64, DomainError> {
        eval_length_expr_cm(doc, self.required(key)?, &self.label(key), 0.0)
    }

    /// As [`Self::length`], but `default` (cm) when the request has no `key`.
    pub(super) fn length_or(
        self,
        doc: &PartDocument,
        key: &str,
        default: f64,
    ) -> Result<f64, DomainError> {
        match self.text(key) {
            None => Ok(default),
            Some(_) => self.length(doc, key),
        }
    }

    pub(super) fn count(self, key: &str, default: usize) -> Result<usize, DomainError> {
        let Some(count) = optional_index_arg(self.args, key)? else {
            return Ok(default);
        };
        usize::try_from(count).map_err(|cause| wire_err(self.label(key), cause))
    }

    pub(super) fn number(self, key: &str, default: f64) -> Result<f64, DomainError> {
        let given = self.args.get(key).filter(|given| !given.is_null());
        let read = |given: &Value| {
            let number = given.as_f64();
            number.ok_or_else(|| wire_err(format!("{} {given}", self.label(key)), "a number"))
        };
        given.map_or(Ok(default), read)
    }

    /// Three numbers, for example a point in cm.
    pub(super) fn vector(self, key: &str) -> Result<Option<[f64; 3]>, DomainError> {
        let given = self.args.get(key).cloned().unwrap_or(Value::Null);
        let label = format!("{} {given}", self.label(key));
        let components = serde_json::from_value(given);
        vector_arg(components.map_err(|cause| wire_err(label, cause))?, key)
    }

    /// The reference of the work plane or origin plane in argument `key`.
    pub(super) fn plane(
        self,
        doc: &PartDocument,
        key: &str,
    ) -> Result<Option<SurfacingGeometryRef>, DomainError> {
        let Some(raw) = self.text(key) else {
            return Ok(None);
        };
        let plane = resolve_origin_or_work_plane(doc, raw, &self.label(key))?;
        plane_reference(doc, plane).map(Some)
    }

    /// The value that a table of (panel text, contract name) has for argument `key`.
    pub(super) fn choice(
        self,
        key: &str,
        names: &[(&str, &'static str)],
    ) -> Result<&'static str, DomainError> {
        let given = self.required(key)?;
        let found = names.iter().find(|(_, name)| *name == given);
        let names = || names.iter().map(|(_, name)| *name).collect::<Vec<_>>();
        found.map(|(_, name)| *name).ok_or_else(|| {
            wire_err(
                format!("{} {given:?}", self.label(key)),
                format!("one of {:?}", names()),
            )
        })
    }

    /// As [`Self::choice`], but the first value of the table when the request has no `key`.
    pub(super) fn choice_or_first(
        self,
        key: &str,
        names: &[(&str, &'static str)],
    ) -> Result<&'static str, DomainError> {
        match self.text(key) {
            None => Ok(names[0].1),
            Some(_) => self.choice(key, names),
        }
    }

    /// Refuse an argument that the selected operation does not read.
    pub(super) fn only(self, used: &[&str]) -> Result<(), DomainError> {
        let given = self.args.as_object().into_iter().flatten();
        let is_used = |key: &str| key == FEATURE_NAME || used.contains(&key);
        let unused = given.filter(|(key, value)| !value.is_null() && !is_used(key));
        let unused: Vec<_> = unused.map(|(key, _)| key.as_str()).collect();
        match unused.is_empty() {
            true => Ok(()),
            false => Err(wire_err(
                format!("{} {unused:?}", self.kind),
                format!("only {used:?} for this operation"),
            )),
        }
    }

    pub(super) fn label(self, key: &str) -> String {
        format!("{}.{key}", self.kind)
    }
}

/// The body with this reference key, or the body of a feature for `#<id>`.
pub(super) fn selected_body(text: &str) -> SurfacingEntityRef {
    let id = text.strip_prefix('#').and_then(|id| id.parse().ok());
    SurfacingEntityRef {
        feature_id: id.unwrap_or_default(),
        reference_key: if id.is_some() {
            String::new()
        } else {
            text.to_owned()
        },
        ..Default::default()
    }
}

fn resolve_surfacing_source(
    doc: &PartDocument,
    sources: &PartEvalSnapshot,
    kind: &str,
    source: (String, PartFeatureDefinition),
) -> Result<SurfacingOperation, DomainError> {
    let (_, PartFeatureDefinition::Surfacing(source)) = source else {
        return Err(wire_err(kind, "a surfacing feature"));
    };
    source
        .resolve_with_snapshot(sources, doc.first_rolled_back())
        .map_err(|cause| wire_err(kind, cause))
}

/// Make the feature with the geometry that its sources have now.
///
/// `operation` holds the sources; the recompute path makes the result from them. Thus a new
/// feature and a later recompute always use the same calculation.
pub(super) fn finalize_from_sources(
    (doc, eval): (&mut PartDocument, &mut PartEvaluationService),
    kind: &str,
    op: SurfacingOperation,
    refs: SurfacingInputRefs,
    (recipe, opts): (Option<CurveEditRecipe>, SurfacingEvalOptions),
) -> AddedFeature {
    let src = finalize_surfacing_def(doc, kind, op, refs.clone(), recipe.clone(), opts.clone())?;
    let evaluated = eval.evaluate(doc)?;
    let sources = live_snapshot(doc, &evaluated, &refs.sketch_curve_refs);
    let made = resolve_surfacing_source(doc, &sources, kind, src)?;
    finalize_surfacing_def(doc, kind, made, refs, recipe, opts)
}
