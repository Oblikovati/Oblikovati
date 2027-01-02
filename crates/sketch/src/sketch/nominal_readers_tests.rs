// SPDX-License-Identifier: GPL-2.0-only
//! An evaluated size of a tolerance does not move or change the geometry of a sketch (#4430).

use super::equation_expr::{EquationVarSpec, ExpectedEquationUnit, eval_equation_expr};
use super::pattern_offset::resolve_offset;
use super::rectangular_pattern::length_of;
use super::text_field_values::{SketchTextParameterBinding, resolve_document_sketch_text};
use super::{SketchEntityId, SketchPatternOffset, SketchPatternOffsetTerm};
use crate::{parameter::ParameterCollection, units::UnitsOfMeasure};
use oblikovati_api::types::{
    MODEL_VALUE_UPPER, SKETCH_TEXT_FIELD_MODEL_PARAMETER, SKETCH_TEXT_FIELD_PLACEHOLDER,
    SketchTextField, SketchTextStyle, USER_PARAM,
};

/// "pitch" is 10 mm, and its evaluated size is the upper limit, 12 mm.
fn pitch_at_its_upper_limit() -> ParameterCollection<u64> {
    let mut parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let added = parameters.insert_expression(1, "pitch", USER_PARAM, "10 mm");
    added.expect("a length");
    parameters.set_deviation(1, 0.2, -0.1).expect("limits");
    let chosen = parameters.set_model_value_type(1, MODEL_VALUE_UPPER);
    chosen.expect("the upper limit");
    assert_eq!(parameters.model_value(1).expect("a value").value, 1.2);
    parameters
}

#[test]
fn the_copies_of_a_pattern_keep_the_nominal_distance() {
    let parameters = pitch_at_its_upper_limit();
    assert_eq!(length_of(&parameters, 1), Some(1.0));
    let term = SketchPatternOffsetTerm {
        parameter: 1,
        coefficient: [2.0, -1.0],
    };
    let offset = SketchPatternOffset {
        member: SketchEntityId(7),
        terms: vec![term],
    };
    assert_eq!(resolve_offset(&offset, &parameters), Ok([2.0, -1.0]));
}

#[test]
fn an_equation_curve_reads_the_nominal_size() {
    let var = EquationVarSpec {
        name: "t",
        unit: ExpectedEquationUnit::Dimensionless,
    };
    let value = eval_equation_expr("pitch * t", var, 3.0, &pitch_at_its_upper_limit());
    assert_eq!(value, Ok(30.0));
}

#[test]
fn a_text_field_shows_the_nominal_size() {
    let field = SketchTextField {
        at: 0,
        kind: SKETCH_TEXT_FIELD_MODEL_PARAMETER,
        parameter: "pitch".into(),
        ..Default::default()
    };
    let style = SketchTextStyle {
        content: SKETCH_TEXT_FIELD_PLACEHOLDER.to_string(),
        linked_fields: Some(vec![field]),
        ..Default::default()
    };
    let binding = SketchTextParameterBinding {
        at: 0,
        parameter_id: 1,
    };
    let parameters = pitch_at_its_upper_limit();
    let text = resolve_document_sketch_text(&style, &[binding], &parameters, "Part1.opd");
    assert_eq!(text.expect("a text").content, "10.000");
}
