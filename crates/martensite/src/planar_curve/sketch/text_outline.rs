// SPDX-License-Identifier: GPL-2.0-only
//! Sketch text display samples analytic glyph edges; the model keeps only the text recipe.
use super::{SketchSamplingOptionsV1, sampling};
use martensite_tkbrep::{brep_adaptor::BRepAdaptorCurve, topexp::Explorer, topods};
use martensite_tkernel::ncollection::String8;
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gcpnts::QuasiUniformDeflection;
use martensite_tkmath::{bnd::BoundingBox3, geom_abs::Shape};
use martensite_tkservice::{
    font::{FontFontMgr, FontStrictLevel},
    graphic3d::{
        Graphic3dHorizontalTextAlignment as AlignX, Graphic3dVerticalTextAlignment as AlignY,
    },
};
use martensite_tktopalgo::brep_bnd_lib::BRepBndLib;
use martensite_tkv3d::std_prs::{StdPrsBRepFont, StdPrsBRepFontTextOptions};
use oblikovati_api::types::{
    SketchTextFraction, SketchTextLineSpacing, SketchTextStyle, TEXT_LINE_SPACING_DOUBLE,
    TEXT_LINE_SPACING_EXACTLY, TEXT_LINE_SPACING_MULTIPLE, TEXT_LINE_SPACING_ONE_AND_HALF,
    TEXT_LINE_SPACING_SINGLE,
};
use oblikovati_model::sketch::{sketch_text_width_factor, uniform_sketch_text_width};

#[path = "text_baselines.rs"]
mod text_baselines;
#[path = "text_font_aspect.rs"]
mod text_font_aspect;
#[path = "text_fraction_geometry.rs"]
mod text_fraction_geometry;

/// Derive independent glyph edge paths for preview or committed display.
/// Example: `sample_sketch_text(&style, anchor, options)?`.
pub fn sample_sketch_text(
    style: &SketchTextStyle,
    anchor: [f64; 2],
    options: SketchSamplingOptionsV1,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    sampling::require_sampling_options(options)?;
    let size = working_em(style, anchor, options.working_scale)?;
    if style.content.trim().is_empty() {
        return Ok(Vec::new());
    }
    let shape = glyph_shape(style, size, options.working_scale)?;
    let shift = vertical_shift(&shape, &style.v_align.0)?;
    let placement = TextPlacement {
        anchor,
        shift,
        rotation: style.rotation,
    };
    let mut paths = sample_glyph_edges(&shape, placement, options)?;
    append_text_decorations(&shape, style, size, placement, &mut paths)?;
    Ok(paths)
}

fn append_text_decorations(
    shape: &topods::Shape,
    style: &SketchTextStyle,
    size: f64,
    placement: TextPlacement,
    paths: &mut Vec<Vec<[f64; 2]>>,
) -> Result<(), String> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    let has_underline = runs.iter().any(|run| run.underline);
    let has_strike = runs.iter().any(|run| run.strike_through);
    if !has_underline && !has_strike {
        return Ok(());
    }
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false).map_err(|cause| cause.to_string())?;
    let [min_x, min_y, _, max_x, max_y, _] = bounds.get().map_err(|cause| cause.to_string())?;
    if has_underline {
        let y = min_y - size * 0.12;
        paths.push(place_samples(vec![[min_x, y], [max_x, y]], placement)?);
    }
    if has_strike {
        let y = min_y.midpoint(max_y);
        paths.push(place_samples(vec![[min_x, y], [max_x, y]], placement)?);
    }
    Ok(())
}

fn working_em(style: &SketchTextStyle, anchor: [f64; 2], scale: f64) -> Result<f64, String> {
    let em = if style.font_size == 0. {
        style.height
    } else {
        style.font_size
    };
    let size = em / scale;
    if scale > 0.
        && scale.is_finite()
        && size > 0.
        && size.is_finite()
        && style.rotation.is_finite()
        && anchor.iter().all(|value| value.is_finite())
    {
        return Ok(size);
    }
    Err(format!(
        "sketch text size {size:?}, scale {scale:?}, anchor {anchor:?}, rotation {:?}: expected positive finite size and scale and a finite placement",
        style.rotation
    ))
}

fn glyph_shape(style: &SketchTextStyle, size: f64, scale: f64) -> Result<topods::Shape, String> {
    if style
        .linked_fields
        .as_ref()
        .is_some_and(|fields| !fields.is_empty())
    {
        return Err(format!(
            "sketch text {:?}: expected linked fields to be resolved before shaping",
            style.content
        ));
    }
    let width = glyph_width_factor(style)?;
    let font = sketch_font(style, size, width)?;
    let options = StdPrsBRepFontTextOptions {
        horizontal_alignment: horizontal_alignment(&style.h_align.0)?,
        vertical_alignment: AlignY::Topfirstline,
        ..Default::default()
    };
    let shape = render_glyphs(&font, &options, style, scale, width)?;
    if shape.is_null() {
        return Err(format!(
            "sketch text in font {:?}: expected renderable glyph outlines",
            style.family
        ));
    }
    Ok(shape)
}

fn sketch_font(style: &SketchTextStyle, size: f64, width: f32) -> Result<StdPrsBRepFont, String> {
    let aspect = text_font_aspect::font_aspect(style)?;
    let font = resolve_sketch_font(&style.family, aspect, size)?;
    if !font.set_width_scaling(width) {
        return Err(format!(
            "sketch text width {width:?}: native font declined this scale"
        ));
    }
    Ok(font)
}

pub(super) fn resolve_sketch_font(
    family: &str,
    aspect: martensite_tkservice::font::FontFontAspect,
    size: f64,
) -> Result<StdPrsBRepFont, String> {
    let (primary, search) = if family.is_empty() {
        ("sans-serif", FontStrictLevel::Any)
    } else {
        (family, FontStrictLevel::Aliases)
    };
    let font = StdPrsBRepFont::from_name(&native_string(primary)?, aspect, size, search);
    if font.is_valid() {
        return Ok(font);
    }
    let fallbacks: &[&str] =
        if family.eq_ignore_ascii_case("Tahoma") || family.eq_ignore_ascii_case("Arial") {
            &["Liberation Sans", "Noto Sans", "DejaVu Sans", "sans-serif"]
        } else if family.eq_ignore_ascii_case("Times New Roman") {
            &["Liberation Serif", "Noto Serif", "DejaVu Serif", "serif"]
        } else {
            &[]
        };
    for fallback in fallbacks {
        let candidate = StdPrsBRepFont::from_name(
            &native_string(fallback)?,
            aspect,
            size,
            FontStrictLevel::Any,
        );
        if candidate.is_valid() {
            return Ok(candidate);
        }
    }
    Err(format!(
        "sketch text font {primary:?}: expected an available font family"
    ))
}

fn glyph_width_factor(style: &SketchTextStyle) -> Result<f32, String> {
    let runs = style.formatting_runs.as_deref().unwrap_or_default();
    let percent = uniform_sketch_text_width(&style.content, runs)
        .ok_or("sketch text width: expected one width until mixed glyph layout is available (Martensite #576)")?;
    sketch_text_width_factor(percent).ok_or_else(|| {
        format!("sketch text width {percent:?}: expected positive native font scale")
    })
}

fn render_glyphs(
    font: &StdPrsBRepFont,
    options: &StdPrsBRepFontTextOptions,
    style: &SketchTextStyle,
    scale: f64,
    width: f32,
) -> Result<topods::Shape, String> {
    let text = native_string(&style.content)?;
    let spacing = style.line_spacing.as_deref();
    SketchTextLineSpacing::validate(spacing).map_err(|error| error.to_string())?;
    let spacing = spacing.filter(|choice| choice.mode != TEXT_LINE_SPACING_SINGLE);
    let fractions = style.stacked_fractions.as_deref().unwrap_or_default();
    if !fractions.is_empty() {
        SketchTextFraction::validate(Some(&style.content), fractions)
            .map_err(|error| error.to_string())?;
        let natural = font.line_spacing();
        let advance = spacing
            .map(|choice| working_baseline_advance(choice, natural, scale))
            .transpose()?
            .unwrap_or(natural);
        return text_fraction_geometry::render(font, options, style, fractions, advance, width);
    }
    let Some(spacing) = spacing else {
        return Ok(font.render_text_with(&text, options));
    };
    let natural = font.line_spacing();
    let advance = working_baseline_advance(spacing, natural, scale)?;
    let plan = font
        .plan_text(
            &text,
            options.horizontal_alignment,
            options.vertical_alignment,
        )
        .ok_or("sketch text line spacing: expected a native glyph plan")?;
    let spaced = text_baselines::set_baseline_advance(plan, natural, advance)?;
    Ok(font.render_plan_with(&spaced, options))
}

fn working_baseline_advance(
    spacing: &SketchTextLineSpacing,
    natural: f64,
    scale: f64,
) -> Result<f64, String> {
    [
        (TEXT_LINE_SPACING_ONE_AND_HALF, natural * 1.5),
        (TEXT_LINE_SPACING_DOUBLE, natural * 2.),
        (TEXT_LINE_SPACING_MULTIPLE, natural * spacing.value),
        (TEXT_LINE_SPACING_EXACTLY, spacing.value / scale),
    ]
    .into_iter()
    .find_map(|(mode, advance)| (spacing.mode == mode).then_some(advance))
    .ok_or_else(|| {
        format!(
            "sketch text spacing {:?}: expected an explicit baseline advance",
            spacing.mode
        )
    })
}

pub(super) fn native_string(value: &str) -> Result<String8, String> {
    let length = i32::try_from(value.len()).map_err(|_| {
        format!(
            "sketch text byte count {}: expected an i32 length",
            value.len()
        )
    })?;
    if value.contains('\0') {
        return Err("sketch text contains NUL: expected a UTF-8 string without NUL".into());
    }
    Ok(String8::from_unicode_units(value.as_bytes(), length))
}

fn horizontal_alignment(value: &str) -> Result<AlignX, String> {
    match value {
        "" | "left" => Ok(AlignX::Left),
        "center" => Ok(AlignX::Center),
        "right" => Ok(AlignX::Right),
        _ => Err(format!(
            "text alignment {value:?}: expected left, center or right"
        )),
    }
}

fn vertical_shift(shape: &topods::Shape, value: &str) -> Result<f64, String> {
    if value.is_empty() || value == "baseline" {
        return Ok(0.);
    }
    let mut bounds = BoundingBox3::default();
    BRepBndLib::add_optimal(shape, &mut bounds, false, false).map_err(|cause| cause.to_string())?;
    let [_, min, _, _, max, _] = bounds.get().map_err(|cause| cause.to_string())?;
    match value {
        "lower" => Ok(-min),
        "middle" => Ok(-min.midpoint(max)),
        "upper" => Ok(-max),
        _ => Err(format!(
            "text alignment {value:?}: expected baseline, lower, middle or upper"
        )),
    }
}

#[derive(Clone, Copy)]
struct TextPlacement {
    anchor: [f64; 2],
    shift: f64,
    rotation: f64,
}

fn sample_glyph_edges(
    shape: &topods::Shape,
    placement: TextPlacement,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<Vec<[f64; 2]>>, String> {
    let mut edges = Explorer::new(shape, ShapeEnum::Edge, ShapeEnum::Shape)
        .map_err(|cause| cause.to_string())?;
    let mut paths = Vec::new();
    while edges.more() {
        let samples = edge_samples(edges.current(), options)?;
        paths.push(place_samples(samples, placement)?);
        Explorer::next(&mut edges).map_err(|cause| cause.to_string())?;
    }
    if paths.is_empty() {
        return Err("sketch text shape has no edges: expected glyph outlines".into());
    }
    Ok(paths)
}

pub(super) fn edge_samples(
    edge: &topods::Shape,
    options: SketchSamplingOptionsV1,
) -> Result<Vec<[f64; 2]>, String> {
    let edge = topods::edge(edge).map_err(|cause| cause.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let samples = QuasiUniformDeflection::with_curve(
        &curve as &dyn Adaptor3dCurve,
        options.deflection,
        Shape::C1,
    )
    .map_err(|cause| cause.to_string())?;
    sampling::sampled_positions(&samples, options.maximum_curve_points)
}

fn place_samples(
    samples: Vec<[f64; 2]>,
    placement: TextPlacement,
) -> Result<Vec<[f64; 2]>, String> {
    let (sin, cos) = placement.rotation.sin_cos();
    let placed: Vec<_> = samples
        .into_iter()
        .map(|[x, y]| {
            let y = y + placement.shift;
            [
                placement.anchor[0] + x * cos - y * sin,
                placement.anchor[1] + x * sin + y * cos,
            ]
        })
        .collect();
    if placed
        .iter()
        .flatten()
        .any(|coordinate| !coordinate.is_finite())
    {
        return Err(
            "sketch text outline exceeded the working coordinate range: expected finite vertices"
                .into(),
        );
    }
    Ok(placed)
}

/// Find the nearest point on the analytic glyph shape. For example,
/// `pick_sketch_text(&style, anchor, scale, cursor)?` for a canvas context menu.
pub fn pick_sketch_text(
    style: &SketchTextStyle,
    anchor: [f64; 2],
    scale: f64,
    cursor: [f64; 2],
) -> Result<Option<[f64; 2]>, String> {
    let size = working_em(style, anchor, scale)?;
    if style.content.trim().is_empty() {
        return Ok(None);
    }
    let shape = glyph_shape(style, size, scale)?;
    let shift = vertical_shift(&shape, &style.v_align.0)?;
    let (sin, cos) = style.rotation.sin_cos();
    let [x, y] = [cursor[0] - anchor[0], cursor[1] - anchor[1]];
    let local = [x * cos + y * sin, y * cos - x * sin - shift];
    let [x, y] = closest_glyph_point(&shape, local)?;
    let y = y + shift;
    Ok(Some([
        anchor[0] + x * cos - y * sin,
        anchor[1] + x * sin + y * cos,
    ]))
}

fn closest_glyph_point(shape: &topods::Shape, [x, y]: [f64; 2]) -> Result<[f64; 2], String> {
    use martensite_tkmath::gp::Point3;
    use martensite_tktopalgo::{
        brep_builder_api::BRepBuilderAPIMakeVertex, brep_extrema::BRepExtremaDistShapeShape,
    };
    let target: topods::Shape = BRepBuilderAPIMakeVertex::new(Point3::new(x, y, 0.))
        .and_then(|builder| builder.vertex())
        .map_err(|cause| cause.to_string())?
        .into();
    let distance = BRepExtremaDistShapeShape::with_shapes(&target, shape, Default::default())
        .map_err(|cause| cause.to_string())?;
    let point = distance
        .point_on_shape2(1)
        .map_err(|cause| cause.to_string())?;
    Ok([point.x(), point.y()])
}

/// Standard CAD font aliases that Fontconfig/OS font managers resolve when physical
/// platform fonts are absent.
const STANDARD_FONT_ALIASES: [&str; 3] = ["Arial", "Tahoma", "Times New Roman"];

/// List registered fonts for the sketch editor. For example, offer the returned
/// family names beside the system-default choice in a font picker.
pub fn available_sketch_font_families() -> Vec<String> {
    let mgr = FontFontMgr::get_instance();
    let fonts = mgr.get_available_fonts();
    let mut families: Vec<_> = fonts
        .iter()
        .filter_map(|font| {
            let name = std::str::from_utf8(font.font_name().as_bytes()).ok()?;
            (!name.is_empty()).then(|| name.to_owned())
        })
        .collect();
    for alias in STANDARD_FONT_ALIASES {
        if families.iter().any(|name| name.eq_ignore_ascii_case(alias)) {
            continue;
        }
        if resolve_sketch_font(
            alias,
            martensite_tkservice::font::FontFontAspect::Regular,
            1.0,
        )
        .is_ok()
        {
            families.push(alias.to_owned());
        }
    }
    families.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
    families.dedup_by(|first, second| first.eq_ignore_ascii_case(second));
    families
}
