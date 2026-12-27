// SPDX-License-Identifier: GPL-2.0-only
//! The SVG renderer is contained here; output is coverage, not premultiplied color.
use super::svg_roles::role_document;
use image::{
    RgbaImage,
    imageops::{self, FilterType},
};
use resvg::{tiny_skia, usvg};
use std::{fmt::Write, sync::Arc};

pub(crate) fn rasterize_identity(
    source: &str,
    edge: u32,
    mode: usize,
) -> Result<crate::GuiAtlas, String> {
    rasterize_identity_at_size(source, [edge; 2], mode)
}

pub(crate) fn rasterize_identity_at_size(
    source: &str,
    extent: [u32; 2],
    mode: usize,
) -> Result<crate::GuiAtlas, String> {
    let mut resolved = resolve_identity_paints(source, mode)?;
    apply_identity_classes(&mut resolved, mode)?;
    let pixels = render_at_size(resolved.as_bytes(), extent)?;
    let rgba = pixels.pixels().iter().map(demultiply_pixel).collect();
    Ok(crate::GuiAtlas {
        extent,
        rgba: Arc::new(rgba),
    })
}

fn demultiply_pixel(pixel: &tiny_skia::PremultipliedColorU8) -> [u8; 4] {
    let p = pixel.demultiply();
    [p.red(), p.green(), p.blue(), p.alpha()]
}

fn resolve_identity_paints(mut source: &str, mode: usize) -> Result<String, String> {
    let mut resolved = String::with_capacity(source.len());
    while let Some((before, paint)) = source.split_once("var(--") {
        let (name, rest) = paint
            .split_once(',')
            .ok_or("icon paint: expected a fallback")?;
        let end = rest
            .find(['"', '\''])
            .and_then(|quote| rest[..quote].rfind(')'))
            .ok_or("icon paint: expected a closing delimiter")?;
        resolved.push_str(before);
        resolved.push_str(lookup_identity_paint(name, mode)?);
        source = &rest[end + 1..];
    }
    resolved.push_str(source);
    Ok(resolved)
}

fn lookup_identity_paint(name: &str, mode: usize) -> Result<&'static str, String> {
    super::identity_paints::PAINTS
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, colors)| colors[mode])
        .ok_or_else(|| format!("identity icon paint {name:?}: expected a design token"))
}

fn apply_identity_classes(svg: &mut String, mode: usize) -> Result<(), String> {
    if !svg.contains("class=") {
        return Ok(());
    }
    let rules = build_identity_style_rules(svg, mode)?;
    let root = svg
        .find("<svg")
        .and_then(|start| svg[start..].find('>').map(|end| start + end + 1))
        .ok_or("identity icon classes: expected an SVG root")?;
    svg.insert_str(root, &rules);
    Ok(())
}

fn build_identity_style_rules(svg: &str, mode: usize) -> Result<String, String> {
    let mut rules = String::from("<style>");
    for (token, colors) in super::identity_paints::PAINTS {
        for (prefix, property) in [('f', "fill"), ('s', "stroke")] {
            let class = format!("{prefix}-{token}");
            if svg.contains(&class) {
                write!(rules, ".{class}{{{property}:{}}}", colors[mode])
                    .map_err(|cause| cause.to_string())?;
            }
        }
    }
    rules.push_str("</style>");
    Ok(rules)
}
#[derive(Clone, Debug)]
pub(crate) struct IconRoleMasks {
    pub edge: u32,
    pub cover: [Vec<u8>; 4],
}
pub(crate) fn rasterize_roles(source: &[u8], edge: u32) -> Result<IconRoleMasks, String> {
    if !(1..=512).contains(&edge) {
        return Err(format!(
            "icon edge {edge}: expected a pixel size in 1..=512"
        ));
    }
    let full = render(&role_document(source, None)?, edge * 4)?;
    let bounds = content_bounds(&full)?;
    let mut cover: [Vec<u8>; 4] = Default::default();
    for (role, mask) in cover.iter_mut().enumerate() {
        let pixels = render(&role_document(source, Some(role))?, edge * 4)?;
        *mask = normalized_alpha(&pixels, bounds, edge);
    }
    Ok(IconRoleMasks { edge, cover })
}
fn render(source: &[u8], edge: u32) -> Result<tiny_skia::Pixmap, String> {
    render_at_size(source, [edge; 2])
}

/// A diagram of an add-in as colored cells, with the shape of its view box (#4411).
pub(crate) struct SvgPicture {
    pub extent: [u32; 2],
    pub shape: [f32; 2],
    pub colors: Vec<[f32; 4]>,
}

impl SvgPicture {
    /// The part of the diagram that has the element `id`: left, top, right, bottom from 0 to 1.
    /// Example: `SvgPicture::part(svg, "bore")`.
    pub(crate) fn part(svg: &str, id: &str) -> Option<[f32; 4]> {
        let tree = svg_tree(svg.as_bytes()).ok()?;
        let bounds = tree.node_by_id(id)?.abs_bounding_box()?;
        let (width, height) = (tree.size().width(), tree.size().height());
        Some([
            bounds.left() / width,
            bounds.top() / height,
            bounds.right() / width,
            bounds.bottom() / height,
        ])
    }
}

/// Draw `svg` with at most `edge` cells on its longer side.
/// Example: `picture_of_svg("<svg …/>", 96)?`.
pub(crate) fn picture_of_svg(svg: &str, edge: u32) -> Result<SvgPicture, String> {
    let tree = svg_tree(svg.as_bytes())?;
    let shape = [tree.size().width(), tree.size().height()];
    let scale = edge as f32 / shape[0].max(shape[1]);
    let extent = shape.map(|side| (side * scale).round().max(1.) as u32);
    let color = |pixel: &tiny_skia::PremultipliedColorU8| {
        let pixel = pixel.demultiply();
        [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()].map(|part| f32::from(part) / 255.)
    };
    let pixels = render_at_size(svg.as_bytes(), extent)?;
    Ok(SvgPicture {
        extent,
        shape,
        colors: pixels.pixels().iter().map(color).collect(),
    })
}

/// Read a document without access to files or to the network: its text can come from an add-in.
fn svg_tree(source: &[u8]) -> Result<usvg::Tree, String> {
    let resolvers = usvg::Resolvers {
        image_href: usvg::ImageHrefResolver {
            resolve_data: Box::new(|_, _, _, _| None),
            resolve_string: Box::new(|_, _, _| None),
        },
    };
    usvg::Tree::from_data(source, &usvg::Options::default(), &resolvers)
        .map_err(|cause| format!("icon SVG: expected a renderable role document: {cause}"))
}

fn render_at_size(source: &[u8], [width, height]: [u32; 2]) -> Result<tiny_skia::Pixmap, String> {
    let tree = svg_tree(source)?;
    let mut pixmap = tiny_skia::Pixmap::new(width, height)
        .ok_or_else(|| format!("icon raster {width} × {height}: expected allocatable pixels"))?;
    let transform = tiny_skia::Transform::from_scale(
        width as f32 / tree.size().width(),
        height as f32 / tree.size().height(),
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Ok(pixmap)
}
fn content_bounds(pixels: &tiny_skia::Pixmap) -> Result<[u32; 4], String> {
    let mut bounds = [pixels.width(), pixels.height(), 0, 0];
    for (i, p) in pixels.pixels().iter().enumerate() {
        if p.alpha() > 16 {
            let (x, y) = (i as u32 % pixels.width(), i as u32 / pixels.width());
            bounds = [
                bounds[0].min(x),
                bounds[1].min(y),
                bounds[2].max(x + 1),
                bounds[3].max(y + 1),
            ];
        }
    }
    if bounds[0] >= bounds[2] || bounds[1] >= bounds[3] {
        return Err(format!(
            "icon content bounds {bounds:?}: expected nonempty alpha coverage above 16"
        ));
    }
    Ok(bounds)
}
fn normalized_alpha(
    pixels: &tiny_skia::Pixmap,
    [left, top, right, bottom]: [u32; 4],
    edge: u32,
) -> Vec<u8> {
    let cropped = crop_alpha_image(pixels, [left, top, right, bottom]);
    let scale = 0.92 * f64::from(edge) / f64::from((right - left).max(bottom - top));
    let width = (f64::from(right - left) * scale).round().max(1.) as u32;
    let height = (f64::from(bottom - top) * scale).round().max(1.) as u32;
    let scaled = imageops::resize(&cropped, width, height, FilterType::CatmullRom);
    let mut out = RgbaImage::new(edge, edge);
    let (dx, dy) = (
        i64::from((edge - width) / 2),
        i64::from((edge - height) / 2),
    );
    imageops::replace(&mut out, &scaled, dx, dy);
    out.pixels().map(|pixel| pixel[3]).collect()
}
fn crop_alpha_image(pixels: &tiny_skia::Pixmap, [left, top, right, bottom]: [u32; 4]) -> RgbaImage {
    let mut cropped = RgbaImage::new(right - left, bottom - top);
    for (x, y, pixel) in cropped.enumerate_pixels_mut() {
        let alpha = pixels.pixels()[((y + top) * pixels.width() + x + left) as usize].alpha();
        *pixel = image::Rgba([255, 255, 255, alpha]);
    }
    cropped
}
