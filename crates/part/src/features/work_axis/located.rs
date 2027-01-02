// SPDX-License-Identifier: GPL-2.0-only
//! A work axis of kind `line`: an origin, a direction, and the length of a vector (#4430).

use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        work_axis::{WorkAxisConstruction, WorkAxisLine},
        work_geometry::DatumLength,
    },
    features::{
        feature_args::{positive_length, refuse_unused},
        linked_args::SizeLinks,
        sized_datum::{lengths, size_text, with_sizes},
        wire_helpers::{vec3_from, wire_err},
    },
};
use oblikovati_api::wire::{CreateWorkAxisArgs, METHOD_WORK_AXES_CREATE};
use oblikovati_foundation::{Dimension, DomainError, Vec3};
use serde_json::{Value, json};

const SUBJECT: &str = "work axis";

/// The inputs of an axis that follows no other geometry.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct LocatedAxis {
    pub(crate) origin: [DatumLength; 3],
    pub(crate) direction: [f64; 3],
    /// None for an axis without an end.
    pub(crate) length: Option<DatumLength>,
}

impl LocatedAxis {
    /// The index of the length in the sizes of the API.
    pub(crate) const LENGTH: i64 = 3;

    /// The inputs of `def`, or nothing when the axis follows other geometry.
    pub(crate) fn of(def: &PartFeatureDefinition) -> Option<Self> {
        let (origin, direction, length) = match def {
            PartFeatureDefinition::Axis(line) => {
                let origin = line.origin().map(DatumLength::Constant);
                (origin, line.direction(), None)
            }
            PartFeatureDefinition::WorkAxis(axis) => axis.located()?,
            _ => return None,
        };
        Some(Self {
            origin,
            direction,
            length,
        })
    }

    /// Numbers without an end make the line itself; a parameter and an end keep their inputs.
    pub(crate) fn definition(self) -> Result<PartFeatureDefinition, DomainError> {
        let (direction, length) = (self.direction, self.length);
        let numbers = self.origin.map(|length| match length {
            DatumLength::Constant(number) => Some(number),
            DatumLength::Parameter(_) => None,
        });
        let line = WorkAxisLine::new(numbers.map(Option::unwrap_or_default), direction);
        let line = line.map_err(|cause| wire_err("work axis line", cause))?;
        if length.is_none() && numbers.iter().all(Option::is_some) {
            return Ok(PartFeatureDefinition::Axis(line));
        }
        let axis = WorkAxisConstruction::Located {
            origin: self.origin,
            direction,
            length,
        };
        Ok(PartFeatureDefinition::WorkAxis(Box::new(axis)))
    }

    /// Each size with its index and its label, in the order of the API.
    pub(crate) fn sizes(&self) -> impl Iterator<Item = (i64, &'static str, DatumLength)> {
        let origin = ["Origin X", "Origin Y", "Origin Z"].into_iter();
        let all = origin.zip(self.origin);
        let all = all.chain(self.length.map(|length| ("Length", length)));
        (0..)
            .zip(all)
            .map(|(index, (label, size))| (index, label, size))
    }
}

/// The axis of a request. The origin is three numbers, and the end is a length or a place.
pub(crate) fn from_request(
    doc: &mut PartDocument,
    req: &CreateWorkAxisArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let origin = vec3_from(req.origin.as_deref(), [0.0; 3])?;
    let Some(end) = req.end_point.as_deref() else {
        let direction = vec3_from(req.direction.as_deref(), [0.0, 0.0, 1.0])?;
        let body = json!({ "origin": origin, "length": req.length });
        return from_sizes(doc, &body, direction, SizeLinks::Make);
    };
    let others = [
        ("endPoint with direction", req.direction.is_some()),
        ("endPoint with length", !req.length.trim().is_empty()),
    ];
    refuse_unused(METHOD_WORK_AXES_CREATE, &others)?;
    let along = Vec3::sub(vec3_from(Some(end), [0.0; 3])?, origin);
    let body = json!({ "origin": origin, "length": Vec3::dot(along, along).sqrt() });
    // The refusal of a place without a distance names the length, not the direction.
    from_sizes(doc, &body, along, SizeLinks::Make)
}

/// The axis with the `origin` and the `length` in `body`, which can be numbers or expressions. The
/// requests and the panels use this function.
pub(crate) fn from_sizes(
    doc: &mut PartDocument,
    body: &Value,
    direction: [f64; 3],
    links: SizeLinks,
) -> Result<PartFeatureDefinition, DomainError> {
    let length = end_size(doc, &body["length"]);
    let has_end = !length.is_null();
    let sizes = json!({ "origin": body["origin"], "length": length });
    with_sizes(doc, &sizes, links, |doc, sizes| {
        let length = has_end.then(|| positive_length(doc, sizes, "length", SUBJECT));
        LocatedAxis {
            length: length.transpose()?,
            origin: lengths(doc, &sizes["origin"])?,
            direction,
        }
        .definition()
    })
}

/// A number, or a text with the unit of the document; null when the axis has no end.
fn end_size(doc: &PartDocument, length: &Value) -> Value {
    match length.as_str().map(str::trim) {
        Some("") => Value::Null,
        Some(text) => json!(size_text(doc, text, Dimension::Length)),
        None => length.clone(),
    }
}

#[cfg(test)]
#[path = "located_tests.rs"]
mod tests;
