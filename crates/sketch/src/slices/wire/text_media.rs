// SPDX-License-Identifier: GPL-2.0-only
//! Sketch text, font, placed image, and fill region wire handlers.

use super::{
    FillRegionRecord, SketchWireContext, alloc_entity, decode_args, encode_reply, get_sketch,
    parse_angle_rad, parse_length_cm, resolve_sketch_id,
};
use crate::{
    document_sketch::SketchImage,
    sketch::{SketchEntityId, SketchText2D},
};
use oblikovati_api::{Error, types::SketchTextStyle, wire::*};

pub(super) fn try_dispatch(
    ctx: &mut SketchWireContext<'_>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_SKETCH_ADD_TEXT => add_text(ctx, request),
        METHOD_SKETCH_GET_TEXT => get_text(ctx, request),
        METHOD_SKETCH_EDIT_TEXT => edit_text(ctx, request),
        METHOD_SKETCH_SET_TEXT_FONT => set_text_font(ctx, request),
        METHOD_SKETCH_ADD_IMAGE => add_image(ctx, request),
        METHOD_SKETCH_ADD_FILL_REGION => add_fill_region(ctx, request),
        _ => return None,
    })
}

fn add_text(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddTextArgs = decode_args(METHOD_SKETCH_ADD_TEXT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let anchor_id = alloc_entity(ctx.allocator)?;
    let text_id = alloc_entity(ctx.allocator)?;
    let pos = extract_point(args.anchor.as_deref());
    geom.add_point(anchor_id, pos)
        .map_err(|e| Error(e.to_string()))?;
    let style = build_text_style(&args, &ctx.units)?;
    geom.add_text(SketchText2D {
        id: text_id,
        anchor: anchor_id,
        style,
        parameter_bindings: Vec::new(),
        geometry_path: None,
    })
    .map_err(|e| Error(e.to_string()))?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AddEntityIDResult {
        entity_id: text_id.0,
    })
}

fn build_text_style(
    args: &AddTextArgs,
    units: &oblikovati_foundation::UnitsOfMeasure,
) -> Result<SketchTextStyle, Error> {
    let height = parse_length_cm(&args.height, units, 0.5)?;
    let rotation = parse_angle_rad(&args.rotation, 0.0)?;
    let font_size = parse_length_cm(&args.font_size, units, height)?;
    Ok(SketchTextStyle {
        content: args.text.clone(),
        family: args.font.clone(),
        height,
        rotation,
        font_size,
        formatting_runs: args.formatting_runs.clone(),
        line_spacing: args.line_spacing.clone(),
        stacked_fractions: args.stacked_fractions.clone(),
        linked_fields: args.linked_fields.clone(),
        ..SketchTextStyle::default()
    })
}

fn get_text(ctx: &SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: GetTextArgs = decode_args(METHOD_SKETCH_GET_TEXT, request)?;
    let placed = get_sketch(ctx.sketches, args.sketch_index)?;
    let text = placed
        .geometry()
        .text(SketchEntityId(args.entity_id))
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&SketchTextResult {
        entity_id: text.id.0,
        style: text.style.clone(),
    })
}

fn edit_text(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: EditTextArgs = decode_args(METHOD_SKETCH_EDIT_TEXT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let entity_id = SketchEntityId(args.entity_id);
    let mut style = geom
        .text(entity_id)
        .map_err(|e| Error(e.to_string()))?
        .style
        .clone();
    patch_text_style(&mut style, &args, &ctx.units)?;
    geom.set_text_style(entity_id, style.clone())
        .map_err(|e| Error(e.to_string()))?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&SketchTextResult {
        entity_id: args.entity_id,
        style,
    })
}

fn patch_text_style(
    style: &mut SketchTextStyle,
    args: &EditTextArgs,
    units: &oblikovati_foundation::UnitsOfMeasure,
) -> Result<(), Error> {
    if let Some(text) = args.text.as_deref() {
        style.content = text.clone();
    }
    if !args.height.trim().is_empty() {
        style.height = parse_length_cm(&args.height, units, style.height)?;
    }
    if !args.rotation.trim().is_empty() {
        style.rotation = parse_angle_rad(&args.rotation, style.rotation)?;
    }
    if !args.font.trim().is_empty() {
        style.family = args.font.clone();
    }
    if !args.font_size.trim().is_empty() {
        style.font_size = parse_length_cm(&args.font_size, units, style.font_size)?;
    }
    Ok(())
}

fn set_text_font(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetTextFontArgs = decode_args(METHOD_SKETCH_SET_TEXT_FONT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let family = if args.family.trim().is_empty() {
        "Sans".to_owned()
    } else {
        args.family.trim().to_owned()
    };
    let resource = if args.path.trim().is_empty() {
        format!("font://{family}")
    } else {
        args.path.trim().to_owned()
    };
    update_text_entity_font(ctx, sk_id, SketchEntityId(args.entity_id), &family)?;
    ctx.session.text_fonts.insert(
        (sk_id.0, args.entity_id),
        (family.clone(), resource.clone()),
    );
    encode_reply(&SetTextFontResult { resource, family })
}

fn update_text_entity_font(
    ctx: &mut SketchWireContext<'_>,
    sk_id: crate::document_sketch::DocumentSketchId,
    entity_id: SketchEntityId,
    family: &str,
) -> Result<(), Error> {
    let mut geom = ctx
        .sketches
        .get(sk_id)
        .map_err(|e| Error(e.to_string()))?
        .geometry()
        .clone();
    let mut style = geom
        .text(entity_id)
        .map_err(|e| Error(e.to_string()))?
        .style
        .clone();
    style.family = family.to_owned();
    geom.set_text_style(entity_id, style)
        .map_err(|e| Error(e.to_string()))?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))
}

fn add_image(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddSketchImageArgs = decode_args(METHOD_SKETCH_ADD_IMAGE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let id = alloc_entity(ctx.allocator)?;
    let anchor = extract_point(args.anchor.as_deref());
    let width = parse_length_cm(&args.width, &ctx.units, 1.0)?;
    let height = parse_length_cm(&args.height, &ctx.units, 1.0)?;
    let rotation = parse_angle_rad(&args.rotation, 0.0)?;
    let opacity = if args.opacity == 0.0 {
        1.0
    } else {
        args.opacity
    };
    let image = SketchImage::new(id, args.ref_, anchor, width, height, rotation, opacity);
    ctx.sketches
        .add_image(sk_id, image)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AddSketchImageResult { entity_id: id.0 })
}

fn add_fill_region(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddFillRegionArgs = decode_args(METHOD_SKETCH_ADD_FILL_REGION, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let id = alloc_entity(ctx.allocator)?;
    let seed = extract_point(args.seed.as_deref());
    ctx.session
        .fill_regions
        .entry(sk_id.0)
        .or_default()
        .push(FillRegionRecord {
            entity_id: id.0,
            seed,
            style: args.style,
        });
    encode_reply(&AddEntityIDResult { entity_id: id.0 })
}

fn extract_point(raw: Option<&[f64]>) -> [f64; 2] {
    match raw {
        Some([x, y, ..]) => [*x, *y],
        _ => [0.0, 0.0],
    }
}
