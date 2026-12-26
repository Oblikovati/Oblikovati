// SPDX-License-Identifier: GPL-2.0-only
//! Content of a sketch text: character styles, stacked fractions, and linked values (#4426).

use super::{SketchWireContext, clone_geom, parse_angle_rad, parse_length_cm};
use crate::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityId, SketchText2D, SketchTextParameterBinding},
};
use oblikovati_api::{
    Error,
    types::{
        SKETCH_TEXT_FIELD_MODEL_PARAMETER, SketchTextField, SketchTextStyle, TextHorizontalAlign,
        TextVerticalAlign,
    },
    wire::{AddTextArgs, EditTextArgs},
};
use oblikovati_foundation::UnitsOfMeasure;
use oblikovati_parameters::ParameterCollection;

type Parameters = ParameterCollection<u64>;

/// The style of a new text.
pub(super) fn new_style(
    args: &AddTextArgs,
    units: &UnitsOfMeasure,
) -> Result<SketchTextStyle, Error> {
    let height = parse_length_cm(&args.height, units, 0.5)?;
    Ok(SketchTextStyle {
        content: args.text.clone(),
        family: args.font.clone(),
        height,
        rotation: parse_angle_rad(&args.rotation, units, 0.0)?,
        font_size: parse_length_cm(&args.font_size, units, height)?,
        h_align: horizontal(&args.justify),
        v_align: vertical(&args.v_justify),
        formatting_runs: args.formatting_runs.clone(),
        line_spacing: args.line_spacing.clone(),
        stacked_fractions: args.stacked_fractions.clone(),
        linked_fields: args.linked_fields.clone(),
    })
}

// The sketch refuses an unknown alignment by name when it takes the style.
fn horizontal(name: &str) -> TextHorizontalAlign {
    TextHorizontalAlign(name.trim().to_owned().into())
}

fn vertical(name: &str) -> TextVerticalAlign {
    TextVerticalAlign(name.trim().to_owned().into())
}

/// The identity of the parameter behind each parameter field, so that a rename keeps the link.
pub(super) fn bindings_for(
    fields: Option<&[SketchTextField]>,
    parameters: &Parameters,
) -> Result<Vec<SketchTextParameterBinding>, Error> {
    let fields = fields.unwrap_or_default().iter();
    let linked = fields.filter(|field| field.kind == SKETCH_TEXT_FIELD_MODEL_PARAMETER);
    linked
        .map(|field| {
            let parameter_id = parameters.find(&field.parameter).ok_or_else(|| {
                Error(format!(
                    "linkedFields at {}: expected the name of a parameter of the document, got {:?}",
                    field.at, field.parameter
                ))
            })?;
            let at = field.at;
            Ok(SketchTextParameterBinding { at, parameter_id })
        })
        .collect()
}

/// The authored style with the current names of its parameters.
pub(super) fn current_style(text: &SketchText2D, parameters: &Parameters) -> SketchTextStyle {
    let mut style = text.style.clone();
    for field in style.linked_fields.iter_mut().flatten() {
        let mut bindings = text.parameter_bindings.iter();
        let binding = bindings.find(|binding| binding.at == field.at);
        if let Some(state) = binding.and_then(|it| parameters.get(it.parameter_id)) {
            field.parameter.clone_from(&state.name);
        }
    }
    style
}

/// Take the new content and the new links; returns the links to parameters. New content without
/// styles is plain text, because the old positions have no meaning in it.
fn patch_content(
    style: &mut SketchTextStyle,
    mut bindings: Vec<SketchTextParameterBinding>,
    args: &EditTextArgs,
    parameters: &Parameters,
) -> Result<Vec<SketchTextParameterBinding>, Error> {
    if let Some(content) = args.text.as_deref() {
        style.content.clone_from(content);
        (style.formatting_runs, style.stacked_fractions) = (None, None);
        style.linked_fields = None;
        bindings.clear();
    }
    if let Some(fields) = args.linked_fields.as_deref() {
        bindings = bindings_for(fields.as_deref(), parameters)?;
        style.linked_fields.clone_from(fields);
    }
    Ok(bindings)
}

/// Apply the fields that an edit gives. The other fields stay.
pub(super) fn edit(
    ctx: &mut SketchWireContext<'_>,
    sketch: DocumentSketchId,
    args: &EditTextArgs,
) -> Result<SketchTextStyle, Error> {
    let id = SketchEntityId(args.entity_id);
    let mut geometry = clone_geom(ctx, sketch)?;
    let text = geometry.text(id).map_err(refused)?.clone();
    let parameters = &ctx.host.parameters;
    let mut style = current_style(&text, parameters);
    let bindings = patch_content(&mut style, text.parameter_bindings, args, parameters)?;
    patch_layout(&mut style, args);
    patch_metrics(&mut style, args, &ctx.units)?;
    let changed = geometry.set_bound_text_style(id, style, bindings);
    changed.map_err(refused)?;
    let style = geometry.text(id).map_err(refused)?.style.clone();
    let stored = ctx.sketches.replace_geometry(sketch, geometry);
    stored.map_err(refused)?;
    Ok(style)
}

fn patch_layout(style: &mut SketchTextStyle, args: &EditTextArgs) {
    if let Some(runs) = args.formatting_runs.as_deref() {
        style.formatting_runs.clone_from(runs);
    }
    if let Some(fractions) = args.stacked_fractions.as_deref() {
        style.stacked_fractions.clone_from(fractions);
    }
    if args.line_spacing.is_some() {
        style.line_spacing.clone_from(&args.line_spacing);
    }
    if !args.font.trim().is_empty() {
        style.family.clone_from(&args.font);
    }
    if !args.justify.trim().is_empty() {
        style.h_align = horizontal(&args.justify);
    }
    if !args.v_justify.trim().is_empty() {
        style.v_align = vertical(&args.v_justify);
    }
}

fn patch_metrics(
    style: &mut SketchTextStyle,
    args: &EditTextArgs,
    units: &UnitsOfMeasure,
) -> Result<(), Error> {
    // An empty value keeps the value of the text.
    style.height = parse_length_cm(&args.height, units, style.height)?;
    style.rotation = parse_angle_rad(&args.rotation, units, style.rotation)?;
    style.font_size = parse_length_cm(&args.font_size, units, style.font_size)?;
    Ok(())
}

fn refused(cause: impl std::fmt::Display) -> Error {
    Error(cause.to_string())
}
