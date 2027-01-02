// SPDX-License-Identifier: GPL-2.0-only
//! The curves of a surface tool: references that the surface follows, or explicit NURBS curves.
use super::{panel_parts::shown_reference, source_args::SourceArgs};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{SurfacingGeometryRef, SurfacingInputRefs},
    },
    features::{spec::sel_val, wire_helpers::wire_err, wire_surfacing_refs::resolve_curve_input},
    surfacing::NurbsCurve3D,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// The curves that one request names, in the order of the calls to [`CurveInputs::curve`].
pub(super) struct CurveInputs<'a> {
    pub(super) doc: &'a mut PartDocument,
    pub(super) eval: &'a mut PartEvaluationService,
    pub(super) args: &'a Value,
    pub(super) kind: &'static str,
    count: usize,
    references: Vec<SurfacingGeometryRef>,
}

impl<'a> CurveInputs<'a> {
    pub(super) fn new(
        doc: &'a mut PartDocument,
        eval: &'a mut PartEvaluationService,
        args: &'a Value,
        kind: &'static str,
    ) -> Self {
        Self {
            doc,
            eval,
            args,
            kind,
            count: 0,
            references: Vec::new(),
        }
    }

    pub(super) fn source(&self) -> SourceArgs<'a> {
        SourceArgs {
            args: self.args,
            kind: self.kind,
        }
    }

    /// The curve of argument `key`. A value with control points is the curve itself.
    pub(super) fn curve(&mut self, key: &str) -> Result<NurbsCurve3D, DomainError> {
        let given = self.args.get(key).cloned().unwrap_or(Value::Null);
        self.read_curve(key, given)
    }

    /// The curves of the list in argument `key`; none when the request has no such list.
    pub(super) fn listed_curves(&mut self, key: &str) -> Result<Vec<NurbsCurve3D>, DomainError> {
        let given = self.args.get(key).and_then(Value::as_array);
        let given = given.cloned().unwrap_or_default().into_iter();
        given.map(|curve| self.read_curve(key, curve)).collect()
    }

    /// Read the curve, or all curves of the list, in argument `key`.
    fn one_or_listed(&mut self, key: &str) -> Result<(), DomainError> {
        match self.args.get(key) {
            Some(Value::Array(_)) => self.listed_curves(key).map(drop),
            _ => self.curve(key).map(drop),
        }
    }

    fn read_curve(&mut self, key: &str, given: Value) -> Result<NurbsCurve3D, DomainError> {
        let label = format!("{} {key} {given}", self.kind);
        self.count += 1;
        let read = |cause| {
            wire_err(
                &label,
                format!("a curve reference or a NURBS curve: {cause}"),
            )
        };
        if given.get("controlPoints").is_some() {
            return serde_json::from_value(given.clone()).map_err(read);
        }
        let item = serde_json::from_value(given.clone()).map_err(read)?;
        let found = resolve_curve_input(self.doc, self.eval, &item, &label)?;
        self.references.extend(found.geom_ref);
        Ok(found.curve)
    }

    pub(super) fn optional_curve(
        &mut self,
        key: &str,
    ) -> Result<Option<NurbsCurve3D>, DomainError> {
        match self.args.get(key).is_none_or(Value::is_null) {
            true => Ok(None),
            false => self.curve(key).map(Some),
        }
    }

    /// The references in the order of the curves. The recompute finds a curve by its position,
    /// so a mixture of references and explicit curves would replace a wrong curve.
    pub(super) fn references(&mut self) -> Result<SurfacingInputRefs, DomainError> {
        if ![0, self.count].contains(&self.references.len()) {
            let expected = "all curves as references, or all as NURBS curves";
            return Err(wire_err(self.kind, expected));
        }
        Ok(SurfacingInputRefs {
            sketch_curve_refs: std::mem::take(&mut self.references),
            ..Default::default()
        })
    }
}

/// The first curve of `keys`, and the references of all of them. The new curve follows its sources,
/// thus a curve that is not in the part is refused.
pub(super) fn followed_curves(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    source: SourceArgs<'_>,
    (first, others): (&str, &[&str]),
) -> Result<(NurbsCurve3D, SurfacingInputRefs), DomainError> {
    let mut curves = CurveInputs::new(doc, eval, source.args, source.kind);
    let curve = curves.curve(first)?;
    for key in others {
        curves.one_or_listed(key)?;
    }
    let refs = curves.references()?;
    match refs.sketch_curve_refs.is_empty() {
        true => Err(no_reference(source, first)),
        false => Ok((curve, refs)),
    }
}

/// The refusal of a curve that the new feature could not follow.
pub(super) fn no_reference(source: SourceArgs<'_>, key: &str) -> DomainError {
    wire_err(source.label(key), "a reference to a curve of the part")
}

/// The selection of all curves that the feature follows.
pub(super) fn shown_curves(def: &PartFeatureDefinition) -> PanelValue {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return sel_val(Vec::new());
    };
    let curves = surface.input_refs().sketch_curve_refs.iter();
    sel_val(curves.filter_map(shown_reference).collect())
}

/// The selection of the curve at `position`; it is empty when the feature has no such reference.
pub(super) fn shown_curve(def: &PartFeatureDefinition, position: usize) -> PanelValue {
    let PartFeatureDefinition::Surfacing(surface) = def else {
        return sel_val(Vec::new());
    };
    let curve = surface.input_refs().sketch_curve_refs.get(position);
    sel_val(curve.and_then(shown_reference).into_iter().collect())
}
