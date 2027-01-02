// SPDX-License-Identifier: GPL-2.0-only
//! The sizes of a work feature as model parameters (#4432).
//!
//! The offset of a plane, the angle of a plane, and the coordinates of a point or an axis get a
//! parameter of their own, as the size of an extrusion does. Thus `width / 2` follows `width`.
use super::{
    PartFeatureSlice,
    feature_args::{datum_length, positive_length},
    linked_args::{SizeLinks, define_with_sizes},
    new_datum::DatumLabel,
    own_sizes::OwnSizes,
    wire_ext::encode_json,
    wire_helpers::wire_err,
    work_axis::{self, located::LocatedAxis},
    work_plane::{self, direction},
    work_point,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{FeatureId, part::PartFeatureDefinition, work_geometry::DatumLength},
};
use oblikovati_api::wire::{
    METHOD_WORK_AXES_CREATE, METHOD_WORK_PLANES_CREATE, METHOD_WORK_POINTS_CREATE,
};
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Value, json};

type Definition = Result<PartFeatureDefinition, DomainError>;

/// Answer the request of a panel; `links` tells if the sizes become parameters.
///
/// The API has only numbers for a coordinate. A panel gives texts, and a text can be an expression.
pub(super) fn create_from_panel(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (method, body): (&str, &Value),
    links: SizeLinks,
) -> Result<String, DomainError> {
    let (label, is_text) = (DatumLabel::default(), |key: &str| body[key][0].is_string());
    match method {
        METHOD_WORK_PLANES_CREATE => work_plane::wire::create_from_json(doc, eval, body, links),
        METHOD_WORK_POINTS_CREATE if is_text("at") => {
            let point = point_definition(doc, body, links)?;
            encode_json(&work_point::wire::place(doc, eval, point, label)?)
        }
        METHOD_WORK_AXES_CREATE if is_text("origin") => {
            let axis = axis_definition(doc, body, links)?;
            encode_json(&work_axis::wire::place(doc, eval, axis, label)?)
        }
        _ => PartFeatureSlice::dispatch_wire(doc, eval, method, &body.to_string()),
    }
}

fn point_definition(doc: &mut PartDocument, body: &Value, links: SizeLinks) -> Definition {
    with_sizes(doc, &json!({ "at": body["at"] }), links, |doc, sizes| {
        lengths(doc, &sizes["at"]).map(PartFeatureDefinition::Point)
    })
}

fn axis_definition(doc: &mut PartDocument, body: &Value, links: SizeLinks) -> Definition {
    let direction = serde_json::from_value(body["direction"].clone());
    let direction = direction.map_err(|cause| wire_err("work axis direction", cause))?;
    work_axis::located::from_sizes(doc, body, direction, links)
}

/// Make a definition from the texts in `sizes`, with a parameter for each text that it reads.
pub(super) fn with_sizes(
    doc: &mut PartDocument,
    sizes: &Value,
    links: SizeLinks,
    build: impl Fn(&PartDocument, &Value) -> Definition,
) -> Definition {
    let made = define_with_sizes(doc, sizes, links, |doc, sizes| {
        Ok((String::new(), build(doc, sizes)?))
    });
    made.map(|(_, definition)| definition)
}

/// A number without a unit has the unit of the document, and then it is a size.
pub(super) fn size_text(doc: &PartDocument, text: &str, dimension: Dimension) -> String {
    let (text, parameters) = (text.trim(), doc.parameters());
    match text.is_empty() || parameters.find(text).is_some() {
        true => text.to_owned(),
        false => parameters.qualify_authored(text, dimension),
    }
}

/// Make the feature `id` again with the new text of its one size, and give the result to `doc`.
///
/// A size that has a parameter of its own keeps this parameter and changes its expression.
pub(super) fn replace_size(
    doc: &mut PartDocument,
    id: FeatureId,
    (parameter, text): (Option<u64>, &str),
    build: impl Fn(&PartDocument, &str) -> Definition,
) -> Result<(), DomainError> {
    let (sizes, mut next) = (OwnSizes::of(doc, id), doc.clone());
    let name = parameter.and_then(|id| doc.parameters().get(id));
    let name = name.map(|state| state.name.clone()).unwrap_or_default();
    let mut edited = json!({ "size": text });
    sizes.take_arguments(&mut next, &json!({ "size": name }), &mut edited)?;
    let changed = with_sizes(&mut next, &edited, SizeLinks::Make, |doc, sizes| {
        build(doc, sizes["size"].as_str().unwrap_or_default())
    })?;
    next.replace_feature(id, changed)?;
    next.remove_unread_parameters(&sizes.identities())?;
    *doc = next;
    Ok(())
}

/// Give scalar `index` of the work feature `id` a parameter with the expression `text`.
///
/// Gives false for a number without a unit and for a feature that is not a work feature with a
/// size. An edit wrote the value of `width / 2` as a constant before (#4432).
pub(super) fn edit_expression(
    doc: &mut PartDocument,
    id: FeatureId,
    (index, text): (i64, &str),
) -> Result<bool, DomainError> {
    let feature = doc.features().get(id);
    let feature = feature.map_err(|cause| wire_err("edit work feature", cause))?;
    let current = feature.definition().clone();
    if text.trim().parse::<f64>().is_ok() || !has_size(&current, index) {
        return Ok(false);
    }
    let changed = with_sizes(
        doc,
        &json!({ "size": text }),
        SizeLinks::Make,
        |doc, sizes| with_size(doc, &current, index, &sizes["size"]),
    )?;
    doc.replace_feature(id, changed).map(|()| true)
}

fn has_size(def: &PartFeatureDefinition, index: i64) -> bool {
    match def {
        PartFeatureDefinition::Point(_) => (0..3).contains(&index),
        _ => match LocatedAxis::of(def) {
            Some(axis) => axis.sizes().any(|(size, ..)| size == index),
            None => index == 0 && work_plane::has_number(def),
        },
    }
}

fn with_size(
    doc: &PartDocument,
    def: &PartFeatureDefinition,
    index: i64,
    size: &Value,
) -> Definition {
    if let PartFeatureDefinition::Point(place) = def {
        return with_length(doc, *place, (index, size)).map(PartFeatureDefinition::Point);
    }
    match LocatedAxis::of(def) {
        Some(axis) => with_axis_size(doc, axis, (index, size)),
        None => work_plane::with_number(doc, def, size.as_str().unwrap_or_default()),
    }
}

pub(super) fn with_axis_size(
    doc: &PartDocument,
    mut axis: LocatedAxis,
    (index, size): (i64, &Value),
) -> Definition {
    match index {
        LocatedAxis::LENGTH => {
            let args = json!({ "length": size });
            axis.length = Some(positive_length(doc, &args, "length", "work axis")?);
        }
        _ => axis.origin = with_length(doc, axis.origin, (index, size))?,
    }
    axis.definition()
}

fn with_length(
    doc: &PartDocument,
    mut place: [DatumLength; 3],
    (index, size): (i64, &Value),
) -> Result<[DatumLength; 3], DomainError> {
    let length = datum_length(doc, &json!({ "coordinate": size }), "coordinate")?;
    let slot = usize::try_from(index).ok().and_then(|at| place.get_mut(at));
    if let (Some(slot), Some(length)) = (slot, length) {
        *slot = length;
    }
    Ok(place)
}

/// The plane `id` with the opposite sign of the size that `parameter` drives. The size continues
/// to follow its expression.
pub(super) fn with_opposite_size(
    doc: &mut PartDocument,
    id: FeatureId,
    parameter: u64,
    plane: &PartFeatureDefinition,
) -> Definition {
    let state = doc.parameters().get(parameter);
    let state = state.ok_or_else(|| wire_err(format!("parameter {parameter}"), "a parameter"))?;
    let (name, source) = (state.name.clone(), state.source.clone());
    if doc.size_parameters(id).contains(&parameter) {
        doc.set_parameter_expression(&name, &direction::turned(&source))?;
        return Ok(plane.clone());
    }
    let size = json!({ "size": direction::opposite(&name) });
    with_sizes(doc, &size, SizeLinks::Make, |doc, sizes| {
        work_plane::with_number(doc, plane, sizes["size"].as_str().unwrap_or_default())
    })
}

pub(super) fn lengths(doc: &PartDocument, texts: &Value) -> Result<[DatumLength; 3], DomainError> {
    let one = |place: usize| {
        let length = datum_length(doc, &json!({ "coordinate": texts[place] }), "coordinate")?;
        length.ok_or_else(|| wire_err(format!("coordinates {texts}"), "three lengths"))
    };
    Ok([one(0)?, one(1)?, one(2)?])
}

#[cfg(test)]
#[path = "sized_datum_tests.rs"]
mod tests;
