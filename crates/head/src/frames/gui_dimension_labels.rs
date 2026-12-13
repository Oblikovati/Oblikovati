// SPDX-License-Identifier: GPL-2.0-only
use super::{HeadWindow, HeadWork};
use oblikovati_gui::GuiDimensionLabel;
#[path = "gui_dimension_projection.rs"]
mod dimension_projection;

/// Project the active sketch axes using the Go grid span (20 cells per side).
pub(super) fn projected_sketch_axes(
    window: &dyn HeadWindow,
    commands: &oblikovati_gui::GuiCommandState,
) -> Vec<[[i32; 2]; 2]> {
    let Some(options) = commands
        .sketch_options
        .as_ref()
        .filter(|options| options.axes_visible)
    else {
        return Vec::new();
    };
    let Some(plane) = commands.active_sketch_plane else {
        return Vec::new();
    };
    let half = options.grid_spacing_cm * 20.;
    if !half.is_finite() || half <= 0. {
        return Vec::new();
    }
    let points = [[-half, 0.], [half, 0.], [0., -half], [0., half]];
    match window.sketch_pixels(plane, &points) {
        Ok(pixels) if pixels.len() == 4 => vec![[pixels[0], pixels[1]], [pixels[2], pixels[3]]],
        _ => Vec::new(),
    }
}

pub(super) fn projected_dimension_labels(
    window: &mut dyn HeadWindow,
    owner: &dyn HeadWork,
) -> Result<(Vec<GuiDimensionLabel>, bool), String> {
    let annotations = owner.sketch_dimension_annotations()?;
    let mut declines = annotations.declines;
    let mut labels = Vec::new();
    let (projections, resized) =
        dimension_projection::project_consistent(window, &annotations.labels)?;
    for (annotation, projection) in annotations.labels.into_iter().zip(projections) {
        match projection.position {
            Ok(pixel) => {
                let line = match projection.line.transpose() {
                    Ok(line) => line,
                    Err(cause) => {
                        declines.push(format!("dimension line {:?}: {cause}", annotation.text));
                        None
                    }
                };
                labels.push(GuiDimensionLabel {
                    pixel,
                    line,
                    witnesses: projection.witnesses,
                    unit: annotation.unit.map(str::to_owned),
                    text: annotation.text,
                    basic_box: annotation.basic_box,
                    role: annotation.role,
                    edit: annotation.edit,
                });
            }
            Err(cause) => declines.push(format!(
                "dimension label {:?} at {:?}: {cause}",
                annotation.text, annotation.position
            )),
        }
    }
    if !declines.is_empty() {
        window.show_command_notice(crate::DesktopCommandNotice::AuthoringFailed {
            cause: declines.join("; "),
        })?;
    }
    Ok((labels, resized))
}
/// Marks the camera cannot place are left out: a mark is a reading aid, never a modelling input.
pub(super) fn projected_constraint_glyphs(
    window: &dyn HeadWindow,
    owner: &dyn HeadWork,
) -> Vec<oblikovati_gui::GuiConstraintGlyph> {
    project_constraint_marks(window, owner.sketch_constraint_marks())
}
fn project_constraint_marks(
    window: &dyn HeadWindow,
    marks: Vec<crate::HeadConstraintMark>,
) -> Vec<oblikovati_gui::GuiConstraintGlyph> {
    let pixels = project_mark_pixels(window, &marks);
    marks
        .into_iter()
        .zip(pixels)
        .filter_map(|(mark, pixel)| {
            Some(oblikovati_gui::GuiConstraintGlyph {
                sketch: mark.sketch,
                constraint: mark.constraint,
                related: mark.related,
                pixel: pixel?,
                text: mark.text,
                selected: mark.selected,
            })
        })
        .collect()
}
fn project_mark_pixels(
    window: &dyn HeadWindow,
    marks: &[crate::HeadConstraintMark],
) -> Vec<Option<[i32; 2]>> {
    let Some(first) = marks.first() else {
        return Vec::new();
    };
    if marks.iter().all(|mark| mark.plane.same_recipe(first.plane)) {
        let points: Vec<_> = marks.iter().map(|mark| mark.at).collect();
        if let Ok(pixels) = window.sketch_pixels(first.plane, &points)
            && pixels.len() == marks.len()
        {
            return pixels.into_iter().map(Some).collect();
        }
    }
    marks
        .iter()
        .map(|mark| window.sketch_pixel(mark.plane, mark.at).ok())
        .collect()
}

/// Project active-sketch degrees-of-freedom indicators into screen pixels and unit screen axes.
pub(super) fn project_freedom_indicators(
    window: &dyn HeadWindow,
    commands: &mut oblikovati_gui::GuiCommandState,
) {
    let Some(plane) = commands.active_sketch_plane else {
        commands.freedom_indicators.clear();
        return;
    };
    for indicator in &mut commands.freedom_indicators {
        let Ok(origin_px) = window.sketch_pixel(plane, indicator.position) else {
            indicator.pixel = None;
            indicator.screen_axes.clear();
            continue;
        };
        indicator.pixel = Some(origin_px);
        indicator.screen_axes = indicator
            .axes
            .iter()
            .filter_map(|&[ax, ay]| {
                let tip = [indicator.position[0] + ax, indicator.position[1] + ay];
                let tip_px = window.sketch_pixel(plane, tip).ok()?;
                let dx = (tip_px[0] - origin_px[0]) as f32;
                let dy = (tip_px[1] - origin_px[1]) as f32;
                const MIN_SCREEN_AXIS_LEN_PX: f32 = 1e-4; // tol:screen_space minimum projected freedom axis length

                let len = dx.hypot(dy);
                (len.is_finite() && len > MIN_SCREEN_AXIS_LEN_PX).then_some([dx / len, dy / len])
            })
            .collect();
    }
}
/// How far the triad's axes reach on screen, in pixels: a mark, not a measure.
const TRIAD_REACH: i32 = 28;
/// The chosen row's outline in pixels; a segment a window cannot project shows nothing.
pub(super) fn projected_browser_outline(
    window: &dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Vec<[[i32; 2]; 2]> {
    owner
        .selected_browser_outline()
        .into_iter()
        .filter_map(|[from, to]| {
            Some([window.model_pixel(from).ok()?, window.model_pixel(to).ok()?])
        })
        .collect()
}
pub(super) fn projected_selected_edges(
    window: &dyn HeadWindow,
    owner: &mut dyn HeadWork,
) -> Vec<Vec<[[i32; 2]; 2]>> {
    owner
        .selected_edge_outlines()
        .into_iter()
        .map(|edge| {
            edge.into_iter()
                .filter_map(|[from, to]| {
                    Some([window.model_pixel(from).ok()?, window.model_pixel(to).ok()?])
                })
                .collect()
        })
        .collect()
}
/// The toolbar's triad at its sketch position; a window that cannot project shows none.
pub(super) fn project_precise_triad(
    window: &dyn HeadWindow,
    owner: &dyn HeadWork,
    commands: &mut oblikovati_gui::GuiCommandState,
) {
    commands.work_axes = project_work_axes(window, owner);
    project_work_point_overlays(window, commands);
    commands.sketch_ellipse_axis_preview =
        owner
            .sketch_ellipse_axis_preview()
            .and_then(|(plane, [first, second])| {
                Some([
                    window.sketch_pixel(plane, first).ok()?,
                    window.sketch_pixel(plane, second).ok()?,
                ])
            });
    if let Some(session) = commands.section_view.session.as_mut()
        && let Some((anchor, ring)) = owner.active_section_guide_geometry()
    {
        session.toolbar_anchor = window.model_pixel(anchor).ok();
        session.rotate_ring = ring
            .into_iter()
            .filter_map(|pt| window.model_pixel(pt).ok())
            .collect();
    }
    let Some(target) = commands.precise_target.as_mut() else {
        return;
    };
    let Some((plane, at)) = owner.precise_triad_position() else {
        return;
    };
    target.triad = window.sketch_pixel(plane, at).ok().map(triad_pixels);
    target.origin_triad = window.sketch_pixel(plane, [0., 0.]).ok().map(triad_pixels);
}
fn project_work_axes(
    window: &dyn HeadWindow,
    owner: &dyn HeadWork,
) -> Vec<oblikovati_gui::GuiWorkAxisDisplay> {
    owner
        .work_axis_displays(window.presentation_bounds())
        .into_iter()
        .filter_map(|segment| {
            let start = window.model_pixel(segment.endpoints[0]).ok()?;
            let end = window.model_pixel(segment.endpoints[1]).ok()?;
            Some(oblikovati_gui::GuiWorkAxisDisplay {
                id: segment.id,
                name: segment.name,
                ends: [start, end],
                selected: segment.selected,
            })
        })
        .collect()
}
fn project_work_point_overlays(
    window: &dyn HeadWindow,
    commands: &mut oblikovati_gui::GuiCommandState,
) {
    for marker in &mut commands.work_points {
        marker.pixel = window.model_pixel(marker.position).ok();
    }
    if let Some(arrow) = commands
        .repair_environment
        .as_mut()
        .and_then(|env| env.normal_arrow.as_mut())
    {
        let origin = arrow.origin_3d;
        let tip = [
            origin[0] + arrow.normal_3d[0] * 1.6,
            origin[1] + arrow.normal_3d[1] * 1.6,
            origin[2] + arrow.normal_3d[2] * 1.6,
        ];
        if let (Ok(o), Ok(t)) = (window.model_pixel(origin), window.model_pixel(tip)) {
            arrow.origin_px = [o[0] as f32, o[1] as f32];
            arrow.tip_px = [t[0] as f32, t[1] as f32];
        }
    }
    let Some(grounded) = commands
        .work_point
        .as_mut()
        .and_then(|wp| wp.grounded.as_mut())
    else {
        return;
    };
    let origin = grounded.coordinates;
    grounded.screen_origin = window.model_pixel(origin).ok();
    let span = 0.8;
    let x = window
        .model_pixel([origin[0] + span, origin[1], origin[2]])
        .ok();
    let y = window
        .model_pixel([origin[0], origin[1] + span, origin[2]])
        .ok();
    let z = window
        .model_pixel([origin[0], origin[1], origin[2] + span])
        .ok();
    if let (Some(x), Some(y), Some(z)) = (x, y, z) {
        grounded.screen_axes = Some([x, y, z]);
    }
}
fn triad_pixels(origin: [i32; 2]) -> [[i32; 2]; 3] {
    [
        origin,
        [origin[0] + TRIAD_REACH, origin[1]],
        [origin[0], origin[1] - TRIAD_REACH],
    ]
}
/// The fixed half-size of an origin datum, in document lengths.
const ORIGIN_PLANE_REACH: f64 = 6.;
/// Leave visual breathing room around the scene when a datum follows its bounds.
const ORIGIN_AUTO_MARGIN: f64 = 1.1;

fn automatic_origin_reach(bounds: Option<[[f64; 3]; 2]>) -> f64 {
    let Some(bounds) = bounds else {
        return ORIGIN_PLANE_REACH;
    };
    if bounds.iter().flatten().any(|value| !value.is_finite()) {
        return ORIGIN_PLANE_REACH;
    }
    let largest = bounds
        .into_iter()
        .flatten()
        .map(f64::abs)
        .fold(0., f64::max);
    let reach = largest * ORIGIN_AUTO_MARGIN;
    if reach.is_finite() {
        reach.max(ORIGIN_PLANE_REACH)
    } else {
        ORIGIN_PLANE_REACH
    }
}

/// Project the built-in origin center point into framebuffer pixels.
pub(super) fn origin_center_pixel(
    window: &dyn HeadWindow,
    commands: &oblikovati_gui::GuiCommandState,
) -> Option<[i32; 2]> {
    if commands.document.is_none()
        || (commands.authoring != oblikovati_gui::GuiAuthoringContext::Part
            && commands.document_type != Some(oblikovati_api::types::DOCUMENT_ASSEMBLY))
    {
        return None;
    }
    window.model_pixel([0., 0., 0.]).ok()
}

/// Project the origin axes at fixed and scene-sized reaches.
pub(super) fn origin_axis_lines(
    window: &dyn HeadWindow,
    commands: &oblikovati_gui::GuiCommandState,
) -> Vec<oblikovati_gui::GuiOriginAxis> {
    if commands.document.is_none()
        || (commands.authoring != oblikovati_gui::GuiAuthoringContext::Part
            && commands.document_type != Some(oblikovati_api::types::DOCUMENT_ASSEMBLY))
    {
        return Vec::new();
    }
    let automatic = automatic_origin_reach(window.presentation_bounds());
    ["X Axis", "Y Axis", "Z Axis"]
        .into_iter()
        .enumerate()
        .filter_map(|(axis, label)| {
            let ends = project_axis(window, axis, ORIGIN_PLANE_REACH)?;
            let automatic_ends = if automatic == ORIGIN_PLANE_REACH {
                ends
            } else {
                project_axis(window, axis, automatic)?
            };
            Some(oblikovati_gui::GuiOriginAxis {
                label,
                ends,
                automatic_ends,
            })
        })
        .collect()
}
fn project_axis(window: &dyn HeadWindow, axis: usize, reach: f64) -> Option<[[i32; 2]; 2]> {
    let mut first = [0.; 3];
    first[axis] = -reach;
    let mut last = [0.; 3];
    last[axis] = reach;
    Some([
        window.model_pixel(first).ok()?,
        window.model_pixel(last).ok()?,
    ])
}
/// Project the origin planes at fixed and scene-sized reaches.
pub(super) fn origin_plane_outlines(
    window: &dyn HeadWindow,
    commands: &oblikovati_gui::GuiCommandState,
) -> Vec<oblikovati_gui::GuiOriginPlane> {
    use oblikovati_gui::GuiOriginPlaneKind::{Xy, Xz, Yz};
    use oblikovati_model::sketch::SketchPlane;
    if commands.document.is_none()
        || (commands.authoring != oblikovati_gui::GuiAuthoringContext::Part
            && commands.document_type != Some(oblikovati_api::types::DOCUMENT_ASSEMBLY))
    {
        return Vec::new();
    }
    let bounds = window.presentation_bounds();
    let automatic = automatic_origin_reach(bounds);
    [
        (Xy, SketchPlane::xy()),
        (Xz, SketchPlane::xz()),
        (Yz, SketchPlane::yz()),
    ]
    .into_iter()
    .filter_map(|(kind, plane)| {
        let corners = project_origin_plane(window, plane, ORIGIN_PLANE_REACH)?;
        let automatic_corners = if automatic == ORIGIN_PLANE_REACH {
            corners
        } else {
            project_origin_plane(window, plane, automatic)?
        };
        Some(oblikovati_gui::GuiOriginPlane {
            kind,
            corners,
            automatic_corners,
            picker_corners: picker_extent(plane, bounds)
                .and_then(|extent| project_plane_extent(window, plane, extent))
                .unwrap_or(corners),
        })
    })
    .collect()
}
fn project_origin_plane(
    window: &dyn HeadWindow,
    plane: oblikovati_model::sketch::SketchPlane,
    reach: f64,
) -> Option<[[i32; 2]; 4]> {
    project_plane_extent(window, plane, [[-reach; 2], [reach; 2]])
}

fn project_plane_extent(
    window: &dyn HeadWindow,
    plane: oblikovati_model::sketch::SketchPlane,
    [[left, bottom], [right, top]]: [[f64; 2]; 2],
) -> Option<[[i32; 2]; 4]> {
    let outline = [[left, bottom], [right, bottom], [right, top], [left, top]];
    window.sketch_pixels(plane, &outline).ok()?.try_into().ok()
}

fn picker_extent(
    plane: oblikovati_model::sketch::SketchPlane,
    bounds: Option<[[f64; 3]; 2]>,
) -> Option<[[f64; 2]; 2]> {
    let [low, high] = bounds?;
    if !bounds_3d_valid(low, high) {
        return None;
    }
    // Origin planes are axis-aligned, but XZ uses -Z for local Y so projected bounds can invert.
    let first = plane.to_sketch(low).ok()?;
    let second = plane.to_sketch(high).ok()?;
    let minimum: [f64; 2] = std::array::from_fn(|i| first[i].min(second[i]));
    let maximum: [f64; 2] = std::array::from_fn(|i| first[i].max(second[i]));
    padded_sketch_bounds(minimum, maximum)
}

fn bounds_3d_valid(low: [f64; 3], high: [f64; 3]) -> bool {
    !(0..3).any(|axis| !low[axis].is_finite() || !high[axis].is_finite() || high[axis] < low[axis])
}

fn padded_sketch_bounds(minimum: [f64; 2], maximum: [f64; 2]) -> Option<[[f64; 2]; 2]> {
    let span: [f64; 2] = std::array::from_fn(|i| maximum[i] - minimum[i]);
    let longest = span[0].max(span[1]);
    if longest <= 0. || span.iter().any(|s| !s.is_finite() || *s < 0.) {
        return None;
    }
    let center: [f64; 2] = std::array::from_fn(|i| minimum[i] + span[i] * 0.5);
    let half = span.map(|width| width.max(longest * 0.15) * 0.625);
    Some([
        std::array::from_fn(|i| center[i] - half[i]),
        std::array::from_fn(|i| center[i] + half[i]),
    ])
}

#[cfg(test)]
#[path = "gui_dimension_labels/tests.rs"]
mod tests;

#[cfg(test)]
#[path = "gui_dimension_labels/origin_tests.rs"]
mod origin_tests;
