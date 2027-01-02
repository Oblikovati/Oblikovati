// SPDX-License-Identifier: GPL-2.0-only
//! The values of a property panel as the source of one API request.
//!
//! A panel and the API have different names for the same choice. Each slice reads all of its
//! fields here and makes the contract arguments. A field that a slice does not read is an
//! error, because the user would see a value that has no effect (#4308).
use super::{
    body_name,
    field::NEW_SOLID,
    list_field::{RowSpec, StepSpec},
    spec::{FieldBlueprint, InitialPanelValues, PartSliceSpec, SectionBlueprint},
    wire_helpers::{json_opt_length_cm, wire_err},
};
use crate::{document::PartDocument, eval::EvaluatedPart};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::{Value, json};
use std::collections::BTreeSet;

mod datum_link;
mod edge_pick;
pub(crate) use edge_pick::EdgeSide;
mod pick;
mod selected_item;
mod surface_pick;
pub(crate) use datum_link::VertexOrPoint;
pub(crate) use pick::{PickedAxis, PickedSketch, SketchPick, TargetPick, along};
pub(crate) use selected_item::{SelectedItem, selected_item};
pub(crate) use surface_pick::{fixed_point_text, point_of_text, point_text};

/// One API request that a panel makes.
#[derive(Debug, PartialEq)]
pub(crate) struct PanelRequest {
    pub(crate) method: &'static str,
    pub(crate) body: Value,
    /// The requests for the other features of a panel that makes several of them.
    pub(crate) more: Vec<Self>,
}

impl PanelRequest {
    pub(crate) fn call(method: &'static str, body: Value) -> Self {
        Self {
            method,
            body,
            more: Vec::new(),
        }
    }

    /// This request and `more` features, which one commit makes together.
    pub(crate) fn and(self, more: Vec<Self>) -> Self {
        Self { more, ..self }
    }

    /// Ask for a new feature. An argument that is null is not in the request.
    pub(crate) fn feature(kind: &str, mut args: Value) -> Self {
        if let Some(map) = args.as_object_mut() {
            map.retain(|_, value| !value.is_null());
        }
        Self::call(METHOD_FEATURES_ADD, json!({ "kind": kind, "args": args }))
    }
}

/// Changes the values of one panel into an API request.
pub(crate) type PanelRequestFn = fn(&mut PanelInput<'_>) -> Result<PanelRequest, DomainError>;

/// The values of one panel, together with the part that the selections refer to.
pub(crate) struct PanelInput<'a> {
    pub(crate) doc: &'a PartDocument,
    pub(crate) part: &'a EvaluatedPart,
    command: &'static str,
    sections: &'static [SectionBlueprint],
    values: &'a InitialPanelValues,
    read: BTreeSet<&'static str>,
}

impl<'a> PanelInput<'a> {
    pub(crate) fn new(
        doc: &'a PartDocument,
        part: &'a EvaluatedPart,
        spec: &'a PartSliceSpec,
        values: &'a InitialPanelValues,
    ) -> Self {
        Self {
            doc,
            part,
            command: spec.meta.command_id,
            sections: spec.sections,
            values,
            read: BTreeSet::new(),
        }
    }

    /// Read selection items that no panel holds.
    pub(crate) fn for_items(
        doc: &'a PartDocument,
        part: &'a EvaluatedPart,
        values: &'a InitialPanelValues,
    ) -> Self {
        Self {
            doc,
            part,
            command: "Select",
            sections: &[],
            values,
            read: BTreeSet::new(),
        }
    }

    /// Make the request, and refuse a panel field that the slice did not read.
    pub(crate) fn request(mut self, make: PanelRequestFn) -> Result<PanelRequest, DomainError> {
        let request = make(&mut self)?;
        let fields = self.sections.iter().flat_map(|section| section.fields);
        // A button changes other fields and has no value of its own.
        let fields = fields.filter(|field| !matches!(field, FieldBlueprint::Button { .. }));
        // The part keeps the name of a body; it is not an argument of the feature.
        let unread = fields
            .map(|field| field.id())
            .filter(|id| *id != body_name::FIELD);
        let unread: Vec<_> = unread.filter(|id| !self.read.contains(id)).collect();
        match unread.is_empty() {
            true => Ok(request),
            false => Err(wire_err(
                format!("{} fields {unread:?}", self.command),
                "a use for each panel field",
            )),
        }
    }

    pub(crate) fn refuse(&self, id: &str, expected: impl std::fmt::Display) -> DomainError {
        let value = match self.values.get(id) {
            Some(value) => format!(" {value:?}"),
            None => String::new(),
        };
        let command = self.command;
        wire_err(format!("{command} {id}{value}"), expected)
    }

    /// The value of a field: the edited value, or the default that the panel shows.
    fn value(&mut self, id: &'static str) -> Result<PanelValue, DomainError> {
        let fields = self.sections.iter().flat_map(|section| section.fields);
        let field = fields.into_iter().find(|field| field.id() == id);
        let field = field.ok_or_else(|| self.refuse(id, "a field of this panel"))?;
        self.read.insert(id);
        let edited = self.values.get(id).cloned();
        Ok(edited.unwrap_or_else(|| field.default_value()))
    }

    /// The rows of a table field.
    pub(crate) fn rows(&mut self, id: &'static str, spec: &RowSpec) -> Vec<Vec<String>> {
        self.read.insert(id);
        spec.rows(self.values.get(id))
    }

    /// One input for each step of a list field; it has the values of that step only.
    pub(crate) fn steps(&mut self, id: &'static str, spec: &StepSpec) -> Vec<InitialPanelValues> {
        self.read.insert(id);
        self.read.extend(spec.fields);
        spec.steps(id, self.values).steps
    }

    /// The same panel with other values.
    pub(crate) fn with_values<'b>(&'b self, values: &'b InitialPanelValues) -> PanelInput<'b> {
        PanelInput {
            doc: self.doc,
            part: self.part,
            command: self.command,
            sections: self.sections,
            values,
            read: BTreeSet::new(),
        }
    }

    /// The values that the panel has; example: `is_shown(field, input.values())`.
    pub(crate) fn values(&self) -> &InitialPanelValues {
        self.values
    }

    /// Mark fields that have no meaning for the other choices of the user.
    pub(crate) fn not_applicable(&mut self, ids: &[&'static str]) {
        self.read.extend(ids);
    }

    /// A text that is not empty.
    pub(crate) fn text(&mut self, id: &'static str) -> Result<String, DomainError> {
        match self.value(id)? {
            PanelValue::Text(text) if !text.trim().is_empty() => Ok(text.trim().to_owned()),
            _ => Err(self.refuse(id, "a text that is not empty")),
        }
    }

    /// A text, or nothing when the field is empty.
    pub(crate) fn note(&mut self, id: &'static str) -> Result<Option<String>, DomainError> {
        match self.value(id)? {
            PanelValue::Text(text) => {
                let text = text.trim();
                Ok((!text.is_empty()).then(|| text.to_owned()))
            }
            _ => Err(self.refuse(id, "a text")),
        }
    }

    pub(crate) fn expression(&mut self, id: &'static str) -> Result<String, DomainError> {
        let text = match self.value(id)? {
            PanelValue::Expression(text) => text.trim().to_owned(),
            PanelValue::Quantity(quantity) => quantity.format_expr(),
            _ => return Err(self.refuse(id, "an expression")),
        };
        match text.is_empty() {
            true => Err(self.refuse(id, "an expression that is not empty")),
            false => Ok(self.with_unit(id, text)),
        }
    }

    /// A number in a field for a length or an angle has the unit of the document. With its unit
    /// it is a size, and gets a parameter.
    fn with_unit(&self, id: &str, text: String) -> String {
        let parameters = self.doc.parameters();
        let mut fields = self.sections.iter().flat_map(|section| section.fields);
        let field = fields.find(|field| field.id() == id);
        match field.and_then(|field| field.size_dimension()) {
            Some(dimension) if parameters.find(&text).is_none() => {
                parameters.qualify_authored(&text, dimension)
            }
            _ => text,
        }
    }

    /// An expression, or nothing when it is a constant zero.
    ///
    /// The name of a parameter stays, because its value can change later.
    pub(crate) fn nonzero_expression(
        &mut self,
        id: &'static str,
    ) -> Result<Option<String>, DomainError> {
        let text = self.expression(id)?;
        let is_parameter = self.doc.parameters().find(&text).is_some();
        let quantity = self.evaluate(id, &text)?;
        Ok((is_parameter || quantity.value != 0.0).then_some(text))
    }

    pub(crate) fn evaluate(
        &self,
        id: &str,
        text: &str,
    ) -> Result<oblikovati_foundation::Quantity, DomainError> {
        let quantity = self.doc.parameters().evaluate_expression(text);
        quantity.map_err(|cause| self.refuse(id, cause))
    }

    pub(crate) fn number(&mut self, id: &'static str) -> Result<f64, DomainError> {
        let text = self.expression(id)?;
        let quantity = self.evaluate(id, &text)?;
        match quantity.dimension == Dimension::Unitless && quantity.value.is_finite() {
            true => Ok(quantity.value),
            false => Err(self.refuse(id, "a number without a unit")),
        }
    }

    pub(crate) fn count(&mut self, id: &'static str) -> Result<u32, DomainError> {
        let number = self.number(id)?;
        match number.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(&number) {
            true => Ok(number as u32),
            false => Err(self.refuse(id, "a whole number of one or more")),
        }
    }

    pub(crate) fn length_cm(&mut self, id: &'static str) -> Result<f64, DomainError> {
        let text = self.expression(id)?;
        let length = json_opt_length_cm(self.doc, &json!({ (id): text }), id)?;
        length.ok_or_else(|| self.refuse(id, "a length"))
    }

    pub(crate) fn choice(&mut self, id: &'static str) -> Result<String, DomainError> {
        match self.value(id)? {
            PanelValue::Choice(choice) => Ok(choice),
            _ => Err(self.refuse(id, "a choice")),
        }
    }

    /// Change the choice of the user into the name that the API has for it.
    pub(crate) fn choice_as(
        &mut self,
        id: &'static str,
        names: &[(&str, &'static str)],
    ) -> Result<&'static str, DomainError> {
        let choice = self.choice(id)?;
        let found = names.iter().find(|(label, _)| *label == choice);
        found.map(|(_, name)| *name).ok_or_else(|| {
            let labels: Vec<_> = names.iter().map(|(label, _)| *label).collect();
            self.refuse(id, format!("one of {labels:?}"))
        })
    }

    pub(crate) fn toggle(&mut self, id: &'static str) -> Result<bool, DomainError> {
        match self.value(id)? {
            PanelValue::Toggle(on) => Ok(on),
            _ => Err(self.refuse(id, "on or off")),
        }
    }

    /// Whether the feature makes a surface, and its operation. A surface changes no solid, thus the
    /// operation has no effect then, and the panel does not show it.
    pub(crate) fn body_output(&mut self) -> Result<(bool, &'static str), DomainError> {
        if self.toggle("surface")? {
            self.not_applicable(&["boolean"]);
            return Ok((true, "new"));
        }
        Ok((false, self.body_operation("boolean")?))
    }

    /// The boolean of a feature that makes material: a part without a solid gets a new one.
    pub(crate) fn body_operation(&mut self, id: &'static str) -> Result<&'static str, DomainError> {
        let names = [
            (NEW_SOLID, "new"),
            ("Join", "join"),
            ("Cut", "cut"),
            ("Intersect", "intersect"),
        ];
        self.material_operation(id, &names)
    }

    /// The choice of `names` for new material. Join has no solid to change in a part without one,
    /// thus it is then the name of New Solid.
    pub(crate) fn material_operation(
        &mut self,
        id: &'static str,
        names: &[(&str, &'static str)],
    ) -> Result<&'static str, DomainError> {
        let operation = self.choice_as(id, names)?;
        let new_solid = names.iter().find(|(label, _)| *label == NEW_SOLID);
        Ok(match new_solid {
            Some((_, new_solid)) if operation == "join" && !self.part.has_solid() => new_solid,
            _ => operation,
        })
    }
}
