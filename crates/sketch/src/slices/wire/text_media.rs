// SPDX-License-Identifier: GPL-2.0-only
//! Sketch text, font, placed image, and fill region wire handlers.

use super::{
    SketchWireContext, alloc_entity, clone_geom, decode_args, encode_reply, extract_vec2_or_origin,
    get_sketch, parse_angle_rad, parse_length_cm, resolve_sketch_id, text_content,
};
use crate::{
    document_sketch::{DocumentSketchId, SketchFillRegion, SketchImage},
    kernel::planar_curve::sketch::read_font_file,
    sketch::{Sketch2D, SketchEntityId, SketchError, SketchText2D},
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
    let style = text_content::new_style(&args, &ctx.units)?;
    let text_id = insert_text_entity(
        ctx,
        sk_id,
        extract_vec2_or_origin(args.anchor.as_deref()),
        style,
    )?;
    encode_reply(&AddEntityIDResult {
        entity_id: text_id.0,
    })
}

fn insert_text_entity(
    ctx: &mut SketchWireContext<'_>,
    sk_id: DocumentSketchId,
    pos: [f64; 2],
    style: SketchTextStyle,
) -> Result<SketchEntityId, Error> {
    let fields = style.linked_fields.as_deref();
    let parameter_bindings = text_content::bindings_for(fields, &ctx.host.parameters)?;
    let mut geom = clone_geom(ctx, sk_id)?;
    let anchor_id = alloc_entity(ctx.allocator)?;
    let text_id = alloc_entity(ctx.allocator)?;
    geom.add_defining_point(anchor_id, pos)
        .map_err(|e| Error(e.to_string()))?;
    geom.add_text(SketchText2D {
        parameter_bindings,
        ..SketchText2D::new(text_id, anchor_id, style)
    })
    .map_err(|e| Error(e.to_string()))?;
    ctx.sketches
        .replace_geometry(sk_id, geom)
        .map_err(|e| Error(e.to_string()))?;
    Ok(text_id)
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
        style: text_content::current_style(text, &ctx.host.parameters),
    })
}

fn edit_text(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: EditTextArgs = decode_args(METHOD_SKETCH_EDIT_TEXT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let style = text_content::edit(ctx, sk_id, &args)?;
    encode_reply(&SketchTextResult {
        entity_id: args.entity_id,
        style,
    })
}

/// A file comes into the document; a family name stays a name that each computer resolves.
fn set_text_font(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetTextFontArgs = decode_args(METHOD_SKETCH_SET_TEXT_FONT, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let text = SketchEntityId(args.entity_id);
    let mut geom = clone_geom(ctx, sk_id)?;
    let reply = match (args.path.trim(), args.family.trim()) {
        ("", "") => Err(Error(
            "path \"\" and family \"\": expected a font file or the name of a font family".into(),
        )),
        ("", family) => name_text_font(&mut geom, text, family),
        (path, _) => keep_text_font(&mut geom, text, path),
    }?;
    let stored = ctx.sketches.replace_geometry(sk_id, geom);
    stored.map_err(|cause| Error(cause.to_string()))?;
    encode_reply(&reply)
}

fn name_text_font(
    geom: &mut Sketch2D,
    text: SketchEntityId,
    family: &str,
) -> Result<SetTextFontResult, Error> {
    let refused = |cause: SketchError| Error(cause.to_string());
    let mut style = geom.text(text).map_err(refused)?.style.clone();
    style.family = family.to_owned();
    geom.set_text_style(text, style).map_err(refused)?;
    geom.set_text_font(text, None).map_err(refused)?;
    Ok(SetTextFontResult {
        resource: format!("font://{family}"),
        family: family.to_owned(),
    })
}

fn keep_text_font(
    geom: &mut Sketch2D,
    text: SketchEntityId,
    path: &str,
) -> Result<SetTextFontResult, Error> {
    let font = read_font_file(path).map_err(Error)?;
    let reply = SetTextFontResult {
        resource: font.id().to_owned(),
        family: font.family().to_owned(),
    };
    let kept = geom.set_text_font(text, Some(font));
    kept.map_err(|cause| Error(cause.to_string()))?;
    Ok(reply)
}

fn add_image(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddSketchImageArgs = decode_args(METHOD_SKETCH_ADD_IMAGE, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let id = alloc_entity(ctx.allocator)?;
    let image = build_sketch_image(id, &args, &ctx.units)?;
    ctx.sketches
        .add_image(sk_id, image)
        .map_err(|e| Error(e.to_string()))?;
    encode_reply(&AddSketchImageResult { entity_id: id.0 })
}

fn build_sketch_image(
    id: SketchEntityId,
    args: &AddSketchImageArgs,
    units: &oblikovati_foundation::UnitsOfMeasure,
) -> Result<SketchImage, Error> {
    let w = parse_length_cm(&args.width, units, 1.0)?;
    let h = parse_length_cm(&args.height, units, 1.0)?;
    let rot = parse_angle_rad(&args.rotation, units, 0.0)?;
    let opacity = effective_image_opacity(args.opacity);
    let anchor = extract_vec2_or_origin(args.anchor.as_deref());
    Ok(SketchImage::new(
        id,
        args.ref_.clone(),
        anchor,
        w,
        h,
        rot,
        opacity,
    ))
}

fn effective_image_opacity(raw: f64) -> f64 {
    if raw == 0.0 { 1.0 } else { raw }
}

fn add_fill_region(ctx: &mut SketchWireContext<'_>, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddFillRegionArgs = decode_args(METHOD_SKETCH_ADD_FILL_REGION, request)?;
    let sk_id = resolve_sketch_id(ctx.sketches, args.sketch_index)?;
    let id = alloc_entity(ctx.allocator)?;
    let seed = extract_vec2_or_origin(args.seed.as_deref());
    let region = SketchFillRegion {
        id,
        seed,
        style: args.style,
    };
    ctx.sketches
        .add_fill_region(sk_id, region)
        .map_err(|cause| Error(cause.to_string()))?;
    encode_reply(&AddEntityIDResult { entity_id: id.0 })
}
